#!/usr/bin/env bash
# target/assets/ に配置された各プラットフォーム向けバイナリ（Windows 単体でも可）と、
# 存在すればニューラルレンダリングエンジンを Ed25519 で署名し、oceandepthz/vana-client の
# GitHub Release vVERSION を作成して公開する。
# VERSION は crates/vana-client/Cargo.toml の version と一致させる必要がある。
# 秘密鍵: VANA_SIGNING_KEY または ~/.config/vana-client-release/signing.pem（リポジトリには含めない）。
#   release/publish.sh 1.0.17-jp.1 [notes file]
set -euo pipefail
cd "$(dirname "$0")/.."

version="${1:?usage: release/publish.sh VERSION [NOTES]}"
crate=$(sed -n 's/^version = "\(.*\)"/\1/p' crates/vana-client/Cargo.toml | head -1)
[ "$crate" = "$version" ] || { echo "Cargo.toml says $crate, not $version" >&2; exit 1; }

# クライアント本体は存在するプラットフォームのものだけ収集する（Windows 単体リリース対応）。
assets=()
for a in \
    target/assets/vana-client-windows-x86_64.exe \
    target/assets/vana-client-linux-x86_64 \
    target/assets/vana-client-linux-aarch64 \
    target/assets/vana-client-macos-aarch64 \
    target/assets/vana-client-macos-x86_64; do
    if [ -f "$a" ]; then assets+=("$a"); else echo "note: no $a; left out" >&2; fi
done
[ ${#assets[@]} -gt 0 ] || { echo "no client binaries found in target/assets/" >&2; exit 1; }

# ニューラルレンダリングエンジン（存在する場合のみ同梱する）。
engine=target/assets/vana-client-nr-engine-linux-x86_64.so
if [ -f "$engine" ]; then assets+=("$engine"); else echo "note: no $engine (release/build-engine.sh); left out" >&2; fi

key="${VANA_SIGNING_KEY:-$HOME/.config/vana-client-release/signing.pem}"
[ -f "$key" ] || { echo "no signing key at $key" >&2; exit 1; }
pub=$(tr -d '[:space:]' < release/signing-key.pub)
[ "$(openssl pkey -in "$key" -pubout -outform DER | tail -c 32 | od -An -tx1 | tr -d ' \n')" = "$pub" ] \
    || { echo "$key is not the key of release/signing-key.pub" >&2; exit 1; }

# Ed25519 署名関数。
# OpenSSL 1.1.1k（AlmaLinux 8 等）では pkeyutl の -rawin が使えないため、その場合は python3 (cryptography) へフォールバックする。
sign_ed25519() {
    local priv_key="$1"
    local in_file="$2"
    local out_file="$3"
    if openssl pkeyutl -help 2>&1 | grep -q -- "-rawin"; then
        openssl pkeyutl -sign -rawin -inkey "$priv_key" -in "$in_file" -out "$out_file"
    else
        python3 - "$priv_key" "$in_file" "$out_file" <<'PY'
import sys
from cryptography.hazmat.primitives import serialization

priv_path, in_path, out_path = sys.argv[1:4]
with open(priv_path, "rb") as f:
    key = serialization.load_pem_private_key(f.read(), password=None)
with open(in_path, "rb") as f:
    data = f.read()
sig = key.sign(data)
# 書き出し前に公開鍵で自己検証する。
key.public_key().verify(sig, data)
with open(out_path, "wb") as f:
    f.write(sig)
PY
    fi
}

sigs=()
for a in "${assets[@]}"; do
    # 公開鍵を埋め込んでいないバイナリは次回以降の自動アップデートができないため拒否する（エンジンは対象外）。
    [ "$a" = "$engine" ] || grep -a -q "$pub" "$a" || { echo "$a was not built with release/signing-key.pub" >&2; exit 1; }
    # アップデータの User-Agent（エンジンは vana_nr_version）でバージョン一致を確認する。
    grep -a -q "vana-client/$version" "$a" || { echo "$a is not version $version" >&2; exit 1; }
    # クライアント側の検証対象（updater::signed_text）: タグ名・アセット名・SHA-256。
    text="$a.text"
    printf 'vana-client release\nv%s\n%s\n%s\n' "$version" "$(basename "$a")" "$(sha256sum "$a" | cut -d' ' -f1)" > "$text"
    sign_ed25519 "$key" "$text" "$a.sig"
    rm -f "$text"
    sigs+=("$a.sig")
done

notes=(--generate-notes)
[ -n "${2:-}" ] && notes=(--notes-file "$2")
git tag "v$version"
git push origin "v$version"
# ハイフン付きバージョン（例: v1.0.17-jp.1）でも自動アップデータが参照する /releases/latest に登録されるよう --latest を明示する。
gh release create "v$version" -R oceandepthz/vana-client --latest --title "vana-client $version" "${notes[@]}" "${assets[@]}" "${sigs[@]}"
