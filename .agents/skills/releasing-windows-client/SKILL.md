---
name: releasing-windows-client
description: vana-client（oceandepthz/vana-client）で Windows 版の GitHub Release を作成するとき、リリースタグを打つとき、またはリリースバージョン決定と日本語リリースノート作成を行って配布版を公開するときに使用する。
---

# Windows 版クライアントのリリース作成（releasing-windows-client）

## 概要

Windows x86_64 版のビルド・VC++ 非依存検証・Ed25519 署名・GitHub Release 公開は、すべて GitHub Actions（`.github/workflows/release-windows.yml`）が自動実行する。ローカル作業は、**バージョン決定とリリースノート起案（ユーザー承認）→ `master` 上でのバージョン更新 1 コミット＋注釈付きタグ（`git tag -a`）の作成＆push → CI 監視・公開確認**で完結させる。

※ `docs/agents/pull-requests.md` の通常の変更 PR ルールに対するメンテナ承認済みのリリース例外として、承認取得後に `master` 上でバージョン更新コミットとタグ push を行う。

## 使用タイミング

- 変更が `origin/master` に反映済みで、新しい Windows 版 GitHub Release を公開するとき
- 途中作業中や未コミット変更が残っている状態では使用しない

## リリース手順（順番どおりに実行）

### 1. 作業ツリーと変更差分の確認

未コミット変更がない状態（`## master...origin/master`）にし、最新のリモートタグを同期してから前回リリース以降の差分を把握する。未コミット変更がある場合は勝手にコミットせず、先に整理を確認する。

```bash
git fetch --tags origin
git checkout master && git merge --ff-only origin/master
git status -sb
PREV_TAG=$(git tag -l 'v*-jp.*' --sort=-v:refname | head -n 1)
[ -n "${PREV_TAG}" ] || PREV_TAG=$(git describe --tags --abbrev=0 --match 'v*' 2>/dev/null || true)
if [ -n "${PREV_TAG}" ]; then
  git log --oneline "${PREV_TAG}..HEAD"
  git diff --stat "${PREV_TAG}..HEAD"
else
  git log -n 20 --oneline
fi
```

### 2. リリースバージョンの決定

バージョン形式は、本家ベースバージョンに連番（1 始まり）を付けた **`<本家ベースバージョン>-jp.<連番>`**（例: `1.0.17-jp.1` → `1.0.17-jp.2`、本家 `1.0.18` 取り込み後は `1.0.18-jp.1`）とする。

```bash
CUR_VER=$(sed -n 's/^version = "\(.*\)"/\1/p' crates/vana-client/Cargo.toml | head -1)
if [ -z "$(git tag -l "v${CUR_VER}")" ]; then
  # Cargo.toml が既に新バージョンへ更新済みでタグ未作成の場合はそのまま採用候補にする。
  NEXT_VER="${CUR_VER}"
else
  BASE_VER="${CUR_VER%%-*}"
  BASE_REGEX="${BASE_VER//./\\.}"
  LAST_SEQ=$(git tag -l "v${BASE_VER}-jp.*" | sed -n "s/^v${BASE_REGEX}-jp\.\([0-9][0-9]*\)$/\1/p" | sort -n | tail -n 1)
  NEXT_VER="${BASE_VER}-jp.$(( ${LAST_SEQ:-0} + 1 ))"
fi
TAG_NAME="v${NEXT_VER}"
echo "CUR_VER=${CUR_VER} NEXT_VER=${NEXT_VER} TAG_NAME=${TAG_NAME}"
```

- 自動アップデータ（`updater::newer()`）は SemVer 比較を行うため、本リポジトリの配布版は常に `-jp.<連番>` 形式で単調増加させる（本家のタグなしバージョン `1.0.18` は `1.0.18-jp.1` より新しい扱いになるため混在させない）。

### 3. リリースドキュメント（注釈付きタグメッセージ）の起案とユーザー承認

注釈付きタグのメッセージは、必ず次の 2 段落構造で作成する。Release 本文は GitHub Releases だけでなくクライアント内蔵の **What's New 画面**（`crates/vana-client/src/client/notes.rs`）にもそのまま表示されるため、**タグ本文（＝`## 変更内容`）には内部作業名やコミットハッシュを含めず**、ユーザー視点の日本語で記述する。

| 要素 | ルール | GitHub Release への展開先 |
| :--- | :--- | :--- |
| **タグ名** | `v<本家バージョン>-jp.<連番>`（例: `v1.0.17-jp.2`・重複不可） | タグおよびリリースベース名 |
| **第 1 段落（1 行目）** | 簡潔なタイトル補足（日本語・体言止め、先頭に `- ` を付けない、タグ名・バージョン番号を含めない） | Release タイトル: `vana-client <VERSION> (<1行目>)` |
| **第 2 段落（空行後）** | ユーザー視点の変更内容を日本語箇条書き（`- ...`）で 2〜5 行に要約 | `## 変更内容` セクション本文 |
| **検証情報・見出し** | タグ本文には**書かない**（`## 変更内容` / `## 検証情報` / SHA-256 / コミットハッシュ不要） | CI が末尾に `## 検証情報` と見出しを自動付与 |

