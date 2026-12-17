//! Behaviour of the Claude Code hook scripts in `.claude/hooks/`.
#![cfg(unix)]
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test when setup fails"
)]

use std::ffi::OsStr;
use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn hook_with_path(script: &str, input: &serde_json::Value, path: Option<&str>) -> Output {
    let path = path.map(|path| ("PATH", OsStr::new(path)));
    hook_with_env(script, input, path.as_slice())
}

fn hook_with_env(script: &str, input: &serde_json::Value, env: &[(&str, &OsStr)]) -> Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root");
    let mut command = Command::new("/bin/bash");
    command
        .arg(root.join(".claude/hooks").join(script))
        .current_dir(root)
        .env("CLAUDE_PROJECT_DIR", root)
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("bash runs");
    let written = child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.to_string().as_bytes());
    assert!(
        written.as_ref().is_ok()
            || written.is_err_and(|error| error.kind() == ErrorKind::BrokenPipe)
    );
    child.wait_with_output().expect("hook finishes")
}

fn hook(script: &str, input: &serde_json::Value) -> Output {
    hook_with_path(script, input, None)
}

fn bash(command: &str) -> Output {
    hook(
        "guard-bash.sh",
        &serde_json::json!({ "tool_input": { "command": command } }),
    )
}

fn decision(output: &Output) -> Option<String> {
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    json["hookSpecificOutput"]["permissionDecision"]
        .as_str()
        .map(str::to_owned)
}

fn assert_blocked(commands: &[&str]) {
    for command in commands {
        let output = bash(command);
        assert_eq!(output.status.code(), Some(2), "{command} should be blocked");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Blocked"),
            "{command}"
        );
    }
}

#[test]
fn commands_that_bypass_checks_are_blocked() {
    assert_blocked(&[
        "git commit --no-verify -m x",
        "git commit -n -m x",
        "git commit -nm x",
        "git commit -anm x",
        "git -c core.hooksPath=/dev/null commit -m x",
        "LEFTHOOK=0 git push",
        "LEFTHOOK_EXCLUDE=x git commit -m y",
        "git push -f",
        "git push --force",
        "git push --force-with-lease",
        "git push origin +main",
        "gh pr edit 3 --add-label guard-approved",
    ]);
}

#[test]
fn bypasses_through_other_command_forms_are_blocked() {
    assert_blocked(&[
        "git -C . commit -n -m x",
        "git --no-pager commit -n -m x",
        "/usr/bin/git commit -n -m x",
        "(git commit -n -m x)",
        "echo ok && git push -f origin x",
        "git -C . push -f",
        "git --git-dir .git push --force-w",
        "git commit --no-veri -m x",
        "git push --no-veri",
    ]);
}

#[test]
fn other_ways_to_disable_hooks_are_blocked() {
    assert_blocked(&[
        "LEFTHOOK=false git commit -m x",
        "LEFTHOOK=\"0\" git push",
        "LEFTHOOK='0' git push",
        "git -c core.hookspath=/x commit -m y",
        "git config core.HOOKSPATH /x",
        "lefthook uninstall",
    ]);
}

fn assert_unanswered(commands: &[&str]) {
    for command in commands {
        let output = bash(command);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "",
            "{command} should get no answer"
        );
    }
}

fn assert_asks(commands: &[&str]) {
    for command in commands {
        let output = bash(command);
        assert_eq!(output.status.code(), Some(0), "{command}");
        assert_eq!(
            decision(&output).as_deref(),
            Some("ask"),
            "{command} should ask"
        );
    }
}

#[test]
fn a_commit_a_push_and_a_pull_request_creation_get_no_question() {
    assert_unanswered(&[
        "git commit -m \"feat: x\"",
        "git -C /repo commit -m x",
        "git --no-pager commit -m x",
        "/usr/bin/git commit -F /tmp/message",
        "(git commit -m x)",
        "cd /repo && git commit -m x",
        "git push origin chore/x",
        "git -C /repo push -u origin chore/x",
        "/usr/bin/git push origin x",
        "(git push)",
        "cd /repo && git add a b && git commit -F /tmp/message && git push",
        "gh pr create --title x",
        "/opt/homebrew/bin/gh pr create --title x",
        "(gh pr create --fill)",
        "git push && gh pr create --title x",
        "gh api repos/a/b/pulls -f title=x -f head=x -f base=main",
    ]);
}

