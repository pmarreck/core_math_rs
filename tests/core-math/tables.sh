#!/usr/bin/env bash
# The tables of core_math_rs against the pinned CORE-MATH C, run by the
# flake's `tables` check (and so by ./test).
# Usage: tables.sh CRATE_DIR CORE_MATH_SOURCE OUT_DIR
#
# 1. Every table is regenerated from the pinned C by tools/tables/generate.lua
#    into a temporary directory, and the committed file must be byte for byte
#    the regenerated one. A table constant of src that the manifest
#    (tools/tables/manifest) neither generates nor exempts fails the
#    generator itself.
# 2. Every floating literal the generator converts to bits is compared with
#    the C compiler's own conversion of the same literal.
# 3. Controls, each of which must fail with this check's message: a committed
#    table with one value changed by one ulp; a copy of the C with one digit of
#    a table changed; a table constant missing from the manifest; a table
#    too long for its file; a literal converted to the wrong bits.
set -euo pipefail
crate=$1 core_math=$2 out=$3
die() { printf 'core_math_rs tables check failed: %s\n' "$*" >&2; exit 1; }

work=$(mktemp -d) || exit
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$out"
: >"$out/tables.txt"
say() { printf '%s\n' "$*" | tee -a "$out/tables.txt"; }

generate() { luajit tools/tables/generate.lua "$@"; }

