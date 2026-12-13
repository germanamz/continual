# Continual

Robust xtask orchestrator for any language, written in Rust. Continual runs a repository's
existing formatters, linters and test runners, adds the checks they do not cover, and enforces
the results the same way locally, in CI and in agent harnesses, so people and agents follow the
repository's rules consistently. See [VISION.md](VISION.md).

Continual is at its foundation stage: the repository has its checks and conventions, and product
features come next.

## Prerequisites

- Rust through [rustup](https://rustup.rs); `rust-toolchain.toml` pins the version and components.
- The cargo tools the checks use:

  ```sh
  cargo install --locked cargo-nextest cargo-llvm-cov cargo-deny cargo-machete cargo-mutants committed
  ```

- [lefthook](https://github.com/evilmartians/lefthook) for git hooks, and `jq` for the Claude
  Code hooks.
- Optional, for agents: [Tusk](https://github.com/germanamz/tusk) and [Ollama](https://ollama.com)
  with the embedding model (`ollama pull nomic-embed-text`). Without Ollama running, Tusk still
  indexes and answers structural queries; semantic queries fail with a connection error, and the
  embeddings stay queued until Ollama is back.

## Setup

```sh
lefthook install          # pre-commit, commit-msg and pre-push hooks
tusk claude install       # optional: the Tusk mod for Claude Code sessions
```

## Commands

| Command | What it does |
| --- | --- |
| `cargo xtask ci` | Every check, in the order CI runs them |
| `cargo nextest run --workspace` | The tests |
| `cargo xtask coverage` | Tests under coverage, with the minimums enforced |
| `cargo xtask mutants` | Mutation testing of the code changed since `origin/main` |
| `cargo xtask comments [paths]` | The no-comment-blocks check |
| `cargo xtask arch` | Crate dependency rules, and the import rules of cores and library crates |
| `cargo xtask guard` | Changes to existing tests and gates that need a contributor's approval |
| `cargo xtask attribution --file <msg>` | Rejects AI attribution in a commit message |

## Task sessions

A task can be built by a background Claude Code session in a git worktree and on a branch of
its own, so that several are built side by side
([Workflow](docs/workflow.md#task-sessions-and-the-lead)). Run these from the main checkout:

| Command | What it does |
| --- | --- |
| `claude --bg --worktree <number>-<slug> --name <number> --permission-mode auto "<prompt>"` | Starts a session in `.claude/worktrees/<number>-<slug>/`, on the new branch `worktree-<number>-<slug>` from `origin/main`, and prints the session's id. The prompt names the ticket by its number. |
| `claude agents` | Lists the sessions. `claude agents --json --all` prints them for a script, each with its `id`, `name` and `state`, and with `waitingFor` when it waits at a permission prompt. |
| `claude attach <id>` | Opens a session in this terminal, where a permission prompt is answered. `claude logs <id>` shows its recent output. |
| `claude stop <id>` | Stops a session. Its conversation and its worktree stay. |
| `claude stop <id>`, then `claude --resume <session id> --bg "<what its pull request needs>"` | Resumes a session that finished its turn, in its worktree and with its whole conversation. Stop it first: resuming a session that still runs starts a copy of it, and the copy works in the main checkout. |
| `claude rm <id>` | Removes a session with its worktree and its branch. It refuses while the worktree holds changes that are not committed or commits that are on no remote, and says what to do: for the commits, it prints the command that discards them. |

A new worktree brings the Tusk mod and a copy of the Tusk index from the main checkout
(`.worktreeinclude`), and builds into a `target/` of its own.

A session in the main checkout runs these for a batch of tasks when it is asked to lead
one: it proposes the tasks, brings their questions to the contributor, starts a session for
each task, and removes the worktree of each merged pull request
([Workflow](docs/workflow.md#building-several-tasks-at-once)). Typing
`/loop watch the batch` in that session leaves it watching the pull requests, and resuming
the sessions whose pull requests need work.

## Contributing

Read [CONVENTIONS.md](CONVENTIONS.md). Agents follow [AGENTS.md](AGENTS.md), its short form.
The design of each area is in [docs/](docs/README.md), and planned work is tracked as Tusk
tickets in [tickets/](tickets/README.md).
Commits follow Conventional Commits, and pull requests fill in
`.github/pull_request_template.md`. When a pull request changes existing tests, gate
configuration or a library crate, CI waits for a contributor to add the `guard-approved` label.

Recommended repository settings, for a contributor with admin access:

- Squash merging only, with "Pull request title and description" as the default message, so
  the checked title and description become the commit on `main`.
- Branch protection on `main` requiring these checks: `lint`, `test (ubuntu-latest)`,
  `test (macos-latest)`, `test (windows-latest)`, `coverage` and `mutants` from CI, and `guard`
  and `commits` from PR checks.
- "Always suggest updating pull request branches" turned off. The "Update branch" button it
  shows writes a merge commit named "Merge branch 'main' into …", which fails the `commits`
  check and cannot be taken out of the branch again, and its rebase rewrites the branch. A
  branch that has fallen behind takes `main` from a checkout, by a merge commit whose message
  follows the commit rules, such as `git merge origin/main -m "chore: merge main"`.

## License

[Apache-2.0](LICENSE)