#[test]
fn every_form_of_merge_asks_for_permission() {
    assert_asks(&[
        "gh pr merge 3",
        "gh pr merge 3 --squash --delete-branch",
        "gh pr -R a/b merge 3",
        "gh pr --repo a/b merge 3",
        "gh pr --repo=a/b merge 3",
        "/opt/homebrew/bin/gh pr merge 3",
        "(gh pr merge 3)",
        "git push && gh pr merge 3",
    ]);
}

#[test]
fn a_merge_through_the_api_asks_for_permission() {
    assert_asks(&[
        "gh api -X PUT repos/a/b/pulls/3/merge",
        "gh api --method PUT /repos/a/b/pulls/3/merge -f merge_method=squash",
        "gh api -X PUT \"repos/a/b/pulls/$number/merge\"",
        "(gh api -X PUT repos/a/b/pulls/3/merge)",
        "gh api graphql -f query='mutation { mergePullRequest(input: {pullRequestId: \"x\"}) { clientMutationId } }'",
        "gh api graphql -f id=x -f query='mutation($id: ID!) { mergePullRequest(input: {pullRequestId: $id}) { clientMutationId } }'",
    ]);
}

#[test]
fn arming_an_automatic_merge_asks_for_permission() {
    assert_asks(&[
        "gh pr merge 3 --auto --squash",
        "gh api graphql -f query='mutation { enablePullRequestAutoMerge(input: {pullRequestId: \"x\"}) { clientMutationId } }'",
        "gh api graphql -f query='mutation { enqueuePullRequest(input: {pullRequestId: \"x\"}) { clientMutationId } }'",
    ]);
}

#[test]
fn a_command_that_names_a_merge_and_runs_none_gets_no_question() {
    assert_unanswered(&[
        "git commit -m \"docs: say that mergePullRequest asks\"",
        "grep -rn enablePullRequestAutoMerge docs",
        "echo repos/a/b/pulls/3/merge",
        "gh pr create --title x --body \"gh pr merge stays with the contributor\"",
        "gh pr view 3 --json mergeable,mergeStateStatus",
        "gh pr checkout merge",
        "gh pr -R a/merge view 3",
        "gh api repos/a/b/pulls/3 --jq .mergeable",
        "gh api repos/a/b/pulls/3/comments",
    ]);
}

#[test]
fn answering_a_review_comment_gets_no_question() {
    assert_unanswered(&[
        "gh api repos/a/b/pulls/3/comments/9/replies -f body=done",
        "gh api -X POST repos/a/b/pulls/3/comments -f body=done -F in_reply_to=9",
        "gh api repos/a/b/pulls/3/comments/9/replies -f body='merged main and settled the merge conflict'",
        "gh api repos/a/b/pulls/3/comments/9/replies -f body='the rule is in docs/merge.md'",
        "gh api repos/a/b/issues/3/comments -f body=done",
        "gh api graphql -f query='mutation { addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: \"x\", body: \"done\"}) { clientMutationId } }'",
        "gh pr comment 3 --body done",
    ]);
}

/// The words after `git` that run `git stash`: alone, and with each subcommand.
const STASHES: [&str; 7] = [
    "stash",
    "stash push",
    "stash pop",
    "stash apply",
    "stash drop",
    "stash list",
    "stash show",
];

fn assert_each_stash_is_blocked(form: impl Fn(&str) -> String) {
    let commands: Vec<String> = STASHES.iter().map(|stash| form(stash)).collect();
    let commands: Vec<&str> = commands.iter().map(String::as_str).collect();
    assert_blocked(&commands);
}

#[test]
fn git_stash_is_blocked_alone_and_with_each_subcommand() {
    assert_each_stash_is_blocked(|stash| format!("git {stash}"));
    assert_blocked(&[
        "git stash -u",
        "git stash push -m wip",
        "git stash show -p stash@{0}",
        "git stash clear",
        "git stash save wip",
    ]);
}

#[test]
fn git_stash_is_blocked_in_every_command_form() {
    assert_each_stash_is_blocked(|stash| format!("git -C /repo {stash}"));
    assert_each_stash_is_blocked(|stash| format!("git --no-pager {stash}"));
    assert_each_stash_is_blocked(|stash| format!("/usr/bin/git {stash}"));
    assert_each_stash_is_blocked(|stash| format!("(git {stash})"));
    assert_each_stash_is_blocked(|stash| format!("git fetch origin && git {stash}"));
}

