//! Écriture des nombres en toutes lettres, en français.

/// Nombres qui s'écrivent d'un seul mot, de zéro à seize.
const SIMPLE_NUMBERS: [&str; 17] = [
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize",
];

/// Écrit `number` en toutes lettres.
pub fn spell(number: u32) -> String {
    if number <= 16 {
        SIMPLE_NUMBERS[number as usize].to_owned()
    } else {
        format!("dix-{}", SIMPLE_NUMBERS[(number - 10) as usize])
    }
}
