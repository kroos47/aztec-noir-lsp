#!/usr/bin/env bash
# noir-lsp: finds a Noir compiler and runs `<binary> lsp`.
#
# Optional. The extension already finds `nargo` and `aztec-nargo` on PATH by itself.
# Use this wrapper only when Zed cannot see your shell PATH, for example when it is
# started from the Dock with a PATH that misses ~/.aztec or ~/.nargo.
#
# Zed settings.json:
#   "lsp": { "nargo": { "binary": { "path": "/absolute/path/to/scripts/noir-lsp.sh" } } }
#
# Order (set NOIR_LSP_TOOLCHAIN=nargo to try standalone nargo first):
#   1. ~/.aztec/current/bin/aztec-nargo   Aztec toolchain (aztec-up, v4 and later)
#   2. ~/.aztec/bin/aztec-nargo           older aztec-up layout
#   3. ~/.nargo/bin/nargo                 standalone Noir (noirup)
#   4. aztec-nargo, then nargo, on PATH

set -euo pipefail

# Prevent shared library injection into the language server.
unset LD_PRELOAD LD_LIBRARY_PATH DYLD_INSERT_LIBRARIES DYLD_LIBRARY_PATH 2>/dev/null || true

lsp_args=("$@")

aztec_candidates=(
    "${HOME}/.aztec/current/bin/aztec-nargo"
    "${HOME}/.aztec/bin/aztec-nargo"
)
nargo_candidates=(
    "${HOME}/.nargo/bin/nargo"
)

die() {
    printf '[noir-lsp] Error: %s\n' "$*" >&2
    exit 1
}

try_exec() {
    local bin
    for bin in "$@"; do
        if [[ -x "$bin" && ( -f "$bin" || -L "$bin" ) ]]; then
            exec "$bin" lsp "${lsp_args[@]}"
        fi
    done
}

try_path() {
    local name
    for name in "$@"; do
        if command -v "$name" >/dev/null 2>&1; then
            exec "$name" lsp "${lsp_args[@]}"
        fi
    done
}

if [[ "${NOIR_LSP_TOOLCHAIN:-aztec-nargo}" == "nargo" ]]; then
    try_exec "${nargo_candidates[@]}" "${aztec_candidates[@]}"
    try_path nargo aztec-nargo
else
    try_exec "${aztec_candidates[@]}" "${nargo_candidates[@]}"
    try_path aztec-nargo nargo
fi

die "neither aztec-nargo nor nargo was found.
  Aztec:      bash -i <(curl -sL https://install.aztec.network)
  Plain Noir: curl -L https://raw.githubusercontent.com/noir-lang/noirup/main/install | bash && noirup"
