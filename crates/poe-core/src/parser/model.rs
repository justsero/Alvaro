//! Tipos de datos que produce el parser. No dependen del trade ni de la red.

/// Rareza tal y como aparece en la línea `Rarity:`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    /// Cualquier otro valor (p. ej. "Divination Card" si GGG añade más).
    Other(String),
}

impl Rarity {
    pub(crate) fn from_text(s: &str) -> Self {
        match s.trim() {
            "Normal" => Rarity::Normal,
            "Magic" => Rarity::Magic,
            "Rare" => Rarity::Rare,
            "Unique" => Rarity::Unique,
            "Currency" => Rarity::Currency,
            "Gem" => Rarity::Gem,
            other => Rarity::Other(other.to_string()),
        }
    }
}

/// Categoría de dominio derivada de `Item Class:`. La traducción a
/// categorías del trade se hace en el módulo `trade`, no aquí.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemCategory {
    BodyArmour,
    Helmet,
    Gloves,
    Boots,
    Shield,
    Buckler,
    Focus,
    Quiver,
    Ring,
    Amulet,
    Belt,
    Jewel,
    Flask,
    Charm,
    OneHandWeapon,
    TwoHandWeapon,
    Bow,
    Crossbow,
    Wand,
    Staff,
    Sceptre,
    Waystone,
    Tablet,
    Currency,
    Socketable,
    Gem,
    Relic,
    Unknown,
}

/// Origen de un modificador. Determina la categoría de stat en el trade
/// (`implicit.stat_…`, `explicit.stat_…`, `fractured.stat_…`, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModSource {
    Implicit,
    Explicit,
    Fractured,
    Desecrated,
    Enchant,
    Rune,
    Crafted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Affix {
    Prefix,
    Suffix,
}

/// Un modificador (una línea de stat).
#[derive(Debug, Clone, PartialEq)]
pub struct Modifier {
    pub source: ModSource,
    /// Solo con copia avanzada (Ctrl+Alt+C).
    pub affix: Option<Affix>,
    /// Nombre del afijo, p. ej. "Hale". Solo con copia avanzada.
    pub name: Option<String>,
    /// Tier del afijo. Solo con copia avanzada.
    pub tier: Option<u32>,
    /// Etiquetas tras el guion largo: "Life", "Elemental", "Fire"…
    pub tags: Vec<String>,
    /// Texto de la línea sin rangos ni marcadores como `(implicit)`.
    pub text: String,
    /// Texto con los números sustituidos por `#`, en el formato de
    /// `/api/trade2/data/stats` (p. ej. `+#% to Fire Resistance`).
    pub pattern: String,
    /// Valores numéricos en el orden en que aparecen.
    pub values: Vec<f64>,
    /// Rango de cada valor si la copia avanzada lo indica (mismo orden que `values`).
    pub ranges: Vec<Option<(f64, f64)>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    pub name: String,
    /// Texto del valor sin el marcador `(augmented)`.
    pub value: String,
    /// Números encontrados en el valor (p. ej. "50-90" → [50, 90]).
    pub numbers: Vec<f64>,
    pub augmented: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Requirements {
    pub level: Option<u32>,
    pub str: Option<u32>,
    pub dex: Option<u32>,
    pub int: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sockets {
    /// Texto tal cual, p. ej. "S S".
    pub raw: String,
    pub count: u32,
}

/// Resultado del parser.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub item_class: String,
    pub category: ItemCategory,
    pub rarity: Rarity,
    /// Nombre propio (raros y únicos). `None` en el resto.
    pub name: Option<String>,
    /// Línea de tipo. En raros/únicos/normales/divisa es la base.
    /// En mágicos incluye prefijo/sufijo: la base exacta se resuelve
    /// en la fase 2 con la lista de bases del trade (`base_type_for_magic`).
    pub type_line: String,
    pub item_level: Option<u32>,
    pub quality: Option<u32>,
    pub stack_size: Option<(u32, u32)>,
    pub waystone_tier: Option<u32>,
    pub gem_level: Option<u32>,
    pub sockets: Option<Sockets>,
    pub requirements: Requirements,
    pub properties: Vec<Property>,
    pub mods: Vec<Modifier>,
    pub corrupted: bool,
    pub unidentified: bool,
    pub mirrored: bool,
    pub sanctified: bool,
    /// `true` si el texto venía de Ctrl+Alt+C (contiene cabeceras `{ … }`).
    pub advanced: bool,
}

impl Item {
    pub fn property(&self, name: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.name == name)
    }

    pub fn mods_of(&self, source: ModSource) -> impl Iterator<Item = &Modifier> {
        self.mods.iter().filter(move |m| m.source == source)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// El texto no empieza por `Item Class:` (no es un objeto de PoE2 en inglés).
    NotAnItem,
    /// Falta la línea `Rarity:` o el nombre del objeto.
    MissingHeader(&'static str),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::NotAnItem => {
                write!(f, "el texto no es un objeto de Path of Exile 2 (en inglés)")
            }
            ParseError::MissingHeader(what) => write!(f, "cabecera incompleta: falta {what}"),
        }
    }
}

impl std::error::Error for ParseError {}
