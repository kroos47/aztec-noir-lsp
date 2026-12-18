# Changelog

## 0.3.0 (2026-12-18)

### Added
- Run buttons (`languages/noir/runnables.scm`) next to `#[test]` functions, including ones inside modules and contracts, and next to top-level `fn main`. They use the task tags `noir-test` and `noir-main`. Task templates for `nargo`, `aztec-nargo` and `aztec` are in `docs/configuration.md`.
- Vim text objects (`languages/noir/textobjects.scm`) for functions, structs, traits, impls, modules, contracts and comments.
- GitHub Actions CI: `cargo fmt --check`, clippy with `-D warnings`, unit tests, the wasm build, a version check between `extension.toml` and `Cargo.toml`, and `scripts/check-queries.sh`.

### Changed
- `src/lib.rs` reformatted with `cargo fmt` (no behavior change).

Run buttons and CI were inspired by [DROOdotFOO/aztec-noir](https://github.com/DROOdotFOO/aztec-noir), rewritten for the tsujp grammar.

## 0.2.0 (2026-12-18)

Targets Noir 1.0.0 and Aztec v6.2.0.

### Fixed
- The language server now starts for Aztec users. Current Aztec installers provide `aztec-nargo`, not `nargo`, and 0.1 only looked for `nargo`.
- `lsp.nargo.binary.path`, `binary.arguments` and `binary.env` are now honored. 0.1 documented `binary.path` but only read `settings.path`.
- The language server now gets your login shell environment (0.1 started it with an empty one).
- Highlighting no longer breaks on trait aliases (`trait A = B;`) and `u128`/`i128` literal suffixes.

### Added
- Toolchain selection: `lsp.nargo.settings.toolchain` (`auto`, `aztec-nargo`, `nargo`). `auto` prefers `aztec-nargo` in projects that depend on aztec-nr.
- Initialization options are passed through to `nargo lsp` (inlay hints, lightweight mode and others).
- Snippets for aztec-nr v6: `#[aztec]` contracts, `#[external("private" | "public" | "utility")]`, `#[internal]`, `#[only_self]`, `#[view]`, `#[storage]`, `#[note]`, `#[event]`, imports.
- Fixtures (`fixtures/plain`, `fixtures/aztec`), `scripts/check-queries.sh`, unit tests.
- Docs: `docs/configuration.md`, `docs/compatibility.md`, `docs/snippets.md`, `CONTRIBUTING.md`, `CLAUDE.md`.

### Changed
- Grammar pinned to tsujp/tree_sitter_noir `dab407a` (was `d473686`).
- `scripts/noir-lsp.sh` looks for `aztec-nargo` first, in `~/.aztec/current/bin` and `~/.aztec/bin`, then `~/.nargo/bin/nargo`, then PATH.
- README notes that `nargo lsp` supports formatting.

### Removed
- Snippets for the old `#[aztec(private)]` / `dep::aztec::prelude` syntax and the removed `constrain` keyword.
- Unused cached-binary code path.

## 0.1.0

First version.
