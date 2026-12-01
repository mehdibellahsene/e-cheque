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

/// Forme vigésimale de quatre-vingts, sans sa marque du pluriel.
const QUATRE_VINGT: &str = "quatre-vingt";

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

/// Formes régionales des dizaines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    septante: bool,
    huitante: bool,
    nonante: bool,
}

impl Options {
    /// Écrit « septante » si `enabled`, « soixante-dix » sinon.
    #[must_use]
    pub const fn septante(self, enabled: bool) -> Self {
        Self {
            septante: enabled,
            ..self
        }
    }

    /// Écrit « huitante » si `enabled`, « quatre-vingts » sinon.
    #[must_use]
    pub const fn huitante(self, enabled: bool) -> Self {
        Self {
            huitante: enabled,
            ..self
        }
    }

    /// Écrit « nonante » si `enabled`, « quatre-vingt-dix » sinon.
    #[must_use]
    pub const fn nonante(self, enabled: bool) -> Self {
        Self {
            nonante: enabled,
            ..self
        }
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            septante: true,
            huitante: true,
            nonante: true,
        }
    }
}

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
    spell_with(number, Options::default())
}

/// Écrit `number` en toutes lettres avec les `options` régionales.
///
/// # Errors
///
/// Retourne [`OutOfRange`] si `number` dépasse [`MAX`].
pub fn spell_with(number: u32, options: Options) -> Result<String, OutOfRange> {
    if number > MAX {
        return Err(OutOfRange(number));
    }
    Ok(Speller { options }.number(number))
}

/// Écrit les nombres en appliquant des options régionales.
struct Speller {
    options: Options,
}

impl Speller {
    /// Écrit un nombre de 0 à [`MAX`].
    fn number(&self, number: u32) -> String {
        let (thousands, rest) = (number / 1000, number % 1000);
        match thousands {
            0 => self.below_thousand(rest, Position::End),
            _ => self.followed_by(self.scaled(thousands, THOUSAND), rest, Position::End),
        }
    }

    /// Écrit un nombre de 0 à 999, situé à `position` dans le nombre complet.
    fn below_thousand(&self, number: u32, position: Position) -> String {
        let (hundreds, rest) = (number / 100, number % 100);
        let round = rest == 0 && position == Position::End;
        match hundreds {
            0 => self.below_hundred(rest, position),
            _ => self.followed_by(self.hundreds_word(hundreds, round), rest, position),
        }
    }

    /// Mot de la centaine, avec un « s » si elle est multipliée et termine le nombre
    /// (« deux cents »).
    fn hundreds_word(&self, hundreds: u32, round: bool) -> String {
        let plural = plural_mark(round && hundreds > 1);
        format!("{}{plural}", self.scaled(hundreds, HUNDRED))
    }

    /// `word` précédé de son multiplicateur, omis quand il vaut un : « cent », « deux cent »,
    /// « mille », « trois mille ».
    fn scaled(&self, multiplier: u32, word: &str) -> String {
        match multiplier {
            1 => word.to_owned(),
            _ => format!(
                "{} {word}",
                self.below_thousand(multiplier, Position::BeforeThousand)
            ),
        }
    }

    /// Ajoute à `head` le reste `rest` (de 0 à 999) situé à `position`, séparé par une espace,
    /// sauf s'il est nul.
    fn followed_by(&self, head: String, rest: u32, position: Position) -> String {
        match rest {
            0 => head,
            _ => format!("{head} {}", self.below_thousand(rest, position)),
        }
    }

    /// Écrit un nombre de 0 à 99, situé à `position` dans le nombre complet.
    fn below_hundred(&self, number: u32, position: Position) -> String {
        let (tens, unit) = (number / 10, number % 10);
        match number {
            0..=16 => simple(number).to_owned(),
            70..=79 if !self.options.septante => format!(
                "{}{}{}",
                tens_word(6),
                link(unit),
                self.below_hundred(10 + unit, position)
            ),
            80 if !self.options.huitante => {
                format!("{QUATRE_VINGT}{}", plural_mark(position == Position::End))
            }
            81..=89 if !self.options.huitante => format!("{QUATRE_VINGT}-{}", simple(unit)),
            90..=99 if !self.options.nonante => {
                format!("{QUATRE_VINGT}-{}", self.below_hundred(10 + unit, position))
            }
            _ if unit == 0 => tens_word(tens).to_owned(),
            _ => format!("{}{}{}", tens_word(tens), link(unit), simple(unit)),
        }
    }
}

/// Marque du pluriel de « cent » et « vingt », présente seulement quand le mot est multiplié et
/// termine le nombre.
fn plural_mark(applies: bool) -> &'static str {
    if applies { "s" } else { "" }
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
