// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Format chords for display. Display names take precedence over loader aliases.

use super::{named, Key};

// In picker order. Loader aliases have their own precedence in names.rs.
pub(super) const KEYS: &[(u32, &str, &str)] = &[
    (0x20, "Space", "Space"),
    (0x09, "Tab", "Tab"),
    (0x0D, "Enter", "Enter"),
    (0x08, "Backspace", "Backspace"),
    (0x1B, "Escape", "Escape"),
    (0x2D, "Insert", "Insert"),
    (0x2E, "Delete", "Delete"),
    (0x24, "Home", "Home"),
    (0x23, "End", "End"),
    (0x21, "PageUp", "PageUp"),
    (0x22, "PageDown", "PageDown"),
    (0x26, "Up", "ArrowUp"),
    (0x28, "Down", "ArrowDown"),
    (0x25, "Left", "ArrowLeft"),
    (0x27, "Right", "ArrowRight"),
    (0x14, "CapsLock", "CapsLock"),
    (0x90, "NumLock", "NumLock"),
    (0x91, "ScrollLock", "ScrollLock"),
    (0x13, "Pause", "Pause"),
    (0xBD, "-", "Minus"),
    (0xBB, "=", "Equal"),
    (0xDB, "[", "BracketLeft"),
    (0xDD, "]", "BracketRight"),
    (0xDC, "\\", "Backslash"),
    (0xBA, ";", "Semicolon"),
    (0xDE, "'", "Quote"),
    (0xC0, "`", "Backquote"),
    (0xBC, ",", "Comma"),
    (0xBE, ".", "Period"),
    (0xBF, "/", "Slash"),
    (0x6F, "Divide", "NumpadDivide"),
    (0x6A, "Multiply", "NumpadMultiply"),
    (0x6D, "Subtract", "NumpadSubtract"),
    (0x6B, "Add", "NumpadAdd"),
    (0x6E, "Decimal", "NumpadDecimal"),
];

// Earlier settings files used these labels for the keypad operators.
const EARLIER: [(u32, &str); 5] = [
    (0x6D, "NumpadMinus"),
    (0x6B, "NumpadPlus"),
    (0x6E, "NumpadDot"),
    (0x6F, "NumpadDivide"),
    (0x6A, "NumpadMultiply"),
];

/// Format a chord for display, using `VK_<number>` for a key without a display name.
pub fn printed(k: &Key) -> String {
    let held = [(k.ctrl, "Ctrl+"), (k.alt, "Alt+"), (k.shift, "Shift+")];
    held.iter().filter(|(on, _)| *on).map(|(_, m)| *m).collect::<String>() + &name_of(k.vk)
}

fn name_of(vk: u32) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).map(String::from).unwrap_or_default(),
        0x60..=0x69 => format!("Numpad{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        _ => KEYS.iter().find(|(code, _, _)| *code == vk)
            .map_or_else(|| format!("VK_{vk}"), |(_, name, _)| (*name).to_string()),
    }
}

fn vk_of(word: &str) -> Option<u32> {
    let upper = word.to_ascii_uppercase();
    if let Some(n) = upper.strip_prefix("NUMPAD").and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < 10) {
        return Some(0x60 + n);
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)) {
        return Some(0x70 + n - 1);
    }
    if let Some(n) = upper.strip_prefix("VK_").and_then(|n| n.parse::<u32>().ok()) {
        return Some(n);
    }
    KEYS.iter().map(|&(code, name, _)| (code, name)).chain(EARLIER)
        .find(|(_, name)| name.eq_ignore_ascii_case(word)).map(|(code, _)| code)
}

/// Read a display chord such as `Ctrl+F6`. Loader names are accepted as aliases.
/// Unknown modifiers, multiple keys and modifier-only chords return `None`.
pub fn read(spec: &str) -> Option<Key> {
    let spec = spec.trim();
    if spec.contains(' ') {
        if let Some(vk) = named(spec) {
            let mut key = Key::bare(vk);
            return (!key.hold(vk, true)).then_some(key);
        }
    }
    let mut key = Key::bare(0);
    let mut without = false;
    for word in spec.split(|c: char| c.is_whitespace() || c == '+').filter(|w| !w.is_empty()) {
        if word.eq_ignore_ascii_case("without") {
            without = true;
            continue;
        }
        if word.eq_ignore_ascii_case("alone") {
            continue;
        }
        if let Some(forbidden) = word.get(..3).filter(|no| no.eq_ignore_ascii_case("no_")).map(|_| &word[3..]) {
            if forbidden.eq_ignore_ascii_case("modifiers") || named(forbidden).is_some_and(|vk| Key::bare(0).hold(vk, false)) {
                continue;
            }
            return None;
        }
        match vk_of(word).or_else(|| named(word)) {
            Some(vk) if key.hold(vk, !without) => {}
            Some(vk) if key.vk == 0 && !without => key.vk = vk,
            _ => return None,
        }
    }
    (key.vk != 0).then_some(key)
}

#[cfg(test)]
mod tests;
