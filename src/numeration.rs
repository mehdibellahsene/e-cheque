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

/// Mot du millier.
const THOUSAND: &str = "mille";

/// Place d'un groupe de trois chiffres dans le nombre, qui décide de l'accord de « cent ».
#[derive(Clone, Copy, PartialEq, Eq)]
enum Position {
    /// Le groupe termine le nombre : « deux cents ».
    End,
    /// Le groupe multiplie « mille », qui le suit : « deux cent mille ».
    BeforeThousand,
}

/// Plus grand nombre que le module sait écrire.
pub const MAX: u32 = 999_999;

/// Nombre trop grand pour être écrit en toutes lettres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} dépasse le plus grand nombre pris en charge ({MAX})")]
pub struct OutOfRange(pub u32);

/// Écrit `number` en toutes lettres, de zéro à [`MAX`].
///
/// # Exemple
///
/// ```
/// use e_cheque::numeration::spell;
///
/// assert_eq!(spell(321).unwrap(), "trois cent vingt-et-un");
/// ```
///
/// # Errors
///
/// Retourne [`OutOfRange`] si `number` dépasse [`MAX`].
pub fn spell(number: u32) -> Result<String, OutOfRange> {
    if number > MAX {
        return Err(OutOfRange(number));
    }
    let (thousands, rest) = (number / 1000, number % 1000);
    Ok(match thousands {
        0 => below_thousand(rest, Position::End),
        _ => followed_by(scaled(thousands, THOUSAND), rest),
    })
}

/// Écrit un nombre de 0 à 999, situé à `position` dans le nombre complet.
fn below_thousand(number: u32, position: Position) -> String {
    let (hundreds, rest) = (number / 100, number % 100);
    let round = rest == 0 && position == Position::End;
    match hundreds {
        0 => below_hundred(rest),
        _ => followed_by(hundreds_word(hundreds, round), rest),
    }
}

/// Mot de la centaine, avec un « s » si elle est multipliée et termine le nombre
/// (« deux cents »).
fn hundreds_word(hundreds: u32, round: bool) -> String {
    let plural = if round && hundreds > 1 { "s" } else { "" };
    format!("{}{plural}", scaled(hundreds, HUNDRED))
}

/// `word` précédé de son multiplicateur, omis quand il vaut un : « cent », « deux cent »,
/// « mille », « trois mille ».
fn scaled(multiplier: u32, word: &str) -> String {
    match multiplier {
        1 => word.to_owned(),
        _ => format!(
            "{} {word}",
            below_thousand(multiplier, Position::BeforeThousand)
        ),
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

/// Ajoute à `head` le reste `rest` (de 0 à 999), séparé par une espace, sauf s'il est nul.
fn followed_by(head: String, rest: u32) -> String {
    match rest {
        0 => head,
        _ => format!("{head} {}", below_thousand(rest, Position::End)),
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
