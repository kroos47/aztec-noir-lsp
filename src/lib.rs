//! Zed extension for Noir with first-class support for Aztec projects.
//!
//! The language server is `nargo lsp`. The binary can come from three places:
//!
//! * a standalone Noir install (`noirup`), which puts `nargo` on PATH;
//! * the Aztec toolchain (`aztec-up`), which puts `aztec-nargo` on PATH. It is a symlink to
//!   the `nargo` bundled with that Aztec version, so it takes the same `lsp` subcommand;
//! * an explicit path in the Zed settings.
//!
//! In `auto` mode the extension picks `aztec-nargo` first for Aztec projects (a `Nargo.toml`
//! that depends on aztec-nr), so the compiler matches the aztec-nr version, and `nargo` first
//! for everything else. Either one is used as a fallback for the other.

use std::collections::HashMap;

use zed_extension_api::{
    self as zed, serde_json, settings::LspSettings, Command, LanguageServerId, Result, Worktree,
};

/// The language server id from `extension.toml`. Users configure it under `lsp.nargo`.
const SERVER_ID: &str = "nargo";

/// Binary names searched for on the worktree's PATH.
const NARGO: &str = "nargo";
const AZTEC_NARGO: &str = "aztec-nargo";
/// Legacy wrapper script (see `scripts/noir-lsp.sh`). It adds the `lsp` subcommand itself.
const WRAPPER: &str = "noir-lsp";

const INSTALL_HELP: &str = "Could not find `nargo` or `aztec-nargo` on the PATH of your login shell.\n\
    Aztec: bash -i <(curl -sL https://install.aztec.network) (installs `aztec-nargo`)\n\
    Plain Noir: curl -L https://raw.githubusercontent.com/noir-lang/noirup/main/install | bash && noirup\n\
    Or set `lsp.nargo.binary.path` in your Zed settings.";

/// Which toolchain the user wants, from `lsp.nargo.settings.toolchain`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Toolchain {
    /// Pick based on the project's `Nargo.toml`.
    Auto,
    /// Prefer standalone `nargo`.
    Nargo,
    /// Prefer `aztec-nargo` from the Aztec toolchain.
    AztecNargo,
}

