mod cli;

use crate::cli::{Cli, Command};
use clap::Parser;
use flate2::read::ZlibDecoder;
use std::fs::File;
use std::io::Read;
use std::{fs, io};

const NULL_BYTE: char = '\0';

fn main() {
    match Cli::parse().command {
        Command::Init(_) => {
            let directory = ".git";
            fs::create_dir(&directory).expect("failed to create directory directory");
            fs::create_dir(format!("{directory}/objects")).expect("failed to create directory objects");
            fs::create_dir(format!("{directory}/refs")).expect("failed to create directory refs");
            fs::write(format!("{directory}/HEAD"), "ref: refs/heads/main\n").unwrap();
            println!("Initialized git directory in {directory}")
        },
        Command::CatFile(args) => {
            let folder = &args.path[0..=1];
            let file = &args.path[2..];
            let read_file_result = File::open(format!(".git/objects/{folder}/{file}"))
                .and_then(|file| {
                    let mut decoder = ZlibDecoder::new(file);
                    let mut buffer = vec![];
                    decoder
                        .read_to_end(&mut buffer)
                        .and_then(|_| String::from_utf8(buffer).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)))
                })
                .and_then(|e| {
                    let index_of_first_null_byte = e
                        .find(NULL_BYTE)
                        .ok_or(io::Error::new(io::ErrorKind::InvalidData, "no null byte found"))?;

                    Ok(String::from(&e[index_of_first_null_byte + 1..]))
                });

            match read_file_result {
                Ok(file) => print!("{}", file),
                Err(error) => println!("reading file failed {}", error),
            }
        }
    }
}
