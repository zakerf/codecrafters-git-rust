use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use sha1::{Digest, Sha1};
use std::fs;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;

const OBJECTS_FOLDER: &str = ".git/objects";
const NULL_BYTE: char = '\0';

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
}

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

        Self::from_sha1(hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>())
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
}

pub struct FileObject {
    hash: Hash,
    header: Vec<u8>,
    content: Vec<u8>,
}

impl FileObject {
    pub fn from_sha1(sha1: String) -> anyhow::Result<FileObject>  {
        let objects_folder = PathBuf::from(OBJECTS_FOLDER);

        if !objects_folder.try_exists()? {
            return Err(GitError::NotInsideRepository.into())
        }

        let hash = Hash::from_sha1(sha1)?;
        let object_path = objects_folder.join(hash.folder()).join(hash.file());

        if !object_path.try_exists()? {
            return Err(GitError::FileNotFound(object_path.into()).into())
        }

        let mut file_content = File::open(object_path)
            .and_then(|file| {
                let mut decoder = ZlibDecoder::new(file);
                let mut buffer = vec![];
                decoder.read_to_end(&mut buffer)?;
                Ok(buffer)
            })?;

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
        let path = self.hash.objects_path();

        fs::create_dir(path.parent().expect("object path should always have a parent"))?;

        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .open(path)?;

        let mut full_content = Vec::with_capacity(self.header.len() + self.content.len());

        full_content.extend(&self.header);
        full_content.extend(&self.content);

        let mut decoder = ZlibEncoder::new(file, flate2::Compression::default());
        decoder.write_all(&full_content)?;
        decoder.finish()?;

        Ok(())
    }

    pub fn hash(&self) -> &Hash {
        &self.hash
    }

    fn file_content(&self) -> &[u8] {
        self.content.as_slice()
    }
}

