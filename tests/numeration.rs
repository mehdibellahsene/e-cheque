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

#[test]
fn spell_seventeen_to_nineteen_as_ten_plus_unit() {
    // Arrange
    let expected = ["dix-sept", "dix-huit", "dix-neuf"];

    // Act
    let actual: Vec<String> = (17..=19).map(spell).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_round_tens_in_swiss_form() {
    // Arrange
    let expected = [
        "vingt",
        "trente",
        "quarante",
        "cinquante",
        "soixante",
        "septante",
        "huitante",
        "nonante",
    ];

    // Act
    let actual: Vec<String> = (2..=9).map(|tens| spell(tens * 10)).collect();

    // Assert
    assert_eq!(actual, expected);
}
