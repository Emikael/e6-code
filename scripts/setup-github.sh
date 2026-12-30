#!/usr/bin/env bash
# Applies the GitHub settings of this repository, then reads each one back.
# Safe to run again: it only sets the values below. Needs the GitHub CLI signed in as the owner.
#
#   bash scripts/setup-github.sh          apply and check
#   bash scripts/setup-github.sh --check  only check
set -euo pipefail

REPO="${E6_REPO:-Emikael/e6-code}"
HERE="$(cd "$(dirname "$0")/.." && pwd)"
FAILED=0

apply() { # label, then gh api arguments
  local label="$1"
  shift
  if gh api "$@" >/dev/null; then
    echo "set    $label"
  else
    echo "FAILED $label"
    FAILED=1
  fi
}

check() { # label, expected, path, jq filter
  local got
  got="$(gh api "$3" --jq "$4" 2>/dev/null || true)"
  if [ "$got" = "$2" ]; then
    echo "ok     $1"
  else
    echo "WRONG  $1: expected '$2', got '$got'"
    FAILED=1
  fi
}

ruleset() { # file, ruleset name
  local id
  id="$(gh api "repos/$REPO/rulesets" --jq ".[] | select(.name == \"$2\") | .id")"
  if [ -n "$id" ]; then
    apply "ruleset: $2" -X PUT "repos/$REPO/rulesets/$id" --input "$HERE/.github/rulesets/$1"
  else
    apply "ruleset: $2" -X POST "repos/$REPO/rulesets" --input "$HERE/.github/rulesets/$1"
  fi
}

if [ "${1:-}" != "--check" ]; then
  apply "description, website, squash merge only" -X PATCH "repos/$REPO" --input - <<'JSON'
{
  "description": "Desktop app for building software with a team of AI coding agents, on top of the CLIs you already use. Source-available. Early development.",
  "homepage": "https://e6code.com",
  "has_wiki": false,
  "allow_squash_merge": true,
  "allow_merge_commit": false,
  "allow_rebase_merge": false,
  "squash_merge_commit_title": "PR_TITLE",
  "squash_merge_commit_message": "PR_BODY",
  "allow_update_branch": true,
  "allow_auto_merge": false,
  "delete_branch_on_merge": true
}
JSON
  apply "pull requests from collaborators only" -X PATCH "repos/$REPO" -f pull_request_creation_policy=collaborators_only
  apply "topics" -X PUT "repos/$REPO/topics" --input - <<'JSON'
{ "names": ["ai-agents", "coding-agents", "developer-tools", "desktop-app", "macos", "rust", "tauri", "react", "react-three-fiber", "mcp"] }
JSON
  apply "secret scanning and push protection" -X PATCH "repos/$REPO" --input - <<'JSON'
{ "security_and_analysis": { "secret_scanning": { "status": "enabled" }, "secret_scanning_push_protection": { "status": "enabled" } } }
JSON
  apply "private vulnerability reports" -X PUT "repos/$REPO/private-vulnerability-reporting"
  apply "dependency alerts" -X PUT "repos/$REPO/vulnerability-alerts"
  apply "security updates" -X PUT "repos/$REPO/automated-security-fixes"
  apply "actions pinned to a commit" -X PUT "repos/$REPO/actions/permissions" --input - <<'JSON'
{ "enabled": true, "allowed_actions": "all", "sha_pinning_required": true }
JSON
  apply "read-only workflow token" -X PUT "repos/$REPO/actions/permissions/workflow" --input - <<'JSON'
{ "default_workflow_permissions": "read", "can_approve_pull_request_reviews": false }
JSON
  apply "approval for workflows from outside" -X PUT "repos/$REPO/actions/permissions/fork-pr-contributor-approval" -f approval_policy=all_external_contributors
  ruleset main.json "Protect main"
  ruleset release-tags.json "Protect release tags"
  echo
fi

R="repos/$REPO"
check "description is set" true "$R" '(.description // "") | startswith("Desktop app for building software")'
check "website" https://e6code.com "$R" .homepage
check "wiki off" false "$R" .has_wiki
check "squash merge only" true,false,false "$R" '[.allow_squash_merge, .allow_merge_commit, .allow_rebase_merge] | map(tostring) | join(",")'
check "PR title and body become the commit" PR_TITLE,PR_BODY "$R" '[.squash_merge_commit_title, .squash_merge_commit_message] | join(",")'
check "merged branches are deleted" true "$R" .delete_branch_on_merge
check "auto-merge off" false "$R" .allow_auto_merge
check "pull requests from collaborators only" collaborators_only "$R" .pull_request_creation_policy
check "10 topics" 10 "$R/topics" '.names | length'
check "secret scanning" enabled "$R" .security_and_analysis.secret_scanning.status
check "push protection" enabled "$R" .security_and_analysis.secret_scanning_push_protection.status
check "private vulnerability reports" true "$R/private-vulnerability-reporting" .enabled
if gh api "$R/vulnerability-alerts" >/dev/null 2>&1; then
  echo "ok     dependency alerts"
else
  echo "WRONG  dependency alerts are off"
  FAILED=1
fi
check "security updates on, not paused" true,false "$R/automated-security-fixes" '[.enabled, .paused] | map(tostring) | join(",")'
check "actions pinned to a commit" true "$R/actions/permissions" .sha_pinning_required
check "read-only workflow token" read,false "$R/actions/permissions/workflow" '[.default_workflow_permissions, (.can_approve_pull_request_reviews | tostring)] | join(",")'
check "approval for workflows from outside" all_external_contributors "$R/actions/permissions/fork-pr-contributor-approval" .approval_policy
check "main rules" deletion,non_fast_forward,pull_request,required_linear_history,required_status_checks "$R/rules/branches/main" 'map(.type) | sort | join(",")'
check "required check, source, up to date" "just check,15368,true" "$R/rules/branches/main" '.[] | select(.type == "required_status_checks") | .parameters | [(.required_status_checks[] | .context, .integration_id), .strict_required_status_checks_policy] | map(tostring) | join(",")'
main_id="$(gh api "$R/rulesets" --jq '.[] | select(.name == "Protect main") | .id' || true)"
check "nobody bypasses the main rules" '[]' "$R/rulesets/$main_id" '.bypass_actors | tostring'
check "release tag rules" active "$R/rulesets" '.[] | select(.name == "Protect release tags") | .enforcement'
check "only you have access" 1 "$R/collaborators" length

echo
if [ "$FAILED" = 0 ]; then
  echo "All settings are in place."
else
  echo "Some settings need attention. See the lines marked FAILED or WRONG."
  exit 1
fi
