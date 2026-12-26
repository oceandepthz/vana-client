//! 管理・カスタマイズ・独自ダイアログ・設定細部の日本語訳とフォーマット関数。

use crate::dat::items::Lang;

// ===== Mod 管理 =====

fn mod_fill_in_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja { format!("{label} を入力してください。") } else { format!("Fill in {label}.") }
}

/// Mod コマンドフォームの未入力エラー。
pub fn mod_fill_in(label: &str) -> String {
    mod_fill_in_for(crate::dat::lang::client(), label)
}

fn mod_update_all_for(lang: Lang, n: usize) -> String {
    if lang == Lang::Ja { format!("すべて更新 ({n})") } else { format!("Update All ({n})") }
}

/// Mod 一覧下部の「すべて更新」ボタンラベル。
pub fn mod_update_all(n: usize) -> String {
    mod_update_all_for(crate::dat::lang::client(), n)
}

fn mod_updating_pct_for(lang: Lang, pct: u32) -> String {
    if lang == Lang::Ja { format!("更新中: {pct}%") } else { format!("updating: {pct}%") }
}

/// Mod 更新進捗表示。
pub fn mod_updating_pct(pct: u32) -> String {
    mod_updating_pct_for(crate::dat::lang::client(), pct)
}

fn mod_version_out_for(lang: Lang, v: &str) -> String {
    if lang == Lang::Ja { format!("{v} が公開中") } else { format!("{v} is out") }
}

/// Mod の新バージョン通知。
pub fn mod_version_out(v: &str) -> String {
    mod_version_out_for(crate::dat::lang::client(), v)
}

fn mod_uninstall_confirm_for(lang: Lang, name: &str) -> String {
    if lang == Lang::Ja {
        format!("{name} をアンインストールしますか？mods フォルダ内のフォルダが削除されます。")
    } else {
        format!("Uninstall {name}? Its folder in the mods folder is deleted.")
    }
}

/// Mod / DAT パックのアンインストール確認文。
pub fn mod_uninstall_confirm(name: &str) -> String {
    mod_uninstall_confirm_for(crate::dat::lang::client(), name)
}

fn mod_field_optional_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja { format!("{label}（任意）") } else { format!("{label} (optional)") }
}

/// 任意入力フィールドの見出し。
pub fn mod_field_optional(label: &str) -> String {
    mod_field_optional_for(crate::dat::lang::client(), label)
}

fn mod_other_owner_for(lang: Lang, cmd: &str, owner: &str) -> String {
    if lang == Lang::Ja {
        format!("//{cmd} は先に読み込まれた {owner} のコマンドとして実行されるため、ここでは実行できません。")
    } else {
        format!("//{cmd} runs {owner}'s command ({owner} was loaded first): Run is off here.")
    }
}

/// 別 Mod が同名コマンドを先に登録している場合の警告。
pub fn mod_other_owner(cmd: &str, owner: &str) -> String {
    mod_other_owner_for(crate::dat::lang::client(), cmd, owner)
}

fn mod_installing_pct_for(lang: Lang, slug: &str, pct: u32) -> String {
    if lang == Lang::Ja { format!("{slug} を導入中: {pct}%") } else { format!("Installing {slug}: {pct}%") }
}

/// Mod / DAT パックの導入進捗表示。
pub fn mod_installing_pct(slug: &str, pct: u32) -> String {
    mod_installing_pct_for(crate::dat::lang::client(), slug, pct)
}

fn mod_last_install_failed_for(lang: Lang, e: &str) -> String {
    if lang == Lang::Ja {
        format!("前回の導入に失敗しました: {e}")
    } else {
        format!("The last install failed: {e}")
    }
}

/// 直近の導入失敗メッセージ。
pub fn mod_last_install_failed(e: &str) -> String {
    mod_last_install_failed_for(crate::dat::lang::client(), e)
}

fn mod_server_list_err_for(lang: Lang, e: &str) -> String {
    if lang == Lang::Ja {
        format!("サーバ Mod 一覧を読み込めませんでした: {e}")
    } else {
        format!("The server mods could not be read: {e}")
    }
}

/// サーバ Mod カタログの読み込み失敗メッセージ。
pub fn mod_server_list_err(e: &str) -> String {
    mod_server_list_err_for(crate::dat::lang::client(), e)
}

fn mod_std_list_err_for(lang: Lang, e: &str) -> String {
    if lang == Lang::Ja {
        format!("標準 Mod 一覧を読み込めませんでした: {e}")
    } else {
        format!("The standard mods could not be read: {e}")
    }
}

/// 標準 Mod カタログの読み込み失敗メッセージ。
pub fn mod_std_list_err(e: &str) -> String {
    mod_std_list_err_for(crate::dat::lang::client(), e)
}

fn mod_server_dat_err_for(lang: Lang, e: &str) -> String {
    if lang == Lang::Ja {
        format!("サーバ DAT カタログを読み込めませんでした: {e}")
    } else {
        format!("The server DAT catalogue could not be read: {e}")
    }
}

/// サーバ DAT カタログの読み込み失敗メッセージ。
pub fn mod_server_dat_err(e: &str) -> String {
    mod_server_dat_err_for(crate::dat::lang::client(), e)
}

fn mod_std_dat_err_for(lang: Lang, e: &str) -> String {
    if lang == Lang::Ja {
        format!("標準 DAT カタログを読み込めませんでした: {e}")
    } else {
        format!("The standard DAT catalogue could not be read: {e}")
    }
}

/// 標準 DAT カタログの読み込み失敗メッセージ。
pub fn mod_std_dat_err(e: &str) -> String {
    mod_std_dat_err_for(crate::dat::lang::client(), e)
}

fn mod_catalogue_err_for(lang: Lang, e: &str) -> String {
    if lang == Lang::Ja {
        format!("カタログを読み込めませんでした: {e}")
    } else {
        format!("The catalogue could not be read: {e}")
    }
}

/// カタログの読み込み失敗メッセージ。
pub fn mod_catalogue_err(e: &str) -> String {
    mod_catalogue_err_for(crate::dat::lang::client(), e)
}

fn mod_header_help_update_for(lang: Lang, v: &str) -> String {
    if lang == Lang::Ja {
        format!(
            "ON で即座に開始、OFF で停止します。アンインストールはフォルダを削除します。更新は GitHub からバージョン {v} を取得し、有効な Mod は自動で再起動します。"
        )
    } else {
        format!(
            "ON starts the mod at once, OFF stops it. Uninstall deletes its folder. Update gets version {v} from GitHub; a mod that is on restarts on it."
        )
    }
}

/// 更新あり時の Mod ヘッダーヘルプ。
pub fn mod_header_help_update(v: &str) -> String {
    mod_header_help_update_for(crate::dat::lang::client(), v)
}

fn mod_available_tab_for(lang: Lang, n: usize) -> String {
    if lang == Lang::Ja { format!("利用可能 ({n})") } else { format!("Available ({n})") }
}

/// DAT パックの利用可能タブ表示。
pub fn mod_available_tab(n: usize) -> String {
    mod_available_tab_for(crate::dat::lang::client(), n)
}

fn mod_form_enter_help_for(lang: Lang, help: &str) -> String {
    if lang == Lang::Ja { format!("{help} Enter: 入力へ。") } else { format!("{help} Enter: fill it in.") }
}

/// コマンドフォーム一覧選択時のヘルプ。
pub fn mod_form_enter_help(help: &str) -> String {
    mod_form_enter_help_for(crate::dat::lang::client(), help)
}

fn mod_offer_lua_help_for(lang: Lang, slug: &str, version: &str, name: &str) -> String {
    if lang == Lang::Ja {
        format!(
            "Lua Mod {slug} {version}（{name}）: 導入すると mods フォルダへコピーして有効化します。次回ログイン時から開始されます。"
        )
    } else {
        format!(
            "Lua mod {slug} {version} in {name}: Install copies it into the mods folder, on. It starts at the next login."
        )
    }
}

/// ダウンロードフォルダ内 Lua Mod アーカイブの説明。
pub fn mod_offer_lua_help(slug: &str, version: &str, name: &str) -> String {
    mod_offer_lua_help_for(crate::dat::lang::client(), slug, version, name)
}

fn mod_offer_dat_help_for(lang: Lang, files: usize, name: &str) -> String {
    if lang == Lang::Ja {
        format!(
            "{files} 個のゲームファイル（{name}）: 導入すると mods フォルダへ展開して先頭で有効化します。再起動後に反映されます。"
        )
    } else {
        format!(
            "{files} game file{} in {name}: Install unpacks them into the mods folder, on and first. Takes effect on restart.",
            if files == 1 { "" } else { "s" }
        )
    }
}

/// ダウンロードフォルダ内 DAT パックアーカイブの説明。
pub fn mod_offer_dat_help(files: usize, name: &str) -> String {
    mod_offer_dat_help_for(crate::dat::lang::client(), files, name)
}

fn mod_offer_catalogue_help_for(
    lang: Lang,
    desc: &str,
    authors: &[String],
    size: &str,
    verb: &str,
    version: &str,
    lua: bool,
) -> String {
    if lang == Lang::Ja {
        let by = if authors.is_empty() { String::new() } else { format!(" 作者: {}。", authors.join(", ")) };
        let sz = if size.is_empty() { String::new() } else { format!(" {size}。") };
        let verb_ja = match verb {
            "Update" => "更新",
            "Replace" => "置き換え",
            _ => "導入",
        };
        let what = if lua {
            "次回ログイン時から開始されます。"
        } else {
            "再起動後に反映されます。"
        };
        format!(
            "{}{by}{sz} {verb_ja} でバージョン {version} を GitHub から mods フォルダへダウンロードします。{what}",
            desc.trim()
        )
        .trim()
        .to_string()
    } else {
        let by = if authors.is_empty() { String::new() } else { format!(" By {}.", authors.join(", ")) };
        let sz = if size.is_empty() { String::new() } else { format!(" {size}.") };
        let what = if lua { "It starts at the next login." } else { "Takes effect on restart." };
        format!("{}{by}{sz} {verb} downloads version {version} from GitHub into the mods folder. {what}", desc.trim())
            .trim()
            .to_string()
    }
}

/// カタログ提供 Mod / DAT パックの説明。
pub fn mod_offer_catalogue_help(
    desc: &str,
    authors: &[String],
    size: &str,
    verb: &str,
    version: &str,
    lua: bool,
) -> String {
    mod_offer_catalogue_help_for(crate::dat::lang::client(), desc, authors, size, verb, version, lua)
}

