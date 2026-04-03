use crate::git::hash::Hash;
use chrono::{DateTime, FixedOffset};
use crate::git::utils::{write_git_object, NULL_BYTE};

#[allow(dead_code)]
pub struct Commit {
    hash: Hash,
    tree_hash: Hash,
    parent_hash: Option<Hash>,
    author: AuthorInformation,
    committer: AuthorInformation,
    message: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct AuthorInformation {
    pub name: String,
    pub email: String,
    pub timestamp: DateTime<FixedOffset>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct CreateCommit {
    pub tree_hash: Hash,
    pub parent_hash: Option<Hash>,
    pub author: AuthorInformation,
    pub committer: AuthorInformation,
    pub message: String,
}

impl Commit {
    pub fn persist(request: CreateCommit) -> anyhow::Result<Commit> {
        let mut content = String::new();

        content.push_str(&format!("tree {}\n", request.tree_hash.to_string()));
        if let Some(parent) = request.parent_hash.clone() {
            content.push_str(&format!("parent {}\n", parent.to_string()));
        }
        content.push_str(&format!("author {} <{}> {}, {}\n", request.author.name, request.author.email, request.author.timestamp.timestamp(), request.author.timestamp.offset().to_string()));
        content.push_str(&format!("committer {} <{}> {}, {}\n", request.committer.name, request.committer.email, request.committer.timestamp.timestamp(), request.committer.timestamp.offset().to_string()));
        content.push('\n');
        content.push_str(request.message.as_str());
        content.push('\n');

        let header = format!("commit {}{}", content.len(), NULL_BYTE).into_bytes();
        let content = content.as_bytes();

        let mut full_content = header.clone();
        full_content.extend(content);

        let hash = Hash::try_from(full_content.as_slice())?;

        write_git_object(hash.objects_path(), &header, &content.to_vec())?;

        let commit = Commit {
            hash,
            tree_hash: request.tree_hash,
            parent_hash: request.parent_hash,
            author: request.author,
            committer: request.committer,
            message: request.message,
        };

        Ok(commit)
    }

    pub fn hash(&self) -> &Hash {
        &self.hash
    }
}

