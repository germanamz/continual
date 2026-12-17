---
type: ticket
title: Act on GitHub as the agents' app
blocks:
  - tickets/agent-identity/115-count-the-approval-label-only-from-a-person
  - tickets/agent-identity/116-take-the-contributors-account-out-of-the-agents-rules
parent: tickets/agent-identity/113-have-agents-act-on-github-as-their-own-app
points: 3
priority: high
status: completed
---

# Act on GitHub as the agents' app

## Goal

Have every Claude Code session in this repository commit, push, open pull requests and comment
as the agents' app, and never as the contributor.

## Design

[Workflow: the agents' GitHub identity](../../docs/workflow.md#the-agents-github-identity) and
[Claude Code settings and hooks](../../docs/workflow.md#claude-code-settings-and-hooks).

## Carried over

- The contributor registers the app, installs it and puts its key on the machine (`README.md`).
- Claude Code's documentation says that the file a session-start hook writes runs before each
  Bash command. It does not say so of a background session in a worktree, so that is tried.
- GitHub's documentation does not say which name a squash merge puts on `main`, nor what email
  ties a commit to an app. Both are tried on a pull request.

## Behaviours to test

- A session's git and gh use the app's token, name and email, over HTTPS.
- A session with no app, no token or no script never uses the contributor's login, and its
  commits are refused.
- Two repositories that the app serves each have a token of their own.
- A token is asked for this repository alone, is used again until ten minutes before it
  expires, and is readable by the contributor's user alone.
- A session starts by saying who it acts as, or why it cannot.
- The commands that go back to the contributor's login are blocked.
- Tried on GitHub: a push, a pull request and a comment of the app's, from a session in a
  conversation and from a background one, with CI running on the pull request, and a push that
  changes a workflow refused.

## Done when

- A pull request opened by the app has run every check, and the pull request of this task says
  what each trial showed.
- `README.md` holds the setup, and the design documents describe the change.
