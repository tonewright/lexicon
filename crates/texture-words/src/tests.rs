// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{one_slip, TextureWord, TELLING};

#[test]
fn texture_names_round_trip_in_declaration_order() {
    for (at, word) in TextureWord::ALL.into_iter().enumerate() {
        assert_eq!((word as usize, TextureWord::of_key(word.key())), (at, Some(word)));
        assert!(word.key().bytes().all(|b| b.is_ascii_lowercase()), "{}", word.key());
    }
    for name in ["Diffuse", "texture.Fur_Tex", ""] {
        assert_eq!(TextureWord::of_key(name), None);
    }
}

#[test]
fn suggestions_exclude_exact_matches_and_short_words() {
    for (name, expected) in [
        ("sparkel", TextureWord::Sparkle),
        ("glowmsk", TextureWord::Glowmask),
        ("diffuze", TextureWord::Diffuse),
        ("glowmaskk", TextureWord::Glowmask),
        ("dyemsk", TextureWord::Dyemask),
    ] {
        assert_eq!(TextureWord::nearest(name), Some(expected));
    }
    for name in ["sparkle", "fir", "sprakel", "f"] {
        assert_eq!(TextureWord::nearest(name), None);
    }
}

#[test]
fn a_word_is_spelled_lower_case_led_by_a_letter_and_never_a_register() {
    let spelled = ["matcap", "t5a", "tile2", "t", "t5", "MatCap", "5ramp", "", "wet_noise"].map(TextureWord::spelled);
    assert_eq!(spelled, [true, true, true, false, false, false, false, false, false]);
}

#[test]
fn no_key_is_one_slip_from_two_words_of_four_letters() {
    let telling: Vec<&str> = TextureWord::ALL.iter().map(|word| word.key()).filter(|key| key.len() >= TELLING).collect();
    for (i, a) in telling.iter().enumerate() {
        for b in &telling[i + 1..] {
            assert!(slips(a, b) > 2, "{a} and {b} can suggest conflicting corrections");
        }
    }
}

#[test]
fn one_slip_agrees_with_edit_distance_for_short_strings() {
    let mut cases = vec![String::new()];
    let mut start = 0;
    for _ in 0..4 {
        let end = cases.len();
        for i in start..end {
            for c in ['a', 'b', 'é'] {
                cases.push(format!("{}{c}", cases[i]));
            }
        }
        start = end;
    }
    for a in &cases {
        for b in &cases {
            assert_eq!(one_slip(a, b), slips(a, b) <= 1, "{a:?} and {b:?}");
        }
    }
}

fn slips(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut rows = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in rows[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let mut best = (rows[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1])).min(rows[i - 1][j] + 1).min(rows[i][j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
        }
    }
    rows[a.len()][b.len()]
}
