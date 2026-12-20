//! Tests del parser con textos de objetos (ver tests/fixtures/items/README.md).

use poe_core::parser::{parse, Affix, Item, ItemCategory, ModSource, ParseError, Rarity};

fn fixture(name: &str) -> Item {
    let path = format!("{}/tests/fixtures/items/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    parse(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Busca un mod por su patrón (formato del trade) y devuelve sus valores.
fn values(item: &Item, pattern: &str) -> Vec<f64> {
    item.mods
        .iter()
        .find(|m| m.pattern == pattern)
        .unwrap_or_else(|| {
            let all: Vec<_> = item.mods.iter().map(|m| &m.pattern).collect();
            panic!("no hay mod '{pattern}'. Mods: {all:#?}")
        })
        .values
        .clone()
}

#[test]
fn body_armour_rare_with_runes() {
    let it = fixture("01_body_armour_rare_runes.txt");
    assert_eq!(it.item_class, "Body Armours");
    assert_eq!(it.category, ItemCategory::BodyArmour);
    assert_eq!(it.rarity, Rarity::Rare);
    assert_eq!(it.name.as_deref(), Some("Doom Shroud"));
    assert_eq!(it.type_line, "Vile Robe");
    assert_eq!(it.item_level, Some(82));
    assert_eq!(it.quality, Some(20));
    assert_eq!(it.requirements.level, Some(65));
    assert_eq!(it.requirements.int, Some(121));
    let sockets = it.sockets.as_ref().unwrap();
    assert_eq!(sockets.count, 2);
    assert!(it.advanced);
    assert!(!it.corrupted);

    let es = it.property("Energy Shield").unwrap();
    assert_eq!(es.numbers, vec![412.0]);
    assert!(es.augmented);

    assert_eq!(it.mods_of(ModSource::Rune).count(), 2);
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 5);
    assert_eq!(values(&it, "+# to maximum Life"), vec![174.0]);
    assert_eq!(values(&it, "+#% to all Elemental Resistances"), vec![10.0]);

    let life = it
        .mods
        .iter()
        .find(|m| m.pattern == "+# to maximum Life")
        .unwrap();
    assert_eq!(life.affix, Some(Affix::Prefix));
    assert_eq!(life.name.as_deref(), Some("Fecund"));
    assert_eq!(life.tier, Some(2));
    assert_eq!(life.tags, vec!["Life"]);
    assert_eq!(life.ranges, vec![Some((150.0, 174.0))]);
}

#[test]
fn helmet_fractured() {
    let it = fixture("02_helmet_rare_fractured.txt");
    assert_eq!(it.category, ItemCategory::Helmet);
    assert_eq!(it.requirements.str, Some(64));
    assert_eq!(it.requirements.int, Some(64));
    let fr: Vec<_> = it.mods_of(ModSource::Fractured).collect();
    assert_eq!(fr.len(), 1);
    assert_eq!(fr[0].pattern, "+# to maximum Life");
    assert_eq!(fr[0].values, vec![109.0]);
    assert_eq!(fr[0].text, "+109 to maximum Life");
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 3);
    assert_eq!(values(&it, "+#% to Chaos Resistance"), vec![23.0]);
}

#[test]
fn gloves_desecrated() {
    let it = fixture("03_gloves_rare_desecrated.txt");
    let d: Vec<_> = it.mods_of(ModSource::Desecrated).collect();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].pattern, "+#% increased Attack Speed");
    assert_eq!(d[0].values, vec![12.0]);
    assert_eq!(d[0].name.as_deref(), Some("Kurgal's"));
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 4);
    assert_eq!(it.sockets, None);
}

#[test]
fn boots_corrupted_with_enchant() {
    let it = fixture("04_boots_rare_corrupted.txt");
    assert!(it.corrupted);
    assert_eq!(it.category, ItemCategory::Boots);
    let e: Vec<_> = it.mods_of(ModSource::Enchant).collect();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].pattern, "+#% to Chaos Resistance");
    assert_eq!(values(&it, "#% increased Movement Speed"), vec![30.0]);
    assert_eq!(it.requirements.dex, Some(61));
}

#[test]
fn bow_with_implicit_and_damage() {
    let it = fixture("05_bow_rare.txt");
    assert_eq!(it.category, ItemCategory::Bow);
    assert_eq!(
        it.property("Physical Damage").unwrap().numbers,
        vec![118.0, 221.0]
    );
    assert_eq!(
        it.property("Attacks per Second").unwrap().numbers,
        vec![1.1]
    );
    assert_eq!(
        it.property("Critical Hit Chance").unwrap().numbers,
        vec![5.0]
    );
    let imp: Vec<_> = it.mods_of(ModSource::Implicit).collect();
    assert_eq!(imp.len(), 1);
    assert_eq!(imp[0].pattern, "Bow Attacks fire an additional Arrow");
    assert!(imp[0].values.is_empty());
    assert_eq!(values(&it, "Adds # to # Physical Damage"), vec![19.0, 35.0]);
    assert_eq!(values(&it, "Adds # to # Lightning Damage"), vec![3.0, 52.0]);
    assert_eq!(
        values(&it, "+# to Level of all Projectile Skills"),
        vec![2.0]
    );
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 6);
}

