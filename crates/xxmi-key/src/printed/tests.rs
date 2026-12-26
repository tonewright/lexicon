// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn key(vk: u32, ctrl: bool, alt: bool, shift: bool) -> Key {
    Key { vk, ctrl, alt, shift }
}

#[test]
fn a_key_printed_reads_back_as_the_key_it_was() {
    for vk in 1..=0xFE {
        let one = key(vk, true, true, false);
        if !Key::bare(0).hold(vk, true) {
            assert_eq!(read(&printed(&one)), Some(one), "{vk:#x} printed {}", printed(&one));
        }
    }
    assert_eq!(printed(&key(0x26, true, false, false)), "Ctrl+Up");
    assert_eq!(printed(&key(0x38, true, false, true)), "Ctrl+Shift+8");
    assert_eq!(printed(&key(0x67, false, false, true)), "Shift+Numpad7");
    assert_eq!(printed(&Key::bare(0x21)), "PageUp");
}

#[test]
fn a_bare_minus_is_the_main_row_s_where_the_ini_s_is_the_keypad_s() {
    assert_eq!(read("-"), Some(Key::bare(0xBD)));
    assert_eq!(read("*"), Some(Key::bare(0x6A)));
}

#[test]
fn the_loader_s_names_read_where_no_printed_one_matches() {
    assert_eq!(read("CTRL UP"), read("Ctrl+Up"));
    assert_eq!(read("ctrl OEM_MINUS"), Some(key(0xBD, true, false, false)));
    assert_eq!(read("NUM 1"), Some(Key::bare(0x61)));
    assert_eq!(read("RSHIFT 0"), Some(key(0x30, false, false, true)));
    assert_eq!(read("VK_PRIOR"), Some(Key::bare(0x21)));
    assert_eq!(read("VK_103"), Some(Key::bare(103)));
}

#[test]
fn what_a_key_forbids_means_nothing() {
    assert_eq!(read("ctrl no_shift no_alt VK_UP"), Some(key(0x26, true, false, false)));
    assert_eq!(read("NO_MODIFIERS /"), Some(Key::bare(0xBF)));
    assert_eq!(read("Alt+F5 without Ctrl"), Some(key(0x74, false, true, false)));
    assert_eq!(read("Down alone"), Some(Key::bare(0x28)));
}

#[test]
fn a_key_counts_every_word_and_names_a_key() {
    let refused = ["NOT A KEY", "Foo+5", "Ctrl", "Alt+", "5+6", "Ctrl+Q+W", "5 without 6", "no_ctlr+5", "NO_MODIFIER 5"];
    assert_eq!(refused.map(read), [None; 9]);
}

#[cfg(feature = "capture")]
#[test]
fn every_bindable_key_has_a_printed_name() {
    let all = crate::bindable();
    assert!(all.iter().all(|b| !b.name.starts_with("VK_") && read(&b.name) == Some(Key::bare(b.vk))), "{all:?}");
    assert_eq!(all.iter().find(|b| b.vk == 0x6D).map(|b| (b.name.as_str(), b.code.as_str())), Some(("Subtract", "NumpadSubtract")));
}

#[test]
fn earlier_keypad_names_still_read() {
    assert_eq!((read("NumpadMinus"), read("Ctrl+NumpadDot")), (Some(Key::bare(0x6D)), Some(key(0x6E, true, false, false))));
}
