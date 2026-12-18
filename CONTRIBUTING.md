# Contributing

## Setup

- Rust via `rustup`, plus `rustup target add wasm32-wasip2`
- Zed
- Optional, for checks: `tree-sitter` CLI (`npm i -g tree-sitter-cli`), a C compiler, and `nargo` or `aztec-nargo`

## Workflow

1. Install the dev extension: Zed → `zed: install dev extension` → this folder.
2. Make your change.
3. Run the checks:
   ```bash
   cargo test
   cargo clippy --target wasm32-wasip2
   scripts/check-queries.sh
   (cd fixtures/plain && nargo test)
   (cd fixtures/aztec && aztec-nargo check)   # or nargo check with the matching Noir version
   ```
4. `zed: rebuild dev extension` and open `fixtures/aztec` and `fixtures/plain` in Zed. Check highlighting, hover and diagnostics.
5. Update `CHANGELOG.md` and any doc your change affects.

See [CLAUDE.md](CLAUDE.md) for how the code is organised and the rules for grammar, query and snippet changes, and [docs/compatibility.md](docs/compatibility.md) for the upgrade checklist.
