//! クライアント UI の簡易多言語（i18n）テーブルとヘルパー。
//! `config.json` の `language`（`dat::lang::client()`）が `Lang::Ja` のときに日本語を返す。

mod character_social;
mod combat_chat;
mod items_econ;
mod manage_dialogs;

use crate::dat::items::Lang;

pub use character_social::{
    element_name, macro_palette_note, macro_set_tab, region_orders_fallback, social_mail_to, social_rank,
    social_search_found, status_mentor,
};
pub use combat_chat::{
    chat_empty_tab, chat_found_lines, cmd_hint_page, out_of_range_label, palette_item_note, range_label,
    search_more_hits, target_dist_label,
};
pub use items_econ::{
    auction_bazaar_unlisted, bazaar_price_tag, equip_bag_note, loot_best, loot_short_lot, loot_your_lot,
    shop_confirm_bazaar, shop_confirm_buy, shop_confirm_sell, storage_move_qty, storage_moving,
};
pub use manage_dialogs::{
    edit_mode_now, edit_placed_by_mod, firstrun_existing_found, firstrun_gb_progress, firstrun_intro,
    firstrun_no_files_err, firstrun_phase, firstrun_shortcut_err, firstrun_unfinished_err, gm_augments_pairs,
    gm_err_needed, gm_err_order, gm_err_spaces, gm_err_too_long, gm_err_whole_number, gm_id_hint, gm_needs_level,
    gm_only_note, gm_page_of, gm_tag, mod_available_tab, mod_catalogue_err, mod_classic_dat_pack_help,
    mod_classic_update_help, mod_classic_version_out, mod_field_optional, mod_fill_in, mod_form_enter_help,
    mod_header_help_update, mod_installing_pct, mod_last_install_failed, mod_offer_catalogue_help, mod_offer_dat_help,
    mod_offer_lua_help, mod_offer_update_all_help, mod_offer_update_all_label, mod_other_owner, mod_server_dat_err,
    mod_server_list_err, mod_std_dat_err, mod_std_list_err, mod_uninstall_confirm, mod_update_all, mod_updating_pct,
    mod_version_out, modes_now, notes_title, nr_also_in, nr_downloading_classic, nr_downloading_modern, nr_drop_folder,
    nr_making_classic, nr_making_modern, nr_unavailable, nr_use_in_game, nr_use_it_help, pad_from_retail,
    pad_input_name, pad_note_assigned, pad_note_unassigned, pad_playing, pad_waiting_sec, timer_left_of,
    updater_behind, updater_checking, updater_client_available, updater_client_installed, updater_downloading_client,
    updater_files_avail, updater_files_progress, updater_game_updated, updater_mb_progress, updater_no_release,
    updater_unsigned, updater_up_to_date, updater_viewer_updated, upscaler_unavailable, widescan_count,
};

/// 現在のクライアント言語が日本語かどうか。
pub fn is_ja() -> bool {
    crate::dat::lang::client() == Lang::Ja
}

/// 英語・日本語のペアから現在言語の文字列を選ぶ。
pub fn t<'a>(en: &'a str, ja: &'a str) -> &'a str {
    if is_ja() { ja } else { en }
}

/// 指定言語で翻訳する（テストや検索など、言語を明示したい箇所向け）。
pub fn tr_for<'a>(lang: Lang, en: &'a str) -> &'a str {
    if lang == Lang::Ja { ja_str(en).unwrap_or(en) } else { en }
}

/// 現在言語で翻訳する。未登録の文字列は原文をそのまま返す。
pub fn tr(en: &str) -> &str {
    tr_for(crate::dat::lang::client(), en)
}

/// `&'static str` を保持したまま指定言語で翻訳する。
pub fn tr_static_for(lang: Lang, en: &'static str) -> &'static str {
    if lang == Lang::Ja { ja_str(en).unwrap_or(en) } else { en }
}

/// `&'static str` を保持したまま現在言語で翻訳する。
pub fn tr_static(en: &'static str) -> &'static str {
    tr_static_for(crate::dat::lang::client(), en)
}

/// ゲームマスターメニューのヘルプ文言。
pub fn gm_help(level: u8) -> String {
    if is_ja() {
        format!("現在の権限レベル ({level}) で利用できる GM コマンド。")
    } else {
        format!("GM commands for your level ({level}).")
    }
}

/// トップバーのネットワーク状態ツールチップ本文。
pub fn net_tooltip(pct: i32, sent: u64, recv: u64) -> String {
    if is_ja() {
        format!(
            "接続状態 {pct}%: サーバからの応答がない間は低下します。\nS {sent} / R {recv}: 1秒あたりの送受信バイト数。"
        )
    } else {
        format!(
            "Connection {pct}%: it falls while the server sends nothing.\nS {sent} / R {recv}: bytes sent and received a second."
        )
    }
}

/// インストール済み Mod / DAT パック件数サマリー。
pub fn mods_installed(total: usize, on: usize) -> String {
    if is_ja() { format!("{total} 件導入 / {on} 件有効") } else { format!("{total} installed, {on} on") }
}

/// 利用可能な更新件数サマリー。
pub fn updates_waiting(n: usize) -> String {
    if is_ja() {
        if n == 0 { "なし".into() } else { format!("{n} 件の更新あり") }
    } else if n == 0 {
        "none".into()
    } else {
        format!("{n} waiting")
    }
}

/// Classic 設定画面のページタイトル行ヘルプ文言。
pub fn settings_page_help(title_en: &str) -> String {
    if is_ja() {
        format!("左 / 右: {} の別ページに切り替え。", tr(title_en))
    } else {
        format!("Left / Right: another page of {}.", title_en.to_lowercase())
    }
}

/// 設定検索で該当なしだった際の文言。
pub fn nothing_matches(q: &str) -> String {
    if is_ja() {
        format!("「{q}」に一致する項目はありません。")
    } else {
        format!("Nothing matches \u{201c}{q}\u{201d}.")
    }
}

/// 設定反映タイミング注記。
pub fn when_note(next_zone: bool, restart: bool) -> &'static str {
    if next_zone {
        t(" Takes effect at the next zone load.", " 次のエリア移動時に反映されます。")
    } else if restart {
        t(" Takes effect on restart.", " クライアント再起動後に反映されます。")
    } else {
        ""
    }
}

/// 英語原文に対する日本語訳テーブル。
fn ja_str(en: &str) -> Option<&'static str> {
    core_ja_str(en)
        .or_else(|| combat_chat::ja_str(en))
        .or_else(|| items_econ::ja_str(en))
        .or_else(|| character_social::ja_str(en))
        .or_else(|| manage_dialogs::ja_str(en))
}