impl Toolchain {
    fn from_settings(settings: Option<&serde_json::Value>) -> Self {
        match settings
            .and_then(|s| s.get("toolchain"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("nargo") => Self::Nargo,
            Some("aztec-nargo") | Some("aztec_nargo") | Some("aztec") => Self::AztecNargo,
            _ => Self::Auto,
        }
    }
}

/// True when the worktree's root `Nargo.toml` depends on aztec-nr.
///
/// Aztec contracts declare a dependency such as
/// `aztec = { git = "https://github.com/aztec-labs-eng/aztec-nr/", tag = "v6.2.0", directory = "aztec" }`.
/// Older projects point at `AztecProtocol/aztec-packages` or `AztecProtocol/aztec-nr`.
fn is_aztec_project(worktree: &Worktree) -> bool {
    worktree
        .read_text_file("Nargo.toml")
        .map(|manifest| manifest_uses_aztec(&manifest))
        .unwrap_or(false)
}

fn manifest_uses_aztec(manifest: &str) -> bool {
    let lower = manifest.to_ascii_lowercase();
    if lower.contains("aztec-nr") || lower.contains("aztec-packages") {
        return true;
    }
    // A dependency key named `aztec` (path dependencies inside a monorepo, for example).
    lower.lines().any(|line| {
        line.trim_start()
            .strip_prefix("aztec")
            .map(|rest| rest.trim_start().starts_with('='))
            .unwrap_or(false)
    })
}

/// Order in which binaries are looked up on PATH.
fn candidate_order(toolchain: Toolchain, aztec_project: bool) -> [&'static str; 2] {
    let prefer_aztec = match toolchain {
        Toolchain::AztecNargo => true,
        Toolchain::Nargo => false,
        Toolchain::Auto => aztec_project,
    };
    if prefer_aztec {
        [AZTEC_NARGO, NARGO]
    } else {
        [NARGO, AZTEC_NARGO]
    }
}

/// True for the bundled wrapper script, which adds `lsp` itself.
fn is_wrapper(path: &str) -> bool {
    path.ends_with(WRAPPER) || path.ends_with("noir-lsp.sh")
}

/// Extra arguments from the legacy `lsp.nargo.settings.args` setting.
fn legacy_args(settings: Option<&serde_json::Value>) -> Vec<String> {
    settings
        .and_then(|s| s.get("args"))
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

fn lsp_settings(worktree: &Worktree) -> LspSettings {
    LspSettings::for_worktree(SERVER_ID, worktree).unwrap_or_default()
}

/// Finds the binary to run and the default arguments it needs.
fn resolve_binary(worktree: &Worktree, settings: &LspSettings) -> Result<(String, Vec<String>)> {
    let user_settings = settings.settings.as_ref();
    let default_args = |path: &str| {
        if is_wrapper(path) {
            vec![]
        } else {
            vec!["lsp".to_string()]
        }
    };

    // 1. `lsp.nargo.binary.path`, the standard Zed setting.
    if let Some(path) = settings.binary.as_ref().and_then(|b| b.path.clone()) {
        let args = default_args(&path);
        return Ok((path, args));
    }

    // 2. `lsp.nargo.settings.path`, kept for configs written for version 0.1.
    if let Some(path) = user_settings
        .and_then(|s| s.get("path"))
        .and_then(|v| v.as_str())
        .map(String::from)
    {
        let args = default_args(&path);
        return Ok((path, args));
    }

    // 3. Search PATH, in the order the toolchain setting and the project call for.
    let toolchain = Toolchain::from_settings(user_settings);
    let aztec_project = toolchain == Toolchain::Auto && is_aztec_project(worktree);
    for name in candidate_order(toolchain, aztec_project) {
        if let Some(path) = worktree.which(name) {
            return Ok((path, vec!["lsp".to_string()]));
        }
    }

    // 4. Legacy wrapper script on PATH.
    if let Some(path) = worktree.which(WRAPPER) {
        return Ok((path, vec![]));
    }

    let (platform, _) = zed::current_platform();
    if platform == zed::Os::Windows {
        return Err(
            "Noir and Aztec do not ship Windows binaries. Run Zed in WSL, or build \
            nargo from source and add it to PATH."
                .into(),
        );
    }

    Err(INSTALL_HELP.into())
}

struct AztecNoirExtension;

impl zed::Extension for AztecNoirExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let settings = lsp_settings(worktree);
        let (command, default_args) = resolve_binary(worktree, &settings)?;

        // `binary.arguments` replaces the defaults entirely, as in other Zed extensions.
        let args = match settings.binary.as_ref().and_then(|b| b.arguments.clone()) {
            Some(args) => args,
            None => {
                let mut args = default_args;
                args.extend(legacy_args(settings.settings.as_ref()));
                args
            }
        };

        // Start from the login shell's environment so nargo sees HOME and PATH (it needs HOME
        // for its git dependency cache), then apply `binary.env` on top.
        let mut env: HashMap<String, String> = worktree.shell_env().into_iter().collect();
        if let Some(extra) = settings.binary.as_ref().and_then(|b| b.env.clone()) {
            env.extend(extra);
        }

        Ok(Command {
            command,
            args,
            env: env.into_iter().collect(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        // Passed through to `nargo lsp` unchanged. Supported keys (Noir 1.0): enableCodeLens,
        // enableInlayHints, enableCompletions, enableSignatureHelp, enableCodeActions,
        // enableSemanticTokens, enableLightweightMode, enableParsingCache, inlayHints.
        Ok(lsp_settings(worktree).initialization_options)
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(lsp_settings(worktree).settings)
    }
}

zed::register_extension!(AztecNoirExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_current_aztec_dependency() {
        let manifest = r#"
[package]
name = "counter"
type = "contract"

[dependencies]
aztec = { git = "https://github.com/aztec-labs-eng/aztec-nr/", tag = "v6.2.0", directory = "aztec" }
"#;
        assert!(manifest_uses_aztec(manifest));
    }

    #[test]
    fn detects_legacy_aztec_packages_dependency() {
        let manifest = r#"
[dependencies]
aztec = { git = "https://github.com/AztecProtocol/aztec-packages/", tag = "v4.0.0", directory = "noir-projects/aztec-nr/aztec" }
"#;
        assert!(manifest_uses_aztec(manifest));
    }

    #[test]
    fn detects_path_dependency_named_aztec() {
        assert!(manifest_uses_aztec(
            "[dependencies]\naztec = { path = \"../aztec\" }\n"
        ));
    }

    #[test]
    fn plain_noir_project_is_not_aztec() {
        let manifest = r#"
[package]
name = "hello"
type = "bin"

[dependencies]
poseidon = { tag = "v0.3.0", git = "https://github.com/noir-lang/poseidon" }
aztec_like_name = "no"
"#;
        assert!(!manifest_uses_aztec(manifest));
    }

    #[test]
    fn candidate_order_follows_toolchain() {
        assert_eq!(candidate_order(Toolchain::Auto, true), [AZTEC_NARGO, NARGO]);
        assert_eq!(
            candidate_order(Toolchain::Auto, false),
            [NARGO, AZTEC_NARGO]
        );
        assert_eq!(
            candidate_order(Toolchain::Nargo, true),
            [NARGO, AZTEC_NARGO]
        );
        assert_eq!(
            candidate_order(Toolchain::AztecNargo, false),
            [AZTEC_NARGO, NARGO]
        );
    }

    #[test]
    fn toolchain_setting_parses() {
        let s = serde_json::json!({ "toolchain": "aztec-nargo" });
        assert_eq!(Toolchain::from_settings(Some(&s)), Toolchain::AztecNargo);
        let s = serde_json::json!({ "toolchain": "Nargo" });
        assert_eq!(Toolchain::from_settings(Some(&s)), Toolchain::Nargo);
        assert_eq!(Toolchain::from_settings(None), Toolchain::Auto);
    }

    #[test]
    fn wrapper_gets_no_lsp_argument() {
        assert!(is_wrapper("/usr/local/bin/noir-lsp"));
        assert!(is_wrapper("/home/me/noir-zed/scripts/noir-lsp.sh"));
        assert!(!is_wrapper("/home/me/.aztec/current/bin/aztec-nargo"));
    }
}
