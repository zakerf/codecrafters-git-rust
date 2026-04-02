use assert_cmd::Command;
use assert_fs::prelude::{PathAssert, PathChild};
use std::fs;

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

    let tree = create_test_tree(&temp_git_dir, &[("a.txt", "hello"), ("b.txt", "world")]);

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("ls-tree")
        .arg("--name-only")
        .arg(tree)
        .assert()
        .success()
        .stdout("a.txt\nb.txt\n");

    Ok(())
}

fn create_test_tree(dir: &assert_fs::TempDir, files: &[(&str, &str)]) -> String {
    for (name, _) in files {
        let blob_hash = Command::new("git")
            .args(["hash-object", "-w", "--stdin"])
            .current_dir(dir.path())
            .output()
            .unwrap()
            .stdout;
        let blob_hash = String::from_utf8(blob_hash).unwrap().trim().to_string();

        Command::new("git")
            .args(["update-index", "--add", "--cacheinfo", "100644", &blob_hash, name])
            .current_dir(dir.path())
            .unwrap();
    }

    // Write tree and return hash
    let tree_hash = Command::new("git")
        .args(["write-tree"])
        .current_dir(dir.path())
        .output()
        .unwrap()
        .stdout;
    String::from_utf8(tree_hash).unwrap().trim().to_string()
}