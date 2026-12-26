# Lexicon

Lexicon gives Rust tools a shared spelling for keyboard shortcuts and texture names in mod files.
An importer and an editor can read the same chord without keeping separate key tables.

```rust
use xxmi_key::{printed, read};
use texture_words::TextureWord;

let chord = read("CTRL VK_F6").unwrap();
assert_eq!(printed(&chord), "Ctrl+F6");
assert_eq!(TextureWord::nearest("difuse"), Some(TextureWord::Diffuse));
```

## Choose a crate

| Crate | Use it for |
| --- | --- |
| [`xxmi-key`](crates/xxmi-key/src/lib.rs) | Read and print keyboard chords, including legacy names. |
| [`texture-words`](crates/texture-words/src/lib.rs) | Look up texture roles and inputs by name and suggest corrections. |

Both crates have zero dependencies by default. Add only the crates you need.

```toml
[dependencies]
xxmi-key = { git = "https://github.com/tonewright/lexicon" }
texture-words = { git = "https://github.com/tonewright/lexicon" }
```

If several libraries exchange `Key` or `TextureWord`, pin the same Git revision in each manifest.
Cargo treats types from different revisions as distinct.

## Keyboard formats

Use `read` and `printed` for the spelling a player sees. Use the `ini` feature for a loader binding.
For example, `-` is the main keyboard minus sign in a description and keypad subtraction in an INI.
The source format determines which parser to call.

| Optional `xxmi-key` feature | Adds |
| --- | --- |
| `ini` | `of_ini` and `in_ini` to read and write a single XXMI key binding |
| `capture` | `bindable`, `binds` and `captured` to translate browser keyboard events |
| `serde` | `serde::Serialize` for `Key` |

For the INI functions, add `features = ["ini"]` to the `xxmi-key` dependency.
The application decides what pressing a key does. Each game decides which textures it uses.

## Moving from the Clef workspace

Enable the features above for the APIs you use. Clef still exposes the combined keyboard API
through `xxmi_ini::key`. Direct callers of `Fit`, `fires` or `fired` can import them from
`xxmi_press`. These functions decide how a loader reacts to a press.

## Development

Run `cargo test --locked --workspace --all-features` from the repository root.
See [contributing](CONTRIBUTING.md) for the scope, checks and compatibility rules.

[GPL-3.0-or-later](LICENSE)
