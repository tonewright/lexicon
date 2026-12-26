# Contributing to Lexicon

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

## Checks

Use the [pinned Rust toolchain](rust-toolchain.toml). Run the default and full suites, then check
the affected features in isolation. Keep test inputs synthetic.

```sh
cargo test --locked --workspace
cargo test --locked --workspace --all-features
cargo test --locked -p xxmi-key --features ini
cargo test --locked -p xxmi-key --features capture
cargo test --locked -p xxmi-key --features serde
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo doc --locked --workspace --all-features --no-deps
cargo deny --locked --all-features check licenses advisories sources bans
```
