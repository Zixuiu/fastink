#!/usr/bin/env bash
# 全绿时把 ai-detect/results 分支开成一个 PR 给人审。只创建 PR，不合并（合并永远由人来做）。
#
# 用法：bash tools/ai-loop/open_green_pr.sh <YYYY-MM-DD>
# 环境：GH_TOKEN、RESULT_BRANCH（默认 ai-detect/results）、RESULTS（本轮结果目录，用来记 skip）
#
# 权限：workflow 需要 pull-requests: write（见 ai-detect-loop.yml），仓库也要允许 Actions 建 PR。
# 没有权限时这里只记一行 skip 并 exit 0，不让整条 workflow 变红。
set -euo pipefail

date="${1:?usage: open_green_pr.sh <YYYY-MM-DD>}"
branch="${RESULT_BRANCH:-ai-detect/results}"
repo="${GITHUB_REPOSITORY:?GITHUB_REPOSITORY not set}"
run_url="${GITHUB_SERVER_URL:-https://github.com}/${repo}/actions/runs/${GITHUB_RUN_ID:-0}"

note_result() {
  echo "$1" >> "${GITHUB_OUTPUT:-/dev/null}"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    echo "- 开 PR：$2" >> "$GITHUB_STEP_SUMMARY"
  fi
}

persist_skip_line() {
  local line="$1"
  mkdir -p "$RESULTS"
  printf '%s\n' "$line" >> "${RESULTS}/skipped.jsonl"
  # 结果分支在开 PR 之前就已经推好了，这里把 skip 行单独补一次 commit，让人在分支上也能看到。
  local wt
  wt="$(mktemp -d)"
  git fetch -q origin "$branch" || return 0
  git worktree add -q -B "open-green-pr-skip-$$" "$wt" "origin/$branch" || return 0
  (
    cd "$wt" || exit 0
    mkdir -p "$(dirname "$RESULTS")"
    cp "${OLDPWD}/${RESULTS}/skipped.jsonl" "${RESULTS}/skipped.jsonl"
    git config user.name "ai-detect-loop"
    git config user.email "ai-detect-loop@users.noreply.github.com"
    git add "${RESULTS}/skipped.jsonl"
    if ! git diff --cached --quiet; then
      git commit -q -m "chore(detection): 开 PR 跳过记录 $(date -u +%F)"
      git push -q origin "HEAD:refs/heads/${branch}"
    fi
  ) || true
  git worktree remove --force "$wt" > /dev/null 2>&1 || true
  rm -rf "$wt"
}

skip_pr() {
  local reason="$1"
  echo "开 PR 跳过：${reason}"
  if [ -n "${RESULTS:-}" ]; then
    persist_skip_line "$(printf '{"tool":"open-green-pr","reason":"%s"}' "${reason//[\"\\]/}")"
  fi
  note_result "result=skipped" "skip — ${reason}"
  exit 0
}

is_permission_error() {
  grep -qiE 'not permitted|Resource not accessible' "$1"
}

if ! git ls-remote --exit-code --heads origin "$branch" > /dev/null 2>&1; then
  echo "分支 ${branch} 还没推上去，跳过 PR"
  note_result "result=skipped" "skip — 结果分支还没推上去"
  exit 0
fi

err="$(mktemp)"
trap 'rm -f "$err"' EXIT

if ! existing="$(gh pr list --repo "$repo" --head "$branch" --state open --json number --jq 'length' 2>"$err")"; then
  if is_permission_error "$err"; then
    skip_pr "GitHub Actions 没有建 PR 的权限（$(tr '\n' ' ' < "$err" | cut -c1-160)）"
  fi
  cat "$err" >&2
  exit 1
fi
if [ "$existing" != "0" ]; then
  echo "已有 open PR：$(gh pr list --repo "$repo" --head "$branch" --state open --json url --jq '.[0].url')"
  note_result "result=exists" "已有 open PR"
  exit 0
fi

title="chore(detection): ai-detect-loop ${date} 检测结果全绿"
body=$(cat <<EOF
ai-detect-loop 在 ${date} 的检测没有红项，把结果补进来：

- seed × site 逐份结果：\`bench/detection/results/<policy>/<seed>/<site>.json\`
- 本轮闭环记录：\`bench/detection/loop/${date}/\`
- 工作流运行记录：${run_url}
- 本轮红项数为 0（CreepJS lie 数、反爬通过率、内存门线都过；跳过的步骤写在各自记录的 \`skipped[]\` 里）
- 周报生成：\`python3 bench/detection/summarize.py --weeks 8\`

本 PR 由 \`.github/workflows/ai-detect-loop.yml\` 自动创建，**不做自动合并**，请人工看过再合。
EOF
)

if ! gh pr create --repo "$repo" --base main --head "$branch" --title "$title" --body "$body" > "$err" 2>&1; then
  if is_permission_error "$err"; then
    skip_pr "GitHub Actions 没有建 PR 的权限（$(tr '\n' ' ' < "$err" | cut -c1-160)）"
  fi
  cat "$err" >&2
  exit 1
fi
cat "$err"
note_result "result=created" "已创建 PR"
