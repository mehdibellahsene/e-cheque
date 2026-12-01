//! Tests de [`e_cheque::numeration`].

use e_cheque::numeration::spell;

#[test]
fn spell_numbers_from_zero_to_sixteen() {
    // Arrange
    let expected = [
        "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix",
        "onze", "douze", "treize", "quatorze", "quinze", "seize",
    ];

    // Act
    let actual: Vec<String> = (0..=16).map(spell).collect();

    // Assert
    assert_eq!(actual, expected);
}
