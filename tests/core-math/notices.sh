#!/usr/bin/env bash
# The CORE-MATH notices of core_math_rs.
# Usage: notices.sh CRATE_DIR CORE_MATH_SOURCE
#        notices.sh --notice CRATE_DIR > NOTICE
#
# The first form checks that each translation carries the notice of its source
# at the upstream pin, and that CRATE_DIR/NOTICE holds exactly the notices the
# translations carry (what the second form prints), so that a program linking
# the crate can ship them from one top-level file.
set -uo pipefail
fail() { printf 'CORE-MATH notice check: %s\n' "$*" >&2; exit 1; }

notice() {
  awk '
    NR > 70 { exit }
    {
      sub(/^[[:space:]]*(\/\/|\/\*+|\*)[[:space:]]*/, "")
      sub(/[[:space:]]*\*\/[[:space:]]*$/, "")
      gsub(/[[:space:]]+/, " ")
      if (match($0, /[Cc]opyright \([cC]\)/)) copyright = 1
      if (/This file is part of the CORE-MATH project/) copyright = 0
      if (/Permission is hereby granted, free of charge/) terms = 1
      if ((copyright || terms) && length($0)) printf "%s ", $0
      if (terms && /SOFTWARE\.[[:space:]]*$/) exit
    }
  ' "$1" | sed -E 's/ +/ /g; s/ $//'
}

# translations: the translated files under src of the current directory (not
# lib.rs, fma.rs, the rounding helpers, the NaN rule (nan.rs), the exception status type (status.rs) and each
# function's flags (NAME/status.rs), the tests of an accurate path (NAME/accurate/tests.rs, NAME/refine/tests.rs, NAME/exact/tests.rs), the tests of the mode arithmetic (modefloat/tests.rs), atan2's table of known inputs, its modes, quotient and test helpers, and the vectors of the proofs (proof_vectors.rs and proof_vectors/), which are ours),
# one per line, sorted.
translations() { find src -name '*.rs' -type f ! -path src/lib.rs ! -path src/fma.rs ! -path src/rounding.rs ! -path 'src/rounding/*' ! -path src/status.rs ! -path src/nan.rs ! -path 'src/*/status.rs' ! -path src/sin/modes.rs ! -path src/cos/modes.rs ! -path src/cos/modes/tests.rs ! -path src/tan/modes.rs ! -path src/tan/modes/tests.rs ! -path src/acosh/modes.rs ! -path src/acosh/modes/tests.rs ! -path src/asinh/modes.rs ! -path src/asinh/modes/tests.rs ! -path src/atanh/modes.rs ! -path src/atanh/modes/tests.rs ! -path src/powf/tests.rs ! -path src/compoundf/tests.rs ! -path src/cosh/tests.rs ! -path src/erf/modes.rs ! -path src/erf/modes/tests.rs ! -path src/erfc/modes.rs ! -path src/erfc/modes/tests.rs ! -path src/hyperbolic.rs ! -path src/hyperbolic/tests.rs ! -path src/sinh/tests.rs ! -path src/tanh/tests.rs ! -path src/atan2/modes.rs ! -path src/atan2/modes/tests.rs ! -path src/atan2/quotient.rs ! -path src/atan2/quotient/tests.rs ! -path src/atan2/exact.rs ! -path src/atan2/tint/tests.rs ! -path src/atan2/status/tests.rs ! -path src/tan/dint/tests.rs ! -path src/atan/modes.rs ! -path src/atan/modes/tests.rs ! -path src/asin/modes.rs ! -path src/asin/modes/tests.rs ! -path src/acos/modes.rs ! -path src/acos/modes/tests.rs ! -path 'src/*/accurate/tests.rs' ! -path 'src/*/refine/tests.rs' ! -path 'src/*/exact/tests.rs' ! -path src/atan2/known.rs ! -path src/modefloat/tests.rs ! -path src/proof_vectors.rs ! -path 'src/proof_vectors/*' | LC_ALL=C sort; }

