//! アイテム・装備・調べる・ストレージ・戦利品・競売所・ショップ・宅配・合成・トレードの日本語訳とフォーマット関数。

use super::tr_for;
use crate::dat::items::Lang;

/// バザー価格タグの表示（指定言語版）。
fn bazaar_price_tag_for(lang: Lang, price_gil: &str) -> String {
    if lang == Lang::Ja { format!("バザー {price_gil} G") } else { format!("Bazaar {price_gil} G") }
}

/// バザー価格タグの表示。
pub fn bazaar_price_tag(price_gil: &str) -> String {
    bazaar_price_tag_for(crate::dat::lang::client(), price_gil)
}

/// 装備候補リストのバッグ名＋利用不可理由の表示（指定言語版）。
fn equip_bag_note_for(lang: Lang, bag_name_en: &str, reason_en: &str) -> String {
    if lang == Lang::Ja {
        format!("{} ({})", tr_for(lang, bag_name_en), tr_for(lang, reason_en))
    } else {
        format!("{bag_name_en} ({reason_en})")
    }
}

/// 装備候補リストのバッグ名＋利用不可理由の表示。
pub fn equip_bag_note(bag_name_en: &str, reason_en: &str) -> String {
    equip_bag_note_for(crate::dat::lang::client(), bag_name_en, reason_en)
}

/// ストレージ移動数量の確認ラベル（指定言語版）。
fn storage_move_qty_for(lang: Lang, item_name: &str) -> String {
    if lang == Lang::Ja {
        format!("{item_name} をいくつ移動しますか？")
    } else {
        format!("Move how many {item_name}?")
    }
}

/// ストレージ移動数量の確認ラベル。
pub fn storage_move_qty(item_name: &str) -> String {
    storage_move_qty_for(crate::dat::lang::client(), item_name)
}

/// ストレージ移動中の表示（指定言語版）。
fn storage_moving_for(lang: Lang, item_name: &str, count: u32) -> String {
    if lang == Lang::Ja {
        if count > 1 { format!("{item_name} x{count} を移動中...") } else { format!("{item_name} を移動中...") }
    } else if count > 1 {
        format!("Moving {item_name} x{count}...")
    } else {
        format!("Moving {item_name}...")
    }
}

/// ストレージ移動中の表示。
pub fn storage_moving(item_name: &str, count: u32) -> String {
    storage_moving_for(crate::dat::lang::client(), item_name, count)
}

/// 戦利品プールの最高ロット表示（指定言語版）。
fn loot_best_for(lang: Lang, high: Option<(u16, &str)>) -> String {
    if lang == Lang::Ja {
        match high {
            Some((lot, who)) if !who.is_empty() => format!("最高ロット {lot} ({who})"),
            Some((lot, _)) => format!("最高ロット {lot}"),
            None => "ロットなし".into(),
        }
    } else {
        match high {
            Some((lot, who)) if !who.is_empty() => format!("Best lot {lot} ({who})"),
            Some((lot, _)) => format!("Best lot {lot}"),
            None => "No lots yet".into(),
        }
    }
}

/// 戦利品プールの最高ロット表示。
pub fn loot_best(high: Option<(u16, &str)>) -> String {
    loot_best_for(crate::dat::lang::client(), high)
}

/// 戦利品プールの自分のロット値表示（指定言語版）。
fn loot_your_lot_for(lang: Lang, lot: i16) -> String {
    if lang == Lang::Ja { format!("自分のロット {lot}") } else { format!("Your lot {lot}") }
}

/// 戦利品プールの自分のロット値表示。
pub fn loot_your_lot(lot: i16) -> String {
    loot_your_lot_for(crate::dat::lang::client(), lot)
}

/// 戦利品プールの短縮ロット値表示（指定言語版）。
fn loot_short_lot_for(lang: Lang, lot: i16) -> String {
    if lang == Lang::Ja { format!("ロット {lot}") } else { format!("Lot {lot}") }
}

