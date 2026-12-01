//! Écriture des nombres en toutes lettres, en français.

/// Nombres qui s'écrivent d'un seul mot, de zéro à seize.
const SIMPLE_NUMBERS: [&str; 17] = [
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize",
];

/// Noms des dizaines de vingt à nonante, en forme suisse.
const TENS: [&str; 8] = [
    "vingt",
    "trente",
    "quarante",
    "cinquante",
    "soixante",
    "septante",
    "huitante",
    "nonante",
];

/// Mot de la centaine.
const HUNDRED: &str = "cent";

/// Écrit `number` en toutes lettres.
pub fn spell(number: u32) -> String {
    match number {
        0..=99 => below_hundred(number),
        100..=199 => followed_by(HUNDRED.to_owned(), number % 100),
        _ if number % 100 == 0 => format!("{} {HUNDRED}s", simple(number / 100)),
        _ => followed_by(format!("{} {HUNDRED}", simple(number / 100)), number % 100),
    }
}

/// Écrit un nombre de 0 à 99.
fn below_hundred(number: u32) -> String {
    let (tens, unit) = (number / 10, number % 10);
    match number {
        0..=16 => simple(number).to_owned(),
        _ if unit == 0 => tens_word(tens).to_owned(),
        _ => format!("{}{}{}", tens_word(tens), link(unit), simple(unit)),
    }
}

/// Ajoute à `head` le reste `rest` (de 0 à 99), séparé par une espace, sauf s'il est nul.
fn followed_by(head: String, rest: u32) -> String {
    match rest {
        0 => head,
        _ => format!("{head} {}", below_hundred(rest)),
    }
}

/// Liaison entre la dizaine et l'unité : « -et- » devant « un », un trait d'union sinon.
fn link(unit: u32) -> &'static str {
    if unit == 1 { "-et-" } else { "-" }
}

/// Mot d'un nombre simple (de zéro à seize).
fn simple(number: u32) -> &'static str {
    SIMPLE_NUMBERS[number as usize]
}

/// Mot de la dizaine `tens` (de 1 à 9) : « dix », puis vingt à nonante.
fn tens_word(tens: u32) -> &'static str {
    match tens {
        1 => simple(10),
        _ => TENS[(tens - 2) as usize],
    }
}
