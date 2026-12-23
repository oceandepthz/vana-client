---
name: syncing-upstream
description: vana-client（oceandepthz/vana-client）で本家 upstream（lenonk/vana-client）の最新変更を取り込むとき、独立リポジトリを本家と同期するとき、または upstream 追従用の PR を作成するときに使用する。
---

# 本家 `upstream` 変更の取り込み（syncing-upstream）

## 概要

本家 `upstream`（`https://github.com/lenonk/vana-client.git`）の `master` ブランチにおける最新変更を、`oceandepthz/vana-client` へ安全かつ再現性高く取り込むための手順書です。

今後の取り込み時に共通祖先（`merge-base`）を正しく前進させるため、**作業ブランチへの `git merge --no-ff --no-commit upstream/master`** と **PR の Merge commit（`gh pr merge --merge`）** を徹底します。

> **責務の分離**: 本スキルは `upstream/master` の取り込み（PR 作成・CI 検証・承認後の Merge commit マージ）までを対象とします。Windows 版のリリース作成（タグ打ち）は行わず、必要時のみ `.agents/skills/releasing-windows-client/SKILL.md`（`releasing-windows-client` スキル、`-jp.<連番>` 形式必須）の利用を案内してください。

## 使用タイミング

- `master` がクリーンで、`upstream/master` の最新変更を取り込みたいとき
- 未コミット変更が残っている状態や、別機能・別修正ブランチで作業中のときは使用しない

## 取り込み手順（順番どおりに実行）

### 1. 作業ツリー・リモート・差分の確認

現在ブランチが `master` かつ未コミット変更がないことを確認し、`upstream` リモートの向き先を点検してから差分を確認します。未コミット変更がある場合や別ブランチで作業中の場合は、勝手にコミット・破棄・ブランチ切り替えせず中断してください。

```bash
git status -sb
```

1. `upstream` リモートが未設定なら追加し、設定済みなら `lenonk/vana-client` を指しているか確認します（HTTPS / SSH、`.git` や末尾 `/` の有無は許容。別リポジトリを指していれば停止してユーザーに確認）。誤操作防止のため `upstream` へは絶対に push しません。

```bash
if ! git remote get-url upstream >/dev/null 2>&1; then
  git remote add upstream https://github.com/lenonk/vana-client.git
else
  git remote get-url upstream
fi
```

2. リモートを取得し、ローカル `master` を `origin/master` へ fast-forward 同期したうえで未取り込み差分を確認します。

```bash
git fetch --prune origin
git fetch --prune upstream
git merge --ff-only origin/master
git log --oneline master..upstream/master
git diff --stat master...upstream/master
```

- `git log --oneline master..upstream/master` が **0 件（差分なし）** の場合は、「`upstream/master` はすでに `master` へ取り込み済み（最新）」と報告して**ここで終了**してください。空ブランチや空 PR は作成しません。

### 2. 取り込み用ブランチの作成とマージ（`--no-commit`）

UTC 日付ベースで作業ブランチ（`chore/sync-upstream-<YYYYMMDD>`）を作成し、`upstream/master` を Merge commit 予定（`--no-ff --no-commit`）でマージします。非競合の独自保持対象ファイルをコミット前に必ず点検するため、`--no-commit` を付けます。同日に既存ブランチがローカルまたは `origin` に存在する場合は `-2`, `-3` ... を付与してください。

```bash
SYNC_DATE=$(date -u +%Y%m%d)
BRANCH_NAME="chore/sync-upstream-${SYNC_DATE}"
SUFFIX=2
while git show-ref --verify --quiet "refs/heads/${BRANCH_NAME}" || \
      git show-ref --verify --quiet "refs/remotes/origin/${BRANCH_NAME}"; do
  BRANCH_NAME="chore/sync-upstream-${SYNC_DATE}-${SUFFIX}"
  SUFFIX=$((SUFFIX + 1))
done

git checkout -b "${BRANCH_NAME}" master
UPSTREAM_SHA=$(git rev-parse --short=8 upstream/master)
git merge --no-ff --no-commit upstream/master
```

