# Lexicon

[![Check Lexicon](https://github.com/tonewright/lexicon/actions/workflows/check.yml/badge.svg?branch=main&event=push)](https://github.com/tonewright/lexicon/actions/workflows/check.yml)
[![License GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

Lexicon is a pair of Rust libraries for tools that read and edit game mods.
Use `key-chord` to read and display keyboard shortcuts such as `Ctrl+F6`.
Use `texture-words` to check texture names and suggest corrections for typos.

Both crates work independently and have no runtime dependencies by default.

## Install

Add the crates you need to `Cargo.toml`. Lexicon is available through Git.
Enable the `xxmi` feature for INI bindings. Display shortcuts work with the default features.

```toml
[dependencies]
key-chord = { git = "https://github.com/tonewright/lexicon", features = ["xxmi"] }
texture-words = { git = "https://github.com/tonewright/lexicon" }
```

If several libraries exchange `Key` or `TextureWord` values, use the same Git revision
in each manifest. Cargo treats types from different revisions as distinct.

## Display a keyboard shortcut

`of_ini` reads the value of an XXMI `key` or `back` entry. `printed` formats it for a player.
Use `read` to parse a shortcut the player edits, then `in_ini` to write the binding back.

```rust
use key_chord::{printed, read};
use key_chord::xxmi::{in_ini, of_ini};

let original = of_ini("CTRL VK_F6").unwrap();
assert_eq!(printed(&original), "Ctrl+F6");

let edited = read("Alt+F6").unwrap();
assert_eq!(of_ini(&in_ini(&edited)), Some(edited));
assert_eq!(read("Ctrll+F6"), None);
```

**Choose the parser by the source of the text.** A bare `-` means the main keyboard
minus key in a menu and keypad subtraction in an XXMI binding.

```rust
use key_chord::{printed, read};
use key_chord::xxmi::of_ini;

assert_eq!(printed(&read("-").unwrap()), "-");
assert_eq!(printed(&of_ini("-").unwrap()), "Subtract");
```

| `key-chord` feature | What it adds |
| --- | --- |
| Default | `Key`, `read`, `printed` and `named` for individual key names |
| `xxmi` | `key_chord::xxmi::{of_ini, in_ini}` for XXMI bindings |
| `capture` | `captured`, `binds` and `bindable` for keyboard events and key pickers |
| `serde` | `serde::Serialize` for `Key` |

Lexicon uses Windows virtual-key codes on every platform. Your application handles
input events and decides what a shortcut does.

## Check a texture name

`of_key` looks up an exact, case-sensitive name. `spelled` checks whether a name has
the right form, so an editor can preserve an unfamiliar name and offer a suggestion.

```rust
use texture_words::TextureWord;

let input = "difuse";
assert!(TextureWord::spelled(input));
assert_eq!(TextureWord::of_key(input), None);

let suggestion = TextureWord::nearest(input).unwrap();
assert_eq!(suggestion.key(), "diffuse");
assert_eq!(TextureWord::of_key("diffuse"), Some(TextureWord::Diffuse));
```

Suggestions allow one missing, extra or replaced byte, or a swap of two adjacent bytes.
Only names of four or more letters can be suggested. Each game decides which names it uses.

## Project

- [Migrate from `xxmi-key`](CONTRIBUTING.md#migrating-from-xxmi-key).
- [Build the API reference and run the checks](CONTRIBUTING.md#checks).
- [Read the scope and compatibility rules](CONTRIBUTING.md#what-belongs-here).
- [Report a bug](https://github.com/tonewright/lexicon/issues/new) or [report a security issue privately](SECURITY.md).
- [GPL-3.0-or-later](LICENSE)