fn mod_offer_update_all_label_for(lang: Lang, ups: usize) -> String {
    if lang == Lang::Ja { format!("すべて更新 ({ups})") } else { format!("Update all ({ups})") }
}

/// カタログ一括更新行のラベル。
pub fn mod_offer_update_all_label(ups: usize) -> String {
    mod_offer_update_all_label_for(crate::dat::lang::client(), ups)
}

fn mod_offer_update_all_help_for(lang: Lang, lua: bool) -> String {
    if lang == Lang::Ja {
        let what = if lua { "Lua Mod" } else { "DAT パック" };
        let after = if lua {
            "有効な Mod は自動で再起動します。"
        } else {
            "再起動後に反映されます。"
        };
        format!("更新のあるすべての {what} を順にダウンロードします。{after}")
    } else {
        let what = if lua { "Lua mod" } else { "DAT pack" };
        let after = if lua { "A mod that is on restarts on it." } else { "Takes effect on restart." };
        format!("Downloads the newer version of every {what} with one, one after another. {after}")
    }
}

/// カタログ一括更新行の説明。
pub fn mod_offer_update_all_help(lua: bool) -> String {
    mod_offer_update_all_help_for(crate::dat::lang::client(), lua)
}

fn mod_classic_update_help_for(lang: Lang, v: &str) -> String {
    if lang == Lang::Ja {
        format!("更新: GitHub からバージョン {v} をダウンロードします。有効な Mod は自動で再起動します。")
    } else {
        format!("Update downloads version {v} from GitHub. A mod that is on restarts on it.")
    }
}

/// Classic 設定画面の Mod 更新ヘルプ。
pub fn mod_classic_update_help(v: &str) -> String {
    mod_classic_update_help_for(crate::dat::lang::client(), v)
}

fn mod_classic_version_out_for(lang: Lang, v: &str) -> String {
    if lang == Lang::Ja {
        format!("Lua Mod: ON / OFF。バージョン {v} が公開中です（更新で取得）。")
    } else {
        format!("A Lua mod: ON / OFF. Version {v} is out: Update gets it.")
    }
}

/// Classic 設定画面の Mod バージョン通知ヘルプ。
pub fn mod_classic_version_out(v: &str) -> String {
    mod_classic_version_out_for(crate::dat::lang::client(), v)
}

fn mod_classic_dat_pack_help_for(lang: Lang, pos: usize, total: usize) -> String {
    if lang == Lang::Ja {
        format!("DAT パック {pos}/{total}: 上位ほど優先されます。ON / OFF または移動。再起動後に反映されます。")
    } else {
        format!(
            "DAT pack {pos} of {total}: a higher one's textures win. ON / OFF, or Move it. Takes effect on restart."
        )
    }
}

/// Classic 設定画面の DAT パック行ヘルプ。
pub fn mod_classic_dat_pack_help(pos: usize, total: usize) -> String {
    mod_classic_dat_pack_help_for(crate::dat::lang::client(), pos, total)
}

// ===== Extras / 広域スキャン =====

fn timer_left_of_for(lang: Lang, left: &str, total: &str) -> String {
    if lang == Lang::Ja { format!("残り {left} / {total}") } else { format!("{left} left of {total}") }
}

/// タイマー効果ツールチップの残り時間。
pub fn timer_left_of(left: &str, total: &str) -> String {
    timer_left_of_for(crate::dat::lang::client(), left, total)
}

fn widescan_count_for(lang: Lang, shown: usize, filtered_total: Option<usize>) -> String {
    match (lang, filtered_total) {
        (Lang::Ja, Some(all)) => format!("広域スキャン ({shown} / {all})"),
        (Lang::Ja, None) => format!("広域スキャン ({shown})"),
        (Lang::En, Some(all)) => format!("Wide Scan ({shown} of {all})"),
        (Lang::En, None) => format!("Wide Scan ({shown})"),
    }
}

/// 広域スキャン見出し（件数付き）。
pub fn widescan_count(shown: usize, filtered_total: Option<usize>) -> String {
    widescan_count_for(crate::dat::lang::client(), shown, filtered_total)
}

// ===== コントローラ =====

fn pad_input_name_for(lang: Lang, v: i32, di: bool) -> String {
    if lang != Lang::Ja {
        return super::super::padcfg::name_of(v, di);
    }
    match v {
        -1 => "未割当".into(),
        0..=15 if !di => match v {
            4 => "十字キー右",
            5 => "十字キー左",
            6 => "十字キー上",
            7 => "十字キー下",
            _ => super::super::padcfg::BUTTONS[v as usize],
        }
        .into(),
        _ if v.abs() >= 32 && di => {
            let axis = match v.abs() - 31 {
                1 => "X 軸",
                2 => "Y 軸",
                3 => "Z 軸",
                4 => "X 回転",
                5 => "Y 回転",
                6 => "Z 回転",
                7 => "スライダー 1",
                8 => "スライダー 2",
                9 => "ハットスイッチ X",
                _ => "ハットスイッチ Y",
            };
            if v < 0 { format!("{axis}（反転）") } else { axis.into() }
        }
        _ if v.abs() >= 32 => {
            let axis = match v.abs() - 31 {
                1 => "左スティック X",
                2 => "左スティック Y",
                3 => "Z 軸",
                4 => "右スティック X",
                5 => "右スティック Y",
                6 => "Rz 軸",
                7 | 8 => "スライダー",
                _ => "ハットスイッチ",
            };
            if v < 0 { format!("{axis}（反転）") } else { axis.into() }
        }
        _ => format!("ボタン {v}"),
    }
}

/// コントローラ入力名の表示（`padcfg::name_of` の多言語版）。
pub fn pad_input_name(v: i32, di: bool) -> String {
    pad_input_name_for(crate::dat::lang::client(), v, di)
}

fn pad_waiting_sec_for(lang: Lang, secs: f32) -> String {
    if lang == Lang::Ja {
        format!("コントローラ入力待ち（残り {secs:.0} 秒）。Escape で変更せず終了。")
    } else {
        format!("Waiting for the controller ({secs:.0} s). Escape leaves it as it was.")
    }
}

/// コントローラ割り当て待機メッセージ。
pub fn pad_waiting_sec(secs: f32) -> String {
    pad_waiting_sec_for(crate::dat::lang::client(), secs)
}

fn pad_from_retail_for(lang: Lang, src: &str) -> String {
    if lang == Lang::Ja {
        format!("リテール版ゲームパッドコンフィグの設定を使用中（{src}）。")
    } else {
        format!("The retail Gamepad Config tool's, read from {src}.")
    }
}

/// リテール設定参照元の表示。
pub fn pad_from_retail(src: &str) -> String {
    pad_from_retail_for(crate::dat::lang::client(), src)
}

fn pad_playing_for(lang: Lang, first: &str, extra: usize) -> String {
    if lang == Lang::Ja {
        if extra > 0 { format!("使用中: {first}（ほか {extra} 台）") } else { format!("使用中: {first}") }
    } else if extra > 0 {
        format!("Playing: {first} (+{extra} more)")
    } else {
        format!("Playing: {first}")
    }
}

/// 接続中コントローラ表示。
pub fn pad_playing(first: &str, extra: usize) -> String {
    pad_playing_for(crate::dat::lang::client(), first, extra)
}

fn pad_note_assigned_for(lang: Lang, label: &str, input: &str) -> String {
    if lang == Lang::Ja { format!("{label}: {input}。") } else { format!("{label}: {input}.") }
}

/// ボタン割り当て完了ノート。
pub fn pad_note_assigned(label: &str, input: &str) -> String {
    pad_note_assigned_for(crate::dat::lang::client(), label, input)
}

fn pad_note_unassigned_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja { format!("{label}: 未割当。") } else { format!("{label}: unassigned.") }
}

/// ボタン割り当て解除ノート。
pub fn pad_note_unassigned(label: &str) -> String {
    pad_note_unassigned_for(crate::dat::lang::client(), label)
}

// ===== GM ウィンドウ =====

fn gm_only_note_for(lang: Lang, level: u8, count: usize) -> String {
    if lang == Lang::Ja {
        format!("Vana Client 独自機能（リテールには非搭載）。GM のみ表示。権限レベル {level} で {count} 件利用可能。")
    } else {
        format!("Vana Client only: not in the retail client. Shown to GMs only; level {level} sees {count} commands.")
    }
}

/// GM ウィンドウ左ペインの説明注記。
pub fn gm_only_note(level: u8, count: usize) -> String {
    gm_only_note_for(crate::dat::lang::client(), level, count)
}

fn gm_tag_for(lang: Lang, danger: bool, level: u8) -> String {
    match (lang, danger) {
        (Lang::Ja, true) => format!("危険 · GM {level}"),
        (Lang::Ja, false) => format!("GM {level}"),
        (Lang::En, true) => format!("Danger · GM {level}"),
        (Lang::En, false) => format!("GM {level}"),
    }
}

/// GM コマンド行の権限タグ。
pub fn gm_tag(danger: bool, level: u8) -> String {
    gm_tag_for(crate::dat::lang::client(), danger, level)
}

fn gm_page_of_for(lang: Lang, page: usize, pages: usize) -> String {
    if lang == Lang::Ja { format!("{page} / {pages} ページ") } else { format!("Page {page} of {pages}") }
}

/// GM コマンド一覧のページ表示。
pub fn gm_page_of(page: usize, pages: usize) -> String {
    gm_page_of_for(crate::dat::lang::client(), page, pages)
}

fn gm_needs_level_for(lang: Lang, name: &str, level: u8) -> String {
    if lang == Lang::Ja {
        format!("!{name} · 必要権限 GM {level}")
    } else {
        format!("!{name} · needs GM {level}")
    }
}

/// GM コマンド詳細見出し。
pub fn gm_needs_level(name: &str, level: u8) -> String {
    gm_needs_level_for(crate::dat::lang::client(), name, level)
}

fn gm_augments_pairs_for(lang: Lang, pairs: usize) -> String {
    if lang == Lang::Ja { format!("オーグメント ({pairs} 組)") } else { format!("Augments ({pairs} pairs)") }
}

/// GM ウィンドウのオーグメント展開ボタン。
pub fn gm_augments_pairs(pairs: usize) -> String {
    gm_augments_pairs_for(crate::dat::lang::client(), pairs)
}

fn gm_id_hint_for(lang: Lang, name: &str, id: &str) -> String {
    if lang == Lang::Ja { format!("{name}: ID {id}。") } else { format!("{name}: id {id}.") }
}