- **`git rebase upstream/master` は禁止**です（公開済み `master` との履歴不整合・強制 push につながるため）。

### 3. 競合解消と独自変更の保全チェック

競合が発生したファイル（および競合がなくても該当ファイルに変更が入った場合）は、必ず 3-way 差分を確認し、下表のルールに従って解消・点検してください。`--ours` / `--theirs` の無条件一括採用は避けます。

| 分類 | 対象ファイル | マージ時の方針 |
| :--- | :--- | :--- |
| **リポジトリ参照・署名鍵（独自値維持）** | `crates/vana-client/src/client/updater.rs` | `RELEASE_REPO` は **`oceandepthz/vana-client`** を維持（`notes.rs` / `catalogue.rs` も連動）。`updater::tests::release_signatures` 内の独自鍵テスト署名ベクタ（1 つ目の `sig`）を維持（RFC 8032 test 3 の 2 つ目は変更しない）。 |
| | `release/signing-key.pub` | **独自 Ed25519 公開鍵を維持**（本家公開鍵へ戻すと自動アップデート検証が壊れる）。 |
| | `release/publish.sh`<br>`release/fetch-ci-builds.sh` | `oceandepthz/vana-client`、Windows 単体対応（`--windows-only` 等）、OpenSSL 1.1.1k での `python3` フォールバック、`--latest` を維持。 |
| | `README.md` | 独立リポジトリ説明と `oceandepthz/vana-client` へのリリースリンクを維持。 |
| **バージョン・依存定義** | `crates/vana-client/Cargo.toml`<br>`Cargo.lock`（`vana-client`） | 本家ベースバージョン据え置き時は現行の `-jp.<N>` を維持。本家ベースバージョンが上がった場合（例: `1.0.17` → `1.0.18`）は **`<本家新バージョン>-jp.1`**（例: `1.0.18-jp.1`）へ更新し、`Cargo.lock` の `[[package]] name = "vana-client"` も必ず同期する（`-jp` 無しの本家バージョンをそのまま残さない）。 |
| | ルート `Cargo.toml` の `[patch.crates-io]` | **本家の参照（`lenonk/gpu-allocator`, `lenonk/cpal`）を維持**。 |
| **MOD / DAT カタログ** | `catalogue/mods.json` | 本家から追加・更新された標準 MOD の URL プレフィックス（`https://raw.githubusercontent.com/lenonk/vana-client/master/crates/vana-client/assets/mods/`）を `oceandepthz/vana-client` へ置換統一する。**URL 置換のみで各 MOD の `mod.toml` バージョンは上げない**（次回同期時の不要コンフリクト防止。理由詳細は `docs/upstream-and-release.md` 参照）。CI の `standard_mods_listed` で整合検証する。 |
| | `catalogue/dats.json` | **本家（`lenonk/vana-client`）の Release URL を維持**（大容量アーカイブを自リポジトリにホストしないため）。 |
| **日本語クライアント独自実装（3-way 統合）** | `crates/vana-client/src/client/{game_ui.rs,mod.rs,modern/theme.rs,servmes.rs,textcmd.rs}`<br>`crates/vana-client/src/config.rs`<br>`crates/vana-client/src/dat/{battle.rs,dialog.rs,msgshift.rs}`<br>`crates/vana-client/src/main.rs`<br>`crates/vana-client/src/render/mtext.rs` | 本家の変更を取り込みつつ、日本語 DAT 言語選択（`game_ui.rs`, `servmes.rs`, `textcmd.rs`, `dat/{battle,dialog,msgshift}.rs`, `client/mod.rs`）・ロビーリージョン（`config.rs` の `client_region()`, `main.rs`, `client/mod.rs`）・`mtext` のシステム CJK フォールバック（`render/mtext.rs` の `CJK_FONTS`, `modern/theme.rs`）を保持する。 |
| **独自バグ修正（3-way 統合）** | `crates/vana-client/src/voice/mod.rs` | チャンネル変更時の即時ビーコン送信と回帰テスト `channel_change_announced_at_once` を保持（本家側で同等の修正が入った場合のみ統合）。 |
| **独自ワークフロー・テンプレート・スキル・手順書** | `.github/workflows/release-windows.yml`<br>`.github/ISSUE_TEMPLATE/*`<br>`.github/PULL_REQUEST_TEMPLATE.md`<br>`.agents/skills/*`<br>`docs/upstream-and-release.md` | 独自運用ファイルを保持する。`.github/workflows/release-builds.yml` は本家更新を優先して取り込む。 |

