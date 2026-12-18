# Aztec Noir for Zed

A [Zed](https://zed.dev) extension for [Noir](https://noir-lang.org), built for [Aztec](https://aztec.network) smart contract development. It works with both toolchains:

- **`aztec-nargo`**, which the Aztec installer puts on your PATH, and
- **`nargo`**, from a standalone Noir install (`noirup`).

> **Not published yet.** Install it as a dev extension (see [Install](#install)).

## Compatibility

| Component | Tested version |
|---|---|
| Noir / `nargo` | 1.0.0 |
| Aztec toolchain / aztec-nr | v6.2.0 (bundles Noir 1.0.0) |
| Zed extension API | `zed_extension_api` 0.7.0 |
| Grammar | [tsujp/tree_sitter_noir](https://github.com/tsujp/tree_sitter_noir) `dab407a` |

See [docs/compatibility.md](docs/compatibility.md) for how these were checked and what to do when a new version ships.

## Features

- **Language server** through `nargo lsp` (or `aztec-nargo lsp`): diagnostics, hover, go to definition, references, rename, completions, signature help, inlay hints, code actions, semantic tokens, document symbols and **formatting**.
- **Picks the right compiler.** In an Aztec project (a `Nargo.toml` that depends on aztec-nr) it starts `aztec-nargo`, so the compiler matches your Aztec version. In plain Noir projects it starts `nargo`. If only one is installed, it uses that one.
- **Syntax highlighting**, bracket matching, indentation and outline for `.nr` files.
- **Run buttons** next to `#[test]` functions and `fn main`, wired to Zed tasks for `nargo test`, `aztec-nargo test` or `aztec test`. See [docs/configuration.md](docs/configuration.md#run-buttons-tests-and-main).
- **Vim text objects**: `af`/`if` for functions, `ac`/`ic` for structs, traits, impls, modules and contracts, `gc` for comments.
- **Snippets** for Noir and for current aztec-nr syntax (`#[aztec]`, `#[external("private")]`, `#[storage]`, `#[note]`, `#[event]` and more). See [docs/snippets.md](docs/snippets.md).

## Prerequisites

Install one or both toolchains.

**Aztec** (installs `aztec`, `aztec-nargo`, `aztec-wallet` and friends):

```bash
bash -i <(curl -sL https://install.aztec.network)
# or a specific version
VERSION=6.2.0 bash -i <(curl -sL https://install.aztec.network)
```

`aztec-nargo` ends up at `~/.aztec/current/bin/aztec-nargo`. It is a link to the `nargo` bundled with that Aztec version. Current installers (Aztec v5 and v6) add it as `aztec-nargo` and do not put a plain `nargo` on your PATH, which is why version 0.1 of this extension could not find the language server.

**Plain Noir:**

```bash
curl -L https://raw.githubusercontent.com/noir-lang/noirup/main/install | bash
noirup
```

Check that your shell can see them: `which aztec-nargo nargo`.

## Install

1. Clone this repository.
2. In Zed, open the command palette (**Cmd+Shift+P**) and run `zed: install dev extension`.
3. Pick the folder that contains `extension.toml`.

After changing the extension, run `zed: rebuild dev extension`. Zed needs Rust installed through `rustup` to build dev extensions.

## Configuration

Everything is optional. With no settings the extension finds the binary itself.

```jsonc
{
  "languages": {
    "Noir": {
      "tab_size": 4,
      "format_on_save": "on"
    }
  },
  "lsp": {
    "nargo": {
      "settings": {
        // "auto" (default), "aztec-nargo" or "nargo"
        "toolchain": "auto"
      }
    }
  }
}
```

Open the folder that contains `Nargo.toml` (or the workspace root) in Zed. The language server only works from the project root.

All options (binary path, arguments, environment, initialization options such as inlay hints) are in [docs/configuration.md](docs/configuration.md).

## Troubleshooting

1. **"Could not find nargo or aztec-nargo"**: Zed looks at the PATH of your login shell. Run `which aztec-nargo` in a terminal. If it prints a path, either restart Zed from that terminal (`zed .`) or set `lsp.nargo.binary.path` to that path.
2. **Wrong compiler version in an Aztec project**: set `"toolchain": "aztec-nargo"`, or point `binary.path` at `~/.aztec/current/bin/aztec-nargo`. Use `aztec-up use <version>` to switch Aztec versions; `current` follows it.
3. **Errors about aztec-nr that compile fine with `aztec compile`**: your `nargo` is a different Noir version than the one your Aztec version bundles. Prefer `aztec-nargo` (see 2).
4. **No highlighting**: run `zed: rebuild dev extension`, then check **Zed: Open Log** for grammar build errors.
5. **Dependency errors in `Nargo.toml`**: for Aztec v6 the dependency is
   ```toml
   [dependencies]
   aztec = { git = "https://github.com/aztec-labs-eng/aztec-nr/", tag = "v6.2.0", directory = "aztec" }
   ```
   Keep the tag equal to your `aztec --version`.

More detail is in [docs/configuration.md](docs/configuration.md#troubleshooting).

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md). In short:

```bash
cargo test                              # unit tests for binary detection
cargo build --target wasm32-wasip2      # build the extension
scripts/check-queries.sh                # check .scm queries against the pinned grammar
```

GitHub Actions runs all of these on every push and pull request (`.github/workflows/ci.yml`).

## Acknowledgements

Syntax highlighting uses the [tree_sitter_noir](https://github.com/tsujp/tree_sitter_noir) grammar by [@tsujp](https://github.com/tsujp), built directly against the Noir compiler source.

## License

MIT
