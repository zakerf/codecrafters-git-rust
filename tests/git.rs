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

    fs::write(temp_git_dir.path().join("orange.txt"), b"apple mango raspberry blueberry grape strawberry").expect("failed to write file");

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("hash-object")
        .arg("-w")
        .arg("orange.txt")
        .assert()
        .success()
        .stdout("c96dfee98483f5290bf2325c9b81be4ee249ae7a\n");

    Ok(())
}