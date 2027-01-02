#!/usr/bin/env bash
# control.sh OUT_DIR NAME LEMMA_NAME LEMMA [USED=FILE...]: one control of the lemmas
# (tests/proofs/controls.nix), with the texts in the environment variables
# old and new: the lemma LEMMA_NAME (whose text is the file LEMMA) with old,
# which must be in it exactly once, replaced by new. Each supported solver must answer
# sat: without the condition or the value the control changes, the claim is
# false, so the lemma's unsat is not vacuous. A control of a lemma in pieces
# is solved whole, its piece lines being comments.
#
# The environment variable assume, when not empty, is an SMT-LIB term
# asserted before (check-sat): the operands of a counterexample one solver
# finds, for a control the other searches for too slowly, so that it need
# only confirm them. The summary says so.
#
# The environment variable rejects, when not empty, makes it a control of
# lemma.sh's own checks instead: lemma.sh must fail on the altered lemma,
# with a message that holds the text rejects (such as a lemma not in the form
# form.lua checks, or hypotheses that hold for no input).
# USED=FILE, for a control of a chain lemma, is passed on to lemma.sh: the
# lemmas it follows from.
#
# Writes OUT_DIR/summary.txt.
source "$(dirname "$0")/solve.sh"
out=$1 name=$2 lemma_name=$3 lemma=$4
: "${old:?}" "${new?}"
mkdir -p "$out"
[[ $(grep -cF -- "$old" "$lemma") == 1 ]] || die "control $name: '$old' is not exactly once in $lemma_name"
query=$work/$name.smt2
OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' \
    "$lemma" >"$query"
if [[ -n ${rejects:-} ]]; then
    [[ -z ${assume:-} ]] || die "control $name: rejects and assume together"
    if bash "$(dirname "$0")/lemma.sh" "$work/out" "$name" "$query" "${@:5}" >"$work/stdout" 2>"$work/stderr"; then
        die "control $name: lemma.sh accepts the altered $lemma_name"
    fi
    grep -qF -- "$rejects" "$work/stderr" ||
        die "control $name: lemma.sh fails on the altered $lemma_name, but not with '$rejects': $(head -c 300 "$work/stderr")"
    printf 'control %s fails as it should: lemma.sh rejects it (%s)\n' "$name" "$rejects" | tee "$out/summary.txt"
    exit 0
fi
at=""
if [[ -n ${assume:-} ]]; then
    [[ $(grep -cx '(check-sat)' "$query") == 1 ]] || die "control $name: an assumption needs exactly one (check-sat)"
    ASSUME=$assume awk '$0 == "(check-sat)" { print "(assert " ENVIRON["ASSUME"] ")" } { print }' "$query" >"$query.assumed"
    mv "$query.assumed" "$query"
    at=", at the operands it names"
fi
# Bitwuzla has no unbounded integer sort. Limit this exception to the
# original integer lemma, with an explicit solver declaration.
if grep -Fxq "(set-logic QF_NIA)" "$lemma" && grep -q "^; solvers: cvc5 (" "$lemma"; then
    solvers=(cvc5)
fi
solve_all "$query"
expect sat "$query" "control $name"
printf 'control %s fails as it should: sat in %s%s\n' "$name" "$(solvers_of "$query" | paste -sd' ' - | sed 's/ / and /')" "$at" | tee "$out/summary.txt"
