use crate::git::hash::Hash;
use crate::git::tree::TreeObject;
use crate::git::utils::{GitError};
use std::fs;
use chrono::{Local};
use crate::git::commit::{AuthorInformation, Commit, CreateCommit};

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

    pub fn commit_tree(&self, tree: Hash, message: String, parent: Option<Hash>) -> anyhow::Result<Hash> {
        let timestamp = Local::now()
            .fixed_offset();
        let author = AuthorInformation {
            name: "John Doe".to_string(),
            email: "john@example.com".to_string(),
            timestamp,
        };
        Commit::persist(CreateCommit {
            tree_hash: tree,
            parent_hash: parent,
            committer: author.clone(),
            author,
            message,
        })
            .map(|c| c.hash().clone())
    }
}
