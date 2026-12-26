// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::key;
use crate::read;

#[test]
fn a_press_binds_the_letter_typed_and_any_other_key_under_the_finger() {
    let held = |ctrl, alt, shift| key(0, ctrl, alt, shift);
    assert_eq!(captured("z", "KeyY", held(true, false, false), false), Some(key(0x5A, true, false, false)));
    assert_eq!(captured("&", "Digit1", held(false, false, true), false), Some(key(0x31, false, false, true)));
    assert_eq!(captured("Enter", "NumpadEnter", held(false, false, false), false), Some(key(0x0D, false, false, false)));
    assert_eq!(captured("Shift", "ShiftLeft", held(false, false, true), false), None);
    assert_eq!(captured("q", "KeyQ", held(false, false, false), true), None);
}

#[test]
fn a_modifier_alone_or_a_press_with_a_windows_key_binds_nothing() {
    assert_eq!(binds(key(0x26, false, true, false), false), Some(key(0x26, false, true, false)));
    assert_eq!(binds(key(0xA2, true, false, false), false), None);
    assert_eq!(binds(key(0x5B, false, false, false), false), None);
    assert_eq!(binds(key(0x51, false, false, false), true), None);
}

#[test]
fn every_bindable_key_is_named_once_and_reads_back() {
    let all = bindable();
    assert_eq!(all.len(), 105);
    let subtract = all.iter().find(|key| key.vk == 0x6D).unwrap();
    assert_eq!((subtract.name.as_str(), subtract.code.as_str()), ("Subtract", "NumpadSubtract"));
    for (at, one) in all.iter().enumerate() {
        assert!(!one.name.starts_with("VK_"));
        assert_eq!(printed(&Key::bare(one.vk)), one.name);
        assert_eq!(read(&one.name), Some(Key::bare(one.vk)), "{}", one.name);
        assert!(all[at + 1..].iter().all(|other| other.vk != one.vk && other.code != one.code && !other.name.eq_ignore_ascii_case(&one.name)), "{}", one.name);
    }
}
