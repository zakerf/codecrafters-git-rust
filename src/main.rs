mod cli;
pub mod git;

use std::path::PathBuf;
use crate::cli::{Cli, Command};
use crate::git::object::FileObject;
use crate::git::repository::Repository;
use crate::git::tree::TreeObject;
use clap::Parser;

fn main() {
    match Cli::parse().command {
        Command::Init(_) => {
            let result = Repository::init();
            match result {
                Ok(_) => println!("Initialized git directory in .git"),
                Err(e) => eprintln!("failed to initialize git directory in .git, error: {}", e),
            }
        },
        Command::CatFile(args) => {
            let git_object = FileObject::try_from(args.path)
                .and_then(|object| object.file_content_as_string());
            match git_object {
                Ok(file) => print!("{}", file),
                Err(error) => eprintln!("reading file failed {}", error),
            }
        },
        Command::HashFile(args) => {
            let git_object_result = FileObject::try_from(PathBuf::from(args.file_to_write))
                .and_then(|mut object| {
                    object.persist()?;
                    Ok(object)
                });
            match git_object_result {
                Ok(git_object) => println!("{}", git_object.hash().to_string()),
                Err(error) => eprintln!("writing file failed {}", error),
            }
        },
        Command::CatTree(args) => {
            let git_tree = TreeObject::try_from(args.hash);
            match git_tree {
                Ok(tree) => println!("{}", tree.summary().join("\n")),
                Err(error) => eprintln!("reading tree failed {}", error),
            }
        },
        Command::HashTree => {
            let result = Repository::get_current()
                .and_then(|repo| repo.write_current_tree());
            match result {
                Ok(hash) => println!("{}", hash.to_string()),
                Err(error) => eprintln!("failed to write current tree, error: {}", error),
            }
        }
    }
}
