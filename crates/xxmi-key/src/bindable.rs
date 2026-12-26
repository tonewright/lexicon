// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The keys a person can bind, in the order a list offers them: each as a keyboard prints it, and as a browser's
//! `KeyboardEvent.code` names the key under the finger, physical rather than what the layout types; and the key a
//! browser's press binds.

use super::{printed, Key};

/// One key a person can bind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bindable {
    pub vk: u32,
    /// As [`printed`] spells it.
    pub name: String,
    /// The `KeyboardEvent.code` of the key under the finger.
    pub code: String,
}

const ODD: [(u32, &str); 35] = [
    (0x20, "Space"),
    (0x09, "Tab"),
    (0x0D, "Enter"),
    (0x08, "Backspace"),
    (0x1B, "Escape"),
    (0x2D, "Insert"),
    (0x2E, "Delete"),
    (0x24, "Home"),
    (0x23, "End"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x26, "ArrowUp"),
    (0x28, "ArrowDown"),
    (0x25, "ArrowLeft"),
    (0x27, "ArrowRight"),
    (0x14, "CapsLock"),
    (0x90, "NumLock"),
    (0x91, "ScrollLock"),
    (0x13, "Pause"),
    (0xBD, "Minus"),
    (0xBB, "Equal"),
    (0xDB, "BracketLeft"),
    (0xDD, "BracketRight"),
    (0xDC, "Backslash"),
    (0xBA, "Semicolon"),
    (0xDE, "Quote"),
    (0xC0, "Backquote"),
    (0xBC, "Comma"),
    (0xBE, "Period"),
    (0xBF, "Slash"),
    (0x6F, "NumpadDivide"),
    (0x6A, "NumpadMultiply"),
    (0x6D, "NumpadSubtract"),
    (0x6B, "NumpadAdd"),
    (0x6E, "NumpadDecimal"),
];

/// The key `press` binds, with a Windows key held or not: none for a modifier alone, or with a Windows key held,
/// which Windows keeps.
pub fn binds(press: Key, windows: bool) -> Option<Key> {
    (!windows && !matches!(press.vk, 0x5B | 0x5C) && !Key::bare(0).hold(press.vk, true)).then_some(press)
}

/// [`binds`] for a browser's press: a letter the one the layout typed (`typed`, its `KeyboardEvent.key`), since
/// Windows names letters by layout, any other key the one under the finger (`code`); none for a key nobody can bind.
pub fn captured(typed: &str, code: &str, press: Key, windows: bool) -> Option<Key> {
    let letter = typed.chars().next().filter(|c| typed.len() == 1 && c.is_ascii_alphabetic()).map(|c| u32::from(c.to_ascii_uppercase()));
    static ALL: std::sync::LazyLock<Vec<Bindable>> = std::sync::LazyLock::new(bindable);
    let vk = letter.or_else(|| if code == "NumpadEnter" { Some(0x0D) } else { ALL.iter().find(|b| b.code == code).map(|b| b.vk) })?;
    binds(Key { vk, ..press }, windows)
}

/// Every key a person can bind: the letters, the digits, the function keys, the keypad's digits, then the rest.
pub fn bindable() -> Vec<Bindable> {
    let letters = (b'A'..=b'Z').map(|c| (u32::from(c), format!("Key{}", c as char)));
    let digits = (b'0'..=b'9').map(|d| (u32::from(d), format!("Digit{}", d as char)));
    let functions = (1..=24).map(|f| (0x70 + f - 1, format!("F{f}")));
    let keypad = (0..=9).map(|n| (0x60 + n, format!("Numpad{n}")));
    let odd = ODD.iter().map(|(vk, code)| (*vk, (*code).to_string()));
    letters.chain(digits).chain(functions).chain(keypad).chain(odd).map(|(vk, code)| Bindable { vk, name: printed(&Key::bare(vk)), code }).collect()
}

#[cfg(test)]
mod tests;
