//! Écriture des nombres en toutes lettres, en français.

/// Écrit `number` en toutes lettres.
pub fn spell(number: u32) -> String {
    let words = [
        "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix",
        "onze", "douze", "treize", "quatorze", "quinze", "seize",
    ];
    words[number as usize].to_string()
}
