# Compatibility

## Current targets (December 2026)

| Component | Version | Notes |
|---|---|---|
| Noir | 1.0.0 | First stable release. Commit `275d3ab`. |
| Aztec | v6.2.0 | Bundles Noir 1.0.0 (the `noir/noir-repo` submodule points at the `v1.0.0` tag). |
| aztec-nr | v6.2.0 | Lives at `github.com/aztec-labs-eng/aztec-nr` since v6. Earlier versions were under `AztecProtocol`. |
| Grammar | tsujp/tree_sitter_noir `dab407a` | Latest commit. Tracks Noir v1.0.0-beta.19 syntax. |
| Zed API | `zed_extension_api` 0.7.0 | Latest on crates.io. |

## What was checked for 0.2.0

- `cargo test`: unit tests for Aztec project detection and lookup order.
- `cargo build --release --target wasm32-wasip2` and `cargo clippy`: clean.
- `scripts/check-queries.sh`: all four query files compile against the pinned grammar, and both fixtures parse with no errors. The old pin (`d473686`) failed on trait aliases and `u128` literal suffixes.
- `nargo test` on `fixtures/plain` with nargo 1.0.0: passes.
- `nargo check` on `fixtures/aztec` against aztec-nr v6.2.0 with nargo 1.0.0: passes.
- Every Aztec snippet, expanded with its defaults, passes `nargo check` against aztec-nr v6.2.0.
- `nargo lsp`, started both as `nargo` and through an `aztec-nargo` symlink: initializes, reports formatting, completion and semantic token support, publishes diagnostics, and answers hover in the Aztec fixture.

Not checked: running inside Zed itself (needs a desktop), Windows, and the real `aztec-up` install (its host was not reachable from the test machine; the binary name and path come from the Aztec docs).

## Toolchain facts the extension relies on

- `aztec-up` can keep several versions (`aztec-up install`, `aztec-up use`, `aztec-up list`). The active one's binaries are in `~/.aztec/current/bin`, which the installer adds to PATH.
- The Noir compiler is installed as `aztec-nargo`, a symlink to the bundled `nargo`. It accepts every `nargo` subcommand, including `lsp`. A plain `nargo` is not installed by Aztec.
- `noirup` installs `nargo` into `~/.nargo/bin`.

## Upgrading to a new Noir or Aztec version

1. Find the Noir version Aztec bundles: in `AztecProtocol/aztec-packages` at the release tag, `git ls-tree <tag> noir/noir-repo` gives the Noir commit; match it to a Noir tag.
2. Check `tooling/lsp/src/requests/mod.rs` in Noir for changed initialization options, and update `docs/configuration.md`.
3. Check for new grammar commits upstream. Bump `rev` in `extension.toml`, then run `scripts/check-queries.sh`. Fix any query that fails.
4. Update the aztec-nr tag in `fixtures/aztec/Nargo.toml`, run `nargo check` there with the matching nargo, and fix snippets if macros were renamed.
5. Update the tables in this file and in `README.md`, and add a `CHANGELOG.md` entry.
