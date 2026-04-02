use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use sha1::{Digest, Sha1};
use std::{fs, io};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;
use anyhow::Context;
use hex::FromHex;

const OBJECTS_FOLDER: &str = ".git/objects";
const NULL_BYTE: char = '\0';
const REGULAR_FILE_MODE: &str = "100644";
const EXECUTABLE_FILE_MODE: &str = "100755";
const SYMBOLIC_LINK_MODE: &str = "120000";
const DIRECTORY_MODE: &str = "40000";

#[derive(thiserror::Error, Debug)]
enum GitError {
    #[error("not inside a git repository, .git folder not found")]
    NotInsideRepository,
    #[error("file not found at path {0}")]
    FileNotFound(PathBuf),
    #[error("invalid data because of {0}")]
    InvalidData(&'static str),
    #[error("string '{0}' is not a valid sha1")]
    InvalidSha1(String),
}

pub struct Repository;

impl Repository {
    pub fn init() -> anyhow::Result<()> {
        fs::create_dir(".git")?;
        fs::create_dir(".git/objects")?;
        fs::create_dir(".git/refs")?;
        fs::write(".git/HEAD", "ref: refs/heads/main\n")?;

        Ok(())
    }

    pub fn get_current() -> anyhow::Result<Repository> {
        match std::env::current_dir()?.join(".git").try_exists() {
            Ok(_) => Ok(Repository),
            Err(e) => Err(e.into()),
        }
    }

    pub fn write_current_tree(&self) -> anyhow::Result<Hash> {
        let current_dir = std::env::current_dir()?;
        let mut current_tree = TreeObject::from_directory(current_dir)?;
        current_tree.persist()?;
        Ok(current_tree.hash.clone())
    }
}

#[derive(Debug, Clone)]
pub struct Hash {
    inner: String,
}

impl Hash {
    fn from_sha1(sha1: String) -> anyhow::Result<Hash> {
        if sha1.is_empty() || sha1.len() != 40 {
            return Err(GitError::InvalidSha1(sha1).into())
        }

        if !sha1.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(GitError::InvalidSha1(sha1).into())
        }

        Ok(Hash {
            inner: sha1.trim().to_string(),
        })
    }

    fn from_file_content(bytes: &Vec<u8>) -> anyhow::Result<Hash> {
        let mut actual_file_content: Vec<u8> = format!("blob {}{}", bytes.len(), NULL_BYTE).into();
        actual_file_content.extend(bytes);

        let mut hasher = Sha1::default();
        hasher.update(&actual_file_content);

        Ok(Hash {
            inner: hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>(),
        })
    }

    fn from_raw_bytes(bytes: &[u8]) -> anyhow::Result<Hash> {
        let mut hasher = Sha1::default();
        hasher.update(bytes);
        Ok(Hash {
            inner: hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>(),
        })
    }

    pub fn folder(&self) -> &str {
        &self.inner[0..=1]
    }

    pub fn file(&self) -> &str {
        &self.inner[2..]
    }

    pub fn objects_path(&self) -> PathBuf {
        PathBuf::from(OBJECTS_FOLDER).join(self.folder()).join(self.file())
    }

    pub fn to_string(&self) -> String {
        self.inner.clone()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        Vec::from_hex(self.inner.clone()).expect("invalid validation in constructor")
    }
}

enum ObjectKind {
    File(FileObject),
    Tree(TreeObject),
}

pub struct FileObject {
    hash: Hash,
    header: Vec<u8>,
    content: Vec<u8>,
}