/// 主要メニュー・設定・共通 UI の日本語訳テーブル。
fn core_ja_str(en: &str) -> Option<&'static str> {
    Some(match en {
        // 共通 UI / ボタン / ダイアログ
        "OK" => "OK",
        "Cancel" => "キャンセル",
        "Yes" => "はい",
        "No" => "いいえ",
        "No (Vana Client)" => "いいえ (Vana Client)",
        "Back" => "戻る",
        "Exit" => "終了",
        "Edit" => "編集",
        "Reset" => "リセット",
        "Default" => "デフォルト",
        "Done" => "完了",
        "ON" => "ON",
        "OFF" => "OFF",
        "On" => "オン",
        "Off" => "オフ",
        "Show" => "表示",
        "Hide" => "非表示",
        "Hold" => "保留",
        "Random" => "ランダム",
        "Newest" => "最新",
        "Delete" => "削除",
        "Copy" => "コピー",
        "Copy Line" => "行をコピー",
        "Cut" => "切り取り",
        "Paste" => "貼り付け",
        "Select All" => "すべて選択",
        "Retry" => "リトライ",
        "Accept" => "受諾",
        "Decline" => "辞退",
        "Back to Home Point" => "ホームポイントに戻る",
        "Password:" => "パスワード:",
        "K.O." => "戦闘不能",
        "Revival" => "蘇生",
        "Details" => "詳細",
        "Retail" => "リテール",
        "Page" => "ページ",
        "Unavailable" => "利用不可",
        "Not Ready" => "準備未完了",
        "Not Here" => "未同梱",
        "Not in This Release" => "このリリースには未同梱",
        "Use It" => "これを使う",
        "Choose File..." => "ファイルを選択...",
        "Open Folder" => "フォルダを開く",

        // タイトル・ログイン・ロビー画面
        "Select Character" => "キャラクター選択",
        "Select a character to log on with." => "ログインするキャラクターを選択します。",
        "Create Character" => "キャラクター作成",
        "Create a new character." => "新しいキャラクターを作成します。",
        "Delete Character" => "キャラクター削除",
        "Delete a character." => "キャラクターを削除します。",
        "Config" => "コンフィグ",
        "Change settings." => "各種設定を変更します。",
        "Return to the previous screen." => "前の画面に戻ります。",
        "Other settings: window mode, resolution, graphics, sound and mods." => {
            "その他の設定: ウィンドウモード、解像度、描画品質、サウンド、Mod など。"
        }
        "Server Type" => "接続先種別",
        "Private" => "プライベート",
        "PlayOnline, or a private server. Left / Right or Alt+Down: change it." => {
            "PlayOnline またはプライベートサーバ。左 / 右 または Alt+下: 切り替え。"
        }
        "Server" => "サーバ",
        "The server's address." => "サーバのアドレス。",
        "The server's address. Left / Right or Alt+Down: servers used before." => {
            "サーバのアドレス。左 / 右 または Alt+下: 履歴から選択。"
        }
        "Account" => "アカウント",
        "Left / Right or Alt+Down: accounts used before on this server." => {
            "左 / 右 または Alt+下: このサーバで使用したアカウント履歴から選択。"
        }
        "The Square Enix ID the PlayOnline member is registered to." => {
            "PlayOnline メンバーが登録されているスクウェア・エニックス ID。"
        }
        "The Square Enix ID. Left / Right or Alt+Down: IDs used before." => {
            "スクウェア・エニックス ID。左 / 右 または Alt+下: 履歴から選択。"
        }
        "PlayOnline ID" => "PlayOnline ID",
        "The member's PlayOnline ID: four letters and four digits." => "PlayOnline ID（英字4文字と数字4桁）。",
        "POL password" => "POL パスワード",
        "The member's PlayOnline password (15 characters at most)." => "PlayOnline パスワード（最大15文字）。",
        "Square Enix ID" => "スクエニ ID",
        "Password" => "パスワード",
        "The Square Enix account's password." => "スクウェア・エニックス アカウントのパスワード。",
        "One-time code" => "ワンタイムコード",
        "One-time pass." => "ワンタイムパス",
        "trusted" => "信頼済み",
        "only with 2FA" => "2FA 利用時のみ",
        "with a token only" => "トークン利用時のみ",
        "The six digits of the security token or app, for an account that uses one." => {
            "セキュリティトークンまたは認証アプリの6桁コード（利用アカウントのみ）。"
        }
        "Remember password" => "パスワードを記憶",
        "Trust this computer" => "この PC を信頼",
        "Update" => "アップデート",
        "Log in" => "ログイン",
        "Create account" => "アカウント作成",
        "Catalogue" => "カタログ",
        "Enter: use it. Escape: close." => "Enter: 決定。Escape: 閉じる。",
        "Enter: use it. Delete: forget it and its password. Escape: close." => {
            "Enter: 決定。Delete: 履歴とパスワードを削除。Escape: 閉じる。"
        }
        "Square Enix accounts are made on Square Enix's website." => {
            "スクウェア・エニックス アカウントは公式サイトで作成してください。"
        }
        "Update the game files or vana-client." => "ゲームファイルまたは vana-client を更新します。",
        "With two-factor sign-in: log in once with the code, then this computer needs none until the server stops trusting it." => {
            "二要素認証有効時: 一度コードでログインすると、サーバが信頼を解除するまでこの PC では入力を省略できます。"
        }
        "Set the GitHub repository for this server's mod and DAT catalogue." => {
            "このサーバの Mod / DAT カタログ用 GitHub リポジトリを設定します。"
        }
        "Enter the PlayOnline ID and password and the Square Enix ID and password first." => {
            "先に PlayOnline ID・パスワードとスクエニ ID・パスワードを入力してください。"
        }
        "Enter the server, account name and password first." => {
            "先にサーバ・アカウント名・パスワードを入力してください。"
        }
        "Keep the passwords on this computer, encrypted, and fill them in next time." => {
            "パスワードを暗号化してこの PC に保存し、次回から自動入力します。"
        }
        "Change this account's password, or turn two-factor sign-in (a code from an authenticator app) on or off." => {
            "パスワード変更や二要素認証（認証アプリ）の有効 / 無効を設定します。"
        }
        "Log in with this account." => "このアカウントでログインします。",
        "Create a new account on this server with the account name and password above." => {
            "入力したアカウント名とパスワードで新規アカウントを作成します。"
        }
        "Exit the game." => "ゲームを終了します。",
        "Enter your account information to log in." => "アカウント情報を入力してログインしてください。",
        "Settings" => "設定",
        "Extras" => "拡張機能",
        "Title Screen" => "タイトル画面",
        "Open" => "開く",

        // メインコマンドメニュー
        "Menu" => "メニュー",
        "Status" => "ステータス",
        "Equipment" => "装備変更",
        "Customization" => "カスタマイズ",
        "Items" => "アイテム",
        "Magic" => "魔法",
        "Abilities" => "アビリティ",
        "Mog House" => "モグハウス",
        "Social" => "ソーシャル",
        "Journal" => "クエスト・ミッション",
        "Map" => "マップ",
        "World" => "ワールド",
        "Synthesis" => "合成",
        "System" => "システム",
        "Game Master" => "ゲームマスター",
        "Party" => "パーティ",
        "Trade" => "トレード",
        "Linkshell" => "リンクシェル",
        "Search" => "サーチ",
        "Communication" => "コミュニケーション",
        "View House" => "レイアウト",
        "Set Bazaar" => "バザー設定",
        "Missions" => "ミッション",
        "Quests" => "クエスト",
        "Records of Eminence" => "エミネンス・レコード",
        "View your Records of Eminence objectives and progress." => "エミネンス・レコードの目標と進捗を確認します。",
        "Key Items" => "だいじなもの",
        "Region Info" => "リージョン情報",
        "Current Time" => "現在時刻",
        "Macros" => "マクロ",
        "Help Desk" => "ヘルプデスク",
        "Log Out" => "ログアウト",
        "Shut Down" => "シャットダウン",

        // トップバー
        "Help" => "ヘルプ",
        "Network" => "ネットワーク",
        "Help Desk reply" => "ヘルプデスク返信",

        // 右クリックメニュー
        "Use" => "使う",
        "Drop" => "捨てる",
        "Sort" => "整理",
        "Move to..." => "移動先...",
        "No bag takes it here" => "ここでは移動できるかばんがありません",
        "Target" => "ターゲット",
        "Talk" => "話す",
        "Attack" => "攻撃",
        "Check" => "調べる",
        "Tell" => "テル",
        "Invite to Party" => "パーティに誘う",
        "Focus Target" => "フォーカスターゲット",
        "Mog Satchel" => "モグサッチェル",
        "Mog Sack" => "モグサック",
        "Mog Case" => "モグケース",
        "Mog Wardrobe" => "モグワードローブ",
        "Mog Wardrobe 2" => "モグワードローブ2",
        "Mog Wardrobe 3" => "モグワードローブ3",
        "Mog Wardrobe 4" => "モグワードローブ4",
        "Mog Wardrobe 5" => "モグワードローブ5",
        "Mog Wardrobe 6" => "モグワードローブ6",
        "Mog Wardrobe 7" => "モグワードローブ7",
        "Mog Wardrobe 8" => "モグワードローブ8",

        // HUD 基本ラベル・レイアウトエディタ
        "Solo" => "ソロ",
        "Alliance" => "アライアンス",
        "Casting" => "詠唱中",
        "Time" => "時間",
        "Time Left" => "残り時間",
        "Focus" => "フォーカス",
        "Location" => "現在地",
        "Chat" => "チャット",
        "Menu Title" => "メニュータイトル",
        "Help Bar" => "ヘルプバー",
        "Status Icons" => "ステータスアイコン",
        "Alliance 1" => "アライアンス1",
        "Alliance 2" => "アライアンス2",
        "Cast Bar" => "詠唱バー",
        "Pending Action" => "送信中アクション",
        "Countdown" => "カウントダウン",
        "Objective" => "目標進捗",
        "Action Menu" => "アクションメニュー",
        "Favourites" => "お気に入り",
        "Item Info" => "アイテム情報",
        "Treasure Pool" => "戦利品",
        "Main Menu" => "メインメニュー",
        "Command Window" => "コマンドウィンドウ",
        "Magic Categories" => "魔法カテゴリ",
        "Spell List" => "魔法一覧",
        "Command Palette" => "コマンドパレット",
        "Block List" => "ブラックリスト",
        "Macro Palette" => "マクロパレット",
        "Wide Scan" => "広域スキャン",

        // Settings タブ（Classic）
        "General" => "一般",
        "Screen" => "画面",
        "Textures" => "テクスチャ",
        "Effects" => "エフェクト",
        "Sound" => "サウンド",
        "Misc." => "その他",
        "Client" => "クライアント",
        "Controls" => "操作",
        "Graphics" => "グラフィック",
        "Upscaling" => "アップスケーリング",
        "DAT Packs" => "DAT パック",
        "Mods" => "Mod",
        "Maps" => "マップ",
        "Timers" => "タイマー",
        "Battle" => "バトル",

        // Modern Settings グループ・ページ・見出し
        "Game" => "ゲーム",
        "Input" => "入力",
        "Gameplay" => "ゲームプレイ",
        "Interface" => "インターフェース",
        "Chat & Log" => "チャット・ログ",
        "Display" => "表示",
        "Image Quality" => "画質",
        "Lighting & Shadows" => "光・影",
        "Characters & World" => "キャラ・ワールド",
        "Effects & Colour" => "エフェクト・色調",
        "Mouse & Cursor" => "マウス・カーソル",
        "Camera & Keys" => "カメラ・キー",
        "Controller" => "コントローラ",
        "Startup & Account" => "起動・アカウント",
        "Targeting" => "ターゲティング",
        "Inventory & Equipment" => "所持品・装備",
        "Look" => "外観",
        "Party & Target" => "パーティ・ターゲット",
        "Other" => "その他",
        "Filters" => "フィルタ",
        "Colours" => "配色",
        "Window" => "ウィンドウ",
        "Scaling" => "スケーリング",
        "Brightness" => "明るさ",
        "Edges & Stability" => "輪郭・安定化",
        "Lights" => "光源",
        "Shadows" => "影",
        "Characters" => "キャラクター",
        "Volume" => "音量",
        "Output" => "出力",
        "Mouse" => "マウス",
        "Camera" => "カメラ",
        "Keyboard" => "キーボード",
        "Movement" => "移動",
        "Startup" => "起動",

        // Modern Settings サブページ・検索・操作ヒント
        "Chat Filters" => "チャットフィルタ",
        "Font Colors" => "フォントカラー",
        "Choose which kinds of chat and battle messages show in the log." => {
            "ログに表示するチャットやバトルメッセージの種類を選択します。"
        }
        "Choose whose visual effects you see: yours, your party's and other players'." => {
            "自分・パーティ・他プレイヤーのうち、誰のエフェクトを表示するか選択します。"
        }
        "Choose the colour of each kind of chat and battle message." => {
            "チャットやバトルメッセージの種類ごとの表示色を選択します。"
        }
        "Type to search" => "キーワードで検索",
        "Retail only" => "リテールのみ",
        "Pick a setting to see what it does." => "設定項目を選ぶと説明が表示されます。",
        "Pick a setting to see what it does. Escape clears the search." => {
            "設定項目を選ぶと説明が表示されます。Escape で検索をクリアします。"
        }
        "Up / Down: a setting. Left / Right: change it. Type to search. Ctrl+R: Retail only." => {
            "上 / 下: 項目選択。左 / 右: 変更。文字入力: 検索。Ctrl+R: リテールのみ切替。"
        }
        "Up / Down: a setting. Left / Right: change it. Backspace: delete a letter. Escape: clear the search." => {
            "上 / 下: 項目選択。左 / 右: 変更。Backspace: 1文字削除。Escape: 検索クリア。"
        }
        "Up / Down: a function. Press a key to give it that key; its key again takes it off. Escape: back." => {
            "上 / 下: 機能選択。キーを押すと割り当て（同じキーで解除）。Escape: 戻る。"
        }
        "Up / Down: a colour and its hue, saturation and brightness; Left / Right change them. The mouse: the square and the strip." => {
            "上 / 下: 色・色相・彩度・明度。左 / 右: 調整。マウスでも直接選択できます。"
        }
        "Enter: open the Controller window. Escape: close." => {
            "Enter: コントローラ設定ウィンドウを開く。Escape: 閉じる。"
        }
        "Enter: open the Mods window (also /lua mods). Escape: close." => {
            "Enter: Mod 管理ウィンドウを開く（/lua mods でも可）。Escape: 閉じる。"
        }
        "Button assignments, the gamepad options and the stick dead zone are in the Controller window, Vana Client's copy of the retail Gamepad Config tool." => {
            "ボタン割り当て、ゲームパッド設定、スティックの遊びはコントローラ設定ウィンドウで変更できます。"
        }
        "Open Controller Window ›" => "コントローラ設定を開く ›",
        "Opens the Controller window: press a button on the pad to give it to a function, as retail's Gamepad Config tool does." => {
            "コントローラ設定ウィンドウを開きます。ボタンを押して機能を割り当てられます。"
        }
        "Lua mods and DAT packs are managed in the Mods window: each mod's settings, commands and permissions, our standard mods to install, and the DAT packs." => {
            "Lua Mod と DAT パックの管理（個別設定・コマンド・権限・標準 Mod の導入・DAT パック）は Mod 管理ウィンドウで行います。"
        }
        "Open Mods Window ›" => "Mod 管理を開く ›",
        "Opens the Mods window. Also /lua mods." => "Mod 管理ウィンドウを開きます（/lua mods でも開けます）。",
        "Lua mods" => "Lua Mod",
        "DAT packs" => "DAT パック",
        "Updates" => "更新",
        "Hue" => "色相",
        "Saturation" => "彩度",
        "Reset keyboard assignment to default?" => "キー割り当てを初期設定に戻しますか？",

        // Settings 項目ラベル・選択肢
        "Language" => "言語",
        "Client and game text language (Japanese, English, German, French)." => {
            "クライアント UI とゲーム内テキストの表示言語（日本語・英語・ドイツ語・フランス語）。"
        }
        "Window Mode" => "ウィンドウモード",
        "Full screen, a window, or a borderless window at your chosen size or the size of your desktop." => {
            "フルスクリーン、ウィンドウ、またはボーダーレス表示を切り替えます。"
        }
        "Full Screen" => "フルスクリーン",
        "Windowed" => "ウィンドウ",
        "Borderless" => "ボーダーレス",
        "Desktop" => "デスクトップ",
        "MIP Mapping" => "ミップマップ",
        "Uses smaller copies of textures on things far away, which stops distant ground and walls from shimmering." => {
            "遠方のテクスチャに縮小版を使用し、地面や壁のちらつきを抑えます。"
        }
        "Gamma Base" => "ガンマベース",
        "Overall brightness. The Gameplay page's red, green and blue brightness sliders are added on top." => {
            "全体の明るさ。ゲームプレイの赤・緑・青スライダが加算されます。"
        }
        "Resolution" => "解像度",
        "The size of the game window." => "ゲームウィンドウのサイズ。",
        "Monitor" => "モニター",
        "Which monitor the game opens on (not retail)." => "ゲームを開くモニター（独自設定）。",
        "GPU" => "GPU",
        "Which graphics card draws the game. Default picks the faster one in laptops with two (not retail)." => {
            "描画に使用するグラフィックカード。Default は高性能側を自動選択します（独自設定）。"
        }
        "Background" => "バックグラウンド解像度",
        "How sharp the 3D world is drawn. Set it higher than the window for a sharper picture at a cost in speed, or lower for speed." => {
            "3D 世界の描画解像度。ウィンドウより大きくすると精細になりますが負荷が増えます。"
        }
        "Menu Size" => "メニューサイズ",
        "The size menus and text are drawn at before they are stretched to the window. Smaller numbers make menus bigger." => {
            "メニューや文字の基準描画サイズ。小さい値ほど大きく表示されます。"
        }
        "3D Aspect" => "3D アスペクト比",
        "Window keeps the 3D world in proportion to the window. Config uses the shape set in the game's config tool, as retail does." => {
            "Window はウィンドウ比率を維持し、Config はリテール同様にコンフィグ設定の比率を使用します。"
        }
        "Draw Distance" => "描画距離",
        "How far away scenery, characters and effects still appear. Retail is the game's distance, the others reach farther (not retail)." => {
            "地形・キャラクター・エフェクトを描画する距離。Retail は本家準拠（独自設定）。"
        }
        "Unlimited" => "無制限",
        "2-D Mapping" => "2D マッピング",
        "Texture quality. High and Low save video memory, Full is the sharpest." => {
            "テクスチャ品質。High / Low は VRAM を節約し、Full は最も鮮明になります。"
        }
        "Map quality. Compressed saves memory, Full is the sharpest." => {
            "マップ画像の品質。Compressed は省メモリ、Full は最も鮮明になります。"
        }
        "Fonts" => "フォント",
        "Text quality. Higher is sharper." => "文字品質。高いほど鮮明になります。",
        "Compressed" => "圧縮",
        "Full" => "フル",
        "High" => "高",
        "Medium" => "中",
        "Low" => "低",
        "Material Maps" => "マテリアルマップ",
        "Gives textures bumps and shine from a material pack (installed beside the game as materials), lit by the sun, the moon and lamps. Higher makes the bumps deeper. Not retail." => {
            "マテリアルパックにより凹凸や光沢を追加します。高いほど質感が強調されます（独自設定）。"
        }
        "Lamp Lights" => "ランプ光源",
        "Baked keeps the lamplight painted onto the walls, as retail. Real makes the lamps give off light (not retail)." => {
            "Baked は本家通りの焼き込み光、Real はランプを動的光源として発光させます（独自設定）。"
        }
        "Baked" => "ベイク",
        "Real" => "リアル",
        "Light Shading" => "ライティング補間",
        "Retail lights the world from lamps at the corners of its triangles, cut off sharply at a light's reach. Smooth lights every pixel and fades the edge out (not retail)." => {
            "Retail は頂点単位、Smooth はピクセル単位で滑らかに減衰させます（独自設定）。"
        }
        "Smooth" => "スムーズ",
        "Normal" => "標準",
        "Environment Animation" => "環境アニメーション",
        "Makes grass, trees and other plants sway. Smooth sways them more smoothly than Normal." => {
            "草木などの揺れ表現。Smooth は Normal より滑らかに動きます。"
        }
        "Bump Mapping" => "バンプマッピング",
        "Gives some walls and floors a raised, textured look. Off also lights them a little differently." => {
            "一部の壁や床に凹凸感を与えます。"
        }
        "Graphics Stabilization" => "描画安定化",
        "Retail's fix for glitches on some old graphics cards. It only changes the moving shine some spells and effects put on characters. Leave it Off unless that shine looks broken." => {
            "一部の旧世代 GPU 向けの不具合回避設定。通常は OFF のままで問題ありません。"
        }
        "3D LCD Mode" => "3D LCD モード",
        "Draws the game for 3D screens that need two side-by-side pictures. Leave it Off on a normal screen." => {
            "サイドバイサイド方式の 3D 液晶向け表示。通常は OFF にしてください。"
        }
        "Turns all sound on or off." => "すべてのサウンドの有効 / 無効を切り替えます。",
        "Sound Effect Channels" => "効果音同時発音数",
        "How many sound effects can play at the same time. More means fewer sounds are cut off." => {
            "同時に再生できる効果音の数。増やすと音が途切れにくくなります。"
        }
        "Sound in Background" => "バックグラウンド再生",
        "Keeps playing sound while you are in another window." => "別ウィンドウ操作中もサウンドを再生し続けます。",
        "Music Volume" => "BGM 音量",
        "Music volume at the title screen. In game, use the sliders on the Gameplay page." => {
            "タイトル画面での BGM 音量。ゲーム中はゲームプレイ設定で調整します。"
        }
        "Sound Effects Volume" => "効果音音量",
        "Sound effects volume at the title screen. In game, use the sliders on the Gameplay page." => {
            "タイトル画面での効果音音量。ゲーム中はゲームプレイ設定で調整します。"
        }
        "Hardware Mouse" => "ハードウェアマウス",
        "Uses your system's mouse pointer with the game's cursor images, instead of a cursor the game draws." => {
            "ゲーム内描画の代わりに OS 標準のマウスカーソル機構を使用します。"
        }
        "Cursor Size" => "カーソルサイズ",
        "How big the game's cursor is, when Hardware Mouse is Off. Auto makes it bigger in bigger windows (not retail)." => {
            "ハードウェアマウス OFF 時のカーソルサイズ。Auto は解像度に応じて調整します（独自設定）。"
        }
        "Auto" => "自動",
        "Keys Hide the Cursor" => "キー操作時にカーソルを隠す",
        "On, as the game does, a key press hides the mouse cursor until the mouse moves. Off keeps it shown while you walk with the keys (not retail)." => {
            "ON 時は本家同様キー入力でカーソルを隠し、OFF 時は移動中も表示を維持します（独自設定）。"
        }
        "Opening Movie" => "オープニングムービー",
        "Plays the opening movie before the title screen. Any key skips it." => {
            "タイトル画面前にオープニングムービーを再生します（任意のキーでスキップ）。"
        }
        "Simple Character Creation" => "簡易キャラクター作成",
        "Shows flat pictures instead of 3D models during character creation." => {
            "キャラクター作成時に 3D モデルではなく静止画を表示します。"
        }
        "Screenshot Size" => "スクリーンショットサイズ",
        "Also saves each screenshot at your screen's size, in ffxiuser/screenshots." => {
            "スクリーンショットを画面サイズでも保存します（ffxiuser/screenshots）。"
        }
        "Send Rate" => "送信レート",
        "How often the client sends to a private server, which answers each time: faster brings what happens around you sooner. A PlayOnline sign-in keeps the game's rate (not retail)." => {
            "プライベートサーバへの位置情報送信頻度（PlayOnline 接続時は本家準拠・独自設定）。"
        }
        "Frame Limit" => "フレーム上限",
        "The most frames drawn each second. The game itself always runs at the same speed." => {
            "1秒あたりの最大描画フレーム数。ゲーム内部速度は変わりません。"
        }
        "Anisotropic Filtering" => "異方性フィルタリング",
        "Keeps ground and walls sharp when you look at them at a slant. Higher is sharper." => {
            "斜め方向から見た地面や壁のテクスチャを鮮明に保ちます。"
        }
        "Party TP" => "パーティ TP 表示",
        "Shows each member's TP in the party window." => "パーティウィンドウに各メンバーの TP を表示します。",
        "Classic uses the game's windows. Modern uses the new windows where there is one (not retail)." => {
            "Classic は本家準拠のウィンドウ、Modern は新しい UI を使用します（独自設定）。"
        }
        "Classic" => "クラシック",
        "Modern" => "モダン",
        "Interface Size" => "UI サイズ",
        "How big the modern windows are (not retail)." => "モダン UI ウィンドウの表示倍率（独自設定）。",
        "Panel Opacity" => "パネル不透明度",
        "How see-through the modern windows' backgrounds are (not retail)." => {
            "モダン UI ウィンドウ背景の不透明度（独自設定）。"
        }
        "UI Setup" => "UI レイアウト",
        "Each character and job keeps its modern windows. Reset puts this one's back where they started; From copies another's places, modes and chat window settings. Pick one, then press Enter or click (not retail)." => {
            "キャラ・ジョブごとのモダン UI 配置を管理します。Reset で初期化、From で別設定をコピーできます（独自設定）。"
        }
        "As Moved" => "現在のまま",
        "Theme" => "テーマ",
        "How the modern windows look. Themes are folders or .toml files in the themes folder of vana-client's data (not retail)." => {
            "モダン UI の外観テーマ。データフォルダ内の themes から読み込まれます（独自設定）。"
        }
        "Edit Layout" => "レイアウト編集",
        "Shows every window, open or not, to move them and join them to each other: drop a window's edge on another's to join them, and the group then moves as one. Escape or Done ends it; /uiedit opens it too (not retail)." => {
            "全ウィンドウの配置やドッキングを編集します（/uiedit でも開けます・独自設定）。"
        }
        "Character Shadows" => "キャラクターの影",
        "Retail gives characters the game's simple shadows. Real makes characters cast proper shadows from the sun and moon, and from lamps when Lamp Lights is Real (not retail)." => {
            "Retail は簡易影、Real は太陽・月・ランプによる実影を描画します（独自設定）。"
        }
        "Shadow Quality" => "影の品質",
        "How sharp Real shadows are. Higher is sharper and uses more video memory (not retail)." => {
            "リアル影の解像度。高いほど鮮明になりますが VRAM を消費します（独自設定）。"
        }
        "Ambient Occlusion" => "アンビエントオクルージョン",
        "Adds soft shade in corners and creases of the world, so buildings look more solid (not retail)." => {
            "建物の隅や段差に自然な陰影を追加し、立体感を高めます（独自設定）。"
        }
        "Colour Grading" => "カラーグレーディング",
        "Gives the 3D world a colour tint. Menus and text keep their colours (not retail)." => {
            "3D 画面に色調補正を適用します。メニューや文字の色は変わりません（独自設定）。"
        }
        "Vivid" => "鮮やか",
        "Warm" => "暖色",
        "Cool" => "寒色",
        "Film" => "フィルム",
        "Anti-aliasing" => "アンチエイリアス",
        "Smooths jagged edges in the 3D world. Menus and text are left alone (not retail). For even smoother edges, set Background higher than the window." => {
            "3D 画面のジャギーを滑らかにします。メニューや文字は対象外です（独自設定）。"
        }
        "Draws the 3D world at a lower resolution and rebuilds the detail from the frames before (AMD FidelityFX Super Resolution 3.1). Quality draws at 67% of the window size, Balanced 59%, Performance 50%, Ultra Performance 33%; Native AA keeps the full size and only smooths edges. External hands the frames to an upscaling engine installed beside the game. Menus and text stay sharp (not retail)." => {
            "AMD FSR 3.1 等で 3D 描画をアップスケールします。メニューや文字は鮮明なまま維持されます（独自設定）。"
        }
        "External" => "外部エンジン",
        "Upscaling Sharpness" => "シャープネス",
        "How much the upscaled picture is sharpened (AMD FidelityFX RCAS). Off leaves it soft (not retail)." => {
            "アップスケール後の輪郭強調の強さ（AMD RCAS・独自設定）。"
        }
        "Neural Rendering" => "ニューラルレンダリング",
        "Runs a neural network over the 3D world each frame, before the upscaling. Costs a lot of GPU time (not retail)." => {
            "毎フレーム 3D 画面にニューラルネットワークを適用します（高負荷・独自設定）。"
        }
        "Gamepad" => "ゲームパッド",
        "Lets you play with a game controller. The button layout follows the game's pad config tool." => {
            "ゲームコントローラでの操作を有効にします。"
        }
        "Stick Dead Zone" => "スティックデッドゾーン",
        "How far you must push a stick before it moves you. Raise it if you drift with the stick let go. 33% matches retail (not retail)." => {
            "スティック入力の遊び幅。ドリフトが出る場合は上げてください（33% が本家準拠・独自設定）。"
        }
        "Mouse Camera Speed" => "マウスカメラ速度",
        "How fast the camera turns when you hold a mouse button and move the mouse. Lower it if the camera spins too fast. Controllers are not affected (not retail)." => {
            "マウスドラッグ時のカメラ回転速度（コントローラには影響しません・独自設定）。"
        }
        "Movement Rate" => "移動更新レート",
        "How many times a second your character moves and turns, with a stick or the keyboard: 30 as the game runs, or 60 as it does with a frame rate add-on (not retail)." => {
            "キャラクター移動・旋回の更新頻度（30 は本家準拠、60 は高フレームレート向け・独自設定）。"
        }
        "Minimap Position" => "ミニマップ位置",
        "Puts the minimap in the top right, moving aside for open menus, or in the top left below the cast bar." => {
            "ミニマップの表示位置（右上または左上）。"
        }
        "Top Right" => "右上",
        "Top Left" => "左上",
        "Minimap Size" => "ミニマップサイズ",
        "How big the minimap is." => "ミニマップの大きさ。",
        "Small" => "小",
        "Large" => "大",
        "Timers Position" => "タイマー位置",
        "Docks the timers window on the left, on the right above the party list, or at the top." => {
            "タイマーウィンドウの固定位置（左・右・上）。"
        }
        "Left" => "左",
        "Right" => "右",
        "Top" => "上",

        // Modern Settings のリテール見出し・オーバーライド・選択肢
        "Gamma Adjustment: Red" => "ガンマ調整: 赤",
        "Gamma Adjustment: Green" => "ガンマ調整: 緑",
        "Gamma Adjustment: Blue" => "ガンマ調整: 青",
        "Inventory: Auto-sort" => "アイテム: 自動整理",
        "Inventory: Sort Type" => "アイテム: 整理方式",
        "Type 1 sorts by category. Type 2 keeps the order and gathers copies of an item beside the first." => {
            "方式1はカテゴリ順、方式2は現在の並びを維持したまま同じアイテムをまとめます。"
        }
        "Camera Behind You: Up / Down" => "後方カメラ: 上下",
        "Inverts the up / down turn of the camera behind you (the mouse and the camera keys)." => {
            "後方カメラの上下回転を反転します（マウス・カメラキー）。"
        }
        "Camera Behind You: Left / Right" => "後方カメラ: 左右",
        "Inverts the left / right turn of the camera behind you (the mouse and the camera keys)." => {
            "後方カメラの左右回転を反転します（マウス・カメラキー）。"
        }
        "First Person: Up / Down" => "一人称カメラ: 上下",
        "Inverts looking up and down in first person (the mouse and the camera keys)." => {
            "一人称視点の上下操作を反転します（マウス・カメラキー）。"
        }
        "First Person: Left / Right" => "一人称カメラ: 左右",
        "Inverts looking left and right in first person (the mouse and the camera keys)." => {
            "一人称視点の左右操作を反転します（マウス・カメラキー）。"
        }
        "Camera Keys: Up / Down" => "カメラキー: 上下",
        "The camera keys' up / down: Same as the rows above (as the mouse), or Normal or Inverted for the keys alone, in both views." => {
            "カメラキーの上下操作。Same はマウスと同じ、Normal / Inverted はキー単独の設定。"
        }
        "Camera Keys: Left / Right" => "カメラキー: 左右",
        "The camera keys' left / right: Same as the rows above (as the mouse), or Normal or Inverted for the keys alone, in both views." => {
            "カメラキーの左右操作。Same はマウスと同じ、Normal / Inverted はキー単独の設定。"
        }
        "Same" => "同じ",
        "Inverted" => "反転",
        "Compact" => "コンパクト",
        "Standard" => "標準",
        "Type 1" => "タイプ1",
        "Type 2" => "タイプ2",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_returns_source_unchanged() {
        assert_eq!(tr_for(Lang::En, "Status"), "Status");
        assert_eq!(tr_for(Lang::En, "Language"), "Language");
        assert_eq!(tr_for(Lang::En, "Unknown key"), "Unknown key");
        assert_eq!(tr_static_for(Lang::En, "Log in"), "Log in");
    }

    #[test]
    fn ja_translates_core_menus_and_settings() {
        let required = [
            // タイトル・ログイン・ロビー
            "Select Character",
            "Create Character",
            "Delete Character",
            "Server Type",
            "Private",
            "Remember password",
            "Trust this computer",
            "Log in",
            "Create account",
            // コマンドメニュー
            "Menu",
            "Status",
            "Equipment",
            "Items",
            "Magic",
            "Abilities",
            "Social",
            "Journal",
            "Map",
            "Synthesis",
            "System",
            "Log Out",
            "Shut Down",
            // トップバー・HUD・右クリック
            "Help",
            "Network",
            "Solo",
            "Party",
            "Alliance",
            "Casting",
            "Use",
            "Drop",
            "Sort",
            "Move to...",
            "Copy Line",
            // Settings
            "Settings",
            "Language",
            "Interface",
            "Window Mode",
            "Resolution",
            "Character Shadows",
            "Retail only",
            "Type to search",
        ];
        for key in required {
            let ja = tr_for(Lang::Ja, key);
            assert_ne!(ja, key, "日本語訳が未登録: {key}");
            assert!(!ja.is_empty(), "日本語訳が空文字: {key}");
        }
        assert_eq!(tr_for(Lang::Ja, "Unknown key"), "Unknown key");
    }
}
