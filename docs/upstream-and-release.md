# 本家追従（upstream 同期）と独自リリース運用

このリポジトリ（`oceandepthz/vana-client`）は、本家 [lenonk/vana-client](https://github.com/lenonk/vana-client) をベースにした独立した Public リポジトリです。Issue・Projects・PR はこのリポジトリ上で独立して管理し、本家の更新は `upstream` リモートから取り込みます。

## 1. リモート構成

| リモート名 | URL | 用途 |
|---|---|---|
| `origin` | `https://github.com/oceandepthz/vana-client` | 自リポジトリ（push / PR 先） |
| `upstream` | `https://github.com/lenonk/vana-client.git` | 本家リポジトリ（fetch 専用） |

新しくクローンした環境では、次のコマンドで `upstream` を追加してください。

```bash
git remote add upstream https://github.com/lenonk/vana-client.git
git fetch upstream
```

誤操作防止のため、ローカルの `upstream` には push しない運用を徹底します。

## 2. 本家（`upstream/master`）の更新を取り込む手順

本家の更新を取り込む際は、`master` に直接マージせず、同期用トピックブランチを作成します。

```bash
git checkout master
git pull origin master
git fetch upstream
git checkout -b chore/sync-upstream-$(date +%Y%m%d) master
git merge upstream/master
```

### コンフリクト解消ルール

本家と独自変更が衝突した場合は、次の基準で解消します。

| ファイル・箇所 | 解消方針 |
|---|---|
| `crates/vana-client/src/client/updater.rs` の `RELEASE_REPO` | **`oceandepthz/vana-client` を維持**（`notes.rs` と `catalogue.rs` の参照先も連動する） |
| `release/publish.sh`・`release/fetch-ci-builds.sh` | **`oceandepthz/vana-client` を維持** |
| `README.md` のリリースリンク・独立リポジトリ説明 | **`oceandepthz/vana-client` を維持** |
| `catalogue/mods.json` | マージ後、追加・更新された標準 MOD の URL プレフィックス（`https://raw.githubusercontent.com/lenonk/vana-client/master/crates/vana-client/assets/mods/`）を `oceandepthz/vana-client` へ置換・統一し、`cargo test -p vana-client standard_mods_listed` で整合性を検証する |
| `catalogue/dats.json` | **本家（`lenonk/vana-client`）の Release URL を維持**（`hd-pack-2` / `material-pack-2` は大容量アーカイブのため、自リポジトリにホストしない限り本家を参照する） |
| `Cargo.toml` の `[patch.crates-io]` | **本家の参照（`lenonk/gpu-allocator`, `lenonk/cpal`）を維持** |
| `release/signing-key.pub` | 独自署名鍵を導入済みの場合は**独自公開鍵を維持**する |

### 検証と取り込み

解消後、CI と同じチェックを実行して PR 経由で `master` にマージします。

```bash
scripts/agent/check.sh
git push -u origin HEAD
```

> [!NOTE]
> `catalogue/mods.json` の整合テスト（`standard_mods_listed`）は、`VANA_WRITE_CATALOGUE=1` の書き出し処理より前に「`files`（URL を含む）が変わったのに `mod.toml` の `version` が変わっていない MOD」を検知して失敗します。URL プレフィックスの差し替えだけで全 MOD のバージョンを上げると次回以降の同期で不要なコンフリクトが多発するため、バージョン番号は維持し URL 文字列のみ置換してください。

## 3. 独自リリースを実施する前の準備（署名鍵のセットアップ）

> [!WARNING]
> 現時点では `release/signing-key.pub` は**本家の Ed25519 公開鍵のまま**になっています。このまま `release/publish.sh` を実行しても、対応する秘密鍵がないため署名・リリースできません。独自バイナリの配布を始める前に、必ず独自鍵ペアへ差し替えてください。

### 手順

1. **Ed25519 鍵ペアを生成する**（秘密鍵はリポジトリ外に保管し、絶対にコミットしない）

   ```bash
   mkdir -p ~/.config/vana-client-release
   openssl genpkey -algorithm ED25519 -out ~/.config/vana-client-release/signing.pem
   chmod 600 ~/.config/vana-client-release/signing.pem
   ```

2. **公開鍵（32 バイト hex）を `release/signing-key.pub` へ書き出す**

   ```bash
   (openssl pkey -in ~/.config/vana-client-release/signing.pem -pubout -outform DER \
     | tail -c 32 | od -An -tx1 | tr -d ' \n'; echo) > release/signing-key.pub
   ```

3. **`crates/vana-client/src/client/updater.rs` のテスト署名ベクタを更新する**

   `updater::tests::release_signatures` は、`release/signing-key.pub` と固定メッセージに対する Ed25519 署名を検証しています。新秘密鍵で同じ固定メッセージに署名し、得られた hex 文字列をテスト内の `sig` へ差し替えてください。

   ```bash
   printf 'vana-client release\nv0.0.0-test\nvana-client-linux-x86_64\n%s\n' \
     "$(printf 'binary' | sha256sum | cut -d' ' -f1)" > /tmp/vana-test-msg.txt
   openssl pkeyutl -sign -rawin -inkey ~/.config/vana-client-release/signing.pem \
     -in /tmp/vana-test-msg.txt | od -An -tx1 | tr -d ' \n'
   echo
   rm -f /tmp/vana-test-msg.txt
   ```

   差し替え後、次のテストが通ることを確認します。

   ```bash
   cargo test -p vana-client updater::tests::release_signatures
   ```

4. **リリースを実行する**

   ```bash
   # バージョン更新コミットを master へ push 済みの状態で実行
   release/fetch-ci-builds.sh
   release/build-linux.sh
   release/publish.sh <VERSION> [NOTES_FILE]
   ```

   ※ `release/build-engine.sh` の成果物（ニューラルレンダリングエンジン）も含める場合は、`publish.sh` 実行前にビルドしてください。

## 4. 推奨 GitHub Labels

Issue / PR テンプレートと揃えるための推奨ラベルです。`gh auth login` 済みの環境で次のコマンドを実行すると一括登録できます。

```bash
REPO=oceandepthz/vana-client
gh label create bug             -R "$REPO" --color d73a4a --description "不具合・バグ報告" --force
gh label create enhancement     -R "$REPO" --color a2eeef --description "新機能・改善提案" --force
gh label create task            -R "$REPO" --color 0075ca --description "開発タスク・調査メモ" --force
gh label create japanese-client -R "$REPO" --color 7057ff --description "日本語クライアント対応" --force
gh label create upstream-sync   -R "$REPO" --color fbca04 --description "本家 upstream からの同期" --force
gh label create release         -R "$REPO" --color 0e8a16 --description "リリース・配布・署名関連" --force
```
