//! Extracción de números y rangos de una línea de texto, sin regex.
//!
//! `+61(60-69) to maximum Life` → patrón `+# to maximum Life`,
//! valores `[61]`, rangos `[Some((60, 69))]`.

/// Resultado de analizar una línea de stat.
#[derive(Debug, Clone, PartialEq)]
pub struct Numbered {
    pub text: String,
    pub pattern: String,
    pub values: Vec<f64>,
    pub ranges: Vec<Option<(f64, f64)>>,
}

/// Intenta leer un número (con signo `-` opcional y decimales) desde `i`.
/// Devuelve `(valor, siguiente_índice)`.
fn read_number(chars: &[char], i: usize, allow_sign: bool) -> Option<(f64, usize)> {
    let mut j = i;
    if allow_sign && j < chars.len() && chars[j] == '-' {
        j += 1;
    }
    let digits_start = j;
    while j < chars.len() && chars[j].is_ascii_digit() {
        j += 1;
    }
    if j == digits_start {
        return None;
    }
    if j + 1 < chars.len() && chars[j] == '.' && chars[j + 1].is_ascii_digit() {
        j += 1;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
    }
    let s: String = chars[i..j].iter().collect();
    s.parse::<f64>().ok().map(|v| (v, j))
}

/// Intenta leer `(a-b)` desde `i` (que debe apuntar a `(`).
fn read_range(chars: &[char], i: usize) -> Option<((f64, f64), usize)> {
    if chars.get(i) != Some(&'(') {
        return None;
    }
    let (a, j) = read_number(chars, i + 1, true)?;
    if chars.get(j) != Some(&'-') {
        return None;
    }
    let (b, k) = read_number(chars, j + 1, true)?;
    if chars.get(k) != Some(&')') {
        return None;
    }
    Some(((a, b), k + 1))
}

/// Un `-` cuenta como signo si no va pegado a algo alfanumérico por la izquierda
/// (así "Two-Handed" o "50-90" no generan negativos).
fn is_sign(chars: &[char], i: usize) -> bool {
    chars[i] == '-'
        && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())
        && (i == 0 || !chars[i - 1].is_alphanumeric())
}

pub fn analyze(line: &str) -> Numbered {
    let chars: Vec<char> = line.chars().collect();
    let mut text = String::with_capacity(line.len());
    let mut pattern = String::with_capacity(line.len());
    let mut values = Vec::new();
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts_number = c.is_ascii_digit() || is_sign(&chars, i);
        // Evita interpretar dígitos dentro de una palabra (p. ej. "T1x").
        let glued_left = i > 0 && chars[i - 1].is_ascii_alphabetic();
        if starts_number && !glued_left {
            if let Some((v, j)) = read_number(&chars, i, true) {
                text.extend(&chars[i..j]);
                pattern.push('#');
                values.push(v);
                match read_range(&chars, j) {
                    Some((r, k)) => {
                        ranges.push(Some(r));
                        i = k;
                    }
                    None => {
                        ranges.push(None);
                        i = j;
                    }
                }
                continue;
            }
        }
        text.push(c);
        pattern.push(c);
        i += 1;
    }
    Numbered {
        text,
        pattern,
        values,
        ranges,
    }
}

/// Solo los números de un valor de propiedad ("50-90", "1.20", "+20%").
pub fn numbers_in(value: &str) -> Vec<f64> {
    let chars: Vec<char> = value.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            if let Some((v, j)) = read_number(&chars, i, false) {
                out.push(v);
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Marcadores que GGG añade al final de una línea entre paréntesis.
pub const LINE_MARKERS: &[&str] = &[
    "implicit",
    "enchant",
    "rune",
    "crafted",
    "fractured",
    "desecrated",
    "augmented",
    "unmet",
];

/// Quita marcadores finales como ` (implicit)` y los devuelve.
pub fn strip_markers(line: &str) -> (&str, Vec<&'static str>) {
    let mut rest = line.trim_end();
    let mut found = Vec::new();
    loop {
        let mut matched = false;
        for m in LINE_MARKERS {
            let suffix_len = m.len() + 2; // "(" + m + ")"
            if rest.len() > suffix_len
                && rest.ends_with(')')
                && rest[..rest.len() - 1].ends_with(m)
                && rest[..rest.len() - 1 - m.len()].ends_with('(')
            {
                rest = rest[..rest.len() - suffix_len].trim_end();
                found.push(*m);
                matched = true;
                break;
            }
        }
        if !matched {
            return (rest, found);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_range() {
        let n = analyze("+61(60-69) to maximum Life");
        assert_eq!(n.pattern, "+# to maximum Life");
        assert_eq!(n.text, "+61 to maximum Life");
        assert_eq!(n.values, vec![61.0]);
        assert_eq!(n.ranges, vec![Some((60.0, 69.0))]);
    }

    #[test]
    fn two_values() {
        let n = analyze("Adds 10(8-12) to 20(18-22) Fire Damage");
        assert_eq!(n.pattern, "Adds # to # Fire Damage");
        assert_eq!(n.values, vec![10.0, 20.0]);
    }

    #[test]
    fn negative_and_decimal() {
        let n = analyze("-10(-15--10)% to Cold Resistance");
        assert_eq!(n.pattern, "#% to Cold Resistance");
        assert_eq!(n.values, vec![-10.0]);
        assert_eq!(n.ranges, vec![Some((-15.0, -10.0))]);
        let n = analyze("Leeches 0.5(0.4-0.6)% of Physical Damage as Life");
        assert_eq!(n.values, vec![0.5]);
        assert_eq!(n.pattern, "Leeches #% of Physical Damage as Life");
    }

    #[test]
    fn hyphen_in_word_is_not_a_sign() {
        let n = analyze("Two-Handed Weapon");
        assert!(n.values.is_empty());
    }

    #[test]
    fn markers() {
        let (s, m) = strip_markers("+20% to Fire Resistance (rune)");
        assert_eq!(s, "+20% to Fire Resistance");
        assert_eq!(m, vec!["rune"]);
        let (s, m) = strip_markers("Level 65 (unmet)");
        assert_eq!(s, "Level 65");
        assert_eq!(m, vec!["unmet"]);
        let (s, m) = strip_markers("Corrupted");
        assert_eq!(s, "Corrupted");
        assert!(m.is_empty());
    }

    #[test]
    fn property_numbers() {
        assert_eq!(numbers_in("50-90 (augmented)"), vec![50.0, 90.0]);
        assert_eq!(numbers_in("+20%"), vec![20.0]);
        assert_eq!(numbers_in("1.20"), vec![1.2]);
    }
}
