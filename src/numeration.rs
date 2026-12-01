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

/// Formes régionales des dizaines 70, 80 et 90.
///
/// Partir d'un préréglage, puis ajuster chaque forme si besoin :
///
/// ```
/// use e_cheque::numeration::{Options, spell_with};
///
/// assert_eq!(spell_with(80, Options::FRANCE).unwrap(), "quatre-vingts");
/// assert_eq!(spell_with(80, Options::FRANCE.huitante(true)).unwrap(), "huitante");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    septante: bool,
    huitante: bool,
    nonante: bool,
}

impl Options {
    /// Forme suisse : septante, huitante, nonante.
    pub const SUISSE: Self = Self {
        septante: true,
        huitante: true,
        nonante: true,
    };

    /// Forme belge : septante, quatre-vingts, nonante.
    pub const BELGIQUE: Self = Self {
        septante: true,
        huitante: false,
        nonante: true,
    };

    /// Forme de France : soixante-dix, quatre-vingts, quatre-vingt-dix.
    pub const FRANCE: Self = Self {
        septante: false,
        huitante: false,
        nonante: false,
    };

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
    /// Forme suisse, conformément à l'énoncé.
    fn default() -> Self {
        Self::SUISSE
    }
}

/// Écrit `number` en toutes lettres, de zéro à [`MAX`], en forme suisse.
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
        if number <= 16 {
            return simple(number).to_owned();
        }
        let tens = self.tens(number);
        match tens.rest {
            0 => {
                let plural = plural_mark(tens.multiplied && position == Position::End);
                format!("{}{plural}", tens.word)
            }
            rest => format!(
                "{}{}{}",
                tens.word,
                link(rest, tens.multiplied),
                self.below_hundred(rest, position)
            ),
        }
    }

    /// Décompose `number` (17 à 99) en dizaine et reste, selon les formes régionales choisies.
    fn tens(&self, number: u32) -> Tens {
        let options = self.options;
        match number / 10 {
            7 if !options.septante => Tens::new(tens_word(6), number - 60, false),
            8 if !options.huitante => Tens::new(QUATRE_VINGT, number - 80, true),
            9 if !options.nonante => Tens::new(QUATRE_VINGT, number - 80, true),
            tens => Tens::new(tens_word(tens), number % 10, false),
        }
    }
}

/// Décomposition d'un nombre de 17 à 99 : un mot de dizaine suivi d'un reste.
struct Tens {
    /// Mot de la dizaine : « dix », « vingt », « soixante », « quatre-vingt »…
    word: &'static str,
    /// Reste écrit après la dizaine, de 0 à 19 (« soixante-douze », « quatre-vingt-dix »).
    rest: u32,
    /// « vingt » multiplié (quatre-vingt) : jamais de « et », et un « s » en fin de nombre.
    multiplied: bool,
}

impl Tens {
    const fn new(word: &'static str, rest: u32, multiplied: bool) -> Self {
        Self {
            word,
            rest,
            multiplied,
        }
    }
}

/// Marque du pluriel de « cent » et « vingt », présente seulement quand le mot est multiplié et
/// termine le nombre.
fn plural_mark(applies: bool) -> &'static str {
    if applies { "s" } else { "" }
}

/// Liaison entre la dizaine et son reste : « -et- » devant « un » et « onze », sauf après
/// quatre-vingt ; un trait d'union sinon.
fn link(rest: u32, multiplied: bool) -> &'static str {
    if matches!(rest, 1 | 11) && !multiplied {
        "-et-"
    } else {
        "-"
    }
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
