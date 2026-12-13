@AGENTS.md

## Claude Code specifics

- Hooks in `.claude/settings.json`: `guard-bash.sh` blocks commands that skip checks or that only
  a contributor may run, blocks `git stash`, and asks for permission before a merge: `gh pr merge`,
  or a `gh api` call that merges a pull request or arms its merge. It finds each in any form
  (full paths, subshells, chains). It answers nothing for a commit, a push or a pull-request
  creation; `after-edit.sh` formats an edited Rust file and runs the comments check;
  `stop-checks.sh` runs the quick checks once before a turn ends with uncommitted changes.
- The settings allow the plain forms of `git add`, `git commit`, `git push` and
  `gh pr create`, so they run without a prompt. Any other form, such as `git -C <dir> commit`,
  is left to Claude Code's own permission rules.
- `guard-bash.sh` matches some patterns anywhere in a shell command's text: the guard approval
  label, settings that disable git hooks and, in a command that runs `gh api`, a pull
  request's merge path and the mutations that merge it. So write files that mention them with
  the Edit or Write tool, and pass a commit message or a pull request's description as a file
  (`git commit -F <file>`, `gh pr create --body-file <file>`).
- Path-scoped rules in `.claude/rules/` load when you touch matching files. Load the
  `placing-a-change` skill when planning any change.
- Load the `leading-a-batch` skill when the contributor asks to build several tasks at once:
  it holds how the lead proposes a batch, holds the sitting, starts a task session for each
  task and watches their pull requests.
- The Tusk mod (installed with `tusk claude install`) adds the Tusk MCP tools and a context
  digest, with the vision, the memory note and the tasks ready to start, at the start of each
  session.
- Skills that write a spec or a plan, such as superpowers' brainstorming and writing-plans,
  follow K1 here: the design goes into the design documents in `docs/` and the tasks into
  tickets made with `tusk_node_create`, never into `docs/superpowers/` or another spec folder.
