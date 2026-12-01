//! Tests de propriétés de [`e_cheque::numeration`].
//!
//! Plutôt que des exemples choisis à la main, chaque propriété est vérifiée par `proptest` sur
//! des centaines de nombres et de combinaisons d'options tirés au hasard ; en cas d'échec, le
//! contre-exemple est réduit au plus simple.

use e_cheque::numeration::{MAX, Options, OutOfRange, spell, spell_with};
use proptest::prelude::*;

/// Écrit `number` en toutes lettres avec les `options` régionales.
fn spelled_with(number: u32, options: Options) -> String {
    spell_with(number, options).expect("nombre dans les limites")
}

/// Toutes les combinaisons des formes septante / huitante / nonante.
fn any_options() -> impl Strategy<Value = Options> {
    (any::<bool>(), any::<bool>(), any::<bool>()).prop_map(|(septante, huitante, nonante)| {
        Options::default()
            .septante(septante)
            .huitante(huitante)
            .nonante(nonante)
    })
}

/// Nombres dont aucun groupe de trois chiffres n'a une dizaine de 70 à 99.
fn numbers_without_seventies_to_nineties() -> impl Strategy<Value = u32> {
    let group = (0u32..10, 0u32..7, 0u32..10).prop_map(|(h, t, u)| h * 100 + t * 10 + u);
    (group.clone(), group).prop_map(|(thousands, rest)| thousands * 1000 + rest)
}

proptest! {
    /// Tout nombre de zéro à MAX s'écrit en minuscules, avec des mots séparés par une seule
    /// espace ou un seul trait d'union.
    #[test]
    fn every_number_in_range_is_well_formed(number in 0..=MAX, options in any_options()) {
        // Act
        let words = spelled_with(number, options);

        // Assert
        prop_assert!(
            words.chars().all(|c| c.is_ascii_lowercase() || matches!(c, 'é' | ' ' | '-')),
            "caractère inattendu : {words}"
        );
        prop_assert!(
            words.split([' ', '-']).all(|word| !word.is_empty()),
            "séparateur mal placé : {words}"
        );
    }

    /// Deux nombres différents ne s'écrivent jamais de la même façon.
    #[test]
    fn distinct_numbers_have_distinct_spellings(
        a in 0..=MAX,
        b in 0..=MAX,
        options in any_options(),
    ) {
        // Arrange
        prop_assume!(a != b);

        // Act
        let (words_a, words_b) = (spelled_with(a, options), spelled_with(b, options));

        // Assert
        prop_assert_ne!(words_a, words_b);
    }

    /// « zéro » ne s'écrit que pour le nombre zéro lui-même.
    #[test]
    fn zero_is_only_spelled_alone(number in 0..=MAX, options in any_options()) {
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
    fn plural_marks_only_end_the_number(number in 0..=MAX, options in any_options()) {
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
        number in 0..=MAX,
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

    /// Tout nombre au-delà de MAX est refusé.
    #[test]
    fn numbers_beyond_limit_are_rejected(number in (MAX + 1)..) {
        // Act
        let result = spell(number);

        // Assert
        prop_assert_eq!(result, Err(OutOfRange(number)));
    }
}
