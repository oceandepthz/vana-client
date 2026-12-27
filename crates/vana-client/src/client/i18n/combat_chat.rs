//! チャット・戦闘・アクション・魔法/アビリティリスト・お気に入り・コマンドパレットの日本語訳とフォーマット関数。

use crate::dat::items::Lang;

/// チャットタブが空のときに表示する案内文（指定言語版）。
fn chat_empty_tab_for(lang: Lang, tab_name_en: &str) -> String {
    if lang == Lang::Ja {
        format!("{tab_name_en} のメッセージはありません。「All」に全メッセージが表示されます。")
    } else {
        format!("No {tab_name_en} messages. All shows everything.")
    }
}

/// チャットタブが空のときに表示する案内文。
pub fn chat_empty_tab(tab_name_en: &str) -> String {
    chat_empty_tab_for(crate::dat::lang::client(), tab_name_en)
}

/// フルログ検索のヒット件数表示（指定言語版）。
fn chat_found_lines_for(lang: Lang, count: usize) -> String {
    if lang == Lang::Ja { format!("{count} 件") } else { format!("{count} lines") }
}

/// フルログ検索のヒット件数表示。
pub fn chat_found_lines(count: usize) -> String {
    chat_found_lines_for(crate::dat::lang::client(), count)
}

/// チャット入力のコマンド候補ページ表示（指定言語版）。
fn cmd_hint_page_for(lang: Lang, shown: usize, total: usize) -> String {
    if lang == Lang::Ja {
        format!("{shown} / {total} 件 (↑ / ↓)")
    } else {
        format!("{shown} of {total} (Up / Down)")
    }
}

/// チャット入力のコマンド候補ページ表示。
pub fn cmd_hint_page(shown: usize, total: usize) -> String {
    cmd_hint_page_for(crate::dat::lang::client(), shown, total)
}

/// リスト検索の追加件数案内（指定言語版）。
fn search_more_hits_for(lang: Lang, n: usize) -> String {
    if lang == Lang::Ja {
        format!("他 {n} 件: 文字を追加して絞り込んでください。")
    } else {
        format!("{n} more: type more to narrow it.")
    }
}

/// リスト検索の追加件数案内。
pub fn search_more_hits(n: usize) -> String {
    search_more_hits_for(crate::dat::lang::client(), n)
}

/// 魔法・アビリティの射程表示（指定言語版）。
fn range_label_for(lang: Lang, range: f32) -> String {
    if lang == Lang::Ja { format!("射程 {range:.0}") } else { format!("Range {range:.0}") }
}

/// 魔法・アビリティの射程表示。
pub fn range_label(range: f32) -> String {
    range_label_for(crate::dat::lang::client(), range)
}

/// 現在ターゲットまでの距離表示（指定言語版）。
fn target_dist_label_for(lang: Lang, dist: f32) -> String {
    if lang == Lang::Ja { format!("距離 {dist:.1}") } else { format!("Target {dist:.1}") }
}

/// 現在ターゲットまでの距離表示。
pub fn target_dist_label(dist: f32) -> String {
    target_dist_label_for(crate::dat::lang::client(), dist)
}

/// ターゲット射程外警告（指定言語版）。
fn out_of_range_label_for(lang: Lang, dist: f32) -> String {
    if lang == Lang::Ja {
        format!("ターゲットが射程外です ({dist:.1})。")
    } else {
        format!("Target out of range ({dist:.1}).")
    }
}

/// ターゲット射程外警告。
pub fn out_of_range_label(dist: f32) -> String {
    out_of_range_label_for(crate::dat::lang::client(), dist)
}

/// コマンドパレットのアイテム注記（指定言語版）。
fn palette_item_note_for(lang: Lang, n: u32) -> String {
    if lang == Lang::Ja {
        if n > 1 { format!("アイテム · {n}") } else { "アイテム".into() }
    } else if n > 1 {
        format!("item · {n}")
    } else {
        "item".into()
    }
}

/// コマンドパレットのアイテム注記。
pub fn palette_item_note(n: u32) -> String {
    palette_item_note_for(crate::dat::lang::client(), n)
}

