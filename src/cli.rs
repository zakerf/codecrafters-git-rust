use clap::{Args, Parser, Subcommand};
use crate::git::hash::Hash;
use crate::git::utils::validate_sha1;

#[derive(Debug, Parser)]
#[command(name = "git")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Init(InitArgs),
    CatFile(CatFileArgs),
    #[command(name = "hash-object")]
    HashFile(HashFileArgs),
    #[command(name = "ls-tree")]
    CatTree(CatTreeArgs),
    #[command(name = "write-tree")]
    HashTree,
    CommitTree(CommitTreeArgs)
}

#[derive(Debug, Args)]
pub struct InitArgs {
}

#[derive(Debug, Args)]
pub struct CatFileArgs {
    #[arg(short, long)]
    pub path: String,
}

#[derive(Debug, Args)]
pub struct CatTreeArgs {
    #[arg(long="name-only")]
    pub hash: String,
}

#[derive(Debug, Args)]
pub struct HashFileArgs {
    #[arg(short='w', long="write")]
    pub file_to_write: String,
}

#[derive(Debug, Args)]
pub struct CommitTreeArgs {
    #[arg(value_parser=hash_from_arg)]
    pub tree: Hash,
    #[arg(short='m', long="message")]
    pub message: String,
    #[arg(short='p', long="parent", value_parser=hash_from_arg)]
    pub parent: Option<Hash>,
}

fn hash_from_arg(arg: &str) -> Result<Hash, String> {
    validate_sha1(arg.to_string())
        .map(|(h, _)| h)
        .map_err(|e| format!("failed to parse hash: {e}"))
}
