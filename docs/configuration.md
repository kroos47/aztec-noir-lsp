# Configuration

All settings live under `lsp.nargo` in Zed's `settings.json` (global, or `.zed/settings.json` in a project). `nargo` is the language server id from `extension.toml`.

## How the binary is chosen

The extension stops at the first step that gives a binary.

1. `lsp.nargo.binary.path`, if set.
2. `lsp.nargo.settings.path`, if set (kept for 0.1 configs; prefer `binary.path`).
3. Search the PATH of your login shell, in this order:
   - `toolchain: "auto"` (default) in an **Aztec project**: `aztec-nargo`, then `nargo`
   - `toolchain: "auto"` in any **other project**: `nargo`, then `aztec-nargo`
   - `toolchain: "aztec-nargo"`: `aztec-nargo`, then `nargo`
   - `toolchain: "nargo"`: `nargo`, then `aztec-nargo`
4. A `noir-lsp` wrapper script on PATH (see [`scripts/noir-lsp.sh`](../scripts/noir-lsp.sh)).

A project counts as an Aztec project when the `Nargo.toml` at the root of the opened folder mentions `aztec-nr` or `aztec-packages`, or has a dependency named `aztec`.

The server is started as `<binary> lsp`. The wrapper script adds `lsp` itself, so it gets no arguments.

## Settings reference

```jsonc
{
  "lsp": {
    "nargo": {
      // Standard Zed binary override. All fields are optional.
      "binary": {
        "path": "/Users/you/.aztec/current/bin/aztec-nargo",
        // Replaces the default ["lsp"] entirely, so include "lsp" yourself.
        "arguments": ["lsp"],
        // Added on top of your login shell environment.
        "env": { "RUST_LOG": "info" }
      },

      // Read by this extension.
      "settings": {
        "toolchain": "auto",   // "auto" | "aztec-nargo" | "nargo"
        "args": []             // extra args appended after "lsp" (ignored when binary.arguments is set)
      },

      // Sent to nargo as LSP initializationOptions. Defaults shown (Noir 1.0).
      "initialization_options": {
        "enableCodeLens": true,
        "enableInlayHints": true,
        "enableCompletions": true,
        "enableSignatureHelp": true,
        "enableCodeActions": true,
        "enableSemanticTokens": true,
        "enableParsingCache": true,
        // Turns off code lens, inlay hints, completions, signature help and code actions.
        "enableLightweightMode": false,
        "inlayHints": {
          "typeHints": { "enabled": true },
          "parameterHints": { "enabled": true },
          "closingBraceHints": { "enabled": true, "minLines": 25 },
          "chainingHints": { "enabled": true }
        }
      }
    }
  }
}
```

The option names come from `LspInitializationOptions` in `tooling/lsp/src/requests/mod.rs` of the Noir repository. Check that file when upgrading Noir.

nargo's code lens buttons (compile, execute, test) were written for VS Code. If they don't show in your Zed version, use the terminal or the Zed tasks below.

## Formatting

`nargo lsp` supports document formatting (the same formatter as `nargo fmt`, configured by `noirfmt.toml`). It skips files that have parse errors. Turn on format on save with:

```json
{ "languages": { "Noir": { "format_on_save": "on" } } }
```

## Example: Zed tasks for Aztec

Add to `.zed/tasks.json` in your project:

```json
[
  { "label": "aztec compile", "command": "aztec compile", "use_new_terminal": false },
  { "label": "aztec test", "command": "aztec test" },
  { "label": "nargo test", "command": "nargo test" }
]
```

## Troubleshooting

- **See what was started.** Open **Zed: Open Log** and search for `nargo`. The log shows the command and any spawn error. The language server log (command palette: `dev: open language server logs`) shows messages from nargo itself.
- **Zed can't find a binary that your terminal finds.** Zed reads the environment of your login shell. Make sure the PATH line that `aztec-up` or `noirup` added is in a file your login shell reads (`~/.zprofile` or `~/.zshrc` for zsh), then restart Zed. Or set `binary.path`.
- **`LineTooLarge` or missing diagnostics.** The project likely fails to resolve dependencies. Run `aztec-nargo check` (or `nargo check`) in the project root and fix what it reports.
- **Opened a subfolder.** Open the folder that holds `Nargo.toml`. The server resolves the package from the workspace root.
- **Multiple Aztec versions.** `~/.aztec/current` follows `aztec-up use <version>`. Restart the language server (`editor: restart language server`) after switching.