/// GM 入力候補の ID ヒント。
pub fn gm_id_hint(name: &str, id: &str) -> String {
    gm_id_hint_for(crate::dat::lang::client(), name, id)
}

fn gm_err_needed_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja { format!("{label} は必須です。") } else { format!("{label} is needed.") }
}

/// GM コマンド必須項目未入力エラー。
pub fn gm_err_needed(label: &str) -> String {
    gm_err_needed_for(crate::dat::lang::client(), label)
}

fn gm_err_order_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja {
        format!("{label} も入力してください（サーバは引数を順番に読み込みます）。")
    } else {
        format!("Fill {label} too: the server reads the fields in order.")
    }
}

/// GM コマンド中間引数未入力エラー。
pub fn gm_err_order(label: &str) -> String {
    gm_err_order_for(crate::dat::lang::client(), label)
}

fn gm_err_spaces_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja {
        format!("{label} に空白は含められません。")
    } else {
        format!("{label} can't contain spaces.")
    }
}

/// GM コマンド空白禁止エラー。
pub fn gm_err_spaces(label: &str) -> String {
    gm_err_spaces_for(crate::dat::lang::client(), label)
}

fn gm_err_whole_number_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja {
        format!("{label} は整数で入力してください。")
    } else {
        format!("{label} must be a whole number.")
    }
}

/// GM コマンド整数必須エラー。
pub fn gm_err_whole_number(label: &str) -> String {
    gm_err_whole_number_for(crate::dat::lang::client(), label)
}

fn gm_err_too_long_for(lang: Lang, bytes: usize, max: usize) -> String {
    if lang == Lang::Ja {
        format!("長すぎます: {bytes} バイト（上限 {max} バイト）。")
    } else {
        format!("Too long: {bytes} bytes, the packet holds {max}.")
    }
}

/// GM コマンド文字数超過エラー。
pub fn gm_err_too_long(bytes: usize, max: usize) -> String {
    gm_err_too_long_for(crate::dat::lang::client(), bytes, max)
}

// ===== レイアウト編集 / UI モード =====

fn edit_mode_now_for(lang: Lang, mode_en: &str) -> String {
    if lang == Lang::Ja {
        format!("現在のモード: {}", super::tr_for(lang, mode_en))
    } else {
        format!("mode now: {mode_en}")
    }
}

/// レイアウト編集ツールバーの現在モード表記。
pub fn edit_mode_now(mode_en: &str) -> String {
    edit_mode_now_for(crate::dat::lang::client(), mode_en)
}

fn edit_placed_by_mod_for(lang: Lang, label: &str) -> String {
    if lang == Lang::Ja { format!("{label}（Mod が配置）") } else { format!("{label} (placed by its mod)") }
}

/// レイアウト編集時の Mod 配置 HUD ラベル。
pub fn edit_placed_by_mod(label: &str) -> String {
    edit_placed_by_mod_for(crate::dat::lang::client(), label)
}

fn modes_now_for(lang: Lang, mode_en: &str) -> String {
    if lang == Lang::Ja { format!("現在: {}", super::tr_for(lang, mode_en)) } else { format!("now: {mode_en}") }
}

/// UI モード設定画面の現在モード表記。
pub fn modes_now(mode_en: &str) -> String {
    modes_now_for(crate::dat::lang::client(), mode_en)
}

// ===== アップデータ =====

fn updater_files_progress_for(lang: Lang, f: &str, total_f: &str, done_mb: f64, total_mb: f64) -> String {
    if lang == Lang::Ja {
        format!("{f} / {total_f} ファイル、{done_mb:.1} / {total_mb:.1} MB")
    } else {
        format!("{f} / {total_f} files, {done_mb:.1} of {total_mb:.1} MB")
    }
}

/// アップデータのファイル数・容量進捗。
pub fn updater_files_progress(f: &str, total_f: &str, done_mb: f64, total_mb: f64) -> String {
    updater_files_progress_for(crate::dat::lang::client(), f, total_f, done_mb, total_mb)
}

fn updater_mb_progress_for(lang: Lang, done_mb: f64, total_mb: f64) -> String {
    if lang == Lang::Ja {
        format!("{done_mb:.1} / {total_mb:.1} MB")
    } else {
        format!("{done_mb:.1} of {total_mb:.1} MB")
    }
}

/// アップデータの容量進捗。
pub fn updater_mb_progress(done_mb: f64, total_mb: f64) -> String {
    updater_mb_progress_for(crate::dat::lang::client(), done_mb, total_mb)
}

fn updater_game_updated_for(lang: Lang, version: &str, total_files: usize) -> String {
    if lang == Lang::Ja {
        format!("ゲームファイルを {version} に更新しました（{total_files} ファイル）。")
    } else {
        format!("Game files updated to {version} ({total_files} files).")
    }
}

/// ゲームファイル更新完了文。
pub fn updater_game_updated(version: &str, total_files: usize) -> String {
    updater_game_updated_for(crate::dat::lang::client(), version, total_files)
}

fn updater_viewer_updated_for(lang: Lang, version: &str, total_files: usize) -> String {
    if lang == Lang::Ja {
        format!("PlayOnline Viewer を {version} に更新しました（{total_files} ファイル）。")
    } else {
        format!("PlayOnline Viewer updated to {version} ({total_files} files).")
    }
}

/// PlayOnline Viewer 更新完了文。
pub fn updater_viewer_updated(version: &str, total_files: usize) -> String {
    updater_viewer_updated_for(crate::dat::lang::client(), version, total_files)
}

fn updater_client_installed_for(lang: Lang, tag: &str) -> String {
    if lang == Lang::Ja {
        format!("vana-client {tag} を導入しました。再起動すると反映されます。")
    } else {
        format!("vana-client {tag} is installed; restart to use it.")
    }
}

/// クライアント本体更新完了文。
pub fn updater_client_installed(tag: &str) -> String {
    updater_client_installed_for(crate::dat::lang::client(), tag)
}

fn updater_downloading_client_for(lang: Lang, tag: &str) -> String {
    if lang == Lang::Ja {
        format!("vana-client {tag} をダウンロード中")
    } else {
        format!("Downloading vana-client {tag}")
    }
}

/// クライアント本体ダウンロード進捗ラベル。
pub fn updater_downloading_client(tag: &str) -> String {
    updater_downloading_client_for(crate::dat::lang::client(), tag)
}

fn updater_checking_for(lang: Lang, what_en: &str) -> String {
    if lang == Lang::Ja {
        format!("{}を確認中", super::tr_for(lang, what_en))
    } else {
        format!("Checking {what_en}")
    }
}

/// アップデータのチェック待機ラベル。
pub fn updater_checking(what_en: &str) -> String {
    updater_checking_for(crate::dat::lang::client(), what_en)
}

fn updater_client_available_for(lang: Lang, current: &str, tag: &str, mb: f64) -> String {
    if lang == Lang::Ja {
        format!("{current} → {tag} ({mb:.1} MB)")
    } else {
        format!("{current} to {tag} ({mb:.1} MB)")
    }
}

/// クライアント更新あり表示。
pub fn updater_client_available(current: &str, tag: &str, mb: f64) -> String {
    updater_client_available_for(crate::dat::lang::client(), current, tag, mb)
}

fn updater_up_to_date_for(lang: Lang, current: &str) -> String {
    if lang == Lang::Ja { format!("最新です ({current})") } else { format!("Up to date ({current})") }
}

/// クライアント最新状態表示。
pub fn updater_up_to_date(current: &str) -> String {
    updater_up_to_date_for(crate::dat::lang::client(), current)
}

fn updater_unsigned_for(lang: Lang, tag: &str) -> String {
    if lang == Lang::Ja {
        format!("{tag} は未署名のため配布対象外")
    } else {
        format!("{tag} is not signed; not offered")
    }
}

/// 未署名リリース表示。
pub fn updater_unsigned(tag: &str) -> String {
    updater_unsigned_for(crate::dat::lang::client(), tag)
}

fn updater_no_release_for(lang: Lang, current: &str) -> String {
    if lang == Lang::Ja {
        format!("新しいリリースはありません ({current})")
    } else {
        format!("No newer release ({current})")
    }
}

/// 新規リリースなし表示。
pub fn updater_no_release(current: &str) -> String {
    updater_no_release_for(crate::dat::lang::client(), current)
}

fn updater_files_avail_for(lang: Lang, files: &str, mb: &str, version: &str) -> String {
    if lang == Lang::Ja {
        format!("{files} ファイル、{mb} MB ({version})")
    } else {
        format!("{files} files, {mb} MB ({version})")
    }
}

/// ファイル更新あり表示。
pub fn updater_files_avail(files: &str, mb: &str, version: &str) -> String {
    updater_files_avail_for(crate::dat::lang::client(), files, mb, version)
}

fn updater_behind_for(lang: Lang, version: &str) -> String {
    if lang == Lang::Ja {
        format!("旧バージョン ({version})、ファイル確認中...")
    } else {
        format!("Out of date ({version}), checking files...")
    }
}

/// ファイル確認中表示。
pub fn updater_behind(version: &str) -> String {
    updater_behind_for(crate::dat::lang::client(), version)
}

// ===== リリースノート =====

fn notes_title_for(lang: Lang, version: &str) -> String {
    if lang == Lang::Ja {
        format!("vana-client {version} の更新内容")
    } else {
        format!("What's New in vana-client {version}")
    }
}

/// リリースノートウィンドウのタイトル。
pub fn notes_title(version: &str) -> String {
    notes_title_for(crate::dat::lang::client(), version)
}

// ===== 初回起動ウィザード =====

fn firstrun_intro_for(lang: Lang, dir: &str) -> String {
    if lang == Lang::Ja {
        format!(
            "vana-client は無料配布されている FINAL FANTASY XI クライアントのゲームファイルを使用します。スクウェア・エニックスからダウンロード（約 7.7 GB）し、下記へインストールします。\n\n{dir}\n\nインストールと更新が完了するとダウンロードファイルは削除されます。実行中は約 25 GB の空き容量が必要です。"
        )
    } else {
        format!(
            "vana-client uses the game files of the free FINAL FANTASY XI client. Download it from Square Enix (about 7.7 GB) and install its game files to\n\n{dir}\n\nThe download is deleted once the game files are installed and up to date. About 25 GB of free space is needed while it runs."
        )
    }
}

/// 初回起動ウィザードの導入説明。
pub fn firstrun_intro(dir: &str) -> String {
    firstrun_intro_for(crate::dat::lang::client(), dir)
}

