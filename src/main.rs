mod cli;
mod git;

use crate::cli::{Cli, Command};
use crate::git::{FileObject, Repository, TreeObject};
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
            let git_object = FileObject::from_sha1(args.path)
                .and_then(|object| object.file_content_as_string());
            match git_object {
                Ok(file) => print!("{}", file),
                Err(error) => eprintln!("reading file failed {}", error),
            }
        },
        Command::CatTree(args) => {
            let git_tree = TreeObject::from_sha1(args.hash);
            match git_tree {
                Ok(tree) => println!("{}", tree.summary().join("\n")),
                Err(error) => eprintln!("reading tree failed {}", error),
            }
        }
        Command::HashObject(args) => {
            let git_object_result = FileObject::from_file(args.file_to_write.into())
                .and_then(|mut object| {
                    object.persist()?;
                    Ok(object)
                });
            match git_object_result {
                Ok(git_object) => println!("{}", git_object.hash().to_string()),
                Err(error) => eprintln!("writing file failed {}", error),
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
