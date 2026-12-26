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

取り込み手順はプロジェクトスキル [`.agents/skills/syncing-upstream/SKILL.md`](../.agents/skills/syncing-upstream/SKILL.md) にまとめています。

本家の更新を取り込む際は、`master` に直接マージせず、同期用トピックブランチを作成します。今後の追従時に共通祖先（`merge-base`）を正しく前進させるため、作業ブランチへの **`git merge --no-ff upstream/master`** と PR の **Merge commit（`--merge`）** を徹底します（`git rebase`・`--squash`・`--rebase` 禁止）。

```bash
git checkout master
git pull origin master
git fetch upstream
git checkout -b chore/sync-upstream-$(date -u +%Y%m%d) master
git merge --no-ff upstream/master
```

### コンフリクト解消ルール

本家と独自変更が衝突した場合は、次の基準で解消します。

| ファイル・箇所 | 解消方針 |
|---|---|
| `crates/vana-client/src/client/updater.rs` の `RELEASE_REPO`・テスト署名ベクタ | **`oceandepthz/vana-client`**（`notes.rs` / `catalogue.rs` 連動）および独自鍵のテスト署名ベクタ（1 つ目の `sig`）を維持（RFC 8032 test 3 側は変更しない） |
| `crates/vana-client/Cargo.toml`・`Cargo.lock`（`vana-client`） | ベース据え置き時は現行 `-jp.<N>` を維持。ベース更新時は **`<本家新バージョン>-jp.1`**（例: `1.0.18-jp.1`）へ更新し `Cargo.lock` も同期 |
| `release/publish.sh`・`release/fetch-ci-builds.sh` | **`oceandepthz/vana-client`**、Windows 単体対応、`python3` フォールバック、`--latest` を維持 |
| `README.md` のリリースリンク・独立リポジトリ説明 | **`oceandepthz/vana-client` を維持** |
| `catalogue/mods.json` | マージ後、追加・更新された標準 MOD の URL プレフィックス（`https://raw.githubusercontent.com/lenonk/vana-client/master/crates/vana-client/assets/mods/`）を `oceandepthz/vana-client` へ置換・統一し、`cargo test -p vana-client standard_mods_listed` で整合性を検証する |
| `catalogue/dats.json` | **本家（`lenonk/vana-client`）の Release URL を維持**（`hd-pack-2` / `material-pack-2` は大容量アーカイブのため、自リポジトリにホストしない限り本家を参照する） |
| `Cargo.toml` の `[patch.crates-io]` | **本家の参照（`lenonk/gpu-allocator`, `lenonk/cpal`）を維持** |
| `release/signing-key.pub` | 独自署名鍵を導入済みの場合は**独自公開鍵を維持**する |
| 日本語クライアント独自実装・`voice/mod.rs` | 3-way マージで本家変更を取り込みつつ、日本語 DAT 言語選択・ロビーリージョン・`mtext` CJK フォールバック・チャンネル変更時即時ビーコン送信を保持 |

### 検証と取り込み

解消後、CI と同じチェックを実行して PR 経由で `master` にマージします。

```bash
scripts/agent/check.sh
git push -u origin HEAD
```

> [!NOTE]
> `catalogue/mods.json` の整合テスト（`standard_mods_listed`）は、`VANA_WRITE_CATALOGUE=1` の書き出し処理より前に「`files`（URL を含む）が変わったのに `mod.toml` の `version` が変わっていない MOD」を検知して失敗します。URL プレフィックスの差し替えだけで全 MOD のバージョンを上げると次回以降の同期で不要なコンフリクトが多発するため、バージョン番号は維持し URL 文字列のみ置換してください。

## 3. 独自リリース運用（署名鍵・Windows 単体リリース）

> [!NOTE]
> `release/signing-key.pub` は**独自 Ed25519 公開鍵へ移行済み**です。対応する秘密鍵はリポジトリ外の `~/.config/vana-client-release/signing.pem`（パーミッション `600`）で保管し、絶対にコミットしないでください（紛失すると既存クライアントの自動アップデートができなくなるため、安全な場所へのバックアップを推奨します）。また、CI 自動リリース用に GitHub Repository Secret `RELEASE_SIGNING_KEY` にも同じ秘密鍵を登録済みです。

### タグ push による Windows 版自動リリース（推奨）

リリース手順はプロジェクトスキル [`.agents/skills/releasing-windows-client/SKILL.md`](../.agents/skills/releasing-windows-client/SKILL.md) にまとめています。

`master` 上で `crates/vana-client/Cargo.toml` と `Cargo.lock` のバージョン（規則: `<本家ベースバージョン>-jp.<連番>`、例: `1.0.17-jp.2`）を更新してコミットし、2 段落構造の注釈付きタグ（`git tag -a`）を push するだけで `.github/workflows/release-windows.yml` が自動実行されます。

