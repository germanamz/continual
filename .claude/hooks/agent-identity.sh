#!/usr/bin/env bash
# SessionStart hook: has every Bash command of the session act on GitHub as the
# agents' app, and never as the contributor. Claude Code runs the file it writes
# before each command. The file first sets credentials that work for nothing, so a
# session that gets no token is refused by GitHub and by git, in place of falling back
# to the contributor's login. It is read by the contributor's shell, so it holds
# nothing that only bash knows. See docs/workflow.md.
set -euo pipefail

if [ -z "${CLAUDE_ENV_FILE:-}" ]; then
  echo "agent-identity.sh: Claude Code gave no CLAUDE_ENV_FILE, so this session's commands act on GitHub as the contributor." >&2
  exit 1
fi
app=${CLAUDE_PROJECT_DIR:-.}/.claude/hooks/agent-app.sh

{
  cat <<'EOF'
export GH_TOKEN='no-agent-token' GIT_TERMINAL_PROMPT=0 GIT_CONFIG_COUNT=6
export GIT_CONFIG_KEY_0='user.name' GIT_CONFIG_VALUE_0=''
export GIT_CONFIG_KEY_1='user.email' GIT_CONFIG_VALUE_1=''
export GIT_CONFIG_KEY_2='credential.https://github.com.helper' GIT_CONFIG_VALUE_2=''
export GIT_CONFIG_KEY_3='credential.https://github.com.helper'
export GIT_CONFIG_VALUE_3='!f() { test "$1" = get && echo username=x-access-token && echo "password=$GH_TOKEN"; }; f'
export GIT_CONFIG_KEY_4='url.https://github.com/.insteadOf' GIT_CONFIG_VALUE_4='git@github.com:'
export GIT_CONFIG_KEY_5='url.https://github.com/.insteadOf' GIT_CONFIG_VALUE_5='ssh://git@github.com/'
EOF
  printf 'eval "$("%s" 2>/dev/null)"\n' "$app"
} >>"$CLAUDE_ENV_FILE"

if exports=$("$app" 2>&1); then
  name=${exports#*GIT_CONFIG_VALUE_0=\'}
  echo "In this session's Bash commands, git and gh act as the GitHub App ${name%%\'*}, not as the contributor."
else
  echo "This session cannot act on GitHub, and its commits are refused: $exports"
  echo "Do not work around it with the contributor's login. Run .claude/hooks/agent-app.sh to see whether it is solved, and tell the contributor."
fi
