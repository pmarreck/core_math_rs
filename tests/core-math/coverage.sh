#!/usr/bin/env bash
# The README coverage table of core_math_rs against the pinned CORE-MATH C and
# the crate's public exports, run by the flake's `coverage` check (and so by
# ./test).
# Usage: coverage.sh CRATE_DIR CORE_MATH_SOURCE OUT_DIR
#
# 1. The block of README.md between the GENERATED markers must be byte for
#    byte what tools/coverage/generate.lua makes from the function directories
#    of the C and the exports of src/lib.rs. So a function without a row, a
#    row without a function and an upstream function without a row all fail.
# 2. Controls, each of which must fail with this check's message: a row
#    removed from the committed table; a row added for a function that does
#    not exist; a public function removed from the exports; a function
#    directory added to a copy of the C; an export with no function.
set -euo pipefail
crate=$1 core_math=$2 out=$3
die() { printf 'core_math_rs coverage check failed: %s\n' "$*" >&2; exit 1; }

work=$(mktemp -d) || exit
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$out"
: >"$out/coverage.txt"
say() { printf '%s\n' "$*" | tee -a "$out/coverage.txt"; }

# stale CRATE C_SOURCE: runs the check on the crate in CRATE against the C in
# C_SOURCE, printing its messages; succeeds when the README is up to date.
stale() { (cd "$1" && luajit tools/coverage/generate.lua --c "$2" --crate . --check 2>&1); }

copy_crate() {
    cp -r "$crate" "$1"
    chmod -R u+w "$1"
}

# expect_failure NAME MESSAGE CRATE C_SOURCE: the check must fail on the
# crate and C given, with MESSAGE among its output.
expect_failure() {
    local name=$1 message=$2 result
    if result=$(stale "$3" "$4"); then die "control $name: the stale table went unnoticed"; fi
    grep -qF -- "$message" <<<"$result" || die "control $name failed with another message: $result"
    say "control $name fails as it should: $(grep -F -- "$message" <<<"$result" | head -n 1)"
}

# 1. The committed table is the generated one.
if ! result=$(stale "$crate" "$core_math"); then die "$result"; fi
rows=$(grep -c '^| `' "$crate/README.md")
ported=$(grep -c '^| `[^`]*` | ported |' "$crate/README.md")
say "coverage: the README table of $rows functions ($ported ported) equals the one generated from the pinned C and the exports"

# 2. Controls.
# 2a. A row removed from the committed table.
copy_crate "$work/control-removed"
sed -i '/^| `atan2` | ported |/d' "$work/control-removed/README.md"
cmp -s "$work/control-removed/README.md" "$crate/README.md" && die 'control row-removed changed nothing'
expect_failure row-removed 'README coverage table lacks the row or line: | `atan2` | ported |' "$work/control-removed" "$core_math"

# 2b. A row added for a function that does not exist.
copy_crate "$work/control-added"
sed -i '/^| `atan2` | ported |/a | `nosuchfn` | ported | yes | - | - | - |' "$work/control-added/README.md"
cmp -s "$work/control-added/README.md" "$crate/README.md" && die 'control row-added changed nothing'
expect_failure row-added 'no function or export backs: | `nosuchfn` | ported |' "$work/control-added" "$core_math"

# 2c. A public function removed from the exports (the table is stale):
# exp_with leaves exp's export line, whatever else that line exports.
copy_crate "$work/control-export"
sed -i '/^pub use exp::{/s/, exp_with\([,}]\)/\1/' "$work/control-export/src/lib.rs"
cmp -s "$work/control-export/src/lib.rs" "$crate/src/lib.rs" && die 'control export-removed changed nothing'
expect_failure export-removed 'no function or export backs: | `exp` | ported | yes | yes |' "$work/control-export" "$core_math"

# 2d. A function directory added to a copy of the C source. The copy links
# every directory of the C but binary64's, which gets a new function.
mkdir -p "$work/control-c/src/binary64/newfunction"
touch "$work/control-c/src/binary64/newfunction/newfunction.c"
while IFS= read -r dir; do
    [[ ${dir##*/} == binary64 ]] || ln -s "$dir" "$work/control-c/src/${dir##*/}"
done < <(find "$core_math/src" -mindepth 1 -maxdepth 1 -type d)
while IFS= read -r dir; do
    ln -s "$dir" "$work/control-c/src/binary64/${dir##*/}"
done < <(find "$core_math/src/binary64" -mindepth 1 -maxdepth 1 -type d)
expect_failure upstream-added 'README coverage table lacks the row or line: | `newfunction` | not yet ported |' "$crate" "$work/control-c"

# 2e. An export that has no function in the C.
copy_crate "$work/control-ghost"
sed -i 's/^pub use exp::{.*};$/&\npub use ghost::ghost;/' "$work/control-ghost/src/lib.rs"
cmp -s "$work/control-ghost/src/lib.rs" "$crate/src/lib.rs" && die 'control export-ghost changed nothing'
expect_failure export-ghost 'the export ghost has no function ghost' "$work/control-ghost" "$core_math"

say "coverage check passed: $rows rows, every one backed by a function of the pinned C, every export in its row"
