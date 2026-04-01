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

pub struct TreeObject {
    hash: Hash,
    header: Vec<u8>,
    files: Vec<(String, FileObject)>,
    trees: Vec<(String, TreeObject)>,
    errors: Vec<(String, anyhow::Error)>,
}

impl TreeObject {
    pub fn from_sha1(sha1: String) -> anyhow::Result<TreeObject> {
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

        let content_as_string = file_content.split_off(null_byte_index + 1)
            .iter()
            .map(|&c| c as char)
            .collect::<String>();

        let entries = content_as_string
            .split_terminator('\n')
            .filter(|s| !s.is_empty())
            .collect::<Vec<&str>>();

        let mut tree = TreeObject {
            hash,
            header: format!("tree {}{}", content_as_string.len(), NULL_BYTE).into(),
            files: vec![],
            trees: vec![],
            errors: vec![],
        };

        for entry in entries {
            match Self::process_entry(entry) {
                Ok((file_name, ObjectKind::File(file))) => tree.add_file(file_name, file),
                Ok((file_name, ObjectKind::Tree(sub_tree))) => tree.add_tree(file_name, sub_tree),
                Err(err) => tree.add_error(entry.to_string(), err),
            }
        }

        anyhow::Ok(tree)
    }

    fn process_entry(entry: &str) -> anyhow::Result<(String, ObjectKind)> {
        let (header, content) = entry.split_once(NULL_BYTE)
            .ok_or(GitError::InvalidData("no null byte found"))?;

        let (mode, name) = header.split_once(' ')
            .ok_or(GitError::InvalidData("no space found in header"))?;

        // 100644 regular file
        // 100755 executable file
        // 120000 symbolic link
        // 40000 directories
        match mode {
            "100644" | "100755" | "120000" => FileObject::from_sha1(content.trim_end().to_string()).map(|file| (name.to_string(), ObjectKind::File(file))),
            "40000" => TreeObject::from_sha1(content.trim_end().to_string()).map(|sub_tree| (name.to_string(), ObjectKind::Tree(sub_tree))),
            _ => Err(GitError::InvalidData("invalid mode").into()),
        }
    }

    fn add_file(&mut self, name: String, file: FileObject) {
        self.files.push((name, file));
    }

    fn add_tree(&mut self, name: String, tree: TreeObject) {
        self.trees.push((name, tree));
    }

    fn add_error(&mut self, name: String, error: anyhow::Error) {
        self.errors.push((name, error));
    }
}

