#!/usr/bin/env bash
# anchors.sh CRATE_DIR: every "; anchor FILE: TEXT" line of the lemmas of
# tests/proofs names a text that is in FILE of the crate, so that a lemma and
# the code it restates cannot drift apart: a change to an anchored line fails
# here until the lemma is reviewed and its anchor updated. Run by the
# flake's checks.anchors, from a copy of src and the lemmas; the solving is
# checks.proofs (lemma.sh). Control: the same check on a copy of
# the crate with one anchored text changed must fail.
set -euo pipefail
crate=$1
die() { printf 'proof anchors: %s\n' "$*" >&2; exit 1; }

# check_anchors DIR: prints a line per missing anchor; returns 1 if any is.
check_anchors() {
    local dir=$1 lemma line rest file text missing=0
    while IFS= read -r lemma; do
        while IFS= read -r line; do
            rest=${line#; anchor }
            file=${rest%%: *}
            text=${rest#*: }
            [[ -f $dir/$file ]] || { printf 'anchor of %s: no file %s\n' "$(basename "$lemma")" "$file"; missing=1; continue; }
            grep -qF -- "$text" "$dir/$file" ||
                { printf 'anchor of %s not in %s: %s\n' "$(basename "$lemma")" "$file" "$text"; missing=1; }
        done < <(grep '^; anchor ' "$lemma")
    done < <(find "$dir/tests/proofs" -maxdepth 1 -name '*.smt2' | sort)
    return "$missing"
}

lemmas=$(find "$crate/tests/proofs" -maxdepth 1 -name '*.smt2' | wc -l)
anchors=$(find "$crate/tests/proofs" -maxdepth 1 -name '*.smt2' -exec grep -h '^; anchor ' {} + | wc -l)
((lemmas > 0 && anchors > 0)) || die "no lemma or no anchor in $crate/tests/proofs"
# The lines "; by" of the chain lemmas (lemma.sh) name lemmas, and no lemma
# follows from itself through them (chain.lua --graph). It prints the lemmas
# some chain lemma follows from.
named=$(find "$crate/tests/proofs" -maxdepth 1 -name '*.smt2' | sort |
    luajit "$crate/tests/proofs/chain.lua" --graph "$crate/tests/proofs") ||
    die "the lines '; by' of the lemmas do not hold together"
# A lemma without an anchor states no code: it may only state facts of IEEE
# 754 that a chain lemma follows from.
while IFS= read -r lemma; do
    grep -q '^; anchor ' "$lemma" && continue
    grep -qx -- "$(basename "$lemma" .smt2)" <<<"$named" ||
        die "$(basename "$lemma") has no anchor, and no chain lemma follows from it"
done < <(find "$crate/tests/proofs" -maxdepth 1 -name '*.smt2')
missing=$(check_anchors "$crate") || die "anchors missing from the source:
$missing"
printf 'proof anchors: %s anchors of %s lemmas are in the source\n' "$anchors" "$lemmas"

# Control: one anchored text of rsqrt's fast path changed in a copy.
copy=$(mktemp -d)
trap 'rm -rf -- "${copy:?}"' EXIT
mkdir -p "$copy/tests"
cp -r "$crate/src" "$copy/src"
cp -r "$crate/tests/proofs" "$copy/tests/proofs"
chmod -R u+w "$copy"
# The copy, unchanged, has every anchor: the control fails only by its change.
check_anchors "$copy" >/dev/null || die 'control anchor-changed: the unchanged copy already misses an anchor'
grep -qF '&& de > 50' "$copy/src/rsqrt/mod.rs" || die 'control anchor-changed: the text to change is not in src/rsqrt/mod.rs'
sed -i 's/&& de > 50/\&\& de > 49/' "$copy/src/rsqrt/mod.rs"
if changed=$(check_anchors "$copy"); then
    die 'control anchor-changed: a changed anchored line of src/rsqrt/mod.rs went unnoticed'
fi
[[ $changed == "anchor of rsqrt_biased_"*" not in src/rsqrt/mod.rs: && de > 50"* ]] ||
    die "control anchor-changed failed, but not by the changed line: $changed"
printf 'control anchor-changed fails as it should: %s\n' "${changed%%$'\n'*}"

# Control: two lemmas of the copy made to follow from each other, a circle
# that would let each prove the other.
printf '; by round_sum_downward ((ab ab) (bb bb))\n' >>"$copy/tests/proofs/round_sum_upward.smt2"
printf '; by round_sum_upward ((ab ab) (bb bb))\n' >>"$copy/tests/proofs/round_sum_downward.smt2"
if circle=$(find "$copy/tests/proofs" -maxdepth 1 -name '*.smt2' | sort |
    luajit "$copy/tests/proofs/chain.lua" --graph "$copy/tests/proofs" 2>&1); then
    die 'control chain-circle: two lemmas that follow from each other went unnoticed'
fi
[[ $circle == *"a lemma follows from itself"* ]] || die "control chain-circle failed, but not by the circle: $circle"
printf 'control chain-circle fails as it should: %s\n' "${circle#chains *: }"