#[test]
fn quarterstaff_decimal_values() {
    let it = fixture("06_quarterstaff_rare.txt");
    assert_eq!(it.category, ItemCategory::TwoHandWeapon);
    assert_eq!(it.quality, None);
    let leech = it
        .mods
        .iter()
        .find(|m| m.pattern == "Leeches #% of Physical Damage as Life")
        .unwrap();
    assert_eq!(leech.values, vec![7.5]);
    assert_eq!(leech.ranges, vec![Some((7.0, 7.9))]);
}

#[test]
fn wand_grants_skill_implicit() {
    let it = fixture("07_wand_rare.txt");
    assert_eq!(it.category, ItemCategory::Wand);
    let imp: Vec<_> = it.mods_of(ModSource::Implicit).collect();
    assert_eq!(imp.len(), 1);
    assert_eq!(imp[0].pattern, "Grants Skill: Level # Power Siphon");
    assert_eq!(imp[0].values, vec![19.0]);
    assert_eq!(values(&it, "+# to Level of all Spell Skills"), vec![3.0]);
    assert!(it.properties.is_empty());
}

#[test]
fn ring_rare() {
    let it = fixture("08_ring_rare.txt");
    assert_eq!(it.category, ItemCategory::Ring);
    assert_eq!(it.requirements.level, Some(60));
    assert_eq!(it.requirements.str, None);
    assert_eq!(it.mods_of(ModSource::Implicit).count(), 1);
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 5);
    assert_eq!(
        values(&it, "Adds # to # Fire damage to Attacks"),
        vec![9.0, 17.0]
    );
    let sfx = it
        .mods_of(ModSource::Explicit)
        .filter(|m| m.affix == Some(Affix::Suffix))
        .count();
    assert_eq!(sfx, 3);
}

#[test]
fn amulet_unique_flavour_text_is_ignored() {
    let it = fixture("09_amulet_unique.txt");
    assert_eq!(it.rarity, Rarity::Unique);
    assert_eq!(it.name.as_deref(), Some("Astramentis"));
    assert_eq!(it.type_line, "Stellar Amulet");
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 2);
    let attrs: Vec<_> = it
        .mods
        .iter()
        .filter(|m| m.pattern == "+# to all Attributes")
        .collect();
    assert_eq!(attrs.len(), 2);
    assert_eq!(
        (attrs[0].source, attrs[0].values[0]),
        (ModSource::Implicit, 6.0)
    );
    assert_eq!(
        (attrs[1].source, attrs[1].values[0]),
        (ModSource::Explicit, 94.0)
    );
    assert_eq!(
        values(&it, "# Physical Damage taken from Attack Hits"),
        vec![-4.0]
    );
    assert!(it.mods.iter().all(|m| !m.text.contains("Fleshless")));
}

#[test]
fn belt_unique_corrupted_multiline_flavour() {
    let it = fixture("10_belt_unique_corrupted.txt");
    assert_eq!(it.name.as_deref(), Some("Headhunter"));
    assert_eq!(it.category, ItemCategory::Belt);
    assert!(it.corrupted);
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 4);
    assert_eq!(
        values(
            &it,
            "When you Kill a Rare monster, you gain its Modifiers for # seconds"
        ),
        vec![20.0]
    );
    assert_eq!(it.mods.len(), 5);
}

#[test]
fn jewel_rare() {
    let it = fixture("11_jewel_rare.txt");
    assert_eq!(it.category, ItemCategory::Jewel);
    assert_eq!(it.type_line, "Sapphire");
    assert_eq!(it.mods.len(), 4);
    assert_eq!(values(&it, "+#% increased maximum Life"), vec![3.0]);
}

#[test]
fn jewel_magic_radius_mods() {
    let it = fixture("12_jewel_time_lost_magic.txt");
    assert_eq!(it.rarity, Rarity::Magic);
    assert_eq!(it.name, None);
    assert_eq!(it.type_line, "Hale Time-Lost Ruby of Fury");
    assert_eq!(it.mods.len(), 2);
    assert_eq!(
        values(
            &it,
            "Notable Passive Skills in Radius also grant +#% increased maximum Life"
        ),
        vec![3.0]
    );
}

