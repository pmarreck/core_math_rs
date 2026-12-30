# What check.sh requires of the log of a test run for the binary32 functions, sourced by it
# (the counterpart of verify.sh).
#
# The binary32 functions with rounding modes and exception status are the registry of
# tests/support/functions32.rs: each has a table of its flags,
# tests/support/binary32/NAME_status.txt, whose `#!` directives hold what the check requires
# of it (the same as for binary64), a function in tests/oracle32/functions.txt and a file of
# controls, tests/core-math/functions32/NAME.sh. The tests must be exactly those of the
# registered functions: a table without tests, or tests without a table, fail the check.
# Their lines are `oracle32-compare-rounding`, `oracle32-compare-status` and `oracle32-table`.

mapfile -t registered32 < <(find tests/support/binary32 -maxdepth 1 -name '*_status.txt' | sed -E 's|.*/([a-z0-9_]+)_status\.txt$|\1|' | sort)
((${#registered32[@]})) || die 'no binary32 function has a table of exception flags (tests/support/binary32/NAME_status.txt)'

# table_directive32 NAME KEY: the words after `#! KEY` in the table of NAME.
table_directive32() { sed -n "s/^#! $2 //p" "tests/support/binary32/$1_status.txt"; }

# verify_registry32 LOG LABEL: the tests of LOG with rounding modes and with status are those of the
# registered binary32 functions, and each is held to its table.
verify_registry32() {
    local log=$1 label=$2 expected found kind pattern
    expected=$(printf '%s\n' "${registered32[@]}")
    found=$(sed -nE 's/^test plain32::([a-z0-9_]+) \.\.\. ok$/\1/p' "$log" | sort -u)
    [[ $found == "$expected" ]] ||
        die "the plain binary32 tests ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    for kind in modes32 exception_status32; do
        found=$(sed -nE "s/^test $kind::([a-z0-9_]+)::[a-z0-9_]+ \.\.\. ok\$/\1/p" "$log" | sort -u)
        [[ $found == "$expected" ]] ||
            die "the $kind tests ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    done
    for pattern in 'matches_the_table_in_nearest_mode' 'matches_the_table_in_upward_mode' \
        'matches_the_table_in_downward_mode' 'matches_the_table_in_toward_zero_mode'; do
        found=$(sed -nE "s/^test tables32::([a-z0-9_]+)::$pattern \.\.\. ok\$/\1/p" "$log" | sort -u)
        [[ $found == "$expected" ]] ||
            die "the binary32 tests of the tables in the $pattern ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    done
}

# worst_cases32 NAME LINE: a function of two arguments (the third column of tests/oracle32/functions.txt is
# 2) was compared on CORE-MATH's worst cases: the line counts some.
worst_cases32() {
    local f=$1 line=$2 worst
    [[ $(awk -v f="$f" '$1 == f { print $3 }' tests/oracle32/functions.txt) == 2 ]] || return 0
    worst=$(sed -nE 's/.* worst=([0-9]+) .*/\1/p' <<<"$line")
    ((${worst:-0} > 0)) || die "the comparison of $f (binary32) ran on none of CORE-MATH's worst cases: $line"
}

# verify_deviations32 LINE FUNCTION KIND MODE: the counts of the inputs on which the C is wrong and the
# port right (confirmed by MPFR) that LINE reports are those of tests/oracle32/deviations.txt.
verify_deviations32() {
    local line=$1 f=$2 kind=$3 rounding=$4 key found expected keys
    [[ $line == *' c_wrong_result='* ]] || die "the binary32 $kind comparison of $f in the $rounding mode did not count the C's wrong results: $line"
    keys=$(grep -ohE ' c_[a-z_]+=' <<<"$line" | tr -d ' =')
    keys+=$'\n'$(awk -v f="$f" -v k="$kind" -v m="$rounding" '$1 == f && $2 == k && $3 == m { for (i = 4; i <= NF; i++) { split($i, kv, "="); print kv[1] } }' tests/oracle32/deviations.txt)
    for key in $(sort -u <<<"$keys"); do
        found=$(sed -nE "s/.* $key=([0-9]+)( .*|\$)/\1/p" <<<"$line")
        expected=$(awk -v f="$f" -v k="$kind" -v m="$rounding" -v key="$key" '$1 == f && $2 == k && $3 == m { for (i = 4; i <= NF; i++) { split($i, kv, "="); if (kv[1] == key) print kv[2] } }' tests/oracle32/deviations.txt)
        [[ ${found:-0} == "${expected:-0}" ]] || die "$f (binary32 $kind, $rounding mode): $key=${found:-0} where tests/oracle32/deviations.txt records ${expected:-0}: $line"
    done
}

# verify_modes32 NAME: NAME_with in each rounding mode against the C run under fesetround of that
# mode, as verify_modes does. In round-to-nearest the mode-generic function is the plain one: the
# same digest.
verify_modes32() {
    local f=$1 rounding line least plain nearest
    least=$(table_directive32 "$f" min_random)
    [[ $least =~ ^[0-9]+$ ]] || die "tests/support/binary32/${f}_status.txt has no \`#! min_random N\`"
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle32-compare-rounding $f mode=$rounding " "$log") || die "no binary32 comparison of $f in the $rounding mode ran with fma=$mode"
        verify_line "$line" "$f (binary32) in the $rounding mode" "$least"
        worst_cases32 "$f" "$line"
        verify_deviations32 "$line" "$f" rounding "$rounding"
        digests+=("$mode $f-rounding-$rounding ${line##* digest=}")
        [[ $rounding == nearest ]] && nearest=${line##* digest=}
    done
    plain_line=$(grep -E "^oracle32-compare $f " "$log") || die "no binary32 comparison of the plain $f ran with fma=$mode"
    verify_line "$plain_line" "the plain $f (binary32)" "$least"
    plain=${plain_line##* digest=}
    digests+=("$mode $f-plain $plain")
    [[ $nearest == "$plain" ]] || die "${f}_with::<Nearest> and $f differ in digest with fma=$mode: $nearest, $plain"
}

# verify_status32 NAME: NAME_status in each rounding mode against the result and the exception flags
# the C raises, as verify_status does.
verify_status32() {
    local f=$1 rounding line least letter name raised
    least=$(table_directive32 "$f" min_random)
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle32-compare-status $f mode=$rounding " "$log") || die "no comparison of the exception flags of $f (binary32) in the $rounding mode ran with fma=$mode"
        verify_line "$line" "the flags of $f (binary32) in the $rounding mode" "$least"
        worst_cases32 "$f" "$line"
        verify_deviations32 "$line" "$f" status "$rounding"
        for letter in $(table_directive32 "$f" never); do
            name=$(flag_name "$letter")
            [[ $line == *" $name=0 "* ]] || die "the C raised $name in $f (binary32) in the $rounding mode: $line"
        done
        for letter in $(table_directive32 "$f" reaches); do
            name=$(flag_name "$letter")
            raised=$(sed -E "s/.* $name=([0-9]+) .*/\1/" <<<"$line")
            ((raised > 0)) || die "no input raised $name in the flags of $f (binary32) in the $rounding mode: $line"
        done
        digests+=("$mode $f-status-$rounding ${line##* digest=}")
    done
}

# verify_table32 NAME: the C's flags on the table of IEEE 754's (all four modes), and the port's, which
# a test of the crate holds to the same table.
verify_table32() {
    local f=$1 line least rounding listed
    least=$(table_directive32 "$f" min_rows)
    [[ $least =~ ^[0-9]+$ ]] || die "tests/support/binary32/${f}_status.txt has no \`#! min_rows N\`"
    line=$(grep -E "^oracle32-table $f " "$log") || die "the C was not compared with the table of IEEE 754's flags for $f (binary32) with fma=$mode"
    printf '  %s\n' "$line"
    [[ $line =~ ^oracle32-table\ $f\ rows=([0-9]+)\ modes=4\ mismatches=0\ c_differs=([0-9]+)$ ]] && ((BASH_REMATCH[1] >= least)) ||
        die "the C and the table of IEEE 754's flags for $f (binary32) disagree, or the table is short: $line"
    listed=$(sed -n 's/^#! c_differs //p' "tests/support/binary32/${f}_status.txt" | awk '{ n += NF - 1 } END { print n + 0 }')
    ((BASH_REMATCH[2] == listed)) || die "the C differs from the table of $f (binary32) in ${BASH_REMATCH[2]} entries, and the table lists $listed: $line"
    for rounding in nearest upward downward toward_zero; do
        grep -qE "^test tables32::$f::matches_the_table_in_${rounding}_mode \.\.\. ok$" "$log" || die "$f's (binary32) status was not held to the table in the $rounding mode with fma=$mode"
    done
    # The table against MPFR's flags (tests/mpfr), row by row.
    line=$(grep -E "^oracle32-table-mpfr $f " "$log") || die "MPFR was not compared with the table of IEEE 754's flags for $f (binary32) with fma=$mode"
    printf '  %s\n' "$line"
    [[ $line =~ ^oracle32-table-mpfr\ $f\ rows=([0-9]+)\ modes=4\ mismatches=0$ ]] && ((BASH_REMATCH[1] >= least)) ||
        die "MPFR and the table of IEEE 754's flags for $f (binary32) disagree, or the table is short: $line"
}

# verify_binary32: everything above, for each registered binary32 function, once for each build of
# check.sh's loop (it runs inside it, with $log, $mode and $hardware set).
verify_binary32() {
    local f
    verify_registry32 "$log" "binary32, fma=$mode"
    while read -r f _; do
        [[ " ${registered32[*]} " == *" $f "* ]] || die "$f is in tests/oracle32/functions.txt but has no table of exception flags"
    done <tests/oracle32/functions.txt
    for f in "${registered32[@]}"; do
        grep -q "^$f " tests/oracle32/functions.txt || die "$f has a table of exception flags but is not in tests/oracle32/functions.txt"
        [[ -f tests/core-math/functions32/$f.sh ]] || die "tests/core-math/functions32/$f.sh (the controls of $f) does not exist"
        verify_modes32 "$f"
        verify_status32 "$f"
        verify_table32 "$f"
    done
}
