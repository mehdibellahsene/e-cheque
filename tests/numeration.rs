//! Tests de [`e_cheque::numeration`].

use e_cheque::numeration::{Options, OutOfRange, spell, spell_with};

/// Écrit `number` en toutes lettres : point d'appel unique du module dans ces tests.
fn spelled(number: u32) -> String {
    spell(number).expect("nombre dans les limites")
}

/// Écrit `number` en toutes lettres avec les `options` régionales.
fn spelled_with(number: u32, options: Options) -> String {
    spell_with(number, options).expect("nombre dans les limites")
}

#[test]
fn spell_numbers_from_zero_to_sixteen() {
    // Arrange
    let expected = [
        "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix",
        "onze", "douze", "treize", "quatorze", "quinze", "seize",
    ];

    // Act
    let actual: Vec<String> = (0..=16).map(spelled).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_seventeen_to_nineteen_as_ten_plus_unit() {
    // Arrange
    let expected = ["dix-sept", "dix-huit", "dix-neuf"];

    // Act
    let actual: Vec<String> = (17..=19).map(spelled).collect();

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
    let actual: Vec<String> = (2..=9).map(|tens| spelled(tens * 10)).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_compound_tens_with_hyphen() {
    // Arrange
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (22, "vingt-deux"),
        (35, "trente-cinq"),
        (47, "quarante-sept"),
        (58, "cinquante-huit"),
        (66, "soixante-six"),
        (77, "septante-sept"),
        (88, "huitante-huit"),
        (99, "nonante-neuf"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers.into_iter().map(spelled).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_tens_ending_with_one_using_et_un() {
    // Arrange
    let expected = [
        "vingt-et-un",
        "trente-et-un",
        "quarante-et-un",
        "cinquante-et-un",
        "soixante-et-un",
        "septante-et-un",
        "huitante-et-un",
        "nonante-et-un",
    ];

    // Act
    let actual: Vec<String> = (2..=9).map(|tens| spelled(tens * 10 + 1)).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_one_hundred_to_one_hundred_ninety_nine() {
    // Arrange
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (100, "cent"),
        (101, "cent un"),
        (110, "cent dix"),
        (117, "cent dix-sept"),
        (121, "cent vingt-et-un"),
        (180, "cent huitante"),
        (199, "cent nonante-neuf"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers.into_iter().map(spelled).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_hundreds_with_plural_only_when_round() {
    // Arrange
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (200, "deux cents"),
        (201, "deux cent un"),
        (300, "trois cents"),
        (321, "trois cent vingt-et-un"),
        (580, "cinq cent huitante"),
        (900, "neuf cents"),
        (999, "neuf cent nonante-neuf"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers.into_iter().map(spelled).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_thousands_from_one_to_nine() {
    // Arrange
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (1000, "mille"),
        (1001, "mille un"),
        (1100, "mille cent"),
        (1200, "mille deux cents"),
        (2000, "deux mille"),
        (2021, "deux mille vingt-et-un"),
        (7300, "sept mille trois cents"),
        (9999, "neuf mille neuf cent nonante-neuf"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers.into_iter().map(spelled).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_tens_and_hundreds_of_thousands() {
    // Arrange
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (10_000, "dix mille"),
        (21_000, "vingt-et-un mille"),
        (80_000, "huitante mille"),
        (100_000, "cent mille"),
        (101_101, "cent un mille cent un"),
        (200_000, "deux cent mille"),
        (300_300, "trois cent mille trois cents"),
        (
            999_999,
            "neuf cent nonante-neuf mille neuf cent nonante-neuf",
        ),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers.into_iter().map(spelled).collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_rejects_numbers_beyond_999_999() {
    // Act
    let result = spell(1_000_000);

    // Assert
    assert_eq!(result, Err(OutOfRange(1_000_000)));
}

#[test]
fn spell_seventies_as_soixante_dix_when_septante_is_disabled() {
    // Arrange
    let options = Options::default().septante(false);
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (70, "soixante-dix"),
        (71, "soixante-et-onze"),
        (72, "soixante-douze"),
        (77, "soixante-dix-sept"),
        (79, "soixante-dix-neuf"),
        (170, "cent soixante-dix"),
        (71_000, "soixante-et-onze mille"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers
        .into_iter()
        .map(|number| spelled_with(number, options))
        .collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_eighties_as_quatre_vingts_when_huitante_is_disabled() {
    // Arrange
    let options = Options::default().huitante(false);
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (80, "quatre-vingts"),
        (81, "quatre-vingt-un"),
        (85, "quatre-vingt-cinq"),
        (89, "quatre-vingt-neuf"),
        (180, "cent quatre-vingts"),
        (80_000, "quatre-vingt mille"),
        (280_000, "deux cent quatre-vingt mille"),
        (80_080, "quatre-vingt mille quatre-vingts"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers
        .into_iter()
        .map(|number| spelled_with(number, options))
        .collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn spell_nineties_as_quatre_vingt_dix_when_nonante_is_disabled() {
    // Arrange
    let options = Options::default().nonante(false);
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (90, "quatre-vingt-dix"),
        (91, "quatre-vingt-onze"),
        (92, "quatre-vingt-douze"),
        (97, "quatre-vingt-dix-sept"),
        (99, "quatre-vingt-dix-neuf"),
        (190, "cent quatre-vingt-dix"),
        (90_000, "quatre-vingt-dix mille"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers
        .into_iter()
        .map(|number| spelled_with(number, options))
        .collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn france_preset_uses_soixante_dix_quatre_vingts_and_quatre_vingt_dix() {
    // Arrange
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (71, "soixante-et-onze"),
        (80, "quatre-vingts"),
        (97, "quatre-vingt-dix-sept"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers
        .into_iter()
        .map(|number| spelled_with(number, Options::FRANCE))
        .collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn belgium_preset_uses_septante_quatre_vingts_and_nonante() {
    // Arrange
    let (numbers, expected): (Vec<u32>, Vec<&str>) = [
        (71, "septante-et-un"),
        (80, "quatre-vingts"),
        (97, "nonante-sept"),
    ]
    .into_iter()
    .unzip();

    // Act
    let actual: Vec<String> = numbers
        .into_iter()
        .map(|number| spelled_with(number, Options::BELGIQUE))
        .collect();

    // Assert
    assert_eq!(actual, expected);
}

#[test]
fn default_options_are_the_swiss_preset() {
    // Act
    let options = Options::default();

    // Assert
    assert_eq!(options, Options::SUISSE);
}
