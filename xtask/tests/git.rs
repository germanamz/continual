//! Behaviour of the checks when git's own environment names another repository, as it
//! does for everything a git hook starts in a linked worktree.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test when setup fails"
)]

use std::path::Path;
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let status = xtask::git::command(dir)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

fn commit(dir: &Path, message: &str) {
    git(
        dir,
        &[
            "commit",
            "--quiet",
            "--no-verify",
            "--allow-empty",
            "-m",
            message,
        ],
    );
}

/// A repository whose first commit is tagged `start` and whose second carries `message`.
fn history(message: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    git(dir.path(), &["init", "--quiet"]);
    commit(dir.path(), "chore: start");
    git(dir.path(), &["tag", "start"]);
    commit(dir.path(), message);
    dir
}

/// Runs `cargo xtask` in `dir` while git's own variable names the repository at `other`.
fn xtask_with_git_dir(dir: &Path, other: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(dir)
        .env("GIT_DIR", other.join(".git"))
        .args(args)
        .output()
        .expect("xtask runs")
}

#[test]
fn the_attribution_check_reads_the_repository_it_runs_in() {
    let attributed = history("fix: b\n\nClaude-Session: x");
    let clean = history("fix: b");
    let range = ["attribution", "--range", "start..HEAD"];
    let found = xtask_with_git_dir(attributed.path(), clean.path(), &range);
    assert_eq!(found.status.code(), Some(1));
    let passed = xtask_with_git_dir(clean.path(), attributed.path(), &range);
    assert_eq!(passed.status.code(), Some(0));
}

#[test]
fn the_comments_check_lists_the_files_of_the_repository_it_runs_in() {
    let dir = tempfile::tempdir().expect("temp dir");
    git(dir.path(), &["init", "--quiet"]);
    std::fs::create_dir_all(dir.path().join(".git/info")).expect("mkdir");
    std::fs::write(dir.path().join(".git/info/exclude"), "excluded.rs\n").expect("write");
    std::fs::write(dir.path().join("checked.rs"), "fn f() {}\n").expect("write");
    std::fs::write(
        dir.path().join("excluded.rs"),
        "// one\n// two\nfn g() {}\n",
    )
    .expect("write");
    let other = history("fix: b");
    let output = xtask_with_git_dir(dir.path(), other.path(), &["comments"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn the_guard_compares_with_the_repository_it_runs_in() {
    let dir = tempfile::tempdir().expect("temp dir");
    git(dir.path(), &["init", "--quiet"]);
    std::fs::create_dir_all(dir.path().join("tests")).expect("mkdir");
    let test = "#[test]\nfn one_is_one() {\n    assert_eq!(1, 1);\n}\n";
    std::fs::write(dir.path().join("tests/t.rs"), test).expect("write");
    git(dir.path(), &["add", "."]);
    git(
        dir.path(),
        &["commit", "--quiet", "--no-verify", "-m", "initial"],
    );
    std::fs::write(dir.path().join("tests/t.rs"), test.replace("1, 1", "1, 2")).expect("write");
    let other = history("fix: b");
    let output = xtask_with_git_dir(
        dir.path(),
        other.path(),
        &["guard", "--base", "HEAD", "--ci"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("tests/t.rs"));
}
