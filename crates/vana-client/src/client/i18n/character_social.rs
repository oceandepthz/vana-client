//! ステータス・ポイント・青魔法・からくり・ジャーナル・リージョン情報・メイズタビュラ・マクロ・ソーシャル系の日本語訳とフォーマット関数。

use crate::dat::items::Lang;

/// 8 属性名（指定言語版）。スキル名の `"Wind"`（管楽器）/`"Dark"`（暗黒魔法）との衝突を避けるため専用関数とする。
fn element_name_for(lang: Lang, idx: usize) -> &'static str {
    const EN: [&str; 8] = ["Fire", "Ice", "Wind", "Earth", "Lightning", "Water", "Light", "Dark"];
    const JA: [&str; 8] = ["火", "氷", "風", "土", "雷", "水", "光", "闇"];
    if lang == Lang::Ja { JA.get(idx).copied().unwrap_or("") } else { EN.get(idx).copied().unwrap_or("") }
}

/// 8 属性名（火〜闇 / Fire〜Dark）。
pub fn element_name(idx: usize) -> &'static str {
    element_name_for(crate::dat::lang::client(), idx)
}

/// メンターランク表示（指定言語版）。
fn status_mentor_for(lang: Lang, mentor: u8) -> String {
    if lang == Lang::Ja { format!("メンター {mentor}") } else { format!("Mentor {mentor}") }
}

/// メンターランク表示。
pub fn status_mentor(mentor: u8) -> String {
    status_mentor_for(crate::dat::lang::client(), mentor)
}

/// サーチ結果等のランク表示（指定言語版）。
fn social_rank_for(lang: Lang, rank: u8) -> String {
    if lang == Lang::Ja { format!("ランク {rank}") } else { format!("Rank {rank}") }
}

/// サーチ結果等のランク表示。
pub fn social_rank(rank: u8) -> String {
    social_rank_for(crate::dat::lang::client(), rank)
}

/// サーチ結果の件数表示（指定言語版）。
fn social_search_found_for(lang: Lang, total: usize) -> String {
    if lang == Lang::Ja { format!("{total} 人見つかりました") } else { format!("{total} found") }
}

/// サーチ結果の件数表示。
pub fn social_search_found(total: usize) -> String {
    social_search_found_for(crate::dat::lang::client(), total)
}

/// PlayOnline メッセージ一覧の宛先表示（指定言語版）。
fn social_mail_to_for(lang: Lang, me: &str) -> String {
    if lang == Lang::Ja { format!("宛先: {me}") } else { format!("To {me}") }
}

/// PlayOnline メッセージ一覧の宛先表示。
pub fn social_mail_to(me: &str) -> String {
    social_mail_to_for(crate::dat::lang::client(), me)
}

/// マクロセットのタブ表示（指定言語版）。
fn macro_set_tab_for(lang: Lang, n: usize) -> String {
    if lang == Lang::Ja { format!("セット {n}") } else { format!("Set {n}") }
}

/// マクロセットのタブ表示。
pub fn macro_set_tab(n: usize) -> String {
    macro_set_tab_for(crate::dat::lang::client(), n)
}

/// マクロパレット表示時のブック名＋セット番号（指定言語版）。
fn macro_palette_note_for(lang: Lang, book: &str, set: usize) -> String {
    if lang == Lang::Ja { format!("{book}  セット {set}") } else { format!("{book}  Set {set}") }
}

/// マクロパレット表示時のブック名＋セット番号。
pub fn macro_palette_note(book: &str, set: usize) -> String {
    macro_palette_note_for(crate::dat::lang::client(), book, set)
}

/// ビシージ行動番号のフォールバック表示（指定言語版）。
fn region_orders_fallback_for(lang: Lang, o: u32) -> String {
    if lang == Lang::Ja { format!("行動 {o}") } else { format!("Orders {o}") }
}

/// ビシージ行動番号のフォールバック表示。
pub fn region_orders_fallback(o: u32) -> String {
    region_orders_fallback_for(crate::dat::lang::client(), o)
}