- 点検・競合解消後に変更ファイルをステージし、マージコミットを確定します（エージェント関与時は自身のエージェント名で `Co-Authored-By` を付与）。

```bash
git commit -m "chore(sync): upstream/master を取り込み (${UPSTREAM_SHA})" \
  -m "Co-Authored-By: <Agent Name> <noreply@example.com>"
```

### 4. ローカル検証（環境制約を踏まえた確認）

AlmaLinux 8.10 等の `libpipewire-0.3` / `clang` 未導入環境では、`scripts/agent/check.sh` の `clippy` / `test` が `libspa-sys` のビルドで失敗します。その場合は勝手にパッケージを導入せず、ローカルでは以下を実行し、`clippy` / `test`（`standard_mods_listed`・`updater::tests::release_signatures`・`--locked` 整合性を含む）は PR の GitHub Actions CI に委ねてください（ビルド依存導入済み環境では `scripts/agent/check.sh` も実行可）。

```bash
cargo fmt --all -- --check
bash -n release/publish.sh release/fetch-ci-builds.sh
git diff --check origin/master...HEAD
git diff --stat origin/master...HEAD
# 独自公開鍵が origin/master と一致していること
test "$(git show origin/master:release/signing-key.pub)" = "$(cat release/signing-key.pub)"
# RELEASE_REPO が oceandepthz/vana-client のままであること
grep -n 'pub const RELEASE_REPO: &str = "oceandepthz/vana-client";' crates/vana-client/src/client/updater.rs
# catalogue/mods.json に本家 URL が残っていないこと（0 件であること）
! grep -n "lenonk/vana-client" catalogue/mods.json
```

### 5. push・PR 作成・GitHub Actions CI 確認

作業ブランチを `origin` へ push し、`.github/PULL_REQUEST_TEMPLATE.md` の構成に沿って PR を作成します。新規クレート追加や依存バージョン更新が `upstream/master` に含まれていた場合は、その一覧も PR 本文へ明記します。

```bash
git push -u origin "${BRANCH_NAME}"

gh pr create \
  -R oceandepthz/vana-client \
  --base master \
  --head "${BRANCH_NAME}" \
  --label upstream-sync \
  --title "chore(sync): upstream/master の最新変更を取り込み (${UPSTREAM_SHA})" \
  --body "## 概要
本家 \`upstream\` (\`lenonk/vana-client\`) の \`master\` ブランチにおける最新変更（\`${UPSTREAM_SHA}\` まで）を取り込みます。

## 関連 Issue
- なし（本家追従）

## 変更種別
- [x] 本家同期（\`upstream-sync\`）

## 取り込み内容・競合解消
- （\`git log --oneline origin/master..upstream/master\` の要約と、競合解消・独自維持したファイル、新規クレート・依存更新の有無を記載）
- 今後の upstream 追従時に共通祖先（\`merge-base\`）を正しく前進させるため、Merge commit（\`--merge\`）でマージします。

## 検証・テスト結果
- ローカル確認: \`cargo fmt --all -- --check\` / \`bash -n\` / \`git diff --check\` / \`release/signing-key.pub\`・\`RELEASE_REPO\`・\`catalogue/mods.json\` 保全確認
- GitHub Actions CI（\`rustfmt\` / \`CI\` の \`ubuntu-24.04\`・\`windows-latest\`・\`engine\`）で \`clippy\`・\`test\`（\`standard_mods_listed\`・\`updater::tests::release_signatures\`・\`--locked\` 整合性を含む）を検証
- 未テスト環境: macOS

## 補足・注意点
- エージェントが同期作業に関与しています（マージコミットに \`Co-Authored-By\` を付与）。"
```