#[test]
fn waystone_rare_corrupted() {
    let it = fixture("13_waystone_rare.txt");
    assert_eq!(it.category, ItemCategory::Waystone);
    assert_eq!(it.waystone_tier, Some(15));
    assert!(it.corrupted);
    assert_eq!(it.property("Item Rarity").unwrap().numbers, vec![64.0]);
    assert_eq!(
        it.property("Waystone Drop Chance").unwrap().numbers,
        vec![190.0]
    );
    assert_eq!(it.mods.len(), 4);
    assert_eq!(
        values(&it, "Players have #% to all maximum Resistances"),
        vec![-20.0]
    );
}

#[test]
fn waystone_normal_tier_from_property() {
    let it = fixture("14_waystone_normal.txt");
    assert_eq!(it.rarity, Rarity::Normal);
    assert_eq!(it.type_line, "Waystone (Tier 10)");
    assert_eq!(it.waystone_tier, Some(10));
    assert!(it.mods.is_empty());
}

#[test]
fn tablet_magic() {
    let it = fixture("15_tablet_magic.txt");
    assert_eq!(it.category, ItemCategory::Tablet);
    assert_eq!(it.property("Uses Remaining").unwrap().numbers, vec![10.0]);
    assert_eq!(it.mods_of(ModSource::Implicit).count(), 2);
    assert_eq!(
        values(
            &it,
            "Breaches in your Maps contain # additional Clasped Hands"
        ),
        vec![3.0]
    );
}

#[test]
fn currency_exalted() {
    let it = fixture("16_currency_exalted.txt");
    assert_eq!(it.rarity, Rarity::Currency);
    assert_eq!(it.category, ItemCategory::Currency);
    assert_eq!(it.type_line, "Exalted Orb");
    assert_eq!(it.stack_size, Some((7, 20)));
    assert!(it.mods.is_empty());
    assert_eq!(it.item_level, None);
}

#[test]
fn currency_divine() {
    let it = fixture("17_currency_divine.txt");
    assert_eq!(it.type_line, "Divine Orb");
    assert_eq!(it.stack_size, Some((1, 20)));
    assert!(it.mods.is_empty());
}

#[test]
fn fragment_splinter() {
    let it = fixture("18_fragment_breach_splinter.txt");
    assert_eq!(it.type_line, "Breach Splinter");
    assert_eq!(it.stack_size, Some((84, 100)));
    assert!(it.mods.is_empty());
}

#[test]
fn ring_plain_copy_without_headers() {
    let it = fixture("19_ring_plain_ctrl_c.txt");
    assert!(!it.advanced);
    assert_eq!(it.mods_of(ModSource::Implicit).count(), 1);
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 3);
    assert_eq!(values(&it, "+# to Dexterity"), vec![19.0]);
    assert!(it
        .mods
        .iter()
        .all(|m| m.affix.is_none() && m.tier.is_none()));
    assert!(it.mods.iter().all(|m| m.ranges.iter().all(Option::is_none)));
}

#[test]
fn helmet_unidentified() {
    let it = fixture("20_helmet_unidentified.txt");
    assert!(it.unidentified);
    assert_eq!(it.name, None);
    assert_eq!(it.type_line, "Kamasan Tiara");
    assert!(it.mods.is_empty());
}

#[test]
fn amulet_magic() {
    let it = fixture("21_amulet_magic.txt");
    assert_eq!(it.rarity, Rarity::Magic);
    assert_eq!(it.type_line, "Healthy Lapis Amulet of the Thunderhead");
    assert_eq!(it.mods_of(ModSource::Implicit).count(), 1);
    assert_eq!(it.mods_of(ModSource::Explicit).count(), 2);
}

#[test]
fn boots_old_requirements_format() {
    let it = fixture("22_boots_old_requirements.txt");
    assert_eq!(it.requirements.level, Some(45));
    assert_eq!(it.requirements.str, Some(34));
    assert_eq!(it.requirements.dex, Some(34));
    assert_eq!(it.property("Armour").unwrap().numbers, vec![120.0]);
}

#[test]
fn windows_line_endings() {
    let text =
        "Item Class: Rings\r\nRarity: Rare\r\nX\r\nGold Ring\r\n--------\r\nItem Level: 50\r\n";
    let it = parse(text).unwrap();
    assert_eq!(it.type_line, "Gold Ring");
    assert_eq!(it.item_level, Some(50));
}

#[test]
fn rejects_non_items() {
    assert_eq!(parse("hola mundo"), Err(ParseError::NotAnItem));
    assert_eq!(parse(""), Err(ParseError::NotAnItem));
    assert_eq!(
        parse("Item Class: Rings"),
        Err(ParseError::MissingHeader("Rarity"))
    );
}

#[test]
fn every_fixture_parses() {
    let dir = format!("{}/tests/fixtures/items", env!("CARGO_MANIFEST_DIR"));
    let mut n = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "txt") {
            let text = std::fs::read_to_string(&path).unwrap();
            parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            n += 1;
        }
    }
    assert!(n >= 15, "se esperaban al menos 15 fixtures, hay {n}");
}
