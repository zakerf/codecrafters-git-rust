mod cli;
pub mod git;

use crate::cli::{Cli, Command};
use crate::git::object::FileObject;
use crate::git::repository::Repository;
use crate::git::tree::TreeObject;
use clap::Parser;
use std::path::PathBuf;

fn main() {
    let result = handle_command();
    match result {
        Ok(message) => print!("{message}"),
        Err(message) => eprintln!("{message}"),
    }
}

fn handle_command() -> anyhow::Result<String, String> {
    match Cli::parse().command {
        Command::Init(_) => {
            let result = Repository::init();
            match result {
                Ok(_) => Ok("Initialized git directory in .git".to_string()),
                Err(e) => Err(format!("failed to initialize git directory in .git, error: {e}")),
            }
        },
        Command::CatFile(args) => {
            let git_object = FileObject::try_from(args.path)
                .and_then(|object| object.file_content_as_string());
            match git_object {
                Ok(file) => Ok(format!("{}", file)),
                Err(error) => Err(format!("reading file failed {error}")),
            }
        },
        Command::HashFile(args) => {
            let git_object_result = FileObject::try_from(PathBuf::from(args.file_to_write))
                .and_then(|mut object| {
                    object.persist()?;
                    Ok(object)
                });
            match git_object_result {
                Ok(git_object) => Ok(format!("{}\n", git_object.hash().to_string())),
                Err(error) => Err(format!("writing file failed {error}")),
            }
        },
        Command::CatTree(args) => {
            let git_tree = TreeObject::try_from(args.hash);
            match git_tree {
                Ok(tree) => Ok(format!("{}\n", tree.summary().join("\n"))),
                Err(error) => Err(format!("reading tree failed {error}")),
            }
        },
        Command::HashTree => {
            let result = Repository::get_current()
                .and_then(|repo| repo.write_current_tree());
            match result {
                Ok(hash) => Ok(format!("{}\n", hash.to_string())),
                Err(error) => Err(format!("failed to write current tree, error: {error}")),
            }
        },
        Command::CommitTree(args) => {
            Repository::get_current()
                .and_then(|repo| repo.commit_tree(args.tree, args.message, args.parent))
                .map(|h| h.to_string())
                .map_err(|e| format!("failed to commit tree, error: {e}"))
        }
    }
}
