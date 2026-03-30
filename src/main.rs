mod cli;

use crate::cli::{Cli, Command};
use clap::Parser;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use sha1::{Digest, Sha1};
use std::fs::File;
use std::io::{Read, Write};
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
        },
        Command::HashObject(args) => {
            let write_result = File::open(args.file_to_write)
                .and_then(|mut file| {
                    // read the file
                    let mut buffer = vec![];
                    file.read_to_end(&mut buffer)?;
                    Ok(buffer)
                })
                .and_then(|buffer| {
                    // hash the baby
                    let mut hasher = Sha1::default();
                    Digest::update(&mut hasher, &buffer);
                    let hash = hasher.finalize();
                    Ok((buffer, hash.iter().map(|b| format!("{:02x}", b)).collect::<String>()))
                })
                .and_then(|(buffer, hash)| {
                    let folder = &hash[0..=1];
                    let file = &hash[2..];
                    let full_fill_path = format!(".git/objects/{folder}/{file}");
                    fs::create_dir(format!(".git/objects/{folder}"))?;
                    fs::write(&full_fill_path, &buffer)
                        .map(|_| (full_fill_path, buffer, hash))
                })
                .and_then(|(file_path, buffer, hash)| {
                    let file = File::open(file_path)?;

                    let mut actual_file_content: Vec<u8> = format!("blob {}{}", buffer.len(), NULL_BYTE).into();
                    actual_file_content.extend(&buffer);

                    let mut decoder = ZlibEncoder::new(file, flate2::Compression::default());
                    decoder.write_all(&actual_file_content)?;
                    decoder.finish()?;

                    Ok(hash)
                });

            match write_result {
                Ok(hash) => println!("{}", hash),
                Err(error) => println!("writing file failed {}", error),
            }
        }
    }
}
