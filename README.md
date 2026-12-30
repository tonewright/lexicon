<h1 align="center">Lexicon</h1>

<p align="center">Read keyboard shortcuts and check texture names in Rust.</p>

<p align="center">
  <a href="https://github.com/tonewright/lexicon/actions/workflows/check.yml"><img src="https://github.com/tonewright/lexicon/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Lexicon"></a>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/Rust-1.95-d9c08a?labelColor=161920" alt="Rust 1.95"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-d9c08a?labelColor=161920" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#display-a-keyboard-shortcut">Keyboard shortcuts</a> ·
  <a href="#check-a-texture-name">Texture names</a> ·
  <a href="CONTRIBUTING.md#checks">API</a> ·
  <a href="CONTRIBUTING.md#migrating-from-xxmi-key">Migration</a>
</p>

Show an XXMI binding such as `CTRL VK_F6` as **Ctrl+F6** in a menu, or suggest
`diffuse` when a mod author types `difuse`. Each crate works on its own and has
no runtime dependencies with the default features.

## Install

Add the crates you need to `Cargo.toml`. Use the same Git revision in applications
and libraries that exchange `Key` or `TextureWord` values.

```toml
[dependencies]
key-chord = { git = "https://github.com/tonewright/lexicon", rev = "4dab5ae69238ac363e3dd6b2e2ea73b5571ecd6b", features = ["xxmi"] }
texture-words = { git = "https://github.com/tonewright/lexicon", rev = "4dab5ae69238ac363e3dd6b2e2ea73b5571ecd6b" }
```

## Display a keyboard shortcut

Enable the `xxmi` feature for INI bindings. For menu text alone, the default features are enough.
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

<details>
<summary><strong>Which minus key?</strong> · Compare menu text with an INI binding</summary>

A bare `-` means the main keyboard minus key in a menu and keypad subtraction in an XXMI binding.

```rust
use key_chord::{printed, read};
use key_chord::xxmi::of_ini;

assert_eq!(printed(&read("-").unwrap()), "-");
assert_eq!(printed(&of_ini("-").unwrap()), "Subtract");
```

</details>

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

[Scope](CONTRIBUTING.md#what-belongs-here) · [Compatibility](CONTRIBUTING.md#compatibility) ·
[Contributing](CONTRIBUTING.md) · [Report a bug](https://github.com/tonewright/lexicon/issues/new) ·
[Security](https://github.com/tonewright/lexicon/security) · [GPL-3.0-or-later](LICENSE)