fn firstrun_existing_found_for(lang: Lang, dir: &str) -> String {
    if lang == Lang::Ja {
        format!(
            "下記のゲームファイルを使用します。\n\n{dir}\n\n最新バージョンでない場合は、タイトル画面の「アップデート」ボタンから更新できます。"
        )
    } else {
        format!(
            "Using the game files in\n\n{dir}\n\nIf they are behind the current version, the Update button on the title screen brings them up to date."
        )
    }
}

/// 既存ゲームファイル検出時の説明。
pub fn firstrun_existing_found(dir: &str) -> String {
    firstrun_existing_found_for(crate::dat::lang::client(), dir)
}

fn firstrun_gb_progress_for(lang: Lang, done_gb: f64, total_gb: f64) -> String {
    if lang == Lang::Ja {
        format!("{done_gb:.2} / {total_gb:.2} GB")
    } else {
        format!("{done_gb:.2} of {total_gb:.2} GB")
    }
}

/// 初回起動ウィザードの容量進捗。
pub fn firstrun_gb_progress(done_gb: f64, total_gb: f64) -> String {
    firstrun_gb_progress_for(crate::dat::lang::client(), done_gb, total_gb)
}

fn firstrun_shortcut_err_for(lang: Lang, e: &str) -> String {
    if lang == Lang::Ja { format!("追加できませんでした: {e}") } else { format!("Could not add it: {e}") }
}

/// ショートカット作成失敗エラー。
pub fn firstrun_shortcut_err(e: &str) -> String {
    firstrun_shortcut_err_for(crate::dat::lang::client(), e)
}

fn firstrun_no_files_err_for(lang: Lang, dir: &str) -> String {
    if lang == Lang::Ja {
        format!(
            "{dir} にゲームファイルが見つかりません。VTABLE.DAT を含む FINAL FANTASY XI フォルダ、またはその上位フォルダを選択してください。"
        )
    } else {
        format!(
            "No game files in {dir}: pick the FINAL FANTASY XI folder (the one with VTABLE.DAT) or a folder above it."
        )
    }
}

/// ゲームファイル未検出エラー。
pub fn firstrun_no_files_err(dir: &str) -> String {
    firstrun_no_files_err_for(crate::dat::lang::client(), dir)
}

fn firstrun_unfinished_err_for(lang: Lang, dir: &str) -> String {
    if lang == Lang::Ja {
        format!(
            "{dir} のインストールは未完了です。同じフォルダで「ダウンロードしてインストール」を選ぶと再開できます。"
        )
    } else {
        format!("The install in {dir} did not finish: choose Download and install with that folder to resume it.")
    }
}

/// 未完了インストールエラー。
pub fn firstrun_unfinished_err(dir: &str) -> String {
    firstrun_unfinished_err_for(crate::dat::lang::client(), dir)
}

fn firstrun_phase_for(lang: Lang, phase_en: &str) -> String {
    if lang != Lang::Ja {
        return phase_en.to_string();
    }
    if let Some(rest) = phase_en.strip_prefix("Downloading from Square Enix (part ").and_then(|s| s.strip_suffix(')'))
        && let Some((i, n)) = rest.split_once(" of ")
    {
        return format!("スクウェア・エニックスからダウンロード中 ({i} / {n})");
    }
    if phase_en == "Unpacking installer archive" {
        return "インストーラを展開中".into();
    }
    if let Some(name) = phase_en.strip_prefix("Unpacking ") {
        return format!("{name} を展開中");
    }
    if let Some(n) = phase_en.strip_prefix("Installing ").and_then(|s| s.strip_suffix(" files")) {
        return format!("{n} 個のファイルをインストール中");
    }
    if phase_en == "Checking for game updates" {
        return "ゲーム更新を確認中".into();
    }
    if let Some(rest) = phase_en.strip_prefix("Updating game files (").and_then(|s| s.strip_suffix(')'))
        && let Some((f, n)) = rest.split_once(" of ")
    {
        return format!("ゲームファイルを更新中 ({f} / {n})");
    }
    if phase_en == "Cleaning up" {
        return "一時ファイルを削除中".into();
    }
    if phase_en == "Installed" {
        return "インストール完了".into();
    }
    phase_en.to_string()
}

/// 初回起動ウィザードの進捗フェーズ表示（英語原文は保持し、描画時のみ変換する）。
pub fn firstrun_phase(phase_en: &str) -> String {
    firstrun_phase_for(crate::dat::lang::client(), phase_en)
}

// ===== 設定細部（Neural Rendering / Upscaler） =====

fn nr_unavailable_for(lang: Lang, reason: &str) -> String {
    if lang == Lang::Ja {
        format!(" この環境では利用不可: {reason}")
    } else {
        format!(" Unavailable here: {reason}")
    }
}

/// Neural Rendering 利用不可理由。
pub fn nr_unavailable(reason: &str) -> String {
    nr_unavailable_for(crate::dat::lang::client(), reason)
}

fn nr_downloading_classic_for(lang: Lang, done_mb: &str, all_mb: &str) -> String {
    if lang == Lang::Ja {
        format!(" エンジンをダウンロード中: {done_mb} / {all_mb} MB。")
    } else {
        format!(" Downloading the engine: {done_mb} of {all_mb} MB.")
    }
}

/// Neural Rendering ダウンロード進捗（Classic ヘルプ）。
pub fn nr_downloading_classic(done_mb: &str, all_mb: &str) -> String {
    nr_downloading_classic_for(crate::dat::lang::client(), done_mb, all_mb)
}

fn nr_downloading_modern_for(lang: Lang, done_mb: &str, all_mb: &str) -> String {
    if lang == Lang::Ja {
        format!("ダウンロード中 {done_mb} / {all_mb} MB")
    } else {
        format!("Downloading {done_mb} of {all_mb} MB")
    }
}

/// Neural Rendering ダウンロード進捗（Modern ボタン）。
pub fn nr_downloading_modern(done_mb: &str, all_mb: &str) -> String {
    nr_downloading_modern_for(crate::dat::lang::client(), done_mb, all_mb)
}

fn nr_use_in_game_for(lang: Lang, game: &str) -> String {
    if lang == Lang::Ja { format!("{game} のファイルを使用") } else { format!("Use the One in {game}") }
}

/// 検出済み DLL 使用ボタン（Modern）。
pub fn nr_use_in_game(game: &str) -> String {
    nr_use_in_game_for(crate::dat::lang::client(), game)
}

fn nr_use_it_help_for(lang: Lang, game: &str) -> String {
    if lang == Lang::Ja {
        format!(" これを使う: {game} 内のファイル。")
    } else {
        format!(" Use It: the one in {game}.")
    }
}

/// 検出済み DLL 使用ヘルプ（Classic）。
pub fn nr_use_it_help(game: &str) -> String {
    nr_use_it_help_for(crate::dat::lang::client(), game)
}

fn nr_also_in_for(lang: Lang, others: &str) -> String {
    if lang == Lang::Ja { format!(" 他の検出先: {others}。") } else { format!(" Also in: {others}.") }
}

/// その他の検出先一覧。
pub fn nr_also_in(others: &str) -> String {
    nr_also_in_for(crate::dat::lang::client(), others)
}

fn nr_drop_folder_for(lang: Lang, dir: &str) -> String {
    if lang == Lang::Ja {
        format!(" または DLL（またはそれを含む zip）を {dir} に配置しても自動検出されます。")
    } else {
        format!(" Or put the DLL (or a zip holding it) in {dir}: it is found there.")
    }
}

/// DLL 配置先フォルダ案内。
pub fn nr_drop_folder(dir: &str) -> String {
    nr_drop_folder_for(crate::dat::lang::client(), dir)
}

fn nr_making_classic_for(lang: Lang, pct: f32) -> String {
    if lang == Lang::Ja { format!("モデル {pct:.0}%") } else { format!("Model {pct:.0}%") }
}

/// モデル作成進捗（Classic ボタン）。
pub fn nr_making_classic(pct: f32) -> String {
    nr_making_classic_for(crate::dat::lang::client(), pct)
}

fn nr_making_modern_for(lang: Lang, pct: f32) -> String {
    if lang == Lang::Ja { format!("モデルを作成中: {pct:.0}%") } else { format!("Making the Model: {pct:.0}%") }
}

/// モデル作成進捗（Modern ボタン）。
pub fn nr_making_modern(pct: f32) -> String {
    nr_making_modern_for(crate::dat::lang::client(), pct)
}

fn upscaler_unavailable_for(lang: Lang, reason: &str) -> String {
    if lang == Lang::Ja {
        format!(" この環境では利用不可: {reason}。")
    } else {
        format!(" Unavailable here: {reason}.")
    }
}

/// Upscaler 利用不可理由。
pub fn upscaler_unavailable(reason: &str) -> String {
    upscaler_unavailable_for(crate::dat::lang::client(), reason)
}