# notice_file: the NOTICE of the crate in the current directory. Each distinct
# copyright notice of the translations' headers appears once, as its first
# file (in sorted order) lays it out, under the permission notice the files
# carrying it include: one group per distinct permission notice, the groups
# and the notices within each sorted.
notice_file() {
  local files
  mapfile -t files < <(translations)
  ((${#files[@]})) || return 1
  cat <<'EOF'
CORE-MATH notices
=================

core_math_rs translates functions of CORE-MATH
(https://core-math.gitlabpages.inria.fr/) into Rust. Each translated source
file keeps the copyright and permission notice of the CORE-MATH file it comes
from. This file gathers them: every distinct copyright notice once, followed
by the permission notice that the files carrying it include, as they include
it. It is generated from the translated files
(tests/core-math/notices.sh --notice), and ./test fails when it differs from
them.
EOF
  LC_ALL=C awk '
    function squeeze(s) { gsub(/[[:space:]]+/, " ", s); return s }
    function finish(   g, key) {
      if (name == "") return
      if (copy == "" || !complete) { printf "no complete notice in %s\n", name > "/dev/stderr"; failed = 1; return }
      if (!(perm in group)) { group[perm] = ++groups; perms[groups] = perm }
      g = group[perm]
      key = squeeze(copy)
      if (!((g, key) in seen)) { seen[g, key] = 1; n[g]++; keys[g, n[g]] = key; copies[g, n[g]] = copy }
    }
    FNR == 1 { finish(); name = FILENAME; state = 0; copy = ""; perm = ""; complete = 0 }
    state == 4 { next }
    # The header ends at the first line that is not a comment.
    !/^[[:space:]]*\/\// { state = 4; next }
    {
      line = $0
      sub(/^[[:space:]]*\/\/[[:space:]]?/, "", line)
      sub(/[[:space:]]+$/, "", line)
      if (state == 0 && line ~ /[Cc]opyright \([cC]\)/) state = 1
      if (state == 1 && line ~ /This file is part of the CORE-MATH project/) state = 2
      if (state == 1 && line != "") copy = copy line "\n"
      if (state == 2 && line ~ /^Permission is hereby granted/) state = 3
      if (state == 3) { perm = perm line "\n"; if (line ~ /SOFTWARE\.$/) { complete = 1; state = 4 } }
    }
    END {
      finish()
      if (failed) exit 1
      for (i = 1; i <= groups; i++) order[i] = i
      for (i = 2; i <= groups; i++) {
        t = order[i]
        for (j = i - 1; j >= 1 && perms[order[j]] > perms[t]; j--) order[j + 1] = order[j]
        order[j + 1] = t
      }
      for (o = 1; o <= groups; o++) {
        g = order[o]
        for (i = 2; i <= n[g]; i++) {
          tk = keys[g, i]; tc = copies[g, i]
          for (j = i - 1; j >= 1 && keys[g, j] > tk; j--) { keys[g, j + 1] = keys[g, j]; copies[g, j + 1] = copies[g, j] }
          keys[g, j + 1] = tk; copies[g, j + 1] = tc
        }
        printf "\n-------------------------------------------------------------------------------\n\n"
        for (i = 1; i <= n[g]; i++) printf "%s\n", copies[g, i]
        printf "%s", perms[g]
      }
    }
  ' "${files[@]}"
}

if [[ ${1:-} == --notice ]]; then
  cd -- "${2:?usage: notices.sh --notice CRATE_DIR}" || fail "cannot enter crate"
  notice_file || fail 'cannot gather the notices'
  exit
fi

crate=$1 upstream=$2
cd -- "$crate" || fail "cannot enter crate"
count=0
while IFS= read -r file; do
  source=$(sed -nE 's@.*translated .* into Rust from (src/binary[0-9]+/[^[:space:]]+).*@\1@p' "$file")
  [[ -n "$source" && -f "$upstream/$source" ]] || fail "missing upstream source for $file"
  actual=$(notice "$file") || fail "cannot read $file"
  expected=$(notice "$upstream/$source") || fail "cannot read $source"
  [[ "$expected" == *'Permission is hereby granted'* && "$expected" == *'THE SOFTWARE IS PROVIDED'* ]] ||
    fail "incomplete upstream notice in $source"
  [[ "$actual" == "$expected" ]] || fail "$file differs from the notice in $source"
  ((count += 1))
done < <(translations)
((count > 0)) || fail 'no translated Rust sources'
printf 'Verified upstream MIT notices on %d Rust translations.\n' "$count"

# NOTICE holds exactly what the translations carry.
regenerate='regenerate it with: tests/core-math/notices.sh --notice . > NOTICE'
gathered=$(notice_file) || fail 'cannot gather the notices of the translations'
[[ -f NOTICE ]] || fail "there is no NOTICE; $regenerate"
cmp -s NOTICE <(printf '%s\n' "$gathered") || fail "NOTICE differs from the notices of the translations; $regenerate"
holders=$(awk 'previous == "" && /^Copyright \([cC]\)/ { n++ } { previous = $0 } END { print n + 0 }' NOTICE)
terms=$(grep -c '^Permission is hereby granted' NOTICE)
printf 'NOTICE holds the %d distinct copyright notices of the translations, under %d permission notices.\n' "$holders" "$terms"

# Its control: a copyright holder added to one translation's notice must
# change what NOTICE has to hold.
control=$(mktemp -d) || fail 'cannot make a directory for the control'
trap 'rm -rf -- "$control"' EXIT
cp -r src "$control/src" && chmod -R u+w "$control/src" || fail 'cannot copy the sources for the control'
holder='// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.'
[[ $(grep -cxF -- "$holder" "$control/src/atan/mod.rs") == 1 ]] || fail 'control notice-new-holder: its line is not in src/atan/mod.rs once'
sed -i 's|^// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>\.$|&\n// Copyright (c) 2026 A. N. Other|' "$control/src/atan/mod.rs"
stale=$(cd "$control" && notice_file) || fail 'control notice-new-holder: cannot gather its notices'
[[ $stale != "$gathered" && $stale == *$'\nCopyright (c) 2026 A. N. Other\n'* ]] ||
  fail 'control notice-new-holder: a new copyright holder left NOTICE unchanged'
printf 'control notice-new-holder fails as it should: NOTICE would need "Copyright (c) 2026 A. N. Other"\n'
