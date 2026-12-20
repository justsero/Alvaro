//! Parser del texto que copia Path of Exile 2 con Ctrl+C / Ctrl+Alt+C
//! (cliente en inglés).
//!
//! El texto se divide en secciones separadas por `--------`. La primera
//! es la cabecera (clase, rareza, nombre, base). El resto se clasifica
//! por su contenido: propiedades, requisitos, sockets, nivel de objeto,
//! modificadores e indicadores como `Corrupted`.
//!
//! El parser es una función pura: no hace E/S ni tiene estado global.

mod model;
mod numbers;

pub use model::*;
pub use numbers::{analyze, Numbered};

const SEPARATOR: &str = "--------";

/// Analiza el texto copiado de un objeto.
pub fn parse(raw: &str) -> Result<Item, ParseError> {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.trim().lines().map(str::trim_end).collect();

    let mut sections: Vec<Vec<&str>> = vec![Vec::new()];
    for line in lines {
        if line == SEPARATOR {
            sections.push(Vec::new());
        } else if !line.trim().is_empty() {
            sections
                .last_mut()
                .expect("siempre hay una sección")
                .push(line.trim());
        }
    }
    sections.retain(|s| !s.is_empty());
    if sections.is_empty() {
        return Err(ParseError::NotAnItem);
    }

    let mut item = parse_header(&sections[0])?;
    item.advanced = normalized.contains("{ ") && normalized.contains("Modifier");

    let mut seen_item_level = false;
    for section in &sections[1..] {
        parse_section(&mut item, section, &mut seen_item_level);
    }

    if item.waystone_tier.is_none() && item.category == ItemCategory::Waystone {
        item.waystone_tier = tier_from_type_line(&item.type_line);
    }
    Ok(item)
}

fn parse_header(header: &[&str]) -> Result<Item, ParseError> {
    let mut it = header.iter();
    let item_class = it
        .next()
        .and_then(|l| l.strip_prefix("Item Class:"))
        .map(|s| s.trim().to_string())
        .ok_or(ParseError::NotAnItem)?;
    let rarity = it
        .next()
        .and_then(|l| l.strip_prefix("Rarity:"))
        .map(Rarity::from_text)
        .ok_or(ParseError::MissingHeader("Rarity"))?;
    let names: Vec<&str> = it.copied().collect();

    let (name, type_line) = match names.as_slice() {
        [] => return Err(ParseError::MissingHeader("nombre del objeto")),
        [only] => (None, only.to_string()),
        [.., n, t] => (Some(n.to_string()), t.to_string()),
    };
    let type_line = type_line
        .strip_prefix("Superior ")
        .map(str::to_string)
        .unwrap_or(type_line);

    Ok(Item {
        category: category_from_class(&item_class),
        item_class,
        rarity,
        name,
        type_line,
        item_level: None,
        quality: None,
        stack_size: None,
        waystone_tier: None,
        gem_level: None,
        sockets: None,
        requirements: Requirements::default(),
        properties: Vec::new(),
        mods: Vec::new(),
        corrupted: false,
        unidentified: false,
        mirrored: false,
        sanctified: false,
        advanced: false,
    })
}

/// Estado del bloque `{ … Modifier … }` actual en copia avanzada.
#[derive(Clone)]
struct ModHeader {
    source: ModSource,
    affix: Option<Affix>,
    name: Option<String>,
    tier: Option<u32>,
    tags: Vec<String>,
}