/// 戦利品プールの短縮ロット値表示。
pub fn loot_short_lot(lot: i16) -> String {
    loot_short_lot_for(crate::dat::lang::client(), lot)
}

/// バザー・競売出品確認メッセージ（指定言語版）。
fn shop_confirm_bazaar_for(lang: Lang, name: &str, price_gil: &str) -> String {
    if lang == Lang::Ja {
        format!("{name} を {price_gil} ギルで出品しますか？")
    } else {
        format!("Put {name} up for {price_gil}?")
    }
}

/// バザー・競売出品確認メッセージ。
pub fn shop_confirm_bazaar(name: &str, price_gil: &str) -> String {
    shop_confirm_bazaar_for(crate::dat::lang::client(), name, price_gil)
}

/// ショップ購入確認メッセージ（指定言語版）。
fn shop_confirm_buy_for(lang: Lang, n: u32, name: &str, total_gil: Option<&str>) -> String {
    if lang == Lang::Ja {
        match total_gil {
            Some(g) => format!("{name} x{n} を {g} ギルで購入しますか？"),
            None => format!("{name} x{n} を購入しますか？"),
        }
    } else {
        match total_gil {
            Some(g) => format!("Buy {n} x {name} for {g}?"),
            None => format!("Buy {n} x {name}?"),
        }
    }
}

/// ショップ購入確認メッセージ。
pub fn shop_confirm_buy(n: u32, name: &str, total_gil: Option<&str>) -> String {
    shop_confirm_buy_for(crate::dat::lang::client(), n, name, total_gil)
}

/// ショップ売却確認メッセージ（指定言語版）。
fn shop_confirm_sell_for(lang: Lang, n: u32, name: &str, total_gil: Option<&str>) -> String {
    if lang == Lang::Ja {
        match total_gil {
            Some(g) => format!("{name} x{n} を {g} ギルで売却しますか？"),
            None => format!("{name} x{n} を売却しますか？"),
        }
    } else {
        match total_gil {
            Some(g) => format!("Sell {n} x {name} for {g}?"),
            None => format!("Sell {n} x {name}?"),
        }
    }
}

/// ショップ売却確認メッセージ。
pub fn shop_confirm_sell(n: u32, name: &str, total_gil: Option<&str>) -> String {
    shop_confirm_sell_for(crate::dat::lang::client(), n, name, total_gil)
}

/// 競売出品リストで非表示のバザーアイテム件数通知（指定言語版）。
fn auction_bazaar_unlisted_for(lang: Lang, count: usize) -> String {
    if lang == Lang::Ja {
        format!("バザー出品中のアイテム {count} 件は表示されていません。")
    } else if count == 1 {
        "1 item in your bazaar is not listed.".into()
    } else {
        format!("{count} items in your bazaar are not listed.")
    }
}

/// 競売出品リストで非表示のバザーアイテム件数通知。
pub fn auction_bazaar_unlisted(count: usize) -> String {
    auction_bazaar_unlisted_for(crate::dat::lang::client(), count)
}

