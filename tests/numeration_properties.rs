//! Tests de propriétés de [`e_cheque::numeration`].
//!
//! Plutôt que des exemples choisis à la main, chaque propriété est vérifiée par `proptest` sur
//! des centaines de nombres et de combinaisons d'options tirés au hasard ; en cas d'échec, le
//! contre-exemple est réduit au plus simple.

use e_cheque::numeration::{MAX, Options, OutOfRange, spell, spell_with};
use proptest::prelude::*;

/// Mots qui composent les nombres de zéro à MAX, une fois les traits d'union retirés
/// (« quatre-vingt » donne « quatre » et « vingt »).
const VOCABULARY: [&str; 30] = [
    "zéro",
    "un",
    "deux",
    "trois",
    "quatre",
    "cinq",
    "six",
    "sept",
    "huit",
    "neuf",
    "dix",
    "onze",
    "douze",
    "treize",
    "quatorze",
    "quinze",
    "seize",
    "vingt",
    "vingts",
    "trente",
    "quarante",
    "cinquante",
    "soixante",
    "septante",
    "huitante",
    "nonante",
    "cent",
    "cents",
    "mille",
    "et",
];

/// Écrit `number` en toutes lettres avec les `options` régionales.
fn spelled_with(number: u32, options: Options) -> String {
    spell_with(number, options).expect("nombre dans les limites")
}

/// Nombres de zéro à MAX, en incluant toujours les valeurs limites.
fn any_number() -> impl Strategy<Value = u32> {
    prop_oneof![Just(0), Just(1), Just(MAX), 0..=MAX]
}

/// Formes septante / huitante / nonante activées ou non.
fn any_forms() -> impl Strategy<Value = (bool, bool, bool)> {
    (any::<bool>(), any::<bool>(), any::<bool>())
}

/// Options construites à partir des formes `(septante, huitante, nonante)`.
fn options_from((septante, huitante, nonante): (bool, bool, bool)) -> Options {
    Options::default()
        .septante(septante)
        .huitante(huitante)
        .nonante(nonante)
}

/// Toutes les combinaisons des formes septante / huitante / nonante.
fn any_options() -> impl Strategy<Value = Options> {
    any_forms().prop_map(options_from)
}

/// Vrai si un groupe de trois chiffres de `number` a `digit` pour chiffre des dizaines.
fn has_tens_digit(number: u32, digit: u32) -> bool {
    [number % 1000, number / 1000]
        .iter()
        .any(|group| group % 100 / 10 == digit)
}

/// Nombres dont aucun groupe de trois chiffres n'a une dizaine de 70 à 99.
fn numbers_without_seventies_to_nineties() -> impl Strategy<Value = u32> {
    let group = (0u32..10, 0u32..7, 0u32..10).prop_map(|(h, t, u)| h * 100 + t * 10 + u);
    (group.clone(), group).prop_map(|(thousands, rest)| thousands * 1000 + rest)
}