# regenerated_matches CRATE C_SOURCE: regenerates the tables of the crate in
# CRATE (the current directory's tools are used) from the C in C_SOURCE into a
# fresh directory and prints the files that differ from the crate's, one per
# line, after any message of the generator. Returns 1 when the generator fails
# or a file differs.
regenerated_matches() {
    local crate_dir=$1 c_source=$2 regen differing=() file
    regen=$(mktemp -d -p "$work") || return 1
    (cd "$crate_dir" && generate --c "$c_source" --crate . --out "$regen") 2>"$regen.log" || {
        cat "$regen.log"
        return 1
    }
    while IFS= read -r file; do
        cmp -s "$regen/$file" "$crate_dir/$file" || differing+=("$file")
    done < <(cd "$regen" && find . -type f -name '*.rs' | sed 's|^\./||' | LC_ALL=C sort)
    ((${#differing[@]} == 0)) && return 0
    printf '%s\n' "${differing[@]/#/differs from the table regenerated from the pinned C: }"
    return 1
}

# literal_list CRATE C_SOURCE FILE: writes to FILE every floating literal the
# generator converts, with the bits it converted it to, one "literal bits" per line.
literal_list() { (cd "$1" && generate --c "$2" --crate . --literals) >"$3"; }

# literals_agree LIST: whether the C compiler's value of each literal of LIST
# equals the bits the generator converted it to. Prints the literals that
# disagree and a count.
literals_agree() {
    local list=$1
    {
        printf '#include <stdint.h>\n#include <stdio.h>\n#include <string.h>\n'
        printf 'static const double value[] = {\n'
        awk '{ print $1 "," }' "$list"
        printf '};\nstatic const char *const text[] = {\n'
        awk '{ print "\"" $1 "\"," }' "$list"
        printf '};\nstatic const uint64_t want[] = {\n'
        awk '{ print "0x" $2 "ULL," }' "$list"
        printf '};\nint main(void) {\n  int bad = 0;\n'
        printf '  for (unsigned i = 0; i < sizeof value / sizeof value[0]; i++) {\n'
        printf '    uint64_t got;\n    memcpy(&got, &value[i], sizeof got);\n'
        printf '    if (got != want[i]) { printf("%%s: the compiler gives %%016llx, the generator %%016llx\\n", text[i], (unsigned long long)got, (unsigned long long)want[i]); bad++; }\n'
        printf '  }\n  printf("%%zu literals checked\\n", sizeof value / sizeof value[0]);\n  return bad != 0;\n}\n'
    } >"$list.c"
    gcc -std=gnu11 -O1 -U_FORTIFY_SOURCE -o "$list.bin" "$list.c" || return 1
    "$list.bin"
}

# The crate and the tools that generate its tables, as copied for the
# controls (the check itself reads them in place).
copy_crate() {
    cp -r "$crate" "$1"
    chmod -R u+w "$1"
}

# 1. The committed tables are the regenerated ones.
cd "$crate"
if ! mismatches=$(regenerated_matches "$crate" "$core_math"); then
    die "$mismatches
regenerate them with: nix develop -c luajit tools/tables/generate.lua --c CORE_MATH_CHECKOUT --write"
fi
say "tables: every table regenerated from the pinned C equals the committed file"

# 2. The generator's literal conversion against the compiler's.
literal_list "$crate" "$core_math" "$work/literals"
if ! agreement=$(literals_agree "$work/literals"); then die "$agreement"; fi
say "literals: $agreement, each converted as the C compiler does"

# 3. Controls.
# 3a. One value of a committed table changed by one ulp.
copy_crate "$work/control-ulp"
sed -i '0,/b(0x3ff02c9a3e778061)/s//b(0x3ff02c9a3e778062)/' "$work/control-ulp/src/exp/tables.rs"
cmp -s "$work/control-ulp/src/exp/tables.rs" "$crate/src/exp/tables.rs" && die 'control table-ulp changed nothing'
if mismatches=$(regenerated_matches "$work/control-ulp" "$core_math"); then
    die 'control table-ulp: a committed table changed by one ulp went unnoticed'
fi
grep -q 'differs from the table regenerated from the pinned C: src/exp/tables.rs' <<<"$mismatches" ||
    die "control table-ulp failed with another message: $mismatches"
say "control table-ulp fails as it should: ${mismatches}"

# 3b. A digit of an array of the C changed (a copy of the C source).
# The copy links every directory of binary64's C but exp's, whose exp.c is edited.
mkdir -p "$work/control-c/src/binary64/exp"
# The tables of the binary32 functions are read from src/binary32, which the copy shares.
ln -s "$core_math/src/binary32" "$work/control-c/src/binary32"
# and those of the binary16 functions from src/binary16.
ln -s "$core_math/src/binary16" "$work/control-c/src/binary16"
while IFS= read -r dir; do
    [[ ${dir##*/} == exp ]] || ln -s "$dir" "$work/control-c/src/binary64/${dir##*/}"
done < <(find "$core_math/src/binary64" -mindepth 1 -maxdepth 1 -type d)
while IFS= read -r file; do
    [[ ${file##*/} == exp.c ]] || ln -s "$file" "$work/control-c/src/binary64/exp/${file##*/}"
done < <(find "$core_math/src/binary64/exp" -type f)
sed '0,/0x1\.02c9a3e778061p+0/s//0x1.02c9a3e778062p+0/' "$core_math/src/binary64/exp/exp.c" >"$work/control-c/src/binary64/exp/exp.c"
cmp -s "$work/control-c/src/binary64/exp/exp.c" "$core_math/src/binary64/exp/exp.c" && die 'control c-table changed nothing'
if mismatches=$(regenerated_matches "$crate" "$work/control-c"); then
    die 'control c-table: a changed digit in the C went unnoticed'
fi
grep -q 'differs from the table regenerated from the pinned C: src/exp/tables.rs' <<<"$mismatches" ||
    die "control c-table failed with another message: $mismatches"
say "control c-table fails as it should: ${mismatches}"

# 3c. A table constant that the manifest does not know.
copy_crate "$work/control-missing"
printf '\npub(crate) const UNLISTED: [f64; 2] = [0.5, 0.25];\n' >>"$work/control-missing/src/exp/mod.rs"
if mismatches=$(regenerated_matches "$work/control-missing" "$core_math"); then
    die 'control table-missing: a table constant missing from the manifest went unnoticed'
fi
grep -q 'src/exp/mod.rs: table constant UNLISTED is neither generated nor exempt' <<<"$mismatches" ||
    die "control table-missing failed with another message: $mismatches"
say "control table-missing fails as it should: ${mismatches##*table generator: }"

# 3d. A table that no longer fits its file: the erf table in one part.
copy_crate "$work/control-long"
sed -i 's/split = 24 },$/split = 94 },/' "$work/control-long/tools/tables/manifest/erf.lua"
cmp -s "$work/control-long/tools/tables/manifest/erf.lua" "$crate/tools/tables/manifest/erf.lua" && die 'control table-long changed nothing'
if mismatches=$(regenerated_matches "$work/control-long" "$core_math"); then
    die 'control table-long: a table over the line limit went unnoticed'
fi
grep -q 'code lines (the limit is 500)' <<<"$mismatches" ||
    die "control table-long failed with another message: $mismatches"
say "control table-long fails as it should: ${mismatches##*table generator: }"

# 3e. A literal converted to the wrong bits (the compiler's value disagrees).
awk 'NR == 1 { sub(/.$/, "f", $2) } { print }' "$work/literals" >"$work/literals-wrong"
cmp -s "$work/literals-wrong" "$work/literals" && die 'control literal-bits changed nothing'
if agreement=$(literals_agree "$work/literals-wrong"); then
    die 'control literal-bits: a literal converted to the wrong bits went unnoticed'
fi
grep -q 'the compiler gives' <<<"$agreement" || die "control literal-bits failed with another message: $agreement"
say "control literal-bits fails as it should: $(head -n 1 <<<"$agreement")"

say "tables check passed: $(wc -l <"$work/literals") floating literals checked, every table equal to the pinned C"
