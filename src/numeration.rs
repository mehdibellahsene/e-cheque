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
    let (thousands, rest) = (number / 1000, number % 1000);
    match thousands {
        0 => below_thousand(rest),
        _ => {
            let head = match thousands {
                1 => "mille".to_owned(),
                _ => format!("{} mille", simple(thousands)),
            };
            match rest {
                0 => head,
                _ => format!("{head} {}", below_thousand(rest)),
            }
        }
    }
}

/// Écrit un nombre de 0 à 999.
fn below_thousand(number: u32) -> String {
    let (hundreds, rest) = (number / 100, number % 100);
    match hundreds {
        0 => below_hundred(rest),
        _ => followed_by(hundreds_word(hundreds, rest == 0), rest),
    }
}

/// Mot de la centaine : « cent », « deux cent »… avec un « s » si la centaine est pile et
/// multipliée (« deux cents »).
fn hundreds_word(hundreds: u32, round: bool) -> String {
    let multiplier = match hundreds {
        1 => String::new(),
        _ => format!("{} ", simple(hundreds)),
    };
    let plural = if round && hundreds > 1 { "s" } else { "" };
    format!("{multiplier}{HUNDRED}{plural}")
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