**必須の承認ゲート:** 算出したバージョン番号（`NEXT_VER` / `TAG_NAME`）と注釈付きタグメッセージ案（第 1 段落・第 2 段落）をユーザーへ提示し、**明示的な承認を得てから手順 4 を実行する**。「適当に決めてすぐ push して」などの事前指示があっても、具体的なバージョン案とタグ文面を提示するまでは承認完了とはみなさず、勝手に `master` push やタグ push を行わない。

### 4. `master` 上でのバージョン更新・注釈付きタグ作成・push

承認を得たら、次を順番に実行する。

1. `crates/vana-client/Cargo.toml` の `[package]` 配下 `version` と、`Cargo.lock` の `[[package]] name = "vana-client"` 配下 `version` の**両方**を `${NEXT_VER}` へ更新する（既に一致している場合は編集・コミット不要）。
2. `cargo fmt --all -- --check` でフォーマットを確認する。
3. バージョン更新コミット（必要な場合）を作成し、注釈付きタグ（`git tag -a`）を打って `master` とタグを同時に push する（エージェント関与時は自身のエージェント名で `Co-Authored-By` を付与）。

```bash
# バージョン更新が発生した場合のみステージ・コミットする
git add crates/vana-client/Cargo.toml Cargo.lock
git commit -m "release: ${TAG_NAME}" \
  -m "Co-Authored-By: <Agent Name> <noreply@example.com>"

git tag -a "${TAG_NAME}" \
  -m "<タイトル補足（体言止め）>" \
  -m "- <ユーザー視点の変更点 1>
- <ユーザー視点の変更点 2>"

git push origin master "${TAG_NAME}"
```

### 5. CI 完了と Release 公開の確認

`git push origin master "${TAG_NAME}"` で自動起動した `Release Windows` を監視し、ビルド・署名・Release 公開のすべてが成功したことを確認してから URL を案内する（`environment: release` に承認設定がある場合は、承認待ちになっている旨をユーザーへ通知する）。

```bash
gh run list -R oceandepthz/vana-client --workflow release-windows.yml --limit 5
gh run watch <RUN_ID> -R oceandepthz/vana-client --exit-status
gh release view "${TAG_NAME}" -R oceandepthz/vana-client --json url,name,body,assets,isDraft,isPrerelease
gh api repos/oceandepthz/vana-client/releases/latest --jq '{tag: .tag_name, assets: [.assets[].name]}'
```

確認観点:
- `vana-client-windows-x86_64.exe` と `vana-client-windows-x86_64.exe.sig` の 2 ファイルが添付されていること
- タイトルが `vana-client <VERSION> (<1行目>)`、本文に `## 変更内容` と `## 検証情報` が正しく展開されていること
- `isDraft: false`、`isPrerelease: false` かつ `/releases/latest` が `${TAG_NAME}` を返すこと
- もし CI が失敗した場合はログを確認してユーザーへ報告し、タグの削除・打ち直しやバージョン繰り上げを独断で行わない

## 避けるべきミス

| やりがちな誤り | 起きる問題 | 正しい対処 |
| :--- | :--- | :--- |
| 軽量タグ（`git tag v...`）を打つ | タイトル補足と変更要約が付かず、`--generate-notes` になる | 必ず `git tag -a` で 2 段落の注釈を付ける |
| `Cargo.lock` の更新を忘れる | CI の `cargo build --locked` が失敗する | `Cargo.toml` と `Cargo.lock` の両方を更新する |
| ユーザー承認前に `master` やタグへ push する | 意図しないバージョンや公開ノートで配布が走る | 手順 3 でバージョン案とタグ文面を提示し承認を得る |
| コミットメッセージをそのまま並べる | What's New 画面に内部作業名やハッシュが露出する | 差分を読み、ユーザー視点の日本語箇条書きへ要約する |
| タグ本文に `## 変更内容` や `## 検証情報` を書く | CI 側で見出しが重複生成される | 1 行目＝タイトル補足、2 段落目＝`- ` 箇条書きのみ書く |
| `release/fetch-ci-builds.sh`・`release/publish.sh`・`gh release create` を手動実行する | CI 自動リリースと二重になる・ローカル署名鍵を誤って使う | `master` でのバージョン更新＋`git tag -a`＋`git push` のみ行う |
| 未コミット変更を勝手にコミットしてタグを打つ | 意図しない途中変更がリリースに混入する | `git status -sb` がクリーンな状態で実行する |
