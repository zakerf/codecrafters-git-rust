use std::{fs, io};
use std::fs::File;
use std::io::Read;
use clap::{Args, Parser, Subcommand};
use flate2::read::ZlibDecoder;

#[derive(Debug, Parser)]
#[command(name = "git")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Init(InitArgs),
    CatFile(CatFileArgs),
}

#[derive(Debug, Args)]
struct InitArgs {
    /// the folder to initialize in
    folder: Option<String>,
}

#[derive(Debug, Args)]
struct CatFileArgs {
    #[arg(short, long)]
    path: String
}

fn main() {
    match Cli::parse().command {
        Command::Init(args) => {
            let directory = args.folder.unwrap_or(String::from(".git"));
            fs::create_dir(&directory).expect("failed to create directory directory");
            fs::create_dir(format!("{directory}/objects")).expect("failed to create directory objects");
            fs::create_dir(format!("{directory}/refs")).expect("failed to create directory refs");
            fs::write(format!("{directory}/HEAD"), "ref: refs/heads/main\n").unwrap();
            println!("Initialized git directory in {directory}")
        },
        Command::CatFile(args) => {
            let folder = &args.path[0..1];
            let file = &args.path[2..];
            let full_path = format!(".git/objects/{folder}/{file}");
            println!("reading file {}", full_path);
            let read_file_result = File::open(full_path)
                .and_then(|file| {
                    let mut decoder = ZlibDecoder::new(file);
                    let mut buffer = vec![];
                    decoder
                        .read_to_end(&mut buffer)
                        .and_then(|_| String::from_utf8(buffer).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)))
                });

            match read_file_result {
                Ok(file) => print!("{}", file),
                Err(error) => println!("reading file failed {}", error),
            }
        }
    }
}
