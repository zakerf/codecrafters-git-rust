use assert_cmd::prelude::*;
use assert_cmd::Command;
use assert_fs::prelude::{PathAssert, PathChild};
use std::fs;

#[test]
fn do_the_thing() -> Result<(), Box<dyn std::error::Error>> {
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
        .stdout(predicates::str::contains("c96dfee98483f5290bf2325c9b81be4ee249ae7a\n"));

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
        .stdout(predicates::str::contains("apple mango raspberry blueberry grape strawberry"));

    fs::write(temp_git_dir.path().join("a.txt"), "hello").expect("failed to write file");
    fs::write(temp_git_dir.path().join("b.txt"), "world").expect("failed to write file");

    let tree = Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("write-tree")
        .assert()
        .success()
        .stdout(predicates::str::contains("d904e901717d5743e9148d30186f4fbece7f0178"))
        .get_output()
        .stdout
        .to_vec();
    let tree = String::from_utf8(tree)?.trim().to_string();

    Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("ls-tree")
        .arg("--name-only")
        .arg(tree.clone())
        .assert()
        .success()
        .stdout("a.txt\nb.txt\norange.txt\n");

    let commit = Command::cargo_bin("codecrafters-git")?
        .current_dir(temp_git_dir.path())
        .arg("commit-tree")
        .arg(tree)
        .arg("-m")
        .arg("initial commit")
        .assert()
        .success()
        .stdout("722eab844136af74df69a92248f51d228cc395b6")
        .get_output()
        .stdout
        .to_vec();
    // let commit = String::from_utf8(commit)?.trim().to_string();
    //
    // std::process::Command::new("git")
    //     .current_dir(temp_git_dir.path())
    //     .arg("cat-file")
    //     .arg("commit")
    //     .arg(&commit)
    //     .assert()
    //     .success();

    Ok(())
}