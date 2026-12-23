#!/usr/bin/env bash
# master (HEAD, push 済み) 上で .github/workflows/release-builds.yml を実行し、完了後に成果物を target/assets/ へ配置する。
#   release/fetch-ci-builds.sh                 # 全 4 バイナリ（Linux aarch64, macOS x2, Windows x86_64）
#   release/fetch-ci-builds.sh --windows-only  # Windows x86_64 のみ監視・取得
set -euo pipefail
cd "$(dirname "$0")/.."

repo=oceandepthz/vana-client
windows_only=false
if [ "${1:-}" = "--windows-only" ]; then
    windows_only=true
    shift
fi
[ $# -eq 0 ] || { echo "usage: release/fetch-ci-builds.sh [--windows-only]" >&2; exit 1; }

all_names=(
    vana-client-linux-x86_64
    vana-client-linux-aarch64
    vana-client-macos-aarch64
    vana-client-macos-x86_64
    vana-client-windows-x86_64.exe
)
if $windows_only; then
    names=(vana-client-windows-x86_64.exe)
else
    names=(vana-client-linux-aarch64 vana-client-macos-aarch64 vana-client-macos-x86_64 vana-client-windows-x86_64.exe)
fi

git fetch -q origin master
head=$(git rev-parse HEAD)
[ "$(git rev-parse origin/master)" = "$head" ] || { echo "HEAD is not origin/master: push the release commit first" >&2; exit 1; }

start=$(date -u +%Y-%m-%dT%H:%M:%SZ)
gh workflow run release-builds.yml -R "$repo" --ref master

# リクエスト直後に一覧へ現れる HEAD 向けの最新実行 ID を取得する。
run=""
for _ in $(seq 60); do
    run=$(gh run list -R "$repo" --workflow release-builds.yml --branch master --event workflow_dispatch --limit 10 \
        --json databaseId,headSha,createdAt \
        --jq "[.[] | select(.headSha == \"$head\" and .createdAt >= \"$start\")] | last | .databaseId // empty")
    [ -n "$run" ] && break
    sleep 5
done
[ -n "$run" ] || { echo "the release-builds run did not start" >&2; exit 1; }
echo "release-builds run $run"

if $windows_only; then
    # Windows x86_64 ジョブの完了のみを監視し、他 OS ジョブの完了待ち・失敗に影響されないようにする。
    while true; do
        job_state=$(gh run view "$run" -R "$repo" --json jobs \
            --jq '.jobs[] | select(.name == "Windows x86_64") | "\(.status) \(.conclusion // "")"')
        status="${job_state%% *}"
        conclusion="${job_state#* }"
        echo "Windows x86_64: ${job_state:-pending}"
        if [ "$status" = "completed" ]; then
            [ "$conclusion" = "success" ] || { echo "Windows x86_64 job failed: $conclusion" >&2; exit 1; }
            break
        fi
        sleep 30
    done
    # 古い他 OS バイナリが混入しないよう全プラットフォーム分を事前に削除する。
    for a in "${all_names[@]}"; do
        rm -f "target/assets/$a" "target/assets/$a.sig"
    done
    rm -rf target/ci-assets
    gh run download "$run" -R "$repo" -n vana-client-windows-x86_64.exe -D target/ci-assets
else
    gh run watch "$run" -R "$repo" --exit-status --interval 30
    for a in "${names[@]}"; do
        rm -f "target/assets/$a" "target/assets/$a.sig"
    done
    rm -rf target/ci-assets
    gh run download "$run" -R "$repo" -D target/ci-assets
fi

mkdir -p target/assets
for a in "${names[@]}"; do
    # gh run download は複数 Artifact 指定時は <artifact>/<file>、単一 (-n) 指定時は <file> 直下に展開する。
    src="target/ci-assets/$a/$a"
    [ -f "$src" ] || src="target/ci-assets/$a"
    [ -f "$src" ] || { echo "downloaded artifact not found for $a" >&2; exit 1; }
    install -m 755 "$src" "target/assets/$a"
    echo "target/assets/$a"
done
rm -rf target/ci-assets