```bash
git checkout master
git pull origin master
# Cargo.toml / Cargo.lock の version を更新してコミット
git tag -a v<VERSION> \
  -m "日本語タイトル補足" \
  -m "- ユーザー視点の変更点 1
- ユーザー視点の変更点 2"
git push origin master v<VERSION>
```

- **リリースノート自動展開**: 注釈付きタグの 1 行目をタイトル補足（`vana-client <VERSION> (<1行目>)`）、2 段落目以降を `## 変更内容` へ展開し、`## 検証情報`（ビルド種別・対象コミット・SHA-256）を自動付与します（軽量タグなど注釈本文が無い場合は `--generate-notes` へフォールバック）。
- **ジョブ構成**: 秘密鍵・書き込み権限を持たない `build-windows`（`windows-latest`）でビルド・VC++ 非依存検証を行い、成功後に `publish`（`ubuntu-24.04` / `environment: release`）が `RELEASE_SIGNING_KEY` で Ed25519 署名・自己検証し、`--latest` 付きで GitHub Release を公開します。
- `pull_request` トリガーには紐付けていないため、PR から秘密鍵へアクセスされる経路はありません。承認フローを入れたい場合は GitHub の `Settings > Environments > release` で Required reviewers やタグ制限を追加できます。
- **手動実行（動作確認用 `.exe` の単体ビルド）**: GitHub Actions の `Release Windows`（`.github/workflows/release-windows.yml`）は `workflow_dispatch` にも対応しており、任意ブランチを指定して手動実行すると `build-windows` のみが走り、`vana-client-windows-x86_64.exe` が Artifact として出力されます（タグ検証・署名・Release 公開はスキップされます）。
- 手元の `~/.config/vana-client-release/signing.pem` のバックアップは引き続き安全に保管してください。

### 手動（ローカル署名）で Windows 版のみをリリースする場合

1. **バージョン更新コミットを `master` へ反映する**（`crates/vana-client/Cargo.toml` と `Cargo.lock`）。
2. **GitHub Actions から Windows バイナリのみを取得する**

   ```bash
   release/fetch-ci-builds.sh --windows-only
   ```

   `release-builds.yml` の `Windows x86_64` ジョブ完了のみを監視し、他 OS のバイナリや古い成果物を掃除した上で `target/assets/vana-client-windows-x86_64.exe` を配置します。

3. **署名して GitHub Release を公開する**

   ```bash
   release/publish.sh <VERSION> [NOTES_FILE]
   ```

   - `target/assets/` に存在するプラットフォームバイナリのみを署名・添付するため、Windows 単体でもそのまま実行できます。
   - OpenSSL 1.1.1k（AlmaLinux 8 等）のように `openssl pkeyutl -rawin` に非対応な環境では、`release/publish.sh` が自動で `python3`（`cryptography`）へフォールバックして Ed25519 署名・自己検証を行います。
   - `gh release create` に `--latest` を明示するため、`v1.0.17-jp.1` のようなハイフン付きタグでも自動アップデータが参照する `/releases/latest` に登録されます。

### 鍵をローテーションする場合の手順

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

   `updater::tests::release_signatures` は、`release/signing-key.pub` と固定メッセージに対する Ed25519 署名を検証しています。新秘密鍵で同じ固定メッセージに署名し、得られた hex 文字列をテスト内の `sig` へ差し替えてください（RFC 8032 test 3 側の `sig` は変更しない）。

   ```bash
   # OpenSSL 3 / -rawin 対応環境の場合
   printf 'vana-client release\nv0.0.0-test\nvana-client-linux-x86_64\n%s\n' \
     "$(printf 'binary' | sha256sum | cut -d' ' -f1)" > /tmp/vana-test-msg.txt
   openssl pkeyutl -sign -rawin -inkey ~/.config/vana-client-release/signing.pem \
     -in /tmp/vana-test-msg.txt | od -An -tx1 | tr -d ' \n'
   echo
   rm -f /tmp/vana-test-msg.txt
   ```

   ```bash
   # OpenSSL 1.1.1k（AlmaLinux 8 等）の場合
   python3 - <<'PY'
   import hashlib
   import os
   from cryptography.hazmat.primitives import serialization
   key_path = os.path.expanduser("~/.config/vana-client-release/signing.pem")
   with open(key_path, "rb") as f:
       key = serialization.load_pem_private_key(f.read(), password=None)
   digest = hashlib.sha256(b"binary").hexdigest()
   msg = f"vana-client release\nv0.0.0-test\nvana-client-linux-x86_64\n{digest}\n".encode()
   sig = key.sign(msg)
   key.public_key().verify(sig, msg)
   print(sig.hex())
   PY
   ```

   差し替え後、次のテストが通ることを確認します。

   ```bash
   cargo test -p vana-client updater::tests::release_signatures
   ```

4. **全プラットフォームをまとめてリリースする場合**

   ```bash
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
