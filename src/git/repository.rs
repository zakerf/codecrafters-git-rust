use crate::git::hash::Hash;
use crate::git::tree::TreeObject;
use crate::git::utils::GitError;
use std::fs;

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
        if !std::env::current_dir()?.join(".git").try_exists()? {
            return Err(GitError::NotInsideRepository.into());
        }
        Ok(Repository)
    }

    pub fn write_current_tree(&self) -> anyhow::Result<Hash> {
        let current_dir = std::env::current_dir()?;
        let mut current_tree = TreeObject::try_from(current_dir)?;
        current_tree.persist()?;
        Ok(current_tree.hash().clone())
    }
}
