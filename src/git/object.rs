use crate::git::hash::Hash;
use crate::git::utils::{decode_git_object, validate_sha1, write_git_object, GitError, NULL_BYTE, OBJECTS_FOLDER};
use std::fs;
use std::path::PathBuf;

pub struct FileObject {
    hash: Hash,
    header: Vec<u8>,
    content: Vec<u8>,
}

impl TryFrom<String> for FileObject {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let (hash, object_path) = validate_sha1(value)?;
        let mut file_content = decode_git_object(object_path)?;

        let null_byte_index = file_content
            .iter()
            .position(|&c| c == NULL_BYTE as u8)
            .ok_or(GitError::InvalidData("no null byte found"))?;

        let content = file_content.split_off(null_byte_index + 1);
        let mut header = file_content;
        header.push(NULL_BYTE as u8);

        Ok(FileObject {
            hash,
            header,
            content,
        })
    }
}

impl TryFrom<PathBuf> for FileObject {
    type Error = anyhow::Error;

    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        let objects_folder = PathBuf::from(OBJECTS_FOLDER);

        if !objects_folder.try_exists()? {
            return Err(GitError::NotInsideRepository.into())
        }

        if !value.try_exists()? {
            return Err(GitError::FileNotFound(value).into())
        }

        let file = fs::read(value)?;
        let header = format!("blob {}{}", file.len(), NULL_BYTE).into_bytes();

        let mut full_content = header.clone();
        full_content.extend(file.clone());

        let hash = Hash::try_from(full_content.as_slice())?;

        Ok(FileObject {
            hash,
            header,
            content: file,
        })
    }
}

impl FileObject {
    pub fn file_content_as_string(&self) -> anyhow::Result<String> {
        String::from_utf8(self.file_content().to_vec())
            .map_err(|e| e.into())
    }

    pub fn persist(&mut self) -> anyhow::Result<()> {
        write_git_object(self.hash.objects_path(), &self.header, &self.content)
    }

    pub fn hash(&self) -> &Hash {
        &self.hash
    }

    fn file_content(&self) -> &[u8] {
        self.content.as_slice()
    }
}