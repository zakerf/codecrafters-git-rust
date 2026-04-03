use crate::git::utils::{GitError, OBJECTS_FOLDER};
use hex::FromHex;
use sha1::{Digest, Sha1};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Hash {
    pub(crate) inner: String,
}

impl TryFrom<String> for Hash {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() || value.len() != 40 {
            return Err(GitError::InvalidSha1(value).into())
        }

        if !value.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(GitError::InvalidSha1(value).into())
        }

        Ok(Hash {
            inner: value.trim().to_string(),
        })
    }
}

impl TryFrom<&[u8]> for Hash {
    type Error = anyhow::Error;
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let mut hasher = Sha1::default();
        hasher.update(value);
        Ok(Hash {
            inner: hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>(),
        })
    }
}

impl Hash {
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