proptest! {
    /// Tout nombre de zéro à MAX s'écrit avec les seuls mots du vocabulaire des nombres,
    /// séparés par une seule espace ou un seul trait d'union.
    #[test]
    fn every_word_belongs_to_the_vocabulary(number in any_number(), options in any_options()) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        for word in words.split([' ', '-']) {
            prop_assert!(VOCABULARY.contains(&word), "mot «{word}» inattendu dans «{words}»");
        }
    }

    /// Changer un seul chiffre d'un nombre change toujours son écriture.
    #[test]
    fn changing_one_digit_changes_the_spelling(
        number in any_number(),
        position in 0u32..6,
        digit in 0u32..10,
        options in any_options(),
    ) {
        // Arrange
        let weight = 10u32.pow(position);
        let current = number / weight % 10;
        prop_assume!(digit != current);
        let other = number - current * weight + digit * weight;

        // Act
        let (words, other_words) = (spelled_with(number, options), spelled_with(other, options));

        // Assert
        prop_assert_ne!(words, other_words, "{} et {}", number, other);
    }

    /// « zéro » ne s'écrit que pour le nombre zéro lui-même.
    #[test]
    fn zero_is_only_spelled_alone(number in any_number(), options in any_options()) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        prop_assert_eq!(words.contains("zéro"), number == 0, "{}", words);
    }

    /// Un nombre d'au moins mille s'écrit : ses milliers, une espace, puis ses trois derniers
    /// chiffres.
    #[test]
    fn thousands_are_followed_by_the_last_three_digits(
        thousands in 1u32..1000,
        rest in 1u32..1000,
        options in any_options(),
    ) {
        // Arrange
        let number = thousands * 1000 + rest;

        // Act
        let words = spelled_with(number, options);

        // Assert
        let expected = format!(
            "{} {}",
            spelled_with(thousands * 1000, options),
            spelled_with(rest, options)
        );
        prop_assert_eq!(words, expected);
    }

    /// Un nombre d'au moins cent se termine par l'écriture de ses deux derniers chiffres.
    #[test]
    fn last_two_digits_end_the_spelling(number in 100..=MAX, options in any_options()) {
        // Arrange
        prop_assume!(number % 100 != 0);

        // Act
        let words = spelled_with(number, options);

        // Assert
        let ending = format!(" {}", spelled_with(number % 100, options));
        prop_assert!(words.ends_with(&ending), "{words} ne finit pas par «{ending}»");
    }

    /// « cents » et « vingts » ne prennent un « s » qu'en fin de nombre, et « mille » jamais.
    #[test]
    fn plural_marks_only_end_the_number(number in any_number(), options in any_options()) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        for plural in ["cents", "vingts"] {
            prop_assert!(!words.contains(plural) || words.ends_with(plural), "{words}");
        }
        prop_assert!(!words.contains("milles"), "{words}");
    }

    /// « cent » prend un « s » exactement quand le nombre se termine par une centaine pile
    /// multipliée : « deux cents », « mille trois cents ».
    #[test]
    fn cent_takes_plural_only_for_round_multiplied_hundreds(
        number in any_number(),
        options in any_options(),
    ) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        let round_multiplied_hundred = number % 100 == 0 && number % 1000 >= 200;
        prop_assert_eq!(words.ends_with("cents"), round_multiplied_hundred, "{}", words);
    }

    /// Les options régionales ne changent que les dizaines de 70 à 99.
    #[test]
    fn options_only_change_seventies_to_nineties(
        number in numbers_without_seventies_to_nineties(),
        options in any_options(),
    ) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        prop_assert_eq!(words, spelled_with(number, Options::SUISSE));
    }

    /// Une centaine pile prend un « s » si et seulement si elle est multipliée, qu'elle suive
    /// ou non des milliers : « cent », « deux cents », « mille trois cents ».
    #[test]
    fn round_hundreds_take_plural_only_when_multiplied(
        thousands in 0u32..1000,
        hundreds in 1u32..10,
        options in any_options(),
    ) {
        // Act
        let words = spelled_with(thousands * 1000 + hundreds * 100, options);

        // Assert
        prop_assert_eq!(words.ends_with("cents"), hundreds >= 2, "{}", words);
    }

    /// « cent » et « mille » ne sont jamais précédés de « un » comme multiplicateur.
    #[test]
    fn un_never_multiplies_cent_or_mille(number in any_number(), options in any_options()) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        prop_assert!(!words.contains("un cent"), "{words}");
        prop_assert!(!words.starts_with("un mille"), "{words}");
    }

    /// « et » relie la dizaine à « un » ou « onze », sauf après quatre-vingt, et nulle part
    /// ailleurs.
    #[test]
    fn et_joins_un_and_onze_except_after_quatre_vingt(
        number in any_number(),
        options in any_options(),
    ) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        for compound in words.split(' ') {
            let parts: Vec<&str> = compound.split('-').collect();
            for (index, part) in parts.iter().enumerate().skip(1) {
                if *part == "et" {
                    let next = parts.get(index + 1).copied();
                    prop_assert!(matches!(next, Some("un" | "onze")), "{words}");
                }
                if matches!(*part, "un" | "onze") {
                    let has_et = parts[index - 1] == "et";
                    let before = &parts[..index - usize::from(has_et)];
                    let after_quatre_vingt = before.ends_with(&["quatre", "vingt"]);
                    prop_assert_eq!(has_et, !after_quatre_vingt, "{}", words);
                }
            }
        }
    }

    /// « septante », « huitante » et « nonante » s'écrivent si et seulement si leur forme est
    /// activée et que le nombre contient la dizaine correspondante.
    #[test]
    fn regional_words_follow_the_options(number in any_number(), forms in any_forms()) {
        // Arrange
        let (septante, huitante, nonante) = forms;

        // Act
        let words = spelled_with(number, options_from(forms));

        // Assert
        prop_assert_eq!(words.contains("septante"), septante && has_tens_digit(number, 7));
        prop_assert_eq!(words.contains("huitante"), huitante && has_tens_digit(number, 8));
        prop_assert_eq!(words.contains("nonante"), nonante && has_tens_digit(number, 9));
    }

    /// « quatre-vingt » prend un « s » en fin de nombre, jamais devant « mille ».
    #[test]
    fn quatre_vingt_takes_plural_only_at_the_end(
        thousands in 0u32..1000,
        rest in 0u32..1000,
        forms in any_forms(),
    ) {
        // Arrange
        let options = options_from(forms).huitante(false);

        // Act
        let ending = spelled_with(thousands * 1000 + 80, options);
        let leading = spelled_with(80_000 + rest, options);

        // Assert
        prop_assert!(ending.ends_with("quatre-vingts"), "{ending}");
        prop_assert!(leading.starts_with("quatre-vingt mille"), "{leading}");
    }

    /// Les formes vigésimales écrivent la dizaine précédente puis le reste : soixante-dix-sept
    /// finit par dix-sept, quatre-vingt-onze par onze.
    #[test]
    fn vigesimal_forms_end_with_their_remainder(thousands in 0u32..1000, rest in 1u32..20) {
        // Arrange
        let (prefix, options) = (thousands * 1000, Options::FRANCE);
        let remainder = spelled_with(rest, options);

        // Act
        let quatre_vingt = spelled_with(prefix + 80 + rest, options);
        let soixante = spelled_with(prefix + 60 + rest, options);

        // Assert
        prop_assert!(quatre_vingt.ends_with(&format!("quatre-vingt-{remainder}")), "{quatre_vingt}");
        prop_assert!(soixante.ends_with(&remainder), "{soixante}");
    }

    /// Tout nombre au-delà de MAX est refusé.
    #[test]
    fn numbers_beyond_limit_are_rejected(number in (MAX + 1)..) {
        // Act
        let result = spell(number);

        // Assert
        prop_assert_eq!(result, Err(OutOfRange(number)));
    }
}
