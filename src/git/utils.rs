use crate::git::hash::Hash;
use crate::git::object::FileObject;
use crate::git::tree::TreeObject;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::{fs, io};

pub(crate) const OBJECTS_FOLDER: &str = ".git/objects";
pub(crate) const NULL_BYTE: char = '\0';
pub(crate) const REGULAR_FILE_MODE: &str = "100644";
pub(crate) const EXECUTABLE_FILE_MODE: &str = "100755";
pub(crate) const SYMBOLIC_LINK_MODE: &str = "120000";
pub(crate) const DIRECTORY_MODE: &str = "40000";

#[derive(thiserror::Error, Debug)]
pub(crate) enum GitError {
    #[error("not inside a git repository, .git folder not found")]
    NotInsideRepository,
    #[error("file not found at path {0}")]
    FileNotFound(PathBuf),
    #[error("invalid data because of {0}")]
    InvalidData(&'static str),
    #[error("string '{0}' is not a valid sha1")]
    InvalidSha1(String),
}

pub(crate) enum ObjectKind {
    File(FileObject),
    Tree(TreeObject),
}

pub fn validate_sha1(sha1: String) -> anyhow::Result<(Hash, PathBuf)> {
    let objects_folder = PathBuf::from(OBJECTS_FOLDER);

    if !objects_folder.try_exists()? {
        return Err(GitError::NotInsideRepository.into())
    }

    let hash = Hash::try_from(sha1)?;
    let object_path = objects_folder.join(hash.folder()).join(hash.file());

    if !object_path.try_exists()? {
        return Err(GitError::FileNotFound(object_path.into()).into())
    }

    Ok((hash, object_path))
}

pub(crate) fn decode_git_object(object_path: PathBuf) -> io::Result<Vec<u8>> {
    File::open(object_path)
        .and_then(|file| {
            let mut decoder = ZlibDecoder::new(file);
            let mut buffer = vec![];
            decoder.read_to_end(&mut buffer)?;
            Ok(buffer)
        })
}

pub(crate) fn write_git_object(path: PathBuf, header: &Vec<u8>, content: &Vec<u8>) -> anyhow::Result<()> {
    // git objects are immutable
    if path.exists() {
        return Ok(())
    }

    if let Some(parent) = path.parent() && !parent.exists() {
        fs::create_dir(path.parent().expect("object path should always have a parent"))?;
    }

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
