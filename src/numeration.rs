//! Écriture des nombres en toutes lettres, en français.

/// Nombres qui s'écrivent d'un seul mot, de zéro à seize.
const SIMPLE_NUMBERS: [&str; 17] = [
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize",
];

/// Écrit `number` en toutes lettres.
pub fn spell(number: u32) -> String {
    match number {
        0..=16 => simple(number).to_owned(),
        17..=19 => format!("{}-{}", simple(10), simple(number % 10)),
        _ => [
            "vingt",
            "trente",
            "quarante",
            "cinquante",
            "soixante",
            "septante",
            "huitante",
            "nonante",
        ][(number / 10 - 2) as usize]
            .to_owned(),
    }
}

/// Mot d'un nombre simple (de zéro à seize).
fn simple(number: u32) -> &'static str {
    SIMPLE_NUMBERS[number as usize]
}
