# CLAUDE.md

Context for AI coding agents working on this repository. Read this before changing anything.

## What this is

A Zed editor extension (`id = "aztec-noir"`) that adds the Noir language to Zed, with Aztec smart contracts as the main use case. It has two parts:

1. **Rust code compiled to WebAssembly** (`src/lib.rs`). Zed calls it to decide which language server binary to start and with which settings. It does nothing else.
2. **Static language files** (`languages/noir/*`, `snippets/noir.json`). Zed reads these directly: tree-sitter queries for highlighting, brackets, indentation and outline, plus snippets.

The language server itself is `nargo lsp`, shipped with the Noir compiler. This repository does not contain or build a language server.

**Project rule: every change must keep working with both `nargo` (standalone Noir) and `aztec-nargo` (Aztec toolchain).**

## Layout

```
extension.toml            Extension manifest: id, version, language server id "nargo", grammar repo + pinned rev
Cargo.toml                Rust crate, depends only on zed_extension_api
src/lib.rs                Binary lookup, command, env, initialization options; unit tests at the bottom
languages/noir/
  config.toml             Language name "Noir", file suffix .nr, comments, brackets
  highlights.scm          Highlight queries (node names must exist in the pinned grammar)
  brackets.scm, indents.scm, outline.scm
  runnables.scm           Run buttons: #[test] fns (tag noir-test), top-level fn main (tag noir-main)
  textobjects.scm         Vim text objects: @function.*, @class.*, @comment.around
snippets/noir.json        Snippets (Noir + aztec-nr v6 syntax)
scripts/check-queries.sh  Compiles every .scm query against the pinned grammar and parses fixtures/
scripts/noir-lsp.sh       Optional wrapper for users whose Zed cannot see their PATH
fixtures/plain/           Plain Noir package (nargo test passes)
fixtures/aztec/           Aztec contract (nargo check passes against aztec-nr v6.2.0)
docs/                     configuration.md, compatibility.md, snippets.md
.github/workflows/ci.yml  CI: fmt, clippy (-D warnings), cargo test, wasm build, version sync, check-queries.sh
```

`extension.wasm`, `target/` and `grammars/` are build outputs and are git-ignored.

## How binary lookup works (src/lib.rs)

Order: `lsp.nargo.binary.path` → legacy `lsp.nargo.settings.path` → PATH search → `noir-lsp` wrapper on PATH.

PATH search order depends on `lsp.nargo.settings.toolchain` (`auto` | `aztec-nargo` | `nargo`). In `auto`, `aztec-nargo` comes first when the root `Nargo.toml` depends on aztec-nr (`manifest_uses_aztec`), otherwise `nargo` comes first. The other one is always the fallback.

Key facts behind this design:

- The Aztec installer (`aztec-up`, v5/v6) installs the Noir compiler as **`aztec-nargo`** in `~/.aztec/current/bin`, a symlink to the bundled `nargo`. It does **not** install a plain `nargo`. Version 0.1 of this extension only looked for `nargo`, so it failed for Aztec-only users.
- Aztec projects should use `aztec-nargo` because aztec-nr is pinned to the Noir version Aztec bundles.
- The WASM sandbox cannot read arbitrary files, so do not use `std::fs` to probe paths like `~/.aztec`. Use `worktree.which()` (searches the login shell PATH) and `worktree.read_text_file()` (relative to the worktree root only).
- The command gets `worktree.shell_env()` as its environment. nargo needs `HOME` for its git dependency cache.
- `binary.arguments` replaces the default `["lsp"]`. The wrapper script gets no `lsp` argument because it adds it.

Keep the language server id `nargo`. Users' settings are keyed on it.

## Commands

```bash
cargo test                                   # unit tests (run natively)
cargo build --release --target wasm32-wasip2 # what Zed builds; needs: rustup target add wasm32-wasip2
cargo fmt --check
cargo clippy --target wasm32-wasip2 --all-targets -- -D warnings
scripts/check-queries.sh                     # needs tree-sitter CLI (npm i -g tree-sitter-cli) and a C compiler
```

LSP smoke test, if `nargo` is installed: `cd fixtures/aztec && nargo check` (fetches aztec-nr from GitHub), then open the folder in Zed with the dev extension.

To try the extension: Zed → `zed: install dev extension` → pick this folder. After edits: `zed: rebuild dev extension`. Logs: `zed: open log`.

## Versions (keep in sync with docs/compatibility.md)

- Noir 1.0.0. Aztec v6.2.0 bundles it.
- aztec-nr dependency for v6: `aztec = { git = "https://github.com/aztec-labs-eng/aztec-nr/", tag = "v6.2.0", directory = "aztec" }`. Before v6 it was under `AztecProtocol/aztec-nr` or `AztecProtocol/aztec-packages` (`noir-projects/aztec-nr/aztec`).
- Grammar: `tsujp/tree_sitter_noir` at `dab407a` (Noir v1.0.0-beta.19 syntax). The official Zed Noir extension (`shuklaayush/zed-noir`) uses `hhamud/tree-sitter-noir` instead; node names differ, so queries are not interchangeable.
- `zed_extension_api` 0.7.0.

## Current aztec-nr syntax (for snippets and fixtures)

```noir
use aztec::macros::aztec;

#[aztec]
pub contract Counter {
    use aztec::{
        macros::{functions::{external, initializer}, storage::storage},
        protocol::address::AztecAddress,
        state_vars::{Map, PublicMutable},
    };

    #[storage]
    struct Storage<Context> {
        counters: Map<AztecAddress, PublicMutable<u64, Context>, Context>,
    }

    #[external("public")]
    #[initializer]
    fn constructor(owner: AztecAddress) { self.storage.counters.at(owner).write(0); }

    #[external("utility")]
    unconstrained fn get(owner: AztecAddress) -> u64 { self.storage.counters.at(owner).read() }
}
```

Function kinds: `#[external("private" | "public" | "utility")]`, `#[internal("private" | "public")]`. Modifiers: `#[initializer]`, `#[noinitcheck]`, `#[view]`, `#[only_self]`, `#[authorize_once(...)]`. Structs: `#[storage]`, `#[note]` (with `#[derive(Deserialize, Eq, Packable, Serialize)]`), `#[event]`. Caller: `self.msg_sender()`. The old `#[aztec(private)]` style and `dep::aztec::prelude` no longer exist; do not add them back.

## Rules for changes

- **Grammar bump**: change `rev` in `extension.toml`, run `scripts/check-queries.sh`, fix any failing query, and add a fixture line for new syntax.
- **Query edits**: only use node names that exist in the pinned grammar (`src/node-types.json` in the grammar repo). The script catches mistakes.
- **Runnables**: in this grammar an attribute (`attribute_item`) is a sibling placed right before the `function_item`, not a child, so runnables.scm uses the `.` anchor. Extensions can't ship tasks; the matching task templates are documented in `docs/configuration.md`. Test a query change with `tree-sitter query languages/noir/runnables.scm <file>` from the grammar checkout.
- **Text objects**: Zed documents only `@function.*`, `@class.*` and `@comment.*` captures. Don't add parameter/loop/call captures.
- **CI must stay green**: run `cargo fmt` before committing; clippy runs with `-D warnings`.
- **Snippet edits**: expand the snippet into `fixtures/aztec` (or a scratch package) and run `nargo check` before committing. Update `docs/snippets.md`.
- **Lookup changes**: add a unit test in `src/lib.rs` and update `docs/configuration.md`.
- **Releases**: bump `version` in both `extension.toml` and `Cargo.toml`, and add a `CHANGELOG.md` entry.
- Do not commit `extension.wasm`, `target/` or `grammars/`.
