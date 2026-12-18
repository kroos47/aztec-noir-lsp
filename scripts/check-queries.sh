#!/usr/bin/env bash
# Checks that every query in languages/noir/*.scm compiles against the grammar
# revision pinned in extension.toml, and that the fixtures parse without errors.
#
# Needs: git, a C compiler, and tree-sitter CLI (npm i -g tree-sitter-cli, or set TS=path).
# Usage: scripts/check-queries.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
TS="${TS:-tree-sitter}"
command -v "$TS" >/dev/null || { echo "tree-sitter CLI not found (npm i -g tree-sitter-cli)"; exit 1; }

repo=$(sed -n '/^\[grammars.noir\]/,/^\[/p' "$root/extension.toml" | sed -n 's/^repository *= *"\(.*\)"/\1/p')
rev=$(sed -n '/^\[grammars.noir\]/,/^\[/p' "$root/extension.toml" | sed -n 's/^rev *= *"\(.*\)"/\1/p')

work="${TMPDIR:-/tmp}/aztec-noir-grammar-$rev"
if [[ ! -d "$work" ]]; then
  git clone -q "$repo" "$work"
  git -C "$work" checkout -q "$rev"
fi
export TREE_SITTER_DIR="$work/.ts-config"
# Per-revision cache, so a parser compiled for another revision is never reused.
export XDG_CACHE_HOME="$work/.cache"
mkdir -p "$TREE_SITTER_DIR"

echo "grammar: $repo @ ${rev:0:10}"
status=0
fixtures=$(find "$root/fixtures" -name '*.nr' | sort)

for f in $fixtures; do
  if (cd "$work" && "$TS" parse --quiet "$f" >/dev/null 2>&1); then
    echo "parse ok      ${f#$root/}"
  else
    echo "PARSE ERROR   ${f#$root/}"; (cd "$work" && "$TS" parse "$f" 2>/dev/null | grep -n 'ERROR\|MISSING' | head -5) || true
    status=1
  fi
done

for q in "$root"/languages/noir/*.scm; do
  first=$(echo "$fixtures" | head -1)
  if out=$(cd "$work" && "$TS" query --quiet "$q" "$first" 2>&1 >/dev/null) && ! grep -q 'Query compilation failed\|Query error' <<<"$out"; then
    echo "query ok      ${q#$root/}"
  else
    echo "QUERY ERROR   ${q#$root/}"; grep -A2 'error' <<<"$out" | head -5
    status=1
  fi
done
exit $status
