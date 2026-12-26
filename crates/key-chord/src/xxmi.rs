// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Read and write the value of an XXMI `key` or `back` entry. Enable the `xxmi` feature.
//! Use [`crate::read`] for display text. A bare `-` here means keypad subtraction.
//!
//! ```
//! use key_chord::{printed, xxmi::{in_ini, of_ini}};
//! let chord = of_ini("CTRL VK_F6").unwrap();
//! assert_eq!(printed(&chord), "Ctrl+F6");
//! assert_eq!(of_ini(&in_ini(&chord)), Some(chord));
//! ```
//!
//! Loader behavior follows `SpectrumQT/XXMI-Libs-Package` at `6bf6a74`, specifically
//! `ParseVKey` in `vkeys.h` and `RegisterKeyBinding` and `InputButtonList` in `input.cpp`.

use super::names::NAMES;
use super::{named, Key};

/// Parse an XXMI `key` or `back` value, including forms like `ALT1`.
/// Return `None` for an unrecognized binding, multiple keys or modifiers alone.
pub fn of_ini(spec: &str) -> Option<Key> {
    let (bare, held) = unnegated(spec);
    if let Some(vk) = named(bare) {
        let mut key = Key::bare(vk);
        return (held && !key.hold(vk, true)).then_some(key);
    }
    let mut key = Key::bare(0);
    for word in words(spec) {
        if word.eq_ignore_ascii_case("no_modifiers") {
            continue;
        }
        let (name, held) = unnegated(word);
        let vk = named(name)?;
        if key.hold(vk, held) || !held {
            continue;
        }
        if key.vk != 0 {
            return None;
        }
        key.vk = vk;
    }
    (key.vk != 0).then_some(key)
}

/// Format an XXMI binding using the first loader alias for the key.
pub fn in_ini(k: &Key) -> String {
    let mut out = String::new();
    for (held, word) in [(k.ctrl, "ctrl "), (k.alt, "alt "), (k.shift, "shift ")] {
        if held {
            out.push_str(word);
        }
    }
    match char::from_u32(k.vk).filter(|c| c.is_ascii_digit() || c.is_ascii_uppercase()) {
        Some(c) => out.push(c),
        None => match NAMES.iter().find(|(_, vk)| *vk == k.vk) {
            Some((name, _)) => out.push_str(name),
            None => out.push_str(&format!("0x{:02X}", k.vk)),
        },
    }
    out
}

fn words(spec: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for word in spec.split(' ').filter(|w| !w.is_empty()) {
        match named(unnegated(word).0).map_or_else(|| glued(word), |_| None) {
            Some((modifier, key)) => out.extend([modifier, key]),
            None => out.push(word),
        }
    }
    out
}

fn glued(word: &str) -> Option<(&str, &str)> {
    let modifier = |name: &str| named(name).is_some_and(|vk| Key::bare(0).hold(vk, true));
    (1..word.len()).filter(|&at| word.is_char_boundary(at)).map(|at| word.split_at(at)).find(|(head, tail)| modifier(head) && named(tail).is_some_and(|_| !modifier(tail)))
}

fn unnegated(word: &str) -> (&str, bool) {
    match word.get(..3) {
        Some(no) if no.eq_ignore_ascii_case("no_") => (&word[3..], false),
        _ => (word, true),
    }
}

#[cfg(test)]
mod tests;
