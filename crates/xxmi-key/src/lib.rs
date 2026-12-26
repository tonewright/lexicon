// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Read and print keyboard chords. Enable `ini` for XXMI bindings, `capture` for browser keys
//! and `serde` to serialize a [`Key`].
//!
//! ```
//! use xxmi_key::{printed, read};
//! let chord = read("Ctrl+F6").unwrap();
//! assert_eq!(printed(&chord), "Ctrl+F6");
//! assert_eq!(read("CTRL VK_F6"), Some(chord));
//! ```

#[cfg(feature = "capture")]
mod bindable;
#[cfg(feature = "ini")]
mod ini;
mod names;
mod printed;

#[cfg(feature = "capture")]
pub use bindable::{bindable, binds, captured, Bindable};
#[cfg(feature = "ini")]
pub use ini::{in_ini, of_ini};
pub use names::named;
pub use printed::{printed, read};

/// A key and exactly the modifiers held with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Key {
    /// The virtual-key code.
    pub vk: u32,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

impl Key {
    /// The key with nothing held.
    pub fn bare(vk: u32) -> Key {
        Key { vk, ctrl: false, alt: false, shift: false }
    }

    fn hold(&mut self, vk: u32, held: bool) -> bool {
        match vk {
            0x11 | 0xA2 | 0xA3 => self.ctrl = held,
            0x12 | 0xA4 | 0xA5 => self.alt = held,
            0x10 | 0xA0 | 0xA1 => self.shift = held,
            _ => return false,
        }
        true
    }
}
