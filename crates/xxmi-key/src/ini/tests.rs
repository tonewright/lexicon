// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn vk(spec: &str) -> Option<u32> {
    of_ini(spec).map(|k| k.vk)
}

fn key(vk: u32, ctrl: bool, alt: bool, shift: bool) -> Key {
    Key { vk, ctrl, alt, shift }
}

#[test]
fn a_bare_character_is_the_key_itself() {
    assert_eq!(vk("9"), Some(0x39));
    assert_eq!(vk("p"), Some(0x50));
    assert_eq!(vk("."), Some(0xBE));
    assert_eq!(vk("["), Some(0xDB));
}

#[test]
fn punctuation_is_named_as_the_loader_names_it() {
    assert_eq!(vk("_"), Some(0xBD));
    assert_eq!(vk("?"), Some(0xBF));
    assert_eq!(vk("-"), Some(0x6D));
    assert_eq!(vk("+"), Some(0x6B));
    assert_eq!(of_ini("ctrl _ no_alt"), Some(key(0xBD, true, false, false)));
}

#[test]
fn a_whole_value_is_one_name_first() {
    assert_eq!(vk("NUM 1"), Some(0x61));
    assert_eq!(vk("Prnt Scrn"), Some(0x2C));
    assert_eq!(vk("0x41"), Some(0x41));
}

#[test]
fn the_three_spellings_of_one_key_agree() {
    let up = vk("VK_UP");
    assert_eq!(vk("up"), up);
    assert_eq!(vk("vk_Up"), up);
    assert_eq!(vk("VK_F5"), vk("f5"));
    assert_eq!(vk("VK_NUMPAD3"), Some(0x63));
    assert_eq!(vk("PGUP"), vk("VK_PRIOR"));
}

#[test]
fn what_a_binding_forbids_reads_as_nothing() {
    assert_eq!(of_ini("alt VK_UP"), Some(key(0x26, false, true, false)));
    assert_eq!(of_ini("no_modifiers ctrl x"), Some(key(0x58, true, false, false)));
    assert_eq!(of_ini("no_modifiers NO_VK_DECIMAL VK_NUMPAD1"), Some(Key::bare(0x61)));
}

#[test]
fn a_left_or_right_modifier_is_the_modifier() {
    assert_eq!(of_ini("RSHIFT 0"), Some(key(0x30, false, false, true)));
    assert_eq!(of_ini("VK_LCONTROL -"), Some(key(0x6D, true, false, false)));
}

#[test]
fn a_modifier_glued_to_its_key_reads_as_both() {
    assert_eq!(of_ini("ALT1"), Some(key(0x31, false, true, false)));
    assert_eq!(of_ini("SHIFT="), Some(key(0xBB, false, false, true)));
    assert_eq!(of_ini("VK_CONTROL, no_alt"), Some(key(0xBC, true, false, false)));
    assert_eq!(of_ini("ctrlshift"), None);
}

#[test]
fn a_word_that_names_nothing_loses_the_binding() {
    assert_eq!(vk("NO_MODIFIER 5"), None);
    assert_eq!(vk("VK_CONTROL, 5"), None);
    assert_eq!(vk("0xZZ"), None);
    assert_eq!(vk("0x100000000"), None);
}

#[test]
fn what_no_keyboard_press_can_be_names_no_key() {
    assert_eq!(vk("xb_left_shoulder"), None);
    assert_eq!(vk(""), None);
    assert_eq!(vk("ctrl alt"), None);
    assert_eq!(vk("no_9"), None);
    assert_eq!(vk("A B"), None);
}

#[test]
fn a_key_written_into_an_ini_reads_there_as_the_same_key() {
    for vk in (1..=0xFE).filter(|vk| !Key::bare(0).hold(*vk, true)) {
        let one = key(vk, true, false, true);
        assert_eq!(of_ini(&in_ini(&one)), Some(one), "{vk:#x} written {}", in_ini(&one));
    }
    assert_eq!(in_ini(&Key::bare(0xBD)), "OEM_MINUS");
}