/// チャット・戦闘・アクション系の英語原文に対する日本語訳テーブル。
/// ※ `core_ja_str` に登録済みのキー（"Party", "Linkshell", "Magic", "Abilities",
/// "Items", "Check", "Trade", "On", "Off", "Yes", "No", "Alliance", "Talk",
/// "Tell", "Attack", "Chat", "Battle", "Favourites", "Communication" 等）はそちらが優先される。
pub(super) fn ja_str(en: &str) -> Option<&'static str> {
    Some(match en {
        // ステータス・ソーシャル等（チャットタブ側では i18n::tr を適用しない）
        "Unity" => "ユニティ",

        // チャット設定 (modern/chat.rs)
        "Chat settings" => "チャット設定",
        "The font size, battle lines in All, their condensing, and which tabs show." => {
            "文字サイズ、「All」タブへの戦闘ログ表示、ログのまとめ表示、表示タブを設定します。"
        }
        "Font Size" => "文字サイズ",
        "Battle in All" => "All に戦闘表示",
        "Shown" => "表示",
        "Hidden" => "非表示",
        "Condense" => "ログをまとめる",
        "Tabs" => "タブ",

        // 戦闘アクションメニュー (modern/combat.rs, listsearch.rs)
        "Call for Help" => "助けを呼ぶ",
        "Disengage" => "戦闘解除",
        "Treasure" => "戦利品",
        "Fish" => "釣り",
        "Dig" => "掘る",
        "Dismount" => "降りる",
        "Invite" => "誘う",
        "Disband" => "解散",
        "Switch Target" => "ターゲット変更",
        "Quarry" => "クォーリー",
        "Scout" => "スカウト",
        "Sprint" => "スプリント",
        "Trust" => "フェイス",
        "Release" => "戻す",
        "Request" => "パーティ申請",
        "Heal" => "ヒーリング",
        "Commands" => "コマンド",
        "Suggested" => "おすすめ",

        // お気に入り (modern/favs.rs)
        "Remove from Favourites" => "お気に入りから削除",
        "Add to Favourites" => "お気に入りに追加",
        "Ctrl+F stars the cursor's row." => "Ctrl+F でカーソル行をお気に入り登録/解除します。",
        "Click to use. Unstar it in its list." => "クリックで使用します。一覧の星マークで解除できます。",

        // 魔法・アビリティリスト・コマンドパレット (modern/lists.rs, magic.rs, registry.rs, listsearch.rs)
        "Esc closes" => "Esc で閉じる",
        "Type a spell, ability, item or command. Recent picks show here." => {
            "魔法・アビリティ・アイテム・コマンド名を入力してください。最近使った項目が表示されます。"
        }
        "Nothing matches." => "一致する項目はありません。",
        "recent" => "最近",
        "favourite" => "お気に入り",
        "Mounts" => "マウント",
        "Emotes" => "エモート",
        "Sort them now?" => "今すぐ並べ替えますか？",
        "No mounts." => "マウントがありません。",
        "No spells learned." => "習得している魔法はありません。",
        "No spells available." => "使用できる魔法はありません。",
        "Nothing available." => "使用できる項目はありません。",
        "MP Cost" => "消費MP",
        "TP Cost" => "消費TP",
        "TP" => "TP",
        "Next" => "再使用",
        "Manual Sort: pick a row to move." => "手動並べ替え: 移動する項目を選択してください。",
        "Manual Sort: pick its new place." => "手動並べ替え: 移動先を選択してください。",
        "Auto-sort" => "自動整頓",
        "Manual Sort" => "手動並べ替え",
        "Set Spells" => "青魔法セット",
        "Traits" => "特性",
        "Monster Abilities" => "モンスターアビリティ",
        "Ranged Attack" => "遠隔攻撃",
        "Friend List" => "フレンドリスト",
        "White Magic" => "白魔法",
        "Black Magic" => "黒魔法",
        "Summoning Magic" => "召喚魔法",
        "Ninjutsu" => "忍術",
        "Songs" => "呪歌",
        "Blue Magic" => "青魔法",
        "Geomancy" => "風水魔法",
        "Job Abilities" => "ジョブアビリティ",
        "Pet Commands" => "ペットコマンド",
        "Weapon Skills" => "ウェポンスキル",
        "Job Traits" => "ジョブ特性",
        "Monster Skills" => "モンスターの技",
        "Self" => "自分",
        "Player" => "プレイヤー",
        "Ally NPC" => "味方NPC",
        "NPC" => "NPC",
        "Enemy" => "敵",
        "Asleep." => "睡眠状態のため使用できません。",
        "Petrified." => "石化状態のため使用できません。",
        "Stunned." => "スタン状態のため使用できません。",
        "Charmed." => "魅了状態のため使用できません。",
        "Terrorized." => "テラー状態のため使用できません。",
        "Silenced." => "静寂状態のため使用できません。",
        "Muted." => "沈黙状態のため使用できません。",
        "Under amnesia." => "アムネジア状態のため使用できません。",
        "Can't be used now." => "現在は使用できません。",
        "command" => "コマンド",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tr_for;
    use super::*;

    #[test]
    fn ja_translates_chat_combat_and_lists() {
        let required = [
            // ステータス・ソーシャル等（チャット設定）
            "Unity",
            "Chat settings",
            "Font Size",
            "Battle in All",
            "Shown",
            "Hidden",
            "Condense",
            "Tabs",
            // 戦闘アクションメニュー
            "Attack",
            "Call for Help",
            "Disengage",
            "Treasure",
            "Switch Target",
            "Trust",
            "Heal",
            "Commands",
            "Suggested",
            // お気に入り
            "Favourites",
            "Remove from Favourites",
            "Add to Favourites",
            // 魔法・アビリティ・検索・状態異常理由
            "White Magic",
            "Black Magic",
            "Summoning Magic",
            "Ninjutsu",
            "Songs",
            "Blue Magic",
            "Geomancy",
            "Job Abilities",
            "Pet Commands",
            "Weapon Skills",
            "Job Traits",
            "Monster Skills",
            "Mounts",
            "Emotes",
            "MP Cost",
            "TP Cost",
            "Next",
            "Auto-sort",
            "Manual Sort",
            "Set Spells",
            "Self",
            "Player",
            "Ally NPC",
            "Enemy",
            "Asleep.",
            "Silenced.",
            "Under amnesia.",
            "Can't be used now.",
            "command",
        ];
        for key in required {
            let ja = tr_for(Lang::Ja, key);
            assert_ne!(ja, key, "日本語訳が未登録: {key}");
            assert!(!ja.is_empty(), "日本語訳が空文字: {key}");
        }
        // 意図的に英字のまま維持する用語（チャットタブ／チャンネル名含む）
        for kept in ["All", "Say", "Linkshell 2", "Assist E", "Assist J", "Assist", "Shout", "Command", "TP", "NPC"] {
            assert_eq!(tr_for(Lang::Ja, kept), kept);
        }
        // 他画面向け訳語・All 参照整合の確認
        assert_eq!(tr_for(Lang::Ja, "Unity"), "ユニティ");
        assert_eq!(tr_for(Lang::Ja, "Battle in All"), "All に戦闘表示");
        assert!(
            tr_for(Lang::Ja, "The font size, battle lines in All, their condensing, and which tabs show.")
                .contains("「All」")
        );
        // core_ja_str 優先キーの整合確認
        assert_eq!(tr_for(Lang::Ja, "Battle"), "バトル");
        assert_eq!(tr_for(Lang::Ja, "Tell"), "テル");
    }

    #[test]
    fn format_helpers_support_en_and_ja() {
        assert_eq!(chat_empty_tab_for(Lang::En, "Party"), "No Party messages. All shows everything.");
        assert_eq!(
            chat_empty_tab_for(Lang::Ja, "Party"),
            "Party のメッセージはありません。「All」に全メッセージが表示されます。"
        );
        assert_eq!(chat_found_lines_for(Lang::En, 12), "12 lines");
        assert_eq!(chat_found_lines_for(Lang::Ja, 12), "12 件");
        assert_eq!(cmd_hint_page_for(Lang::En, 5, 20), "5 of 20 (Up / Down)");
        assert_eq!(cmd_hint_page_for(Lang::Ja, 5, 20), "5 / 20 件 (↑ / ↓)");
        assert_eq!(search_more_hits_for(Lang::En, 4), "4 more: type more to narrow it.");
        assert_eq!(search_more_hits_for(Lang::Ja, 4), "他 4 件: 文字を追加して絞り込んでください。");
        assert_eq!(range_label_for(Lang::En, 20.0), "Range 20");
        assert_eq!(range_label_for(Lang::Ja, 20.0), "射程 20");
        assert_eq!(target_dist_label_for(Lang::En, 12.34), "Target 12.3");
        assert_eq!(target_dist_label_for(Lang::Ja, 12.34), "距離 12.3");
        assert_eq!(out_of_range_label_for(Lang::En, 25.6), "Target out of range (25.6).");
        assert_eq!(out_of_range_label_for(Lang::Ja, 25.6), "ターゲットが射程外です (25.6)。");
        assert_eq!(palette_item_note_for(Lang::En, 1), "item");
        assert_eq!(palette_item_note_for(Lang::En, 5), "item · 5");
        assert_eq!(palette_item_note_for(Lang::Ja, 1), "アイテム");
        assert_eq!(palette_item_note_for(Lang::Ja, 5), "アイテム · 5");
    }
}