#[test]
fn the_block_on_git_stash_says_why_and_what_to_do_instead() {
    let output = bash("git stash");
    let message = String::from_utf8_lossy(&output.stderr);
    for part in [
        "share one stash",
        "leave unfinished work in the worktree",
        "commit before taking main",
    ] {
        assert!(message.contains(part), "{part:?} is not in {message:?}");
    }
}

#[test]
fn a_command_that_names_stash_and_runs_none_passes() {
    assert_unanswered(&[
        "git add docs/stash.md",
        "git commit -F stash-notes.txt",
        "git commit -m \"docs: say that git stash is blocked\"",
        "git log --grep stash",
        "git -C stash status",
        "git diff stash.md",
        "grep -rn \"git stash\" docs",
        "echo git stash",
    ]);
}

#[test]
fn the_bash_guard_keeps_no_file_between_commands() {
    let tmp = tempfile::tempdir().expect("temporary directory");
    for command in [
        "git commit -m x",
        "git push",
        "gh pr create --title x",
        "gh pr merge 3",
    ] {
        let input = serde_json::json!({
            "session_id": "a-session",
            "hook_event_name": "PreToolUse",
            "tool_name": "Bash",
            "tool_use_id": "t1",
            "tool_input": { "command": command },
        });
        let env = [("TMPDIR", tmp.path().as_os_str())];
        let output = hook_with_env("guard-bash.sh", &input, &env);
        assert_eq!(output.status.code(), Some(0), "{command}");
    }
    let left: Vec<_> = std::fs::read_dir(tmp.path())
        .expect("temporary directory is read")
        .collect();
    assert!(left.is_empty(), "the guard left {left:?}");
}

#[test]
fn ordinary_commands_pass_without_a_prompt() {
    for command in [
        "git log -n 5",
        "git -C . log -n 3",
        "head -n 3 f",
        "cargo xtask ci",
        "ls *",
        "ls -f",
        "git status --porcelain",
        "gh api repos/a/b/pulls",
        "git fetch origin",
    ] {
        let output = bash(command);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(decision(&output), None, "{command} should not prompt");
    }
}

#[test]
fn commands_that_go_back_to_the_contributors_login_are_blocked() {
    assert_blocked(&[
        "unset GH_TOKEN && gh pr create --title x",
        "unset GIT_CONFIG_COUNT; git push",
        "env -u GH_TOKEN gh pr view 3",
        "GH_TOKEN= gh pr comment 3 --body x",
        "export GH_TOKEN=$(cat token)",
        "GIT_CONFIG_COUNT=0 git commit -m x",
        "gh auth token",
        "gh auth switch --user someone",
        "/opt/homebrew/bin/gh auth login",
    ]);
}

#[test]
fn commands_that_only_read_the_login_are_not_blocked() {
    for command in [
        "gh auth status",
        "grep -rn GH_TOKEN .claude docs",
        "git config user.name",
    ] {
        assert_eq!(bash(command).status.code(), Some(0), "{command}");
    }
}

#[test]
fn edits_to_non_rust_files_are_ignored() {
    let output = hook(
        "after-edit.sh",
        &serde_json::json!({ "tool_input": { "file_path": "README.md" } }),
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, Vec::<u8>::new());
}

#[test]
fn a_second_stop_in_the_same_turn_is_let_through() {
    let output = hook(
        "stop-checks.sh",
        &serde_json::json!({ "stop_hook_active": true }),
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, Vec::<u8>::new());
}

#[test]
fn without_jq_the_edit_and_stop_hooks_warn_without_blocking() {
    let stop = hook_with_path(
        "stop-checks.sh",
        &serde_json::json!({ "stop_hook_active": false }),
        Some("/nonexistent"),
    );
    assert_eq!(stop.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&stop.stderr).contains("jq"));
    let edit = hook_with_path(
        "after-edit.sh",
        &serde_json::json!({ "tool_input": { "file_path": "a.rs" } }),
        Some("/nonexistent"),
    );
    assert_eq!(edit.status.code(), Some(1));
}

#[test]
fn without_jq_the_bash_guard_blocks() {
    let output = hook_with_path(
        "guard-bash.sh",
        &serde_json::json!({ "tool_input": { "command": "ls" } }),
        Some("/nonexistent"),
    );
    assert_eq!(output.status.code(), Some(2));
}
