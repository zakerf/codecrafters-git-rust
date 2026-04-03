use crate::git::hash::Hash;
use crate::git::object::FileObject;
use crate::git::utils::{decode_git_object, validate_sha1, write_git_object, GitError, ObjectKind, DIRECTORY_MODE, EXECUTABLE_FILE_MODE, NULL_BYTE, OBJECTS_FOLDER, REGULAR_FILE_MODE, SYMBOLIC_LINK_MODE};
use anyhow::Context;
use std::fs;
use std::path::PathBuf;

#[allow(dead_code)]
pub struct TreeObject {
    hash: Hash,
    header: Vec<u8>,
    entries: Vec<TreeEntry>,
}

#[allow(dead_code)]
struct TreeEntry {
    mode: String,
    name: String,
    object: ObjectKind,
}

impl TryFrom<String> for TreeObject {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let (hash, object_path) = validate_sha1(value)?;
        let mut file_content = decode_git_object(object_path)?;

        let null_byte_index = file_content
            .iter()
            .position(|&c| c == NULL_BYTE as u8)
            .ok_or(GitError::InvalidData("no null byte found in header"))?;

        let mut content = file_content.split_off(null_byte_index + 1);
        let mut header = file_content;
        header.push(NULL_BYTE as u8);

        let mut tree = TreeObject {
            hash,
            header,
            entries: vec![],
        };

        while !content.is_empty() && content.len() >= 20 {
            let null_byte_index = content
                .iter()
                .position(|&c| c == NULL_BYTE as u8)
                .ok_or(GitError::InvalidData("invalid tree entry"))?;

            let header = &content[..null_byte_index];
            let space_index = header
                .iter()
                .position(|&c| c == b' ')
                .ok_or(GitError::InvalidData("no space in header"))?;

            let mode = String::from_utf8(header[..space_index].to_vec())?;
            let name = String::from_utf8(header[space_index + 1..].to_vec())?;

            let hash_start = null_byte_index + 1;
            let hash = content[hash_start..hash_start + 20].to_vec().iter().map(|b| format!("{:02x}", b)).collect::<String>();

            content.drain(..hash_start + 20);

            let parse_object_result = match mode.trim() {
                REGULAR_FILE_MODE | EXECUTABLE_FILE_MODE | SYMBOLIC_LINK_MODE => FileObject::try_from(hash).map(|file| (name.trim().to_string(), ObjectKind::File(file))),
                DIRECTORY_MODE => TreeObject::try_from(hash).map(|sub_tree| (name.trim().to_string(), ObjectKind::Tree(sub_tree))),
                _ => Err(GitError::InvalidData("unknown mode").into()),
            };
            match parse_object_result {
                Ok((name, object_kind)) => tree.entries.push(TreeEntry { mode, name, object: object_kind }),
                Err(err) => return Err(err),
            }
        }

        anyhow::Ok(tree)
    }
}

impl TryFrom<PathBuf> for TreeObject {
    type Error = anyhow::Error;

    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        let objects_folder = PathBuf::from(OBJECTS_FOLDER);

        if !objects_folder.try_exists()? {
            return Err(GitError::NotInsideRepository.into())
        }

        if !value.try_exists()? {
            return Err(GitError::FileNotFound(value).into())
        }

        let mut tree = TreeObject {
            hash: Hash { inner: "0000000000000000000000000000000000000000".to_string() },
            header: vec![],
            entries: vec![]
        };

        fs::read_dir(value)?
            .into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|f| !f.file_name().eq(".git"))
            .filter_map(|entry| {
                let path = entry.path();
                if path.is_dir() {
                    TreeObject::try_from(path)
                        .ok()
                        .map(|sub_tree| (entry.file_name().to_string_lossy().to_string(), DIRECTORY_MODE, ObjectKind::Tree(sub_tree)))
                } else {
                    FileObject::try_from(path)
                        .ok()
                        // todo: everything is a regular file
                        .map(|file| (entry.file_name().to_string_lossy().to_string(), REGULAR_FILE_MODE, ObjectKind::File(file)))
                }
            })
            .for_each(|object| tree.entries.push(TreeEntry { name: object.0, mode: object.1.to_string(), object: object.2 }));

        tree.entries.sort_by(|a, b| a.name.cmp(&b.name));

        let content = tree.object_content();
        let total_size = content.len();
        let header = format!("tree {}{}", total_size, NULL_BYTE).into_bytes();

        let mut full_content = header.clone();
        full_content.extend(content);

        let hash = Hash::try_from(full_content.as_slice())?;

        let tree = TreeObject {
            hash,
            header,
            ..tree
        };

        Ok(tree)
    }
}

impl TreeObject {
    pub fn summary(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|entry| entry.name.clone())
            .collect::<Vec<String>>()
    }

    pub fn persist(&mut self) -> anyhow::Result<()> {
        let entries = &mut self.entries;
        for entry in entries.iter_mut() {
            match &mut entry.object {
                ObjectKind::File(file) => { file.persist().with_context(|| format!("failed to persist file {}", entry.name))? }
                ObjectKind::Tree(tree) => { tree.persist().with_context(|| format!("failed to persist file {}", entry.name))? }
            }
        }

        write_git_object(self.hash.objects_path(), &self.header, &self.object_content())
    }

    pub fn hash(&self) -> &Hash {
        &self.hash
    }

    fn object_content(&self) -> Vec<u8> {
        self.entries
            .iter()
            .flat_map(|entry| {
                let hash_bytes = match &entry.object {
                    ObjectKind::File(file) => { file.hash().to_bytes() }
                    ObjectKind::Tree(tree) => { tree.hash.to_bytes() }
                };
                let mut start = format!("{} {}{}", entry.mode, entry.name, NULL_BYTE).into_bytes();
                start.extend(hash_bytes);
                start
            })
            .collect::<Vec<u8>>()
    }
}