fn parse_section(item: &mut Item, section: &[&str], seen_item_level: &mut bool) {
    let first = section[0];

    // Requisitos: formato PoE2 en una línea o formato antiguo en varias.
    if first.starts_with("Requires") || first == "Requirements:" {
        parse_requirements(&mut item.requirements, section);
        return;
    }

    let mut header: Option<ModHeader> = None;
    let mut plain_candidates: Vec<&str> = Vec::new();
    let mut is_property_section = true;

    for &line in section {
        match line {
            "Corrupted" => {
                item.corrupted = true;
                continue;
            }
            "Unidentified" => {
                item.unidentified = true;
                continue;
            }
            "Mirrored" => {
                item.mirrored = true;
                continue;
            }
            "Sanctified" => {
                item.sanctified = true;
                continue;
            }
            _ => {}
        }
        if let Some(v) = line.strip_prefix("Item Level:") {
            item.item_level = v.trim().parse().ok();
            *seen_item_level = true;
            continue;
        }
        if let Some(v) = line.strip_prefix("Sockets:") {
            let raw = v.trim().to_string();
            let count = raw
                .split_whitespace()
                .map(|g| g.chars().filter(|c| c.is_alphabetic()).count() as u32)
                .sum();
            item.sockets = Some(Sockets { raw, count });
            continue;
        }
        if line.starts_with("Note:") {
            continue;
        }
        if line.starts_with('{') && line.ends_with('}') {
            header = Some(parse_mod_header(line));
            is_property_section = false;
            continue;
        }
        // Texto explicativo entre paréntesis (copia avanzada).
        if line.starts_with('(') && line.ends_with(')') {
            continue;
        }

        let (stripped, markers) = numbers::strip_markers(line);
        let marker_source = markers.iter().find_map(|m| source_from_marker(m));

        if header.is_some() || marker_source.is_some() {
            if item.rarity == Rarity::Currency {
                continue;
            }
            let h = header.clone();
            let source = marker_source
                .or(h.as_ref().map(|h| h.source))
                .unwrap_or(ModSource::Explicit);
            push_mod(item, stripped, source, h);
            is_property_section = false;
            continue;
        }

        if let Some((key, value)) = split_property(line) {
            if is_property_section && !*seen_item_level {
                add_property(item, key, value);
                continue;
            }
        }
        is_property_section = false;
        plain_candidates.push(line);
    }

    // Copia normal (Ctrl+C) sin cabeceras: después del nivel de objeto,
    // una sección con números y sin "clave: valor" son explícitos.
    if !item.advanced
        && *seen_item_level
        && item.rarity != Rarity::Currency
        && !plain_candidates.is_empty()
        && plain_candidates
            .iter()
            .any(|l| l.chars().any(|c| c.is_ascii_digit()))
        && plain_candidates.iter().all(|l| split_property(l).is_none())
    {
        for line in plain_candidates {
            push_mod(item, line, ModSource::Explicit, None);
        }
    }
}

fn push_mod(item: &mut Item, line: &str, source: ModSource, header: Option<ModHeader>) {
    let n = numbers::analyze(line);
    let (affix, name, tier, tags) = match header {
        Some(h) => (h.affix, h.name, h.tier, h.tags),
        None => (None, None, None, Vec::new()),
    };
    item.mods.push(Modifier {
        source,
        affix,
        name,
        tier,
        tags,
        text: n.text,
        pattern: n.pattern,
        values: n.values,
        ranges: n.ranges,
    });
}

fn source_from_marker(m: &str) -> Option<ModSource> {
    Some(match m {
        "implicit" => ModSource::Implicit,
        "enchant" => ModSource::Enchant,
        "rune" => ModSource::Rune,
        "crafted" => ModSource::Crafted,
        "fractured" => ModSource::Fractured,
        "desecrated" => ModSource::Desecrated,
        _ => return None,
    })
}

/// `{ Prefix Modifier "Hale" (Tier: 6) — Life }`
fn parse_mod_header(line: &str) -> ModHeader {
    let inner = line.trim_start_matches('{').trim_end_matches('}').trim();
    let (left, tags) = match inner.split_once('—') {
        Some((l, t)) => (
            l.trim(),
            t.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        ),
        None => (inner, Vec::new()),
    };

    let name = left.split('"').nth(1).map(str::to_string);
    let tier = ["(Tier:", "(Rank:"].iter().find_map(|k| {
        left.split_once(k)
            .and_then(|(_, rest)| rest.split(')').next())
            .and_then(|n| n.trim().parse().ok())
    });
    // Las palabras clave están antes del nombre entre comillas.
    let kind = left.split('"').next().unwrap_or(left);

    let affix = if kind.contains("Prefix") {
        Some(Affix::Prefix)
    } else if kind.contains("Suffix") {
        Some(Affix::Suffix)
    } else {
        None
    };
    let source = if kind.contains("Fractured") {
        ModSource::Fractured
    } else if kind.contains("Desecrated") {
        ModSource::Desecrated
    } else if kind.contains("Crafted") {
        ModSource::Crafted
    } else if kind.contains("Enchant") {
        ModSource::Enchant
    } else if kind.contains("Implicit") {
        ModSource::Implicit
    } else if kind.contains("Rune") {
        ModSource::Rune
    } else {
        ModSource::Explicit
    };
    ModHeader {
        source,
        affix,
        name,
        tier,
        tags,
    }
}

/// Divide `Clave: valor`. Rechaza líneas largas que solo contienen ":"
/// por casualidad (frases de texto de ambientación).
fn split_property(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once(": ")?;
    if k.is_empty() || k.len() > 40 || v.trim().is_empty() {
        return None;
    }
    Some((k.trim(), v.trim()))
}

fn add_property(item: &mut Item, key: &str, value: &str) {
    let (clean, markers) = numbers::strip_markers(value);
    let numbers = numbers::numbers_in(clean);
    match key {
        "Quality" => item.quality = numbers.first().map(|v| *v as u32),
        "Stack Size" => {
            if let [a, b, ..] = numbers.as_slice() {
                item.stack_size = Some((*a as u32, *b as u32));
            }
        }
        "Waystone Tier" | "Map Tier" => item.waystone_tier = numbers.first().map(|v| *v as u32),
        "Level" if item.rarity == Rarity::Gem => {
            item.gem_level = numbers.first().map(|v| *v as u32)
        }
        _ => {}
    }
    item.properties.push(Property {
        name: key.to_string(),
        value: clean.to_string(),
        numbers,
        augmented: markers.contains(&"augmented"),
    });
}

fn parse_requirements(req: &mut Requirements, section: &[&str]) {
    let remove_markers = |s: &str| s.replace("(augmented)", "").replace("(unmet)", "");
    for &line in section {
        // Formato PoE2: "Requires: Level 65, 98 Str, 98 Int"
        if let Some(rest) = line.strip_prefix("Requires") {
            let rest = remove_markers(rest.trim_start_matches(':'));
            for part in rest.split(',') {
                let words: Vec<&str> = part.split_whitespace().collect();
                match words.as_slice() {
                    ["Level", n] => req.level = n.parse().ok(),
                    [n, stat] => set_attr(req, stat, n.parse().ok()),
                    _ => {}
                }
            }
            continue;
        }
        // Formato antiguo: "Level: 65", "Str: 98"…
        if let Some((k, v)) = line.split_once(':') {
            let v = remove_markers(v);
            let n = v.trim().parse().ok();
            match k.trim() {
                "Level" => req.level = n,
                stat => set_attr(req, stat, n),
            }
        }
    }
}

fn set_attr(req: &mut Requirements, stat: &str, n: Option<u32>) {
    match stat {
        "Str" | "Strength" => req.str = n,
        "Dex" | "Dexterity" => req.dex = n,
        "Int" | "Intelligence" => req.int = n,
        _ => {}
    }
}

fn tier_from_type_line(type_line: &str) -> Option<u32> {
    let (_, rest) = type_line.split_once("(Tier ")?;
    rest.trim_end_matches(')').trim().parse().ok()
}

fn category_from_class(class: &str) -> ItemCategory {
    use ItemCategory::*;
    match class {
        "Body Armours" => BodyArmour,
        "Helmets" => Helmet,
        "Gloves" => Gloves,
        "Boots" => Boots,
        "Shields" => Shield,
        "Bucklers" => Buckler,
        "Foci" => Focus,
        "Quivers" => Quiver,
        "Rings" => Ring,
        "Amulets" => Amulet,
        "Belts" => Belt,
        "Jewels" => Jewel,
        "Life Flasks" | "Mana Flasks" => Flask,
        "Charms" => Charm,
        "Bows" => Bow,
        "Crossbows" => Crossbow,
        "Wands" => Wand,
        "Staves" => Staff,
        "Sceptres" => Sceptre,
        "Waystones" => Waystone,
        "Tablet" | "Tablets" => Tablet,
        "Relics" => Relic,
        "Skill Gems" | "Support Gems" => Gem,
        "One Hand Maces" | "Claws" | "Daggers" | "One Hand Swords" | "One Hand Axes" | "Spears"
        | "Flails" => OneHandWeapon,
        "Two Hand Maces" | "Quarterstaves" | "Two Hand Swords" | "Two Hand Axes" | "Warstaves" => {
            TwoHandWeapon
        }
        c if c.contains("Currency") || c.contains("Omen") || c.contains("Fragment") => Currency,
        c if c.contains("Socketable") => Socketable,
        _ => Unknown,
    }
}
