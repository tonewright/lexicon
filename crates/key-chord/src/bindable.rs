// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Map browser keyboard events to chords and list the keys available in a picker.

use super::{printed, printed::KEYS, Key};

/// One key a person can bind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bindable {
    /// Windows virtual-key code.
    pub vk: u32,
    /// As [`printed`] spells it.
    pub name: String,
    /// The `KeyboardEvent.code` of the key under the finger.
    pub code: String,
}

/// Reject a modifier by itself, the Windows keys and any chord held with a Windows key.
pub fn binds(press: Key, windows: bool) -> Option<Key> {
    (!windows && !matches!(press.vk, 0x5B | 0x5C) && !Key::bare(0).hold(press.vk, true)).then_some(press)
}

/// Use `KeyboardEvent.key` for ASCII letters and `KeyboardEvent.code` for other keys.
/// Keep the modifiers in `press`. Unsupported keys and chords rejected by [`binds`] return `None`.
///
/// ```
/// use key_chord::{captured, printed, Key};
/// let modifiers = Key { ctrl: true, ..Key::bare(0) };
/// let chord = captured("z", "KeyY", modifiers, false).unwrap();
/// assert_eq!(printed(&chord), "Ctrl+Z");
/// ```
pub fn captured(typed: &str, code: &str, press: Key, windows: bool) -> Option<Key> {
    let letter = typed.chars().next().filter(|c| typed.len() == 1 && c.is_ascii_alphabetic()).map(|c| u32::from(c.to_ascii_uppercase()));
    static ALL: std::sync::LazyLock<Vec<Bindable>> = std::sync::LazyLock::new(bindable);
    let vk = letter.or_else(|| match code {
        "NumpadEnter" => Some(0x0D),
        _ => ALL.iter().find(|b| b.code == code).map(|b| b.vk),
    })?;
    binds(Key { vk, ..press }, windows)
}

/// List bindable keys in display order.
pub fn bindable() -> Vec<Bindable> {
    let letters = (b'A'..=b'Z').map(|c| (u32::from(c), format!("Key{}", c as char)));
    let digits = (b'0'..=b'9').map(|d| (u32::from(d), format!("Digit{}", d as char)));
    let functions = (1..=24).map(|f| (0x70 + f - 1, format!("F{f}")));
    let keypad = (0..=9).map(|n| (0x60 + n, format!("Numpad{n}")));
    let regular = letters.chain(digits).chain(functions).chain(keypad)
        .map(|(vk, code)| Bindable { vk, name: printed(&Key::bare(vk)), code });
    let other = KEYS.iter().map(|&(vk, name, code)| Bindable { vk, name: name.into(), code: code.into() });
    regular.chain(other).collect()
}

#[cfg(test)]
mod tests;
