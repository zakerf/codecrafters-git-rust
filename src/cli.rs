use clap::{Args, Parser, Subcommand};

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
    HashTree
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