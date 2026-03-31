use std::fs;
use assert_cmd::Command;
use assert_fs::prelude::{PathAssert, PathChild};

#[test]
fn test_hash_object() -> Result<(), Box<dyn std::error::Error>> {
    let temp_git_dir = assert_fs::TempDir::new().expect("failed to create temp dir");

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("init")
        .assert()
        .success();

    fs::write(temp_git_dir.path().join("orange.txt"), b"apple mango raspberry blueberry grape strawberry").expect("failed to write file");

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("hash-object")
        .arg("-w")
        .arg("orange.txt")
        .assert()
        .success()
        .stdout("c96dfee98483f5290bf2325c9b81be4ee249ae7a\n");

    temp_git_dir
        .child(".git")
        .child("objects")
        .child("c9")
        .child("6dfee98483f5290bf2325c9b81be4ee249ae7a")
        .assert(predicates::path::exists());

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("cat-file")
        .arg("-p")
        .arg("c96dfee98483f5290bf2325c9b81be4ee249ae7a")
        .assert()
        .success()
        .stdout("apple mango raspberry blueberry grape strawberry");

    Ok(())
}