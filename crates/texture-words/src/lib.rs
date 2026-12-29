// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Texture names shared by mod descriptions and importers. Each game chooses which names it accepts.
//!
//! ```
//! use texture_words::TextureWord;
//! assert_eq!(TextureWord::of_key("diffuse"), Some(TextureWord::Diffuse));
//! assert_eq!(TextureWord::nearest("difuse"), Some(TextureWord::Diffuse));
//! ```

#[cfg(test)]
mod tests;

const TELLING: usize = 4;

macro_rules! texture_words {
    ($($variant:ident => $key:literal),+ $(,)?) => {
        /// A texture role or input that a mod can name.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum TextureWord {
            $(#[doc = $key] $variant),+
        }

        impl TextureWord {
            /// All texture words in declaration order.
            pub const ALL: [Self; [$($key),+].len()] = [$(Self::$variant),+];

            /// The exact spelling used in a file.
            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key),+
                }
            }
        }
    };
}

texture_words! {
    Diffuse => "diffuse",
    Lightmap => "lightmap",
    Normalmap => "normalmap",
    Materialmap => "materialmap",
    Cutoutmap => "cutoutmap",
    Specialmap => "specialmap",
    Glow => "glow",
    Fx => "fx",
    Highlight => "highlight",
    Glowmask => "glowmask",
    Glowgradient => "glowgradient",
    Wenginefx => "wenginefx",
    Matcap => "matcap",
    Ramp => "ramp",
    Sparkle => "sparkle",
    Wetnoise => "wetnoise",
    Pattern => "pattern",
    Star => "star",
    Faceshadow => "faceshadow",
    Hairuv => "hairuv",
    Hairramp => "hairramp",
    Hairnoise => "hairnoise",
    Eyeglow => "eyeglow",
    Eyehighlight => "eyehighlight",
    Noise => "noise",
    Fur => "fur",
    Effectmask => "effectmask",
    Dyemask => "dyemask",
}

impl TextureWord {
    /// Look up an exact, case-sensitive texture name.
    pub fn of_key(key: &str) -> Option<TextureWord> {
        TextureWord::ALL.into_iter().find(|word| word.key() == key)
    }

    /// Suggest a known name of at least four letters within one edit of `key`.
    /// Exact matches and unknown names with no close match return `None`.
    pub fn nearest(key: &str) -> Option<TextureWord> {
        if TextureWord::of_key(key).is_some() {
            return None;
        }
        TextureWord::ALL.into_iter().find(|word| word.key().len() >= TELLING && one_slip(key, word.key()))
    }

    /// Accept lowercase ASCII letters and digits starting with a letter, excluding `t` and
    /// register names such as `t0`. Unknown names can pass this check.
    pub fn spelled(key: &str) -> bool {
        let register = key.strip_prefix('t').is_some_and(|number| number.bytes().all(|b| b.is_ascii_digit()));
        !register && key.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
            && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    }
}

/// The spelling rule for editor schemas. Add a start anchor when matching a whole key.
pub const SPELLED: &str = "(?!t[0-9]*$)[a-z][a-z0-9]*$";

/// Whether two byte strings are equal or differ by one insertion, deletion, substitution
/// or swap of adjacent bytes. Intended for ASCII names.
pub fn one_slip(key: &str, word: &str) -> bool {
    let (a, b) = (key.as_bytes(), word.as_bytes());
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let Some(i) = a.iter().zip(b).position(|(x, y)| x != y) else {
        return true;
    };
    let (a, b) = (&a[i..], &b[i..]);
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Less => a == &b[1..],
        std::cmp::Ordering::Greater => &a[1..] == b,
        std::cmp::Ordering::Equal => a[1..] == b[1..] ||
            (a.len() >= 2 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..]),
    }
}