/// アイテム・装備・ストレージ・経済系の英語原文に対する日本語訳テーブル。
/// ※ `core_ja_str` や `combat_chat::ja_str` に登録済みのキーはそちらが優先される。
pub(super) fn ja_str(en: &str) -> Option<&'static str> {
    Some(match en {
        // アイテム・バッグ・ストレージ (modern/items.rs, modern/storage.rs, items.rs)
        "Inventory" => "マイバッグ",
        "Mog Safe" => "モグ金庫",
        "Mog Safe 2" => "モグ金庫2",
        "Storage" => "収納家具",
        "Mog Locker" => "モグロッカー",
        "Temporary" => "テンポラリアイテム",
        "Recycle Bin" => "ゴミ箱",
        "Sort items?" => "アイテムを整理しますか？",
        "Dispose of item?" => "アイテムを捨てますか？",
        "No items." => "アイテムがありません。",
        "Empty." => "空です。",
        "In your bazaar: Set Bazaar > Set Prices, price 0, frees it." => {
            "バザー出品中です。「バザー設定 > 価格設定」で価格を 0 にすると解除できます。"
        }
        "Away from the moogle" => "モーグルから離れています",
        "Item data is still loading." => "アイテムデータを読み込み中です。",
        "Away from the moogle: this list is read only." => "モーグルから離れているため閲覧のみ可能です。",
        "This can't move." => "このアイテムは移動できません。",
        "No room in this bag." => "このかばんに空きがありません。",
        "No room on the other side." => "移動先に空きがありません。",
        "Nothing goes into the Recycle Bin from here." => "ここからはゴミ箱に移動できません。",
        "Rare: you already hold one." => "Rare: すでに同じアイテムを所持しています。",
        "That Mog Wardrobe is not open to this account." => "このモグワードローブは利用できません。",
        "Installed in your Mog House: put it away in Layout first." => {
            "モグハウスに設置中です。先にレイアウトで片付けてください。"
        }
        "Installed on another floor of your Mog House." => "モグハウスの別の階に設置されています。",
        "A mannequin wears it." => "マネキンが装備しています。",
        "Equipped: take it off first." => "装備中です。先に装備を外してください。",
        "Your equipped linkshell: unequip it first." => "装備中のリンクシェルです。先に外してください。",
        "Only equipment goes in a Mog Wardrobe." => "モグワードローブには装備品のみ入れられます。",
        "Furniture does not go in Storage." => "調度品は収納家具に入れられません。",
        "Only by the moogle." => "モーグルの近くでのみ移動できます。",
        "This list doesn't sort here." => "この一覧はここでは整頓できません。",
        "That row is in another part of this bag: Manual Sort keeps to one." => {
            "別のかばん領域のアイテムです。手動並べ替えは同じ領域内のみ行えます。"
        }
        "That stack changed: pick it again." => "アイテムの状態が変わりました。もう一度選択してください。",
        "Not moved: the server refused it (see the log). Nothing changed." => {
            "移動できませんでした（サーバに拒否されました。ログを確認してください）。"
        }
        "One move at a time: wait for the last one." => "移動処理中です。前の移動が完了するまでお待ちください。",
        "Manual Sort: pick a row, then the row to put it at. Escape or Manual Sort ends it." => {
            "手動並べ替え: 移動する行を選び、次に移動先を選択してください（Escape または手動並べ替えで終了）。"
        }
        "Click or drag moves a stack across, right click one; Shift (or Shift+Enter) asks how many. Tab changes the bag, Num+ its sorting. Type to search every bag." => {
            "クリック/ドラッグで一括移動、右クリックで1個移動、Shift併用で個数指定。Tabでかばん切替、Num+で整頓、文字入力で全かばん検索。"
        }

        // 装備・調べる・マネキン (modern/equip.rs, modern/inspect.rs)
        "Main" => "メイン",
        "Sub" => "サブ",
        "Range" => "レンジ",
        "Ammo" => "矢弾",
        "Head" => "頭",
        "Body" => "胴",
        "Hands" => "両手",
        "Legs" => "両脚",
        "Feet" => "両足",
        "Neck" => "首",
        "Waist" => "腰",
        "Ear 1" => "左耳",
        "Ear 2" => "右耳",
        "Ring 1" => "左指",
        "Ring 2" => "右指",
        "Back" => "背",
        "Defense" => "防御",
        "Enter or click a slot to list everything you can wear there, from every bag. Drag a piece onto a slot to put it on, or a worn one here to take it off." => {
            "部位を選択すると、全かばんから装備可能なアイテムを一覧表示します。部位へドラッグで装備、一覧側へドラッグで外せます。"
        }
        "Moving to the inventory..." => "マイバッグへ移動中...",
        "Nothing you can wear there now." => "現在この部位に装備できるアイテムはありません。",
        "Equipped" => "装備中",
        "inventory full" => "マイバッグ満杯",
        "at the moogle" => "モーグルで取得",
        "locked" => "利用不可",
        "View Wares" => "バザーを見る",
        "Layout" => "レイアウト",
        "Remove all" => "すべて外す",
        "Remove All" => "すべて外す",

        // 戦利品 (modern/loot.rs)
        "Passed" => "パス済み",
        "Lot" => "ロット",
        "Pass" => "パス",
        "Pass on the rest" => "残りをすべてパス",

        // ショップ・バザー・宅配・合成・トレード (modern/shop.rs, modern/post.rs, modern/craft.rs)
        "Buy" => "買う",
        "Sell" => "売る",
        "Bazaar" => "バザー",
        "Guild Shop" => "ギルドショップ",
        "Shop" => "ショップ",
        "Buy or sell?" => "購入または売却を選んでください。",
        "Preparing data..." => "データ準備中...",
        "Nothing to list." => "表示するアイテムがありません。",
        "Gil" => "ギル",
        "Delivery Box" => "宅配ボックス",
        "Sender:" => "差出人:",
        "Receive" => "受け取る",
        "Dispose" => "捨てる",
        "Return" => "送り返す",
        "Please wait..." => "しばらくお待ちください...",
        "Send" => "送る",
        "Close" => "閉じる",
        "Crystal Synthesis" => "クリスタル合成",
        "History" => "合成履歴",
        "Favorite" => "お気に入り登録",
        "Unfavorite" => "お気に入り解除",
        "favorite" => "お気に入り",
        "How many to make" => "合成回数",
        "Ready." => "準備完了",

        // 競売所 (modern/auction.rs)
        "Auction" => "競売所",
        "Bid" => "落札",
        "Sales Status" => "出品リスト",
        "Price History" => "落札履歴",
        "Nothing to sell." => "出品できるアイテムがありません。",
        "Search the auction house" => "競売所を検索",
        "Searching" => "検索中",
        "Reset List" => "並び順リセット",

        // 競売カテゴリ (social::rows 経由)
        "Weapons" => "武器",
        "Armor" => "防具",
        "Scrolls" => "スクロール",
        "Medicines" => "薬品",
        "Furnishings" => "調度品",
        "Materials" => "素材",
        "Food" => "食品",
        "Crystals" => "クリスタル",
        "Others" => "その他",
        "Hand-to-Hand" => "格闘",
        "Daggers" => "短剣",
        "Swords" => "片手剣",
        "Great Swords" => "両手剣",
        "Axes" => "片手斧",
        "Great Axes" => "両手斧",
        "Scythes" => "両手鎌",
        "Polearms" => "両手槍",
        "Katana" => "片手刀",
        "Great Katana" => "両手刀",
        "Clubs" => "片手棍",
        "Staves" => "両手棍",
        "Ranged" => "射撃・弓術",
        "Instruments" => "楽器",
        "Ammunition" => "矢・弾",
        "Shields" => "盾",
        "Earrings" => "耳装備",
        "Rings" => "指装備",
        "Summoning" => "召喚魔法",
        "Dice" => "ダイス",
        "Smithing" => "鍛冶",
        "Goldsmithing" => "彫金",
        "Clothcraft" => "裁縫",
        "Leathercraft" => "革細工",
        "Bonecraft" => "骨細工",
        "Woodworking" => "木工",
        "Alchemy" => "錬金術",
        "Meals" => "調理品",
        "Ingredients" => "食材",
        "Misc. 2" => "雑貨2",
        "Misc. 3" => "雑貨3",
        "Beast-made" => "獣人製品",
        "Cards" => "カード",
        "Ninja Tools" => "忍具",
        "Cursed Items" => "呪物",
        "Automatons" => "オートマトン",
        "Grips" => "グリップ",
        "Pet Items" => "ペットアイテム",

        // 合成ランク・ジョブ名 (shop::req_text の US 補助 DAT キャプション向け)
        "Amateur" => "素人",
        "Recruit" => "見習",
        "Initiate" => "徒弟",
        "Novice" => "下級職人",
        "Apprentice" => "名取",
        "Journeyman" => "目録",
        "Craftsman" => "印可",
        "Artisan" => "高弟",
        "Adept" => "皆伝",
        "Veteran" => "師範",
        "Expert" => "高級職人",
        "Warrior" => "戦士",
        "Monk" => "モンク",
        "White Mage" => "白魔道士",
        "Black Mage" => "黒魔道士",
        "Red Mage" => "赤魔道士",
        "Thief" => "シーフ",
        "Paladin" => "ナイト",
        "Dark Knight" => "暗黒騎士",
        "Beastmaster" => "獣使い",
        "Bard" => "吟遊詩人",
        "Ranger" => "狩人",
        "Samurai" => "侍",
        "Ninja" => "忍者",
        "Dragoon" => "竜騎士",
        "Summoner" => "召喚士",
        "Blue Mage" => "青魔道士",
        "Corsair" => "コルセア",
        "Puppetmaster" => "からくり士",
        "Dancer" => "踊り子",
        "Scholar" => "学者",
        "Geomancer" => "風水士",
        "Rune Fencer" => "魔導剣士",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ja_translates_items_econ_keys() {
        let required = [
            // バッグ・ストレージ・アイテム
            "Inventory",
            "Mog Safe",
            "Mog Safe 2",
            "Storage",
            "Mog Locker",
            "Temporary",
            "Recycle Bin",
            "Sort items?",
            "Dispose of item?",
            "Away from the moogle",
            "No room in this bag.",
            "Equipped: take it off first.",
            "Only equipment goes in a Mog Wardrobe.",
            // 装備・調べる・マネキン
            "Main",
            "Sub",
            "Range",
            "Ammo",
            "Head",
            "Body",
            "Hands",
            "Legs",
            "Feet",
            "Neck",
            "Waist",
            "Ear 1",
            "Ring 2",
            "Defense",
            "Equipped",
            "View Wares",
            "Remove all",
            // 戦利品
            "Passed",
            "Lot",
            "Pass",
            "Pass on the rest",
            // ショップ・競売・宅配・合成
            "Buy",
            "Sell",
            "Bazaar",
            "Guild Shop",
            "Shop",
            "Gil",
            "Delivery Box",
            "Sender:",
            "Receive",
            "Dispose",
            "Return",
            "Send",
            "Close",
            "Crystal Synthesis",
            "History",
            "Favorite",
            "Unfavorite",
            "How many to make",
            "Ready.",
            "Auction",
            "Bid",
            "Sales Status",
            "Price History",
            "Search the auction house",
            "Reset List",
            // 競売カテゴリ・ランク・ジョブ
            "Weapons",
            "Armor",
            "Scrolls",
            "Materials",
            "Food",
            "Crystals",
            "Hand-to-Hand",
            "Great Katana",
            "Pet Items",
            "Amateur",
            "Expert",
            "Warrior",
            "Red Mage",
            "Rune Fencer",
        ];
        for key in required {
            let ja = tr_for(Lang::Ja, key);
            assert_ne!(ja, key, "日本語訳が未登録: {key}");
            assert!(!ja.is_empty(), "日本語訳が空文字: {key}");
        }
    }

    #[test]
    fn format_helpers_support_en_and_ja() {
        assert_eq!(bazaar_price_tag_for(Lang::En, "1,000"), "Bazaar 1,000 G");
        assert_eq!(bazaar_price_tag_for(Lang::Ja, "1,000"), "バザー 1,000 G");
        assert_eq!(equip_bag_note_for(Lang::En, "Mog Safe", "at the moogle"), "Mog Safe (at the moogle)");
        assert_eq!(equip_bag_note_for(Lang::Ja, "Mog Safe", "at the moogle"), "モグ金庫 (モーグルで取得)");
        assert_eq!(storage_move_qty_for(Lang::En, "Hi-Potion"), "Move how many Hi-Potion?");
        assert_eq!(storage_move_qty_for(Lang::Ja, "Hi-Potion"), "Hi-Potion をいくつ移動しますか？");
        assert_eq!(storage_moving_for(Lang::En, "Hi-Potion", 1), "Moving Hi-Potion...");
        assert_eq!(storage_moving_for(Lang::En, "Hi-Potion", 3), "Moving Hi-Potion x3...");
        assert_eq!(storage_moving_for(Lang::Ja, "Hi-Potion", 1), "Hi-Potion を移動中...");
        assert_eq!(storage_moving_for(Lang::Ja, "Hi-Potion", 3), "Hi-Potion x3 を移動中...");
        assert_eq!(loot_best_for(Lang::En, None), "No lots yet");
        assert_eq!(loot_best_for(Lang::En, Some((555, "Naji"))), "Best lot 555 (Naji)");
        assert_eq!(loot_best_for(Lang::En, Some((555, ""))), "Best lot 555");
        assert_eq!(loot_best_for(Lang::Ja, None), "ロットなし");
        assert_eq!(loot_best_for(Lang::Ja, Some((555, "Naji"))), "最高ロット 555 (Naji)");
        assert_eq!(loot_best_for(Lang::Ja, Some((555, ""))), "最高ロット 555");
        assert_eq!(loot_your_lot_for(Lang::En, 777), "Your lot 777");
        assert_eq!(loot_your_lot_for(Lang::Ja, 777), "自分のロット 777");
        assert_eq!(loot_short_lot_for(Lang::En, 777), "Lot 777");
        assert_eq!(loot_short_lot_for(Lang::Ja, 777), "ロット 777");
        assert_eq!(shop_confirm_bazaar_for(Lang::En, "Potion", "100"), "Put Potion up for 100?");
        assert_eq!(shop_confirm_bazaar_for(Lang::Ja, "Potion", "100"), "Potion を 100 ギルで出品しますか？");
        assert_eq!(shop_confirm_buy_for(Lang::En, 2, "Potion", Some("200")), "Buy 2 x Potion for 200?");
        assert_eq!(shop_confirm_buy_for(Lang::En, 2, "Potion", None), "Buy 2 x Potion?");
        assert_eq!(shop_confirm_buy_for(Lang::Ja, 2, "Potion", Some("200")), "Potion x2 を 200 ギルで購入しますか？");
        assert_eq!(shop_confirm_buy_for(Lang::Ja, 2, "Potion", None), "Potion x2 を購入しますか？");
        assert_eq!(shop_confirm_sell_for(Lang::En, 2, "Potion", Some("100")), "Sell 2 x Potion for 100?");
        assert_eq!(shop_confirm_sell_for(Lang::En, 2, "Potion", None), "Sell 2 x Potion?");
        assert_eq!(shop_confirm_sell_for(Lang::Ja, 2, "Potion", Some("100")), "Potion x2 を 100 ギルで売却しますか？");
        assert_eq!(shop_confirm_sell_for(Lang::Ja, 2, "Potion", None), "Potion x2 を売却しますか？");
        assert_eq!(auction_bazaar_unlisted_for(Lang::En, 1), "1 item in your bazaar is not listed.");
        assert_eq!(auction_bazaar_unlisted_for(Lang::En, 3), "3 items in your bazaar are not listed.");
        assert_eq!(auction_bazaar_unlisted_for(Lang::Ja, 2), "バザー出品中のアイテム 2 件は表示されていません。");
    }
}