- PR 作成後、GitHub Actions の全チェック完了を監視・確認します。

```bash
gh run list -R oceandepthz/vana-client --branch "${BRANCH_NAME}" --json databaseId,workflowName,status,conclusion
gh run watch <RUN_ID> -R oceandepthz/vana-client --exit-status
gh pr checks <PR_NUMBER> -R oceandepthz/vana-client
```

### 6. ユーザー承認後の Merge commit マージと `merge-base` 検証

**必須の停止ゲート:** `docs/agents/pull-requests.md` により、エージェントはメンテナの明示的な OK なしに PR を自動マージしません。「そのまま自動マージして」などの事前指示があっても、**PR 作成と CI 検証完了後（または CI 失敗・大規模破壊的変更発生時）は必ず停止**し、PR URL・取り込みコミット要約・競合解消内容・依存更新の有無・CI 結果を報告してユーザー承認（または手動 Merge commit マージ）を求めてください。

ユーザー承認後にエージェントがマージする場合（およびユーザーが手動マージする場合）は、**必ず Merge commit（`--merge`）**を使用します（`--squash` / `--rebase` を求められても、`merge-base` が前進せず次回以降に再競合する理由を説明して `--merge` を採用してください）。ブランチ参照を残す既存運用のため `--delete-branch` は付けません。

```bash
gh pr merge <PR_NUMBER> -R oceandepthz/vana-client --merge
git checkout master
git fetch --prune origin
git merge --ff-only origin/master
test "$(git merge-base master upstream/master)" = "$(git rev-parse upstream/master)"
```

マージ・検証完了後、必要に応じて「Windows 版の新しいリリースを作成する場合は `releasing-windows-client` スキルを使用できます（`-jp.<連番>` 形式）」と案内して完了します。

## 避けるべきミス

| やりがちな誤り | 起きる問題 | 正しい対処 |
| :--- | :--- | :--- |
| `--squash` / `--rebase` や `git rebase upstream/master` を使う | `merge-base` が前進せず、次回取り込み時に過去変更が再競合する | 作業ブランチは `--no-ff --no-commit`、PR は `gh pr merge --merge` を使う |
| `master` へ直接マージ・push する、または承認前に PR を自動マージする | 規約違反・意図しない競合解消の混入リスクがある | `chore/sync-upstream-<YYYYMMDD>` ブランチから PR を出し、CI 通過後にユーザー承認を待つ |
| `release/signing-key.pub`・`updater.rs` の独自署名ベクタ・`RELEASE_REPO` を本家側で上書きする | 自動アップデート検証・参照先が壊れる | 独自公開鍵・署名ベクタ・`oceandepthz/vana-client` を維持する |
| `catalogue/mods.json` の本家 URL を置換し忘れる、または URL 置換で MOD の `version` を上げる | 参照先不整合、または次回同期時の不要コンフリクトが多発する | URL プレフィックスのみ置換し、MOD バージョンは維持する |
| `catalogue/dats.json` や `[patch.crates-io]` の本家参照を `oceandepthz` に書き換える | 大容量 DAT やパッチ済み依存クレートが取得できなくなる | 本家（`lenonk/...`）参照を維持する |
| `Cargo.toml` に `-jp` 無しの本家バージョンをそのまま残す、または `Cargo.lock` の更新を忘れる | バージョン規則違反や CI の `--locked` 失敗につながる | ベース更新時は `<本家新バージョン>-jp.1` にし、`Cargo.lock` も同期する |
| ローカルの依存未導入環境で `clippy` / `test` を無理に回して詰まる | `libspa-sys` ビルド失敗で止まる | ローカルは `fmt` / `bash -n` / diff 検査を行い、`clippy` / `test` は CI に委ねる |
| 差分 0 件のまま作業ブランチや空 PR を作る | 無意味な履歴や空 PR が増える | `master..upstream/master` が 0 件なら即報告して終了する |
| `upstream` リモートへ push する | 本家リポジトリへの誤操作になる | `upstream` は fetch 専用とする |
