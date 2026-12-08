#!/usr/bin/env bash
# Compare the notices of each translation with its source at the upstream pin.
set -uo pipefail
crate=$1 upstream=$2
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

cd -- "$crate" || fail "cannot enter crate"
count=0
while IFS= read -r -d '' file; do
  case "$file" in src/lib.rs|src/fma.rs) continue ;; esac
  source=$(sed -nE 's@.*translated .* into Rust from (src/binary64/[^[:space:]]+).*@\1@p' "$file")
  [[ -n "$source" && -f "$upstream/$source" ]] || fail "missing upstream source for $file"
  actual=$(notice "$file") || fail "cannot read $file"
  expected=$(notice "$upstream/$source") || fail "cannot read $source"
  [[ "$expected" == *'Permission is hereby granted'* && "$expected" == *'THE SOFTWARE IS PROVIDED'* ]] ||
    fail "incomplete upstream notice in $source"
  [[ "$actual" == "$expected" ]] || fail "$file differs from the notice in $source"
  ((count += 1))
done < <(find src -name '*.rs' -type f -print0)
((count > 0)) || fail 'no translated Rust sources'
printf 'Verified upstream MIT notices on %d Rust translations.\n' "$count"