/// ステータス・ジョブ・活動・ソーシャル系の英語原文に対する日本語訳テーブル。
/// ※ 既存モジュール（`core_ja_str`, `combat_chat`, `items_econ`）に登録済みのキーはそちらが優先される。
pub(super) fn ja_str(en: &str) -> Option<&'static str> {
    Some(match en {
        // ステータス・種族・スキル名 (modern/status.rs)
        "Profile" => "プロフィール",
        "Job Levels" => "ジョブレベル",
        "Master Levels" => "マスターレベル",
        "Combat Skills" => "戦闘スキル",
        "Magic Skills" => "魔法スキル",
        "Craft Skills" => "合成スキル",
        "Currencies" => "ポイント一覧",
        "Play Time" => "プレイ時間",
        "Merit Points" => "メリットポイント",
        "Job Points" => "ジョブポイント",
        "Alter Ego Points" => "フェイスポイント",
        "Trust Ascension" => "フェイス強化",
        "M. Level" => "マスターLv",
        "Level" => "レベル",
        "Waiting for the status..." => "ステータス情報を取得中...",
        "Title" => "称号",
        "Nation" => "所属国",
        "Race" => "種族",
        "Home Point" => "ホームポイント",
        "Rank" => "ランク",
        "Rank Points" => "ランクポイント",
        "Item Level" => "アイテムレベル",
        "Attributes" => "基本ステータス",
        "Max HP" => "最大 HP",
        "Max MP" => "最大 MP",
        "Monstrosity" => "モンストロス",
        "Gladiator Rank" => "グラディエーターランク",
        "Gladiator" => "グラディエーター",
        "Colosseum Gladiator" => "コロシアムグラディエーター",
        "High Colosseum Gladiator" => "ハイコロシアムグラディエーター",
        "Prestige" => "プレステージ",
        "Mastery Rank" => "マスタリーランク",
        "Mentor" => "メンター",
        "Asking for the currencies..." => "ポイント情報を取得中...",
        "Only those held" => "所持しているもののみ",
        "Waiting for the play time..." => "プレイ時間を取得中...",
        "Days" => "日",
        "Hours" => "時間",
        "Minutes" => "分",
        "Seconds" => "秒",
        "Show in the log" => "ログに表示",
        "Not available to this character yet." => "このキャラクターではまだ利用できません。",
        "Hume" => "ヒューム",
        "Elvaan" => "エルヴァーン",
        "Tarutaru" => "タルタル",
        "Mithra" => "ミスラ",
        "Galka" => "ガルカ",
        // 戦闘・魔法・採取スキル名（keytops3 キャプション由来）
        "Dagger" => "短剣",
        "Sword" => "片手剣",
        "Great Sword" => "両手剣",
        "Axe" => "片手斧",
        "Great Axe" => "両手斧",
        "Scythe" => "両手鎌",
        "Polearm" => "両手槍",
        "Club" => "片手棍",
        "Staff" => "両手棍",
        "Archery" => "弓術",
        "Marksmanship" => "射撃",
        "Throwing" => "投てき",
        "Guarding" => "ガード",
        "Evasion" => "回避",
        "Shield" => "盾",
        "Parrying" => "受け流し",
        "Divine" => "神聖魔法",
        "Healing" => "回復魔法",
        "Enhancing" => "強化魔法",
        "Enfeebling" => "弱体魔法",
        "Elemental" => "精霊魔法",
        "Dark" => "暗黒魔法",
        "Singing" => "歌唱",
        "String" => "弦楽器",
        "Wind" => "管楽器",
        "Blue" => "青魔法",
        "Handbell" => "風水鈴",
        "Fishing" => "釣り",
        "Cooking" => "調理",
        "Synergy" => "錬成",

        // ポイント画面 (modern/points.rs)
        "Limit Points" => "リミットポイント",
        "Categories" => "カテゴリ",
        "Merits" => "メリット項目",
        "Raise" => "上げる",
        "Lower" => "下げる",
        "Capacity Points" => "キャパシティポイント",
        "Gifts" => "ギフト",
        "Combo Total:" => "累計ジョブポイント:",
        "Gifts Combo Total:" => "累計ギフトポイント:",

        // 青魔法・からくり (modern/bluset.rs, modern/pupset.rs, client/pupset.rs)
        "Type" => "系統",
        "Spells" => "習得済み青魔法",
        "Automaton" => "オートマトン",
        "Capacity" => "属性値",
        "Element" => "属性",
        "Parts" => "パーツ",
        "Frame" => "フレーム",
        "Melee" => "格闘",
        "Fire" => "火",
        "Ice" => "氷",
        "Earth" => "土",
        "Lightning" => "雷",
        "Water" => "水",
        "Light" => "光",

        // ジャーナル (modern/journal.rs)
        "None." => "ありません。",
        "Current:" => "進行中:",
        "Completed:" => "コンプリート:",
        "Current Objectives" => "受領中の目標",
        "Objective List" => "目標一覧",
        "Vana'Bout" => "ヴァナ・バウト",
        "Enter or a click on an entry at the left opens it." => "左の項目を選択すると一覧が開きます。",
        "Type to search every list." => "文字入力で全リストを検索できます。",

        // リージョン情報 (modern/regioninfo.rs)
        "San d'Oria" => "サンドリア",
        "Bastok" => "バストゥーク",
        "Windurst" => "ウィンダス",
        "Beastmen" => "獣人",
        "Neutral" => "中立",
        "Minimal" => "劣勢",
        "Minor" => "やや劣勢",
        "Major" => "優勢",
        "Dominant" => "圧倒的優勢",
        "Equal" => "拮抗",
        "Conquest Points" => "個人戦績",
        "Imperial Standing" => "皇国軍戦績",
        "Allied Notes" => "連合軍戦績",
        "Bayld" => "同盟戦績",
        "Pioneers" => "パイオニア・ワークス",
        "Mummers" => "マッマーズ・ワークス",
        "Inventors" => "インベンター・ワークス",
        "Peacekeepers" => "ピースキーパー・ワークス",
        "Scouts" => "スカウト・ワークス",
        "Couriers" => "クーリエ・ワークス",
        "Mamool Ja Savages" => "マムージャ蕃国軍",
        "Troll Mercenaries" => "トロール傭兵団",
        "Undead Swarm" => "死者の軍団",
        "Mamook" => "マムーク",
        "Halvung" => "ハルブーン",
        "Arrapago Reef" => "アラパゴ暗礁域",
        "The beastmen are dominant." => "獣人勢力が圧倒的に優勢です。",
        "Region" => "リージョン",
        "Controlled by" => "支配国",
        "Tally" => "集計",
        "Nation Ranking" => "国別順位",
        "Besieged" => "ビシージ",
        "Al Zahbi" => "アルザビ",
        "Forces" => "兵力",
        "Orders" => "行動",
        "Archaic Mirrors" => "魔笛の鏡",
        "Prisoners" => "捕虜",
        "Colonization" => "開拓状況",
        "Development" => "開拓率",
        "Bivouacs" => "ビバック",
        "Coalition Ranks" => "ワークスランク",

        // メイズタビュラ (modern/maze.rs)
        "Domino" => "ドミノ",
        "Corner" => "L字(小)",
        "Line of 3" => "直線(3)",
        "T" => "T字",
        "Square" => "正方形",
        "L" => "L字",
        "J" => "J字",
        "S" => "S字",
        "Z" => "Z字",
        "Line of 4" => "直線(4)",
        "Cross" => "十字",
        "Tabula" => "タビュラ",
        "Narrow down list of Maze Runes by type." => "メイズルーンを形状で絞り込みます。",
        "Maze Vouchers" => "メイズバウチャー",
        "Maze Runes" => "メイズルーン",
        "Runes on the tabula" => "配置済みルーン",
        "None learned." => "所持している項目がありません。",
        "Choose a Maze Voucher" => "メイズバウチャーを選択",
        "Arrows or the mouse move it, Num- or the wheel turns it, Enter places it, Escape drops it." => {
            "方向キー/マウスで移動、Num-/ホイールで回転、Enterで配置、Escapeで解除。"
        }
        "Changes are sent when the tabula closes." => "変更内容はタビュラを閉じると送信されます。",

        // マクロ・装備セット (modern/macros.rs)
        "Prev" => "前へ",
        "Paste Line" => "行を貼り付け",
        "Delete Line" => "行を削除",
        "Equipment Sets" => "装備セット",
        "Edit Macros" => "マクロ編集",
        "Edit Macro Books" => "マクロブック編集",
        "Edit Equip. Set" => "装備セット編集",
        "Change Book" => "ブック切替",
        "Change Name" => "名前変更",
        "Copy Book" => "ブックコピー",
        "Paste Book" => "ブック貼り付け",
        "Set Name" => "名前変更",
        "Edit Set" => "セット編集",
        "Copy Set" => "セットコピー",
        "Paste Set" => "セット貼り付け",
        "Clear Set" => "セットクリア",
        "Equip" => "装備する",

        // ソーシャル・検索・フレンド・メール・小物 (modern/social.rs, modern/charlnk.rs, modern/minor.rs)
        "Area" => "エリア",
        "Searching..." => "検索中...",
        "Refine" => "絞り込み",
        "[Hidden]" => "[非表示]",
        "Message" => "メッセージ",
        "Messages" => "メッセージ一覧",
        "Level Sync" => "レベルシンク",
        "New Linkshell" => "新規リンクシェル",
        "No name yet" => "名前未設定",
        "Typing: Enter or Escape ends it (19 characters)." => "入力中: Enter または Escape で確定（最大19文字）。",
        "Left / Right change it, Enter keeps it, Escape puts it back." => {
            "左 / 右で変更、Enter で決定、Escape で元に戻します。"
        }
        "Click the name to type it; pick the shell's colour below." => {
            "名前欄をクリックして入力し、下でパール色を選択してください。"
        }
        "Red" => "赤",
        "Green" => "緑",
        "Blue" => "青",
        "Moogle" => "モーグル",
        "Markers" => "マーカー",
        "Change Map" => "マップ切替",
        "Remodel" => "模様替え",
        "Fishing Ranking" => "フィッシュランキング",
        "Comment" => "コメント",
        "Blacklist" => "ブラックリスト",
        "Gardening" => "栽培",
        "Leave" => "抜ける",
        "Kick" => "除名",
        "Make Leader" => "リーダー委譲",
        "Find Member" => "メンバー検索",
        "Seek Party" => "パーティ希望",
        "Add to Blacklist" => "ブラックリスト登録",
        "Remove from Blacklist" => "ブラックリスト解除",
        "Send Tell" => "テルを送る",
        "Send Message" => "メッセージを送る",
        "Reply" => "返信",
        "Forward" => "転送",
        "Add Friend" => "フレンド登録",
        "Remove Friend" => "フレンド解除",
        "Online Status" => "オンライン状態",
        "View" => "見る",
        "Place" => "配置",
        "Remove" => "外す",
        "Rename" => "名前変更",
        "Track" => "追跡",
        "Remote Scan" => "遠隔スキャン",
        "Customize" => "カスタマイズ",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tr_for;
    use super::*;

    #[test]
    fn ja_translates_character_social_keys() {
        let required = [
            // ステータス・種族・スキル
            "Profile",
            "Job Levels",
            "Master Levels",
            "Combat Skills",
            "Magic Skills",
            "Craft Skills",
            "Currencies",
            "Play Time",
            "Merit Points",
            "Job Points",
            "Alter Ego Points",
            "Trust Ascension",
            "Home Point",
            "Rank Points",
            "Item Level",
            "Days",
            "Hours",
            "Minutes",
            "Seconds",
            "Hume",
            "Elvaan",
            "Tarutaru",
            "Mithra",
            "Galka",
            "Dagger",
            "Wind",
            "Dark",
            // ポイント・青魔法・からくり
            "Limit Points",
            "Capacity Points",
            "Gifts",
            "Automaton",
            "Capacity",
            "Parts",
            "Frame",
            "Melee",
            // ジャーナル・リージョン・メイズ・マクロ
            "Current Objectives",
            "Objective List",
            "San d'Oria",
            "Bastok",
            "Windurst",
            "Conquest Points",
            "Besieged",
            "Al Zahbi",
            "Colonization",
            "Coalition Ranks",
            "Maze Vouchers",
            "Maze Runes",
            "Domino",
            "Cross",
            "Equipment Sets",
            "Paste Line",
            "Delete Line",
            // ソーシャル・小物
            "Refine",
            "[Hidden]",
            "Messages",
            "Level Sync",
            "New Linkshell",
            "Moogle",
            "Markers",
            "Change Map",
            "Remodel",
            "Fishing Ranking",
            "Blacklist",
            "Gardening",
            "Leave",
            "Kick",
            "Track",
        ];
        for key in required {
            let ja = tr_for(Lang::Ja, key);
            assert_ne!(ja, key, "日本語訳が未登録: {key}");
            assert!(!ja.is_empty(), "日本語訳が空文字: {key}");
        }
        // スキル名 Wind/Dark と属性名ヘルパーの衝突回避を確認
        assert_eq!(tr_for(Lang::Ja, "Wind"), "管楽器");
        assert_eq!(tr_for(Lang::Ja, "Dark"), "暗黒魔法");
        assert_eq!(element_name_for(Lang::Ja, 2), "風");
        assert_eq!(element_name_for(Lang::Ja, 7), "闇");
    }

    #[test]
    fn format_helpers_support_en_and_ja() {
        assert_eq!(element_name_for(Lang::En, 0), "Fire");
        assert_eq!(element_name_for(Lang::Ja, 0), "火");
        assert_eq!(element_name_for(Lang::Ja, 8), "");
        assert_eq!(status_mentor_for(Lang::En, 3), "Mentor 3");
        assert_eq!(status_mentor_for(Lang::Ja, 3), "メンター 3");
        assert_eq!(social_rank_for(Lang::En, 10), "Rank 10");
        assert_eq!(social_rank_for(Lang::Ja, 10), "ランク 10");
        assert_eq!(social_search_found_for(Lang::En, 5), "5 found");
        assert_eq!(social_search_found_for(Lang::Ja, 5), "5 人見つかりました");
        assert_eq!(social_mail_to_for(Lang::En, "Naji"), "To Naji");
        assert_eq!(social_mail_to_for(Lang::Ja, "Naji"), "宛先: Naji");
        assert_eq!(macro_set_tab_for(Lang::En, 1), "Set 1");
        assert_eq!(macro_set_tab_for(Lang::Ja, 1), "セット 1");
        assert_eq!(macro_palette_note_for(Lang::En, "WAR", 2), "WAR  Set 2");
        assert_eq!(macro_palette_note_for(Lang::Ja, "WAR", 2), "WAR  セット 2");
        assert_eq!(region_orders_fallback_for(Lang::En, 4), "Orders 4");
        assert_eq!(region_orders_fallback_for(Lang::Ja, 4), "行動 4");
    }
}