/// 管理・カスタマイズ・独自ダイアログ・設定細部の英語原文に対する日本語訳テーブル。
/// ※ 既存モジュール（`core_ja_str`, `combat_chat`, `items_econ`, `character_social`）に登録済みのキーはそちらが優先される。
pub(super) fn ja_str(en: &str) -> Option<&'static str> {
    Some(match en {
        // ===== Mod 管理 / Mod ウィンドウ =====
        "Installed" => "導入済み",
        "Get mods" => "Mod を入手",
        "DATs" => "DAT",
        "Permissions" => "権限",
        "Uninstall" => "アンインストール",
        "Update All" => "すべて更新",
        "Install" => "導入",
        "Replace" => "置き換え",
        "Run" => "実行",
        "Put in Chat Line" => "チャット欄へ送る",
        "Add" => "追加",
        "Clear" => "クリア",
        "Save" => "保存",
        "Pick…" => "選択…",
        "Press a key\u{2026}" => "キーを押してください…",
        "No key" => "未設定",
        "Press a key (Escape: keep, Backspace: none)" => "キーを押してください（Escape: 維持、Backspace: 解除）",
        "Search mods" => "Mod を検索",
        "No mods installed yet: Get mods has ours." => {
            "Mod はまだ導入されていません。「Mod を入手」から標準 Mod を導入できます。"
        }
        "No mods installed yet: Download Standard Mods, or Install from File." => {
            "Mod はまだ導入されていません。「標準 Mod をダウンロード」または「ファイルから導入」を使ってください。"
        }
        "No mod matches." => "一致する Mod はありません。",
        "update queued" => "更新待機中",
        "This mod has no settings." => "この Mod に設定項目はありません。",
        "This mod asks for no permissions." => "この Mod が要求する権限はありません。",
        "This mod declares no commands." => "この Mod に登録されたコマンドはありません。",
        "The mod is off: turn it on to run its commands." => {
            "この Mod は無効です。コマンドを実行するには有効にしてください。"
        }
        "Mod replies" => "Mod の出力",
        "Nothing printed yet." => "まだ出力はありません。",
        "Install from File..." => "ファイルから導入...",
        "Install from File" => "ファイルから導入",
        "Download Standard Mods" => "標準 Mod をダウンロード",
        "Add server" => "サーバ追加",
        "Server mods" => "サーバ Mod",
        "Standard mods" => "標準 Mod",
        "Set the server on login or paste a catalogue URL." => {
            "ログイン時にサーバを指定するか、カタログ URL を貼り付けてください。"
        }
        "No server catalogue is configured for this server." => "このサーバ用のカタログは設定されていません。",
        "Reading the list from GitHub..." => "GitHub から一覧を読み込み中...",
        "No standard mods are listed." => "標準 Mod は登録されていません。",
        "No standard DAT packs are listed." => "標準 DAT パックは登録されていません。",
        "Found in the Downloads folder" => "ダウンロードフォルダで検出",
        "From the catalogue" => "カタログから",
        "No DAT packs installed." => "DAT パックは導入されていません。",
        "Nothing found in the Downloads folder." => "ダウンロードフォルダには何も見つかりませんでした。",
        "Pick a mod's archive (zip, 7z, rar) or its folder: it is copied into the mods folder, on." => {
            "Mod のアーカイブ（zip / 7z / rar）またはフォルダを選択すると、mods フォルダへコピーして有効化します。"
        }
        "GitHub repo (owner/repo or URL) with catalogue/mods.json and catalogue/dats.json. Add saves it for this server." => {
            "catalogue/mods.json と catalogue/dats.json を持つ GitHub リポジトリ（owner/repo または URL）。追加するとこのサーバ用に保存されます。"
        }
        "Version" => "バージョン",
        "By" => "作者",
        "State" => "状態",
        "Pick a mod at the left." => "左の一覧から Mod を選択してください。",
        "Up / Down: a mod. Page Up / Down: scroll its details. Enter: install it (or update it). Tab: the next tab. Escape: close." => {
            "上 / 下: Mod 選択。Page Up / Down: 詳細スクロール。Enter: 導入・更新。Tab: 次のタブ。Escape: 閉じる。"
        }
        "Type to search. Up / Down: a mod. Tab: the next tab. Escape: close." => {
            "文字入力: 検索。上 / 下: Mod 選択。Tab: 次のタブ。Escape: 閉じる。"
        }
        "Left / Right: Yes or No. Enter: answer. Escape: No." => {
            "左 / 右: はい / いいえ。Enter: 決定。Escape: いいえ。"
        }
        "Type to search. Up / Down: a mod. Enter or Right: its page. Tab: the next tab. Escape: close." => {
            "文字入力: 検索。上 / 下: Mod 選択。Enter / 右: 詳細ページへ。Tab: 次のタブ。Escape: 閉じる。"
        }
        "Enter: update every mod with a newer version, one after another; a mod that is on restarts on it. Up: back to the list." => {
            "Enter: 更新のあるすべての Mod を順に更新（有効な Mod は自動再起動）。上: 一覧へ戻る。"
        }
        "Type the value. Tab: the next field. Enter or Escape: done." => {
            "値を入力。Tab: 次の欄。Enter / Escape: 確定。"
        }
        "Type the value. Enter: keep it. Escape: leave it as it was." => "値を入力。Enter: 保存。Escape: キャンセル。",
        "Press the key, with Ctrl, Alt or Shift if you like. Backspace: no key. Escape: leave it as it was." => {
            "割り当てるキーを押してください（Ctrl / Alt / Shift 併用可）。Backspace: 解除。Escape: キャンセル。"
        }
        "ON starts the mod at once, OFF stops it. Uninstall deletes its folder." => {
            "ON で即座に開始、OFF で停止します。アンインストールはフォルダを削除します。"
        }
        "Left / Right: Settings, Commands or Permissions. Escape: back to the list." => {
            "左 / 右: 設定・コマンド・権限を切り替え。Escape: 一覧へ戻る。"
        }
        "Left / Right: change it." => "左 / 右: 変更。",
        "Enter: type it." => "Enter: 入力。",
        "Enter: type it as #RRGGBB. Right, then Enter: the colour picker." => {
            "Enter: #RRGGBB 形式で入力。右→Enter: カラーピッカー。"
        }
        "Enter, then press the key." => "Enter のあとキーを押してください。",
        "Enter: type in it; Left / Right then Enter: a suggestion. Run types the line as the chat line would." => {
            "Enter: 入力。左 / 右→Enter: 候補を選択。実行でチャット欄と同様に送信します。"
        }
        "Run types the line for you, as if typed in the chat line; the mod's replies show here." => {
            "実行するとチャット欄と同じようにコマンドを送信し、出力がここに表示されます。"
        }
        "DAT packs: textures and other game files laid over the game's. Installed: turn each on or off, order them (the higher wins), uninstall. Available: the packs found in the Downloads folder and in the catalogue." => {
            "DAT パック: テクスチャ等のゲームファイルを上書きします。「導入済み」で ON/OFF・優先順（上が優先）・削除、「利用可能」でダウンロードフォルダやカタログから導入できます。"
        }
        "Up / Down: a folder or an archive. Enter: open the folder, or install the archive (a mod's folder too). Escape: back." => {
            "上 / 下: フォルダ・アーカイブ選択。Enter: 開く／導入。Escape: 戻る。"
        }
        "Download Standard Mods: our mods on GitHub, each to install with a press." => {
            "標準 Mod をダウンロード: GitHub 上の公式 Mod をワンボタンで導入できます。"
        }
        "Install from File: pick an archive (zip, 7z, rar) or a mod's folder." => {
            "ファイルから導入: アーカイブ（zip / 7z / rar）または Mod フォルダを選択します。"
        }
        "Left / Right or Tab: Installed or Available." => "左 / 右 または Tab: 導入済み / 利用可能を切り替え。",
        "Left / Right or Tab: Standard or Server catalogue." => "左 / 右 または Tab: 標準 / サーバカタログを切り替え。",
        "Left / Right: ON / OFF, Settings, Uninstall. ON starts the mod at once, OFF stops it." => {
            "左 / 右: ON / OFF・設定・アンインストール。ON で即座に開始、OFF で停止します。"
        }
        "Left / Right: ON / OFF, the order (the higher pack wins), Uninstall. Takes effect on restart." => {
            "左 / 右: ON / OFF・優先順（上が優先）・アンインストール。再起動後に反映されます。"
        }
        "Key Assignment 1" => "キー設定 1",
        "Key Assignment 2" => "キー設定 2",

        // ===== Extras / タイマー / 広域スキャン =====
        "Recasts" => "リキャスト",
        "Buffs" => "強化",
        "Debuffs" => "弱体",
        "None now" => "現在なし",
        "Its length is not known." => "効果時間は不明です。",
        "Past its expected end." => "予定終了時刻を過ぎています。",
        "Scanning..." => "スキャン中...",
        "Scan" => "スキャン",
        "Show all" => "すべて表示",
        "NPCs" => "NPC",
        "Monsters" => "モンスター",
        "Filter by name" => "名前で絞り込み",
        "Click the map where to look." => "絞り込む場所をマップ上でクリックしてください。",
        "Nothing matches the filter." => "条件に一致する対象はありません。",
        "Stop tracking" => "追跡をやめる",
        "Track target" => "ターゲットを追跡",
        "Narrow down range" => "範囲を絞り込む",

        // ===== コントローラ設定（padwin / padcfg） =====
        "Button Settings" => "ボタン設定",
        "Button Combination Settings" => "同時押しボタン設定",
        "Buttons" => "ボタン",
        "Menus" => "メニュー",
        "Up" => "上",
        "Down" => "下",
        "Select / Confirm" => "決定 / 選択",
        "Active Window / Window Options" => "アクティブウィンドウ / ウィンドウオプション",
        "Autorun" => "オートラン",
        "Macro Palette (Ctrl)" => "マクロパレット (Ctrl)",
        "Macro Palette (Alt)" => "マクロパレット (Alt)",
        "Logout" => "ログアウト",
        "Hide Menus" => "メニュー非表示",
        "Shutdown" => "シャットダウン",
        "Heal / Lock Target" => "ヒーリング / ターゲットロック",
        "Change View" => "視点切替",
        "Take Screenshot" => "スクリーンショット",
        "Target Nearby NPC" => "最寄りの NPC をターゲット",
        "Operate menus with movement controls" => "移動操作でメニューを操作",
        "Operate camera with movement controls" => "移動操作でカメラを操作",
        "Toggle movement, menu, and/or camera controls" => "移動・メニュー・カメラ操作を切替",
        "Button Combination" => "同時押しボタン",
        "Jump (/jump)" => "ジャンプ (/jump)",
        "Map (/map)" => "マップ (/map)",
        "Press a button for this direction, or push a stick this way to give the device the whole stick." => {
            "この方向のボタンを押すか、スティックを倒してスティック全体を割り当てます。"
        }
        "Select / Confirm; specify the nearest target / speak to an NPC; open the action command window." => {
            "決定・選択、最寄りのターゲット指定、NPC との会話、アクションコマンドウィンドウ表示。"
        }
        "Cancel." => "キャンセル。",
        "Select the active window; open the Options sub-windows, etc." => {
            "アクティブウィンドウ切替、オプションサブウィンドウ表示など。"
        }
        "Open the Main Menu." => "メインメニューを開く。",
        "Toggle autorun (while moving)." => "オートラン切替（移動中）。",
        "Open macro palette #1 (Ctrl). In windows, held: page up and down; with the Alt button: change bags." => {
            "マクロパレット1（Ctrl）を開く。ウィンドウ内長押しでページ送り、Alt 併用でかばん切替。"
        }
        "Open macro palette #2 (Alt). In windows, held: page up and down; with the Ctrl button: change bags." => {
            "マクロパレット2（Alt）を開く。ウィンドウ内長押しでページ送り、Ctrl 併用でかばん切替。"
        }
        "Temporarily exit the game and return to PlayOnline (not a true log out: your character stays in the game world)." => {
            "一時的にゲームを抜けて PlayOnline へ戻ります（キャラクターはワールドに残ります）。"
        }
        "Hide all windows (press once more to show them again)." => "全ウィンドウを非表示（もう一度押すと再表示）。",
        "The shut down prompt." => "シャットダウン確認を開きます。",
        "Heal (with no target); lock on (with a target)." => "ターゲットなし時はヒーリング、あり時はロックオン。",
        "Toggle the camera view." => "カメラ視点を切り替えます。",
        "Take a screenshot (only while the menus are hidden). With no window open: the chat line." => {
            "スクリーンショット撮影（メニュー非表示時）。ウィンドウ未表示時はチャット入力。"
        }
        "Target the nearest NPC." => "最も近い NPC をターゲットします。",
        "Hold down to operate menu options with the movement controls." => {
            "押している間、移動操作でメニューを操作します。"
        }
        "Hold down to operate the camera with the movement controls." => "押している間、移動操作でカメラを操作します。",
        "Each press toggles the directional control device between movement, camera and/or menu controls." => {
            "押すたびに方向入力を移動・カメラ・メニュー操作の間で切り替えます。"
        }
        "Held: the other buttons do what Button Combination Settings give them." => {
            "押している間、他ボタンが同時押しボタン設定の動作になります。"
        }
        "/jump." => "/jump を実行。",
        "/map." => "/map を実行。",
        "Press a button or push a stick…" => "ボタンを押すかスティックを倒してください…",
        "Press a button…" => "ボタンを押してください…",
        "Enter or a click assigns; Delete unassigns; Tab turns the page." => {
            "Enter / クリック: 割当、Delete: 解除、Tab: ページ切替。"
        }
        "Left as it was." => "変更せずに戻りました。",
        "Nothing pressed: left as it was." => "入力がなかったため変更しませんでした。",
        "The XInput setup." => "XInput 初期配置を適用しました。",
        "Copied the button settings to the unassigned combination settings." => {
            "未割当の同時押し設定へボタン設定をコピーしました。"
        }
        "Used while the Button Combination button is held. Buttons only." => {
            "同時押しボタンを押している間のみ有効です（ボタン専用）。"
        }
        "Assign" => "割当",
        "Unassign" => "解除",
        "Not chosen (the first controller)" => "未選択（先頭のコントローラ）",
        "The chosen controller (not connected)" => "選択済みコントローラ（未接続）",
        "No game controller connected." => "ゲームコントローラが接続されていません。",
        "Use XInput" => "XInput を使用",
        "Use sliders" => "スライダーを使用",
        "Use hat switch" => "ハットスイッチを使用",
        "Turning XInput off takes effect at the next start." => "XInput の無効化は次回起動時に反映されます。",
        "Gamepad Options" => "ゲームパッド設定",
        "Enable Gamepad" => "ゲームパッドを有効化",
        "Enable gamepad when game is inactive" => "非アクティブ時もゲームパッドを有効化",
        "Enable Force Feedback" => "フォースフィードバック（振動）を有効化",
        "Stick Dead Zone (Vana Client)" => "スティックデッドゾーン (Vana Client)",
        "Settings in Use" => "適用中の設定",
        "Saved by Vana Client in config.json." => "Vana Client が config.json に保存した設定を使用中。",
        "the registry" => "レジストリ",
        "The tool's Pattern A, for a DirectInput controller (no saved settings)." => {
            "DirectInput 向けのパターン A（保存設定なし）。"
        }
        "The XInput setup (no saved settings)." => "XInput 初期設定（保存設定なし）。",
        "Retail settings were found too; Use Retail Settings switches to them." => {
            "リテール設定も検出されました。「リテール設定を使用」で切り替えられます。"
        }
        "No controller connected." => "コントローラ未接続。",
        "XInput Setup" => "XInput 初期配置",
        "Copy Assignment" => "設定をコピー",
        "Use Retail Settings" => "リテール設定を使用",
        "Look Again" => "再検出",
        "Using the retail Gamepad Config tool's settings." => {
            "リテール版ゲームパッドコンフィグの設定を使用しています。"
        }
        "Looking for the retail settings again." => "リテール設定を再検出しています。",
        "Vana Client's copy of the retail Gamepad Config tool (Config > Gamepad). Changes apply at once." => {
            "リテール版ゲームパッドコンフィグ相当の設定画面です。変更は即座に反映されます。"
        }

        // ===== GM ウィンドウ（gmwin / gm） =====
        "All commands" => "すべてのコマンド",
        "Travel" => "移動",
        "Player & stats" => "プレイヤー・能力",
        "Items & gil" => "アイテム・ギル",
        "Unlocks & points" => "解放・ポイント",
        "Quests & missions" => "クエスト・ミッション",
        "Mobs & NPCs" => "モンスター・NPC",
        "Moderation" => "管理・処置",
        "World & events" => "ワールド・イベント",
        "Debug & scripts" => "デバッグ・スクリプト",
        "Search commands" => "コマンドを検索",
        "No commands match. Try another word, or All commands." => {
            "一致するコマンドがありません。別の語句か「すべてのコマンド」を試してください。"
        }
        "No fields" => "引数なし",
        "Pick a command to see its fields." => "コマンドを選ぶと入力欄が表示されます。",
        "This command can delete data, disrupt the server or affect other players. Run asks twice." => {
            "このコマンドはデータ削除・サーバ障害・他プレイヤーへの影響を及ぼす可能性があります。実行には2回確認が必要です。"
        }
        "No fields: runs as it is." => "引数なし: そのまま実行されます。",
        "Hide augments" => "オーグメントを隠す",
        "Use my position" => "現在座標を使用",
        "Press again to run" => "もう一度押して実行",
        "Use target" => "ターゲットを使用",
        "Server replies" => "サーバ応答",
        "(more output was cut off)" => "（以降の出力は省略されました）",
        "Commands run directly, not through chat. The server checks your level again." => {
            "コマンドはチャットを経由せず直接送信され、サーバ側で権限が再確認されます。"
        }
        "Empty: yourself." => "空欄: 自分自身。",
        "Zone name or id." => "エリア名または ID。",
        "Item id, or its name with _ for spaces." => "アイテム ID、または空白を _ にした名称。",
        "Empty: your target." => "空欄: 現在のターゲット。",
        "The log's name." => "ログ識別名。",
        "Spell id or name." => "魔法 ID または名称。",
        "Key item id or name." => "だいじなもの ID または名称。",
        "Title id or name." => "称号 ID または名称。",
        "Job, such as WAR or 1." => "ジョブ（例: WAR または 1）。",
        "Skill name or id." => "スキル名または ID。",
        "Sent, waiting for the server." => "送信済み（サーバ応答待ち）。",
        "Ran." => "実行完了。",
        "Failed: unknown command, level too low, or a script error." => {
            "失敗: 未定義コマンド・権限不足・またはスクリプトエラー。"
        }
        "Refused: not a GM, or in jail." => "拒否: GM ではないか、監獄内です。",

        // ===== レイアウト編集 / UI モード（edit / modes） =====
        "UI Modes" => "UI モード",
        "Exploration" => "探索",
        "Combat" => "戦闘",
        "Management" => "管理",
        "Pinned" => "固定",
        "Pin" => "固定する",
        "Menu title" => "メニュータイトル",
        "Help bar" => "ヘルプバー",
        "Status icons" => "ステータスアイコン",
        "Cast bar" => "詠唱バー",
        "Minimap" => "ミニマップ",
        "Training" => "訓練",
        "Skillchains" => "連携",
        "Which panels each mode shows, the mods' windows too. A pinned panel always shows." => {
            "各モードで表示するパネルを設定します（Mod ウィンドウを含む）。固定したパネルは常に表示されます。"
        }
        "Fades: On" => "フェード: ON",
        "Fades: Off" => "フェード: OFF",
        "Explore" => "探索",
        "Manage" => "管理",
        "Shown in Exploration: out of battle, no menu open." => "探索モード（非戦闘・メニュー未表示）で表示します。",
        "Shown in Combat: engaged, and a few seconds after." => "戦闘モード（抜刀中および終了後数秒）で表示します。",
        "Shown in Management: a menu or a window it opens has the keys." => {
            "管理モード（メニュー・ウィンドウ操作中）で表示します。"
        }
        "Pinned: shown in every mode." => "固定: すべてのモードで表示します。",
        "not open" => "未表示",
        "All modes" => "すべてのモード",
        "Drag a window to move it. Drop its edge by another window's edge to join them; joined windows move as one. Drop it on another window's title to add it as a tab. Alt+drag moves a group; right click parts a window, or takes a tab out. The buttons by a window's name pick the modes it shows in; a pinned one shows in all of them. Show narrows the screen to what one mode shows." => {
            "ドラッグでウィンドウを移動します。他ウィンドウの端に近づけて離すと連結して一緒に移動し、タイトルに重ねるとタブ化されます。Alt+ドラッグでグループ移動、右クリックで解除・タブ分離。名前の横のボタンで表示モードを切り替え、固定で常時表示できます。「表示」で特定モードのみに絞り込めます。"
        }
        "Only the windows shown in one mode, or all of them." => {
            "指定モードで表示されるウィンドウのみ、または全ウィンドウを表示します。"
        }
        "Grid: On" => "グリッド: ON",
        "Grid: Off" => "グリッド: OFF",
        "Closed Windows: Hidden" => "未表示ウィンドウ: 隠す",
        "Closed Windows: Shown" => "未表示ウィンドウ: 表示",
        "Mode Fades: On" => "モード切替フェード: ON",
        "Mode Fades: Off" => "モード切替フェード: OFF",
        "Reset Layout" => "配置を初期化",
        "Reset Modes" => "モードを初期化",
        "Not on the screen now:" => "現在画面に表示されていない項目:",
        "add as a tab" => "タブとして追加",
        "join" => "連結",
        "The chat log, and the line you type in." => "チャットログと入力欄。",
        "The name of the menu or window open now." => "現在開いているメニュー・ウィンドウ名。",
        "What the menu row or the window under the cursor does." => "選択中の項目やウィンドウの説明。",
        "Your connection to the server, and PlayOnline mail waiting." => "サーバ接続状態と PlayOnline メール通知。",
        "Your status effects and the time left on each." => "自身にかかっているステータス効果と残り時間。",
        "The zone, the time and day, your map grid, a compass and the weather." => {
            "エリア名・時刻・曜日・座標・方位・天候。"
        }
        "Your party: each member's HP, MP and TP." => "パーティメンバーの HP / MP / TP。",
        "One of your alliance's other parties." => "アライアンス内の別パーティ。",
        "What you have targeted: its name and HP." => "現在のターゲットの名前と HP。",
        "The spell or ability you are using, as it charges." => "使用中の魔法・アビリティの詠唱バー。",
        "The action you just sent, until the server takes or refuses it." => {
            "サーバが受理・拒否するまでの送信中アクション。"
        }
        "An event's or a battlefield's time left." => "イベント・バトルフィールドの残り時間。",
        "An event's objectives and their progress." => "イベント目標と進捗。",
        "The battle commands, while you are engaged." => "抜刀中の戦闘コマンド。",
        "Your starred spells, abilities and items; a click uses one." => {
            "お気に入り登録した魔法・アビリティ・アイテム。"
        }
        "The item picked in a list: its description and details." => "一覧で選択中アイテムの説明・詳細。",
        "The treasure pool: what dropped, to lot on or pass." => "戦利品の確認・ロット・パス。",
        "The main menu." => "メインメニュー。",
        "Where the main menu's pages open." => "メインメニューから開く各ウィンドウ。",
        "The categories of your magic and abilities." => "魔法・アビリティのカテゴリ一覧。",
        "The spells or abilities of a category." => "カテゴリ内の魔法・アビリティ一覧。",
        "What /check finds out about a player or a monster." => "/check で調べた対象の情報。",
        "Find and run any command (Ctrl+Space in the chat line)." => "コマンド検索・実行（チャット欄で Ctrl+Space）。",
        "The players you have blocked." => "ブラックリスト登録済みプレイヤー。",
        "Your macros: shows while Ctrl or Alt is held." => "マクロパレット（Ctrl / Alt 長押しで表示）。",
        "A map of the area around you." => "周辺ミニマップ。",
        "Wide Scan's list of what is around you." => "広域スキャンの検出一覧。",
        "Your training regime and how far along it is." => "訓練目標と進捗状況。",
        "The recast times of your spells and abilities." => "魔法・アビリティのリキャスト時間。",
        "The effects on you, with their time left." => "自身にかかっている強化効果と残り時間。",
        "The effects you put on others, with their time left." => "敵などに付与した弱体効果と残り時間。",
        "The skillchain open now, and what can close it." => "発生中の連携と繋がるウェポンスキル。",

        // ===== アカウント / 2FA ダイアログ（twofa） =====
        "This server's FINAL FANTASY XI folder" => "このサーバの FINAL FANTASY XI フォルダ",
        "Code" => "コード",
        "New password" => "新しいパスワード",
        "Again" => "再入力",
        "Enter the new password." => "新しいパスワードを入力してください。",
        "The two new passwords are not the same." => "2つの新しいパスワードが一致しません。",
        "Enter a code first." => "先にコードを入力してください。",
        "Change password" => "パスワード変更",
        "Turn on two-factor" => "二要素認証を有効化",
        "Turn off two-factor" => "二要素認証を無効化",
        "New recovery code" => "リカバリーコード再発行",
        "Game files" => "ゲームファイル",
        "Choose folder" => "フォルダを選択",
        "Use default" => "デフォルトを使う",
        "Confirm" => "確認",
        "Turn off" => "無効化",
        "Make a new code" => "新しいコードを作成",
        "Change" => "変更",
        "Copy code" => "コードをコピー",
        "Change this account's password, or turn on two-factor sign-in: logging in then also asks for a code from an authenticator app on your phone. Game files picks the game folder this server uses." => {
            "パスワードの変更や二要素認証の設定を行います。二要素認証を有効にするとログイン時に認証アプリのコードが必要になります。「ゲームファイル」ではこのサーバで使用するゲームフォルダを指定できます。"
        }
        "A server that ships its own copy of the game files (with text that follows it) can use that copy: choose its FINAL FANTASY XI folder. It is used from the next login to this server, with that folder's own macros, equip sets and map markers (its USER folder), as the server's own launcher keeps them." => {
            "独自のゲームファイルを配布するサーバでは、その FINAL FANTASY XI フォルダを指定できます。次回ログイン時からそのフォルダ（USER フォルダ内のマクロ・装備セット・マップマーカーを含む）が使用されます。"
        }
        "The current password is the login form's. Enter the new one twice, and with two-factor sign-in on, the code your authenticator app shows now." => {
            "現在のパスワードはログイン画面の入力値を使用します。新しいパスワードを2回入力し、二要素認証有効時は認証アプリのコードも入力してください。"
        }
        "Scan this with an authenticator app (or type in the key under it), then enter the 6-digit code it shows." => {
            "認証アプリでこの QR コードを読み取る（または下のキーを手入力する）と表示される 6 桁のコードを入力してください。"
        }
        "Enter the code your authenticator app shows now, or your recovery code." => {
            "認証アプリのコード、またはリカバリーコードを入力してください。"
        }
        "Change this account's password (the login form's is the current one)." => {
            "このアカウントのパスワードを変更します（現在のパスワードはログイン画面のもの）。"
        }
        "Turn on two-factor sign-in for this account." => "このアカウントの二要素認証を有効にします。",
        "Turn off two-factor sign-in (needs a code or the recovery code)." => {
            "二要素認証を無効にします（認証コードまたはリカバリーコードが必要）。"
        }
        "Replace the recovery code (needs a code or the old recovery code)." => {
            "リカバリーコードを再発行します（認証コードまたは旧リカバリーコードが必要）。"
        }
        "The game files this server uses: its own copy, or the default." => {
            "このサーバが使用するゲームファイル（専用コピーまたはデフォルト）。"
        }
        "Pick the server's FINAL FANTASY XI folder, or a folder above it." => {
            "サーバ専用の FINAL FANTASY XI フォルダ、またはその上位フォルダを選択してください。"
        }
        "This server uses the default game files again." => "このサーバは再びデフォルトのゲームファイルを使用します。",
        "Back to the account menu." => "アカウントメニューに戻ります。",
        "Back to the login form." => "ログイン画面に戻ります。",
        "The new password: 1 to 32 plain ASCII characters." => "新しいパスワード（1〜32文字の半角英数字・記号）。",
        "The new password again." => "新しいパスワードをもう一度入力してください。",
        "With two-factor sign-in on, the code your app shows; else leave it empty." => {
            "二要素認証有効時は認証アプリのコード、無効時は空欄のままにします。"
        }
        "Type the code." => "コードを入力してください。",
        "Write the recovery code down before closing this window." => {
            "このウィンドウを閉じる前にリカバリーコードを控えておいてください。"
        }
        "The server's key could not be shown as a QR code." => {
            "サーバから取得したキーを QR コードとして表示できませんでした。"
        }
        "Two-factor sign-in is on: enter the app's code in One-time code when you log in. Keep this recovery code somewhere safe; it turns two-factor sign-in off if you lose the app." => {
            "二要素認証が有効になりました。ログイン時にワンタイムコード欄へアプリのコードを入力してください。このリカバリーコードは安全な場所に保管してください（アプリ紛失時の解除に使用します）。"
        }
        "Your new recovery code (the old one no longer works):" => "新しいリカバリーコード（以前のコードは無効です）:",
        "Two-factor sign-in is off." => "二要素認証は無効になりました。",
        "The password is changed: log in with the new one." => {
            "パスワードを変更しました。新しいパスワードでログインしてください。"
        }
        "Not changed: check the password in the login form, and the code if two-factor sign-in is on." => {
            "変更できませんでした。ログイン画面のパスワードと、二要素認証有効時はコードを確認してください。"
        }
        "Unexpected reply from the login server." => "ログインサーバから予期しない応答がありました。",
        "Refused: check the password. If two-factor sign-in is on already, turn it off first." => {
            "拒否されました。パスワードを確認してください。既に二要素認証が有効な場合は先に無効化してください。"
        }
        "That code was not accepted (or the password is wrong)." => {
            "コードが受理されませんでした（またはパスワードが誤っています）。"
        }
        "This server's own folder:" => "このサーバ専用フォルダ:",
        "The default folder:" => "デフォルトフォルダ:",
        "Choose the folder in the dialog..." => "ダイアログでフォルダを選択してください...",
        "Asking the login server..." => "ログインサーバへ問い合わせ中...",

        // ===== サーバカタログダイアログ（login_catalogue） =====
        "Server catalogue" => "サーバカタログ",
        "Repository" => "リポジトリ",
        "owner/repo or GitHub URL" => "owner/repo または GitHub URL",
        "Paste the GitHub repo with catalogue/mods.json and catalogue/dats.json. Save or Enter stores it; Clear removes the saved repo for this server." => {
            "catalogue/mods.json と catalogue/dats.json を含む GitHub リポジトリを入力してください。保存／Enter で保存、クリアで削除します。"
        }
        "The mods and DAT packs offered for this server are listed in that repository." => {
            "このサーバ向けに提供される Mod と DAT パックの一覧が格納されたリポジトリを指定します。"
        }

        // ===== アップデータ（updater） =====
        "game files" => "ゲームファイル",
        "PlayOnline Viewer files" => "PlayOnline Viewer ファイル",
        "Updating game files" => "ゲームファイルを更新中",
        "Updating PlayOnline Viewer" => "PlayOnline Viewer を更新中",
        "The game's data files, from the PlayOnline patch server." => {
            "PlayOnline パッチサーバから取得するゲームデータファイル。"
        }
        "The PlayOnline Viewer's files, which a PlayOnline log-in needs current (kept, never run)." => {
            "PlayOnline ログイン時に最新状態が必要な Viewer ファイル（保持のみで起動しません）。"
        }
        "vana-client itself, from its latest release." => "vana-client 本体の最新リリース。",
        "Download and install what is checked." => "チェックを入れた項目をダウンロードして適用します。",
        "Close this window." => "このウィンドウを閉じます。",
        "Starting..." => "開始中...",
        "Please wait; you can keep this window open." => {
            "しばらくお待ちください（このウィンドウは開いたままで構いません）。"
        }
        "Nothing was updated." => "更新された項目はありませんでした。",
        "Restart" => "再起動",
        "Later" => "後で",
        "The update did not finish:" => "アップデートが完了しませんでした:",
        "Only for PlayOnline log-ins" => "PlayOnline ログイン時のみ",
        "Checking..." => "確認中...",
        "Up to date" => "最新です",
        "Could not check" => "確認できませんでした",

        // ===== リリースノート（notes） =====
        "What changed since your last version. Up / Down, Page Up / Page Down or the wheel scrolls; Enter closes." => {
            "前回バージョンからの変更点です。上 / 下・Page Up / Page Down・ホイールでスクロール、Enter で閉じます。"
        }

        // ===== 初回起動ウィザード（firstrun） =====
        "Closing vana-client stops this; the download resumes next time." => {
            "終了すると中断されますが、次回起動時にダウンロードを再開できます。"
        }
        "Closing vana-client stops this; installing starts over next time (the download is kept)." => {
            "終了すると中断されます。次回起動時にインストールをやり直します（ダウンロード済みファイルは保持されます）。"
        }
        "Closing vana-client stops this; the update picks up where it left off next time." => {
            "終了すると中断されますが、次回起動時に続きから更新を再開できます。"
        }
        "Install the game files in" => "ゲームファイルのインストール先",
        "The FINAL FANTASY XI folder" => "FINAL FANTASY XI フォルダを選択",
        "FINAL FANTASY XI game files" => "FINAL FANTASY XI ゲームファイル",
        "Change install folder..." => "インストール先を変更...",
        "Use existing game files..." => "既存のゲームファイルを使用...",
        "Download and install" => "ダウンロードしてインストール",
        "Quit" => "終了",
        "The game files are installed and up to date." => "ゲームファイルのインストールと更新が完了しました。",
        "Add vana-client to the application menu" => "アプリケーションメニューに vana-client を追加",
        "Add a shortcut to the desktop" => "デスクトップにショートカットを作成",
        "Continue" => "続ける",
        "It did not finish:" => "処理が完了しませんでした:",
        "Try again" => "やり直す",

        // ===== 設定細部（settings.rs） =====
        "Neural Rendering runs NVIDIA's DLSS 5 neural rendering network, which vana-client can't distribute: it reads the network's weights from a copy of NVIDIA's nvngx_dlssnr.dll you have (version 310.9.16 or 310.8.0). The DLL is never run. Games with DLSS 5 neural rendering include it." => {
            "ニューラルレンダリングは NVIDIA DLSS 5 ネットワークを使用しますが、vana-client は本体を配布できないため、お手元の nvngx_dlssnr.dll（310.9.16 または 310.8.0）から重みを読み込みます。DLL は実行されません。"
        }
        " Turning it on downloads the engine (12 MB) from this release." => {
            " 有効にするとこのリリースからエンジン（12 MB）をダウンロードします。"
        }
        " The engine is not in this release." => " このリリースにはエンジンが含まれていません。",
        " Looking in your Steam games..." => " Steam ゲーム内を検索中...",
        " Making the model from the DLL." => " DLL からモデルを作成中です。",
        " Downloaded: restart vana-client to turn it on." => {
            " ダウンロード完了: 有効にするには vana-client を再起動してください。"
        }
        "Pick NVIDIA's nvngx_dlssnr.dll, or a zip holding it: the model is made from it and the file is left as it is. Escape: back." => {
            "NVIDIA の nvngx_dlssnr.dll、またはそれを含む zip を選択してください（元ファイルは変更されません）。Escape: 戻る。"
        }
        "Real shadows affected. Performance will be affected." => "リアル影や描画負荷に影響します。",
        " Unavailable here: the GPU (or the OpenGL backend) has no BC texture compression." => {
            " この環境では利用不可: GPU または OpenGL バックエンドが BC テクスチャ圧縮に非対応です。"
        }
        "Enter: open the folder, or install the Lua mod's folder or archive (zip, 7z, rar). Escape: back." => {
            "Enter: フォルダを開く、または Lua Mod フォルダ／アーカイブ（zip / 7z / rar）を導入。Escape: 戻る。"
        }
        "Enter: open the folder, or install the archive (zip, 7z, rar). Escape: back." => {
            "Enter: フォルダを開く、またはアーカイブ（zip / 7z / rar）を導入。Escape: 戻る。"
        }
        "Left / Right or Tab: another page of settings." => "左 / 右 または Tab: 別の設定ページに切り替え。",
        "Pick a Lua mod's archive (zip, 7z, rar) or folder to install. It starts at the next login." => {
            "Lua Mod のアーカイブ（zip / 7z / rar）またはフォルダを選択して導入します。次回ログイン時から開始されます。"
        }
        "Pick a DAT pack archive (zip, 7z, rar) to install. Takes effect on restart." => {
            "DAT パックのアーカイブ（zip / 7z / rar）を選択して導入します。再起動後に反映されます。"
        }
        "This mod on or off. Takes effect at the next login." => "この Mod の有効 / 無効（次回ログイン時に反映）。",
        "This pack on or off. Takes effect on restart." => "このパックの有効 / 無効（再起動後に反映）。",
        "A higher pack's textures win over a lower one's. Takes effect on restart." => {
            "上位のパックのテクスチャが優先されます（再起動後に反映）。"
        }
        "Deletes this mod's folder. Its settings and saved data are kept." => {
            "この Mod のフォルダを削除します（設定と保存データは保持されます）。"
        }
        "Deletes this pack's folder." => "このパックのフォルダを削除します。",
        "Left / Right: another page of settings." => "左 / 右: 別の設定ページに切り替え。",
        "Up / Down: move the pack. Enter: place it here. Escape: put it back." => {
            "上 / 下: パック移動。Enter: 配置確定。Escape: 元に戻す。"
        }
        "A Lua mod: ON / OFF. Takes effect at the next login." => "Lua Mod の ON / OFF（次回ログイン時に反映）。",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tr_for;
    use super::*;

    #[test]
    fn ja_translates_manage_dialogs_keys() {
        let required = [
            // Mod 管理
            "Installed",
            "Get mods",
            "DATs",
            "Permissions",
            "Uninstall",
            "Update All",
            "Install",
            "Replace",
            "Run",
            "Put in Chat Line",
            "Add",
            "Clear",
            "Save",
            "Install from File...",
            "Download Standard Mods",
            // Extras / 広域スキャン
            "Recasts",
            "Buffs",
            "Debuffs",
            "None now",
            "Scan",
            "NPCs",
            "Monsters",
            "Stop tracking",
            "Track target",
            // コントローラ
            "Button Settings",
            "Button Combination Settings",
            "Buttons",
            "Menus",
            "Select / Confirm",
            "Assign",
            "Unassign",
            "Gamepad Options",
            "Settings in Use",
            // GM ウィンドウ
            "All commands",
            "Travel",
            "Player & stats",
            "Items & gil",
            "Moderation",
            "Search commands",
            "Server replies",
            // レイアウト編集 / UI モード
            "UI Modes",
            "Exploration",
            "Combat",
            "Management",
            "Pinned",
            "Pin",
            "Grid: On",
            "Reset Layout",
            "Reset Modes",
            // 独自ダイアログ
            "Change password",
            "Turn on two-factor",
            "Game files",
            "Server catalogue",
            "Repository",
            "Restart",
            "Later",
            "FINAL FANTASY XI game files",
            "Download and install",
            "Continue",
            "Try again",
        ];
        for key in required {
            let ja = tr_for(Lang::Ja, key);
            assert_ne!(ja, key, "日本語訳が未登録: {key}");
            assert!(!ja.is_empty(), "日本語訳が空文字: {key}");
        }
    }

    #[test]
    fn format_helpers_support_en_and_ja() {
        assert_eq!(mod_fill_in_for(Lang::En, "slot"), "Fill in slot.");
        assert_eq!(mod_fill_in_for(Lang::Ja, "slot"), "slot を入力してください。");
        assert_eq!(mod_update_all_for(Lang::En, 3), "Update All (3)");
        assert_eq!(mod_update_all_for(Lang::Ja, 3), "すべて更新 (3)");
        assert_eq!(mod_offer_update_all_label_for(Lang::En, 2), "Update all (2)");
        assert_eq!(mod_offer_update_all_label_for(Lang::Ja, 2), "すべて更新 (2)");
        assert_eq!(widescan_count_for(Lang::En, 4, None), "Wide Scan (4)");
        assert_eq!(widescan_count_for(Lang::Ja, 4, Some(10)), "広域スキャン (4 / 10)");
        assert_eq!(pad_input_name_for(Lang::En, -1, false), "Unassigned");
        assert_eq!(pad_input_name_for(Lang::Ja, -1, false), "未割当");
        assert_eq!(pad_input_name_for(Lang::Ja, 3, false), "A");
        assert_eq!(pad_input_name_for(Lang::Ja, 6, false), "十字キー上");
        assert_eq!(pad_input_name_for(Lang::Ja, -33, false), "左スティック Y（反転）");
        assert_eq!(gm_page_of_for(Lang::En, 1, 5), "Page 1 of 5");
        assert_eq!(gm_page_of_for(Lang::Ja, 1, 5), "1 / 5 ページ");
        assert_eq!(notes_title_for(Lang::En, "1.2.3"), "What's New in vana-client 1.2.3");
        assert_eq!(notes_title_for(Lang::Ja, "1.2.3"), "vana-client 1.2.3 の更新内容");
        assert_eq!(updater_client_available_for(Lang::En, "0.1.0", "v0.2.0", 4.5), "0.1.0 to v0.2.0 (4.5 MB)");
        assert_eq!(updater_client_available_for(Lang::Ja, "0.1.0", "v0.2.0", 4.5), "0.1.0 → v0.2.0 (4.5 MB)");
    }

    #[test]
    fn firstrun_phase_translates_all_known_phases() {
        assert_eq!(
            firstrun_phase_for(Lang::Ja, "Downloading from Square Enix (part 2 of 5)"),
            "スクウェア・エニックスからダウンロード中 (2 / 5)"
        );
        assert_eq!(firstrun_phase_for(Lang::Ja, "Unpacking installer archive"), "インストーラを展開中");
        assert_eq!(firstrun_phase_for(Lang::Ja, "Unpacking foo.cab"), "foo.cab を展開中");
        assert_eq!(firstrun_phase_for(Lang::Ja, "Installing 123 files"), "123 個のファイルをインストール中");
        assert_eq!(firstrun_phase_for(Lang::Ja, "Checking for game updates"), "ゲーム更新を確認中");
        assert_eq!(firstrun_phase_for(Lang::Ja, "Updating game files (3 of 10)"), "ゲームファイルを更新中 (3 / 10)");
        assert_eq!(firstrun_phase_for(Lang::Ja, "Cleaning up"), "一時ファイルを削除中");
        assert_eq!(firstrun_phase_for(Lang::Ja, "Installed"), "インストール完了");
        assert_eq!(
            firstrun_phase_for(Lang::En, "Downloading from Square Enix (part 2 of 5)"),
            "Downloading from Square Enix (part 2 of 5)"
        );
    }
}
