use std::fs;
use assert_cmd::Command;

#[test]
fn test_hash_object() -> Result<(), Box<dyn std::error::Error>> {
    let temp_git_dir = tempfile::tempdir().expect("failed to create temp dir");

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("init")
        .assert()
        .success();

    fs::write(temp_git_dir.path().join("orange.txt"), b"blueberry raspberry orange strawberry mango banana").expect("failed to write file");

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("hash-object")
        .arg("-w")
        .arg("orange.txt")
        .assert()
        .success()
        .stdout("3728813d801ca6bc3b375668b697ab45df24552a\n");

    Ok(())
}