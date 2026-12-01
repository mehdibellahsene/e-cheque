//! Tests de propriétés de [`e_cheque::numeration`].
//!
//! Plutôt que des exemples choisis à la main, chaque propriété est vérifiée par `proptest` sur
//! des centaines de nombres tirés au hasard ; en cas d'échec, le contre-exemple est réduit au
//! plus simple.

use e_cheque::numeration::{OutOfRange, spell};
use proptest::prelude::*;

/// Écrit `number` en toutes lettres : point d'appel unique du module dans ces tests.
fn spelled(number: u32) -> String {
    spell(number).expect("nombre dans les limites")
}

proptest! {
    /// Un nombre d'au moins mille s'écrit : ses milliers, une espace, puis ses trois derniers
    /// chiffres.
    #[test]
    fn thousands_are_followed_by_the_last_three_digits(
        thousands in 1u32..1000,
        rest in 1u32..1000,
    ) {
        // Arrange
        let number = thousands * 1000 + rest;

        // Act
        let words = spelled(number);

        // Assert
        prop_assert_eq!(words, format!("{} {}", spelled(thousands * 1000), spelled(rest)));
    }

    /// « cent » reste invariable devant « mille » : « deux cent mille ».
    #[test]
    fn hundreds_before_thousand_never_take_plural(thousands in 1u32..1000) {
        // Act
        let words = spelled(thousands * 1000);

        // Assert
        prop_assert!(!words.contains("cents"), "{words}");
    }

    /// Tout nombre au-delà de 999 999 est refusé.
    #[test]
    fn numbers_beyond_limit_are_rejected(number in 1_000_000u32..) {
        // Act
        let result = spell(number);

        // Assert
        prop_assert_eq!(result, Err(OutOfRange(number)));
    }
}