impl FileObject {
    pub fn from_sha1(sha1: String) -> anyhow::Result<FileObject>  {
        let (hash, object_path) = validate_sha1(sha1)?;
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

    pub fn from_file(path: PathBuf) -> anyhow::Result<FileObject> {
        let objects_folder = PathBuf::from(OBJECTS_FOLDER);

        if !objects_folder.try_exists()? {
            return Err(GitError::NotInsideRepository.into())
        }

        if !path.try_exists()? {
            return Err(GitError::FileNotFound(path).into())
        }

        let file = fs::read(path)?;
        let hash = Hash::from_file_content(&file)?;

        Ok(FileObject {
            hash,
            header: format!("blob {}{}", file.len(), NULL_BYTE).into(),
            content: file,
        })
    }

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

impl TreeObject {
    pub fn from_sha1(sha1: String) -> anyhow::Result<TreeObject> {
        let (hash, object_path) = validate_sha1(sha1)?;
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
                REGULAR_FILE_MODE | EXECUTABLE_FILE_MODE | SYMBOLIC_LINK_MODE => FileObject::from_sha1(hash).map(|file| (name.trim().to_string(), ObjectKind::File(file))),
                DIRECTORY_MODE => TreeObject::from_sha1(hash).map(|sub_tree| (name.trim().to_string(), ObjectKind::Tree(sub_tree))),
                _ => Err(GitError::InvalidData("unknown mode").into()),
            };
            match parse_object_result {
                Ok((name, object_kind)) => tree.entries.push(TreeEntry { mode, name, object: object_kind }),
                Err(err) => return Err(err),
            }
        }

        anyhow::Ok(tree)
    }

    pub fn from_directory(dir: PathBuf) -> anyhow::Result<TreeObject> {
        let objects_folder = PathBuf::from(OBJECTS_FOLDER);

        if !objects_folder.try_exists()? {
            return Err(GitError::NotInsideRepository.into())
        }

        if !dir.try_exists()? {
            return Err(GitError::FileNotFound(dir).into())
        }

        let mut tree = TreeObject {
            hash: Hash { inner: "0000000000000000000000000000000000000000".to_string() },
            header: vec![],
            entries: vec![]
        };

        fs::read_dir(dir)?
            .into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|f| !f.file_name().eq(".git"))
            .filter_map(|entry| {
                let path = entry.path();
                if path.is_dir() {
                    TreeObject::from_directory(path)
                        .ok()
                        .map(|sub_tree| (entry.file_name().to_string_lossy().to_string(), DIRECTORY_MODE, ObjectKind::Tree(sub_tree)))
                } else {
                    FileObject::from_file(path)
                        .ok()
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

        let hash = Hash::from_raw_bytes(&full_content)?;

        let tree = TreeObject {
            hash,
            header,
            ..tree
        };

        Ok(tree)
    }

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

    fn object_content(&self) -> Vec<u8> {
        self.entries
            .iter()
            .flat_map(|entry| {
                let hash_bytes = match &entry.object {
                    ObjectKind::File(file) => { file.hash.to_bytes() }
                    ObjectKind::Tree(tree) => { tree.hash.to_bytes() }
                };
                let mut start = format!("{} {}{}", entry.mode, entry.name, NULL_BYTE).into_bytes();
                start.extend(hash_bytes);
                start
            })
            .collect::<Vec<u8>>()
    }
}

fn validate_sha1(sha1: String) -> anyhow::Result<(Hash, PathBuf)> {
    let objects_folder = PathBuf::from(OBJECTS_FOLDER);

    if !objects_folder.try_exists()? {
        return Err(GitError::NotInsideRepository.into())
    }

    let hash = Hash::from_sha1(sha1)?;
    let object_path = objects_folder.join(hash.folder()).join(hash.file());

    if !object_path.try_exists()? {
        return Err(GitError::FileNotFound(object_path.into()).into())
    }

    Ok((hash, object_path))
}

fn decode_git_object(object_path: PathBuf) -> io::Result<Vec<u8>> {
    File::open(object_path)
        .and_then(|file| {
            let mut decoder = ZlibDecoder::new(file);
            let mut buffer = vec![];
            decoder.read_to_end(&mut buffer)?;
            Ok(buffer)
        })
}

fn write_git_object(path: PathBuf, header: &Vec<u8>, content: &Vec<u8>) -> anyhow::Result<()> {
    // git objects are immutable
    if path.exists() {
        return Ok(())
    }

    fs::create_dir(path.parent().expect("object path should always have a parent"))?;

    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .open(path)?;

    let mut full_content = Vec::with_capacity(header.len() + content.len());
    full_content.extend(header);
    full_content.extend(content);

    let mut decoder = ZlibEncoder::new(file, flate2::Compression::default());
    decoder.write_all(&full_content)?;
    decoder.finish()?;

    Ok(())
}
