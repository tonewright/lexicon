# Contributing to Lexicon

For security issues affecting `main`, [report privately](https://github.com/tonewright/lexicon/security).
Include the revision and relevant feature flags.

## What belongs here

A crate belongs here when two independent tools need the same modding term, type or spelling
and disagreeing about it would change how they exchange a mod. Name both consumers and give
an example in the change. Keep each crate usable on its own.

- Share the vocabulary and the smallest parser or writer that defines it.
- Keep optional spellings and integrations behind features. Default builds need no external crates.
- Keep file access, whole-file parsing, input polling, key activation, game tables and rendering in consumers.
- Avoid general utilities such as hash maps, caches and thread pools. They have no mod format to describe.
- Keep dependency direction one way. Lexicon cannot depend on the tools that use it.

For example, Stave and Clef share the identity of a key. Clef decides whether a held key fires.
Stave decides where a key is legal in a description.

## Compatibility

Preserve accepted spellings and the meaning of existing inputs. Include a regression test for any fix.
For a new spelling, test both a round trip and a nearby spelling that must keep its old meaning.
Keep published names and ordering stable. Consumer repositories own format version changes.

When moving code, retain its copyright and license notices and record the source revision in the commit.
Use a single Git revision across consumers that exchange these types.

## Migrating from xxmi-key

Rename the Cargo dependency to `key-chord` and change imports from `xxmi_key` to `key_chord`.
For XXMI bindings, replace the `ini` feature with `xxmi` and import `of_ini` and `in_ini`
from `key_chord::xxmi`. The `capture` and `serde` features keep their names.

The accepted key spellings are unchanged. Clef still exposes the combined keyboard API
through `xxmi_ini::key`. Callers of `Fit`, `fires` or `fired` can also use `xxmi_press`.

## Checks

Install [rustup](https://rustup.rs/) and Git. From the repository root, rustup selects the
[pinned toolchain](rust-toolchain.toml). Build the API reference for either crate with all features.

```sh
cargo doc --locked --all-features --no-deps -p key-chord --open
cargo doc --locked --no-deps -p texture-words --open
```

Run these checks before opening a pull request. The last command requires
[cargo-deny](https://github.com/EmbarkStudios/cargo-deny).

```sh
cargo test --locked --workspace
cargo test --locked --workspace --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo deny --locked --all-features check licenses advisories sources bans
```

[CI](.github/workflows/check.yml) also runs each keyboard feature on its own. To reproduce
a single feature run, use `cargo test --locked -p key-chord --features capture` with the feature
you changed. The all-features suite runs the Rust examples in the README.

## Reporting a bug

Include the revision, enabled features and the smallest input that reproduces the problem.
For a binding, say which parser you used and which physical key you expected. For a texture
name, include the original spelling. Keep examples synthetic and omit personal paths and mod files.
