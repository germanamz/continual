//! Behaviour of the scripts that have an agent's session act on GitHub as the agents' app.
#![cfg(unix)]
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test when setup fails"
)]

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

/// Answers the three calls that make a token as GitHub does, and records what it was asked.
const FAKE_CURL: &str = r#"#!/bin/bash
echo "call $*" >> "$FAKE/calls"
cat >> "$FAKE/calls"
[ ! -e "$FAKE/refuse" ] || { echo "curl: (22) 401" >&2; exit 22; }
case "$*" in
  */installation) echo '{"id": 42, "app_slug": "some-agent"}' ;;
  */access_tokens*) printf '{"token": "ghs_%s", "expires_at": "%s"}' "$(cat "$FAKE/token")" "$(cat "$FAKE/expires")" ;;
  */users/*) echo '{"id": 7}' ;;
  *) exit 22 ;;
esac
"#;

/// Prints what git and gh would use in a command of the session.
const PROBE: &str = r#"
echo "token=$GH_TOKEN"
echo "name=$(git config user.name)"
echo "email=$(git config user.email)"
echo "url=$(git ls-remote --get-url git@github.com:some/repository.git)"
printf 'protocol=https\nhost=github.com\n\n' | git credential fill
"#;

/// The contributor's own git configuration, which no session may use.
const CONTRIBUTOR: &str = r#"
[user]
    name = Contributor
    email = contributor@example.com
[credential]
    helper = "!f() { echo username=contributor; echo password=secret; }; f"
"#;

/// A contributor's machine, with a repository that holds the scripts.
struct Machine {
    dir: TempDir,
}

impl Machine {
    /// A machine where the app is not set up.
    fn without_the_app() -> Self {
        let machine = Self {
            dir: tempfile::tempdir().expect("temporary directory"),
        };
        fs::create_dir(machine.path("bin")).expect("bin directory");
        let curl = machine.path("bin/curl");
        fs::write(&curl, FAKE_CURL).expect("fake curl");
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).expect("executable");
        fs::create_dir(machine.path("home")).expect("home directory");
        fs::write(machine.path("home/.gitconfig"), CONTRIBUTOR).expect("git configuration");
        machine.adds_the_repository("repository");
        machine.issues("first", "2999-01-01T00:00:00Z");
        machine
    }

    /// A repository of the same owner, with the scripts, that names the app's directory.
    fn adds_the_repository(&self, name: &str) {
        let hooks = self.path(name).join(".claude/hooks");
        fs::create_dir_all(&hooks).expect("hooks directory");
        for script in ["agent-app.sh", "agent-identity.sh"] {
            let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.claude/hooks");
            fs::copy(source.join(script), hooks.join(script)).expect("script");
        }
        let app = self.path("app").display().to_string();
        let url = format!("git@github.com:some/{name}.git");
        self.git(name, &["init", "-q"]);
        self.git(name, &["remote", "add", "origin", &url]);
        self.git(name, &["config", "agents.appDirectory", &app]);
    }

    fn git(&self, repository: &str, arguments: &[&str]) {
        let done = xtask::git::command(&self.path(repository))
            .args(arguments)
            .status()
            .expect("git runs");
        assert!(done.success());
    }

    /// A machine that holds the app's client ID and a key of its own.
    fn with_the_app() -> Self {
        let machine = Self::without_the_app();
        fs::create_dir(machine.path("app")).expect("app directory");
        fs::write(machine.path("app/client-id"), "Iv1.abc\n").expect("client ID");
        let made = Command::new("openssl")
            .args(["genrsa", "-out"])
            .arg(machine.path("app/private-key.pem"))
            .arg("2048")
            .output()
            .expect("openssl runs");
        assert!(made.status.success());
        machine
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Has GitHub hand out `token`, good until `expires`, from now on.
    fn issues(&self, token: &str, expires: &str) {
        fs::write(self.path("token"), token).expect("token");
        fs::write(self.path("expires"), expires).expect("expiry");
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.path("calls")).unwrap_or_default()
    }

    fn bash(&self, arguments: &[&str]) -> Command {
        self.bash_in("repository", arguments)
    }

    fn bash_in(&self, repository: &str, arguments: &[&str]) -> Command {
        let path = std::env::var("PATH").expect("PATH");
        let mut command = Command::new("/bin/bash");
        command
            .args(arguments)
            .current_dir(self.path(repository))
            .env("PATH", format!("{}:{path}", self.path("bin").display()))
            .env("HOME", self.path("home"))
            .env("FAKE", self.dir.path())
            .env("CLAUDE_PROJECT_DIR", self.path(repository))
            .env("CLAUDE_ENV_FILE", self.path("env"));
        for variable in ["GIT_CONFIG_COUNT", "GIT_DIR", "GIT_INDEX_FILE", "GH_TOKEN"] {
            command.env_remove(variable);
        }
        command
    }

    fn app(&self) -> Output {
        self.app_in("repository")
    }

    fn app_in(&self, repository: &str) -> Output {
        self.bash_in(repository, &[".claude/hooks/agent-app.sh"])
            .output()
            .expect("bash runs")
    }

    /// Starts a session, then runs `script` as one of its Bash commands.
    fn in_a_session(&self, script: &str) -> Output {
        let started = self
            .bash(&[".claude/hooks/agent-identity.sh"])
            .output()
            .expect("bash runs");
        assert_eq!(started.status.code(), Some(0), "{}", text(&started.stderr));
        self.bash(&["-c", &format!(". \"$CLAUDE_ENV_FILE\"\n{script}")])
            .output()
            .expect("bash runs")
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn a_session_acts_as_the_app() {
    let output = Machine::with_the_app().in_a_session(PROBE);
    assert_eq!(
        text(&output.stdout),
        "token=ghs_first\n\
         name=some-agent[bot]\n\
         email=7+some-agent[bot]@users.noreply.github.com\n\
         url=https://github.com/some/repository.git\n\
         protocol=https\n\
         host=github.com\n\
         username=x-access-token\n\
         password=ghs_first\n"
    );
}

#[test]
fn a_session_never_falls_back_to_the_contributors_login() {
    let output = Machine::without_the_app().in_a_session(PROBE);
    assert_eq!(
        text(&output.stdout),
        "token=no-agent-token\n\
         name=\n\
         email=\n\
         url=https://github.com/some/repository.git\n\
         protocol=https\n\
         host=github.com\n\
         username=x-access-token\n\
         password=no-agent-token\n"
    );
}

#[test]
fn a_session_that_cannot_run_the_app_script_does_not_fall_back_either() {
    let machine = Machine::with_the_app();
    let output = machine.in_a_session("true");
    assert!(output.status.success());
    let env = fs::read_to_string(machine.path("env")).expect("environment file");
    let gone = env.replace("agent-app.sh", "gone.sh");
    assert_ne!(gone, env, "the environment file runs the script");
    fs::write(machine.path("env"), gone).expect("environment file");
    let output = machine
        .bash(&["-c", ". \"$CLAUDE_ENV_FILE\"\necho \"$GH_TOKEN\""])
        .output()
        .expect("bash runs");
    assert_eq!(text(&output.stdout), "no-agent-token\n");
}

#[test]
fn a_commit_without_the_app_is_refused() {
    let machine = Machine::without_the_app();
    let output = machine.in_a_session("git commit -q --allow-empty -m x");
    assert!(!output.status.success());
    assert!(text(&output.stderr).contains("empty ident name"));
}

#[test]
fn a_session_starts_by_saying_who_it_acts_as() {
    let with = Machine::with_the_app()
        .bash(&[".claude/hooks/agent-identity.sh"])
        .output()
        .expect("bash runs");
    assert!(text(&with.stdout).contains("some-agent[bot]"));
    let without = Machine::without_the_app()
        .bash(&[".claude/hooks/agent-identity.sh"])
        .output()
        .expect("bash runs");
    assert!(text(&without.stdout).contains("README.md"));
}

#[test]
fn a_session_with_no_environment_file_says_so() {
    let output = Machine::with_the_app()
        .bash(&[".claude/hooks/agent-identity.sh"])
        .env_remove("CLAUDE_ENV_FILE")
        .output()
        .expect("bash runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("CLAUDE_ENV_FILE"));
}

#[test]
fn the_token_is_asked_for_this_repository_alone() {
    let machine = Machine::with_the_app();
    assert!(machine.app().status.success());
    let calls = machine.calls();
    assert!(calls.contains("/app/installations/42/access_tokens"));
    assert!(
        calls.contains(r#"{"repositories":["repository"]}"#),
        "{calls}"
    );
}

#[test]
fn each_repository_the_app_serves_has_a_token_of_its_own() {
    let machine = Machine::with_the_app();
    machine.adds_the_repository("another");
    assert!(text(&machine.app().stdout).contains("ghs_first"));
    machine.issues("second", "2999-01-01T00:00:00Z");
    assert!(text(&machine.app_in("another").stdout).contains("ghs_second"));
    assert!(text(&machine.app().stdout).contains("ghs_first"));
    assert!(machine.calls().contains(r#"{"repositories":["another"]}"#));
}

#[test]
fn a_repository_that_names_no_app_is_told_where_to_set_it_up() {
    let machine = Machine::with_the_app();
    machine.git("repository", &["config", "--unset", "agents.appDirectory"]);
    let output = machine.app();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stdout), "");
    assert!(text(&output.stderr).contains("agents.appDirectory"));
}

#[test]
fn the_app_proves_itself_with_its_key() {
    let machine = Machine::with_the_app();
    assert!(machine.app().status.success());
    let calls = machine.calls();
    let jwt = calls
        .split("Authorization: Bearer ")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("a bearer token");
    let verify = r#"
decode() { local text; text=$(tr '_-' '/+'); while [ $((${#text} % 4)) -ne 0 ]; do text="$text="; done; openssl base64 -d -A <<<"$text"; }
openssl rsa -in "$FAKE/app/private-key.pem" -pubout -out "$FAKE/public.pem" 2>/dev/null
printf '%s' "${1##*.}" | decode > "$FAKE/signature"
printf '%s' "${1%.*}" | openssl dgst -sha256 -verify "$FAKE/public.pem" -signature "$FAKE/signature"
payload=${1#*.}
printf '%s' "${payload%.*}" | decode | jq -r '"\(.iss) \(.exp - .iat <= 660) \(.exp - now <= 600)"'
"#;
    let output = machine
        .bash(&["-c", verify, "verify", jwt])
        .output()
        .expect("bash runs");
    assert_eq!(text(&output.stdout), "Verified OK\nIv1.abc true true\n");
}

#[test]
fn a_token_is_used_again_until_it_is_about_to_expire() {
    let machine = Machine::with_the_app();
    assert!(machine.app().status.success());
    machine.issues("second", "2999-01-01T00:00:00Z");
    assert!(text(&machine.app().stdout).contains("ghs_first"));
    let cache = machine.path("app/tokens/some/repository.json");
    let old = fs::read_to_string(&cache).expect("cache");
    fs::write(&cache, old.replace("2999-", "2001-")).expect("cache");
    assert!(text(&machine.app().stdout).contains("ghs_second"));
}

#[test]
fn only_the_contributors_user_can_read_the_token() {
    let machine = Machine::with_the_app();
    assert!(machine.app().status.success());
    let mode = fs::metadata(machine.path("app/tokens/some/repository.json"))
        .expect("cache")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn a_token_that_cannot_be_made_leaves_nothing_to_act_with() {
    let machine = Machine::with_the_app();
    fs::write(machine.path("refuse"), "").expect("refusal");
    let output = machine.app();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stdout), "");
    assert!(text(&output.stderr).contains("401"));
    assert!(!machine.path("app/tokens/some/repository.json").exists());
}

#[test]
fn a_machine_without_the_app_is_told_where_to_set_it_up() {
    let output = Machine::without_the_app().app();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stdout), "");
    assert!(text(&output.stderr).contains("README.md"));
}
