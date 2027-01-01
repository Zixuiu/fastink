#!/usr/bin/env bash
# 全绿时把 ai-detect/results 分支开成一个 PR 给人审。只创建 PR，不合并（合并永远由人来做）。
#
# 用法：bash tools/ai-loop/open_green_pr.sh <YYYY-MM-DD>
# 环境：GH_TOKEN、RESULT_BRANCH（默认 ai-detect/results）
set -euo pipefail

date="${1:?usage: open_green_pr.sh <YYYY-MM-DD>}"
branch="${RESULT_BRANCH:-ai-detect/results}"
repo="${GITHUB_REPOSITORY:?GITHUB_REPOSITORY not set}"
run_url="${GITHUB_SERVER_URL:-https://github.com}/${repo}/actions/runs/${GITHUB_RUN_ID:-0}"

if ! git ls-remote --exit-code --heads origin "$branch" > /dev/null 2>&1; then
  echo "分支 ${branch} 还没推上去，跳过 PR"
  exit 0
fi

existing="$(gh pr list --repo "$repo" --head "$branch" --state open --json number --jq 'length')"
if [ "$existing" != "0" ]; then
  echo "已有 open PR：$(gh pr list --repo "$repo" --head "$branch" --state open --json url --jq '.[0].url')"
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

gh pr create --repo "$repo" --base main --head "$branch" --title "$title" --body "$body"
