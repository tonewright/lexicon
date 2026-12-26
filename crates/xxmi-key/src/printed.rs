// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A key as a keyboard prints it (`Ctrl+Up`, `Numpad7`, `-`), which a description holds and reads back. The loader's
//! names read too where no printed one matches (`OEM_MINUS`, `NUM 1`, `RSHIFT 0`); a bare `-` is the main row's here.

use super::{named, Key};

const PUNCTUATION: [(u32, &str); 11] = [
    (186, ";"),
    (187, "="),
    (188, ","),
    (189, "-"),
    (190, "."),
    (191, "/"),
    (192, "`"),
    (219, "["),
    (220, "\\"),
    (221, "]"),
    (222, "'"),
];

const NAMED: [(u32, &str); 24] = [
    (8, "Backspace"),
    (9, "Tab"),
    (13, "Enter"),
    (19, "Pause"),
    (20, "CapsLock"),
    (27, "Escape"),
    (32, "Space"),
    (33, "PageUp"),
    (34, "PageDown"),
    (35, "End"),
    (36, "Home"),
    (37, "Left"),
    (38, "Up"),
    (39, "Right"),
    (40, "Down"),
    (45, "Insert"),
    (46, "Delete"),
    (106, "Multiply"),
    (107, "Add"),
    (109, "Subtract"),
    (110, "Decimal"),
    (111, "Divide"),
    (144, "NumLock"),
    (145, "ScrollLock"),
];

// The names the host's own settings wrote for the keypad's operators before they were printed as a description prints
// them, read still so a settings file written then keeps its keys.
const EARLIER: [(u32, &str); 5] = [(0x6D, "NumpadMinus"), (0x6B, "NumpadPlus"), (0x6E, "NumpadDot"), (0x6F, "NumpadDivide"), (0x6A, "NumpadMultiply")];

/// The key as a keyboard prints it: `Ctrl+Up`, `Alt+Shift+F5`, `Numpad7`, a code with no name as `VK_<n>`.
pub fn printed(k: &Key) -> String {
    let held = [(k.ctrl, "Ctrl+"), (k.alt, "Alt+"), (k.shift, "Shift+")];
    held.iter().filter(|(on, _)| *on).map(|(_, m)| *m).collect::<String>() + &name_of(k.vk)
}

fn name_of(vk: u32) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).map(String::from).unwrap_or_default(),
        0x60..=0x69 => format!("Numpad{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        _ => NAMED.iter().chain(&PUNCTUATION).find(|(code, _)| *code == vk).map_or_else(|| format!("VK_{vk}"), |(_, name)| (*name).to_string()),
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
    NAMED.iter().chain(&PUNCTUATION).chain(&EARLIER).find(|(_, name)| name.eq_ignore_ascii_case(word)).map(|(code, _)| *code)
}

/// A key as [`printed`] spells it, or in the loader's words (`CTRL UP`), read: `None` unless every word counts and
/// one alone names a key, so a misspelt modifier never binds its key bare.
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
