#!/usr/bin/env bash
# Prints the exports that have git and gh act as the agents' GitHub App: a token for
# this repository that lasts an hour, and the name and email of the app's commits.
# It keeps the token beside the app's key and makes another one ten minutes before
# it expires. On any failure it prints no export and says why on standard error.
# The line agent-identity.sh writes runs it before each Bash command of a session.
# See README.md ("The agents' GitHub App"). Written for bash 3.2, the version macOS
# ships.
set -euo pipefail
umask 077

home=${CONTINUAL_AGENT_HOME:-$HOME/.config/continual-agent}
key=$home/private-key.pem
client_id=$home/client-id
session=$home/session.json

fail() {
  echo "agent-app.sh: $1. See README.md, \"The agents' GitHub App\"." >&2
  exit 1
}

still_good() {
  [ -f "$session" ] && jq -e '(.expires_at | fromdateiso8601) - now > 600' "$session" >/dev/null 2>&1
}

print_exports() {
  jq -r '"export GH_TOKEN=\(.token | @sh) GIT_CONFIG_VALUE_0=\(.name | @sh) GIT_CONFIG_VALUE_1=\(.email | @sh)"' "$session"
}

base64url() {
  openssl base64 -A | tr '+/' '-_' | tr -d '='
}

json_web_token() {
  local now claims signature
  now=$(date +%s)
  claims=$(jq -cn --arg iss "$(tr -d '[:space:]' <"$client_id")" --argjson now "$now" \
    '{iat: ($now - 60), exp: ($now + 540), iss: $iss}')
  claims=$(printf '{"alg":"RS256","typ":"JWT"}' | base64url).$(printf '%s' "$claims" | base64url)
  signature=$(printf '%s' "$claims" | openssl dgst -sha256 -sign "$key" -binary | base64url) || return 1
  printf '%s.%s' "$claims" "$signature"
}

# A credential goes through standard input, which keeps it out of the list of processes.
github() {
  local credential=$1 path=$2
  shift 2
  curl --silent --show-error --fail --max-time 10 --config - "$@" "https://api.github.com$path" <<EOF
header = "Authorization: Bearer $credential"
header = "Accept: application/vnd.github+json"
header = "X-GitHub-Api-Version: 2022-11-28"
EOF
}

repository() {
  local url
  url=$(git -C "$(dirname "$0")" config --get remote.origin.url)
  url=${url##*github.com[:/]}
  printf '%s' "${url%.git}"
}

# bash leaves `set -e` off in a function called before `||`, so each step returns by hand.
make_session() {
  local jwt installation granted token slug bot draft repository
  repository=$(repository) || return 1
  jwt=$(json_web_token) || return 1
  installation=$(github "$jwt" "/repos/$repository/installation") || return 1
  granted=$(github "$jwt" "/app/installations/$(jq -r .id <<<"$installation")/access_tokens" \
    --data "$(jq -cn --arg name "${repository##*/}" '{repositories: [$name]}')") || return 1
  token=$(jq -r .token <<<"$granted")
  slug=$(jq -r .app_slug <<<"$installation")
  bot=$(github "$token" "/users/$slug%5Bbot%5D") || return 1
  draft=$(mktemp "$home/session.XXXXXX") || return 1
  printf '%s\n%s\n' "$granted" "$bot" | jq -s --arg name "${slug}[bot]" '
    {
      token: .[0].token,
      expires_at: .[0].expires_at,
      name: $name,
      email: "\(.[1].id)+\($name)@users.noreply.github.com"
    }' >"$draft" || return 1
  mv "$draft" "$session"
}

for tool in jq openssl curl; do
  command -v "$tool" >/dev/null 2>&1 || fail "it needs $tool"
done
[ -f "$key" ] && [ -f "$client_id" ] || fail "the agents' GitHub App is not set up in $home"
still_good || make_session || fail "GitHub gave no token"
print_exports
