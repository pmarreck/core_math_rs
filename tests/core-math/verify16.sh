# What check.sh requires of the log of a test run for the binary16 functions, sourced by it
# (the counterpart of verify32.sh).
#
# The binary16 functions with rounding modes and exception status are the registry of
# tests/support/functions16.rs: each has a table of its flags,
# tests/support/binary16/NAME_status.txt, whose `#!` directives hold what the check requires
# of it (`reaches`, `never`, `min_rows`, `c_differs`), a function in tests/oracle16/functions.txt
# and a file of controls, tests/core-math/functions16/NAME.sh. The tests must be exactly those of
# the registered functions: a table without tests, or tests without a table, fail the check. A
# binary16 function has 65,536 inputs and every one is compared, so a comparison line must say
# `total=65536`. Their lines are `oracle16-compare`, `oracle16-compare-rounding`,
# `oracle16-compare-status`, `oracle16-mpfr` and `oracle16-table`. The tests need the `f16` feature:
# they are in the log of the run with it ($log16).

mapfile -t registered16 < <(find tests/support -maxdepth 2 -path 'tests/support/binary16/*' -name '*_status.txt' | sed -E 's|.*/([a-z0-9_]+)_status\.txt$|\1|' | sort)

# table_directive16 NAME KEY: the words after `#! KEY` in the table of NAME.
table_directive16() { sed -n "s/^#! $2 //p" "tests/support/binary16/$1_status.txt"; }

# Require one complete comparison per call. MPFR reports port_mismatches
# and no hardware flag. The other comparisons identify the FMA build
# and carry a result digest. A missing count cannot stand for zero.
verify_line16() {
    local line=$1 what=$2 pattern
    printf '  %s\n' "$line"
    local name='[a-z0-9_]+' rounding='mode=(nearest|upward|downward|towardzero)'
    local count='[0-9]+' digest='digest=[0-9a-f]{16}'
    local results="hardware_fma=$hardware total=65536 mismatches=0 c_wrong_result=$count"
    case $line in
        'oracle16-compare '*)
            pattern="oracle16-compare $name $results $digest" ;;
        'oracle16-compare-rounding '*)
            pattern="oracle16-compare-rounding $name $rounding $results $digest" ;;
        'oracle16-compare-status '*)
            pattern="oracle16-compare-status $name $rounding $results c_wrong_flags=$count"
            pattern+=" invalid=$count divide_by_zero=$count overflow=$count underflow=$count inexact=$count $digest" ;;
        'oracle16-mpfr '*)
            pattern="oracle16-mpfr $name $rounding total=65536 port_mismatches=0 c_wrong_result=$count c_wrong_flags=$count" ;;
        *) die "unknown binary16 comparison for $what: $line" ;;
    esac
    [[ $line =~ ^$pattern$ ]] || die "invalid binary16 comparison for $what with hardware_fma=$hardware: $line"
}

# A line missing a build label or an error count used to pass. Exercise
# this even before the first function is added to the binary16 registry.
check_lines16() {
    local hardware=true good mpfr bad
    good='oracle16-compare sample hardware_fma=true total=65536 mismatches=0 c_wrong_result=0 digest=0123456789abcdef'
    mpfr='oracle16-mpfr sample mode=nearest total=65536 port_mismatches=0 c_wrong_result=0 c_wrong_flags=0'
    verify_line16 "$good" sample >/dev/null
    verify_line16 "$mpfr" sample >/dev/null
    for bad in "${good/ hardware_fma=true/}" "${good/true/false}" "${mpfr% c_wrong_flags=0}" \
        "${good%?}" "${good/65536/65535}" "${mpfr/mismatches=0/mismatches=1}" "$good"$'\n'"$good"; do
        if (verify_line16 "$bad" sample) >/dev/null 2>&1; then
            die "accepted malformed binary16 comparison: $bad"
        fi
    done
}
check_lines16

# verify_registry16 LOG LABEL: the tests of LOG with rounding modes, with status and against MPFR are
# those of the registered binary16 functions, and each is held to its table.
verify_registry16() {
    local log=$1 label=$2 expected found kind pattern
    expected=$(printf '%s\n' "${registered16[@]}")
    found=$(sed -nE 's/^test plain16::([a-z0-9_]+) \.\.\. ok$/\1/p' "$log" | sort -u)
    [[ $found == "$expected" ]] ||
        die "the plain binary16 tests ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    for kind in modes16 exception_status16 mpfr16; do
        found=$(sed -nE "s/^test $kind::([a-z0-9_]+)::[a-z0-9_]+ \.\.\. ok\$/\1/p" "$log" | sort -u)
        [[ $found == "$expected" ]] ||
            die "the $kind tests ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    done
    for pattern in 'matches_the_table_in_nearest_mode' 'matches_the_table_in_upward_mode' \
        'matches_the_table_in_downward_mode' 'matches_the_table_in_toward_zero_mode'; do
        found=$(sed -nE "s/^test tables16::([a-z0-9_]+)::$pattern \.\.\. ok\$/\1/p" "$log" | sort -u)
        [[ $found == "$expected" ]] ||
            die "the binary16 tests of the tables in the $pattern ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    done
}

# verify_deviations16 LINE FUNCTION KIND MODE: the counts of the inputs on which the C is wrong and the
# port right (confirmed by MPFR) that LINE reports are those of tests/oracle16/deviations.txt.
verify_deviations16() {
    local line=$1 f=$2 kind=$3 rounding=$4 key found expected keys
    [[ $line == *' c_wrong_result='* ]] || die "the binary16 $kind comparison of $f in the $rounding mode did not count the C's wrong results: $line"
    keys=$(grep -ohE ' c_[a-z_]+=' <<<"$line" | tr -d ' =')
    keys+=$'\n'$(awk -v f="$f" -v k="$kind" -v m="$rounding" '$1 == f && $2 == k && $3 == m { for (i = 4; i <= NF; i++) { split($i, kv, "="); print kv[1] } }' tests/oracle16/deviations.txt)
    for key in $(sort -u <<<"$keys"); do
        found=$(sed -nE "s/.* $key=([0-9]+)( .*|\$)/\1/p" <<<"$line")
        expected=$(awk -v f="$f" -v k="$kind" -v m="$rounding" -v key="$key" '$1 == f && $2 == k && $3 == m { for (i = 4; i <= NF; i++) { split($i, kv, "="); if (kv[1] == key) print kv[2] } }' tests/oracle16/deviations.txt)
        [[ ${found:-0} == "${expected:-0}" ]] || die "$f (binary16 $kind, $rounding mode): $key=${found:-0} where tests/oracle16/deviations.txt records ${expected:-0}: $line"
    done
}

# verify_modes16 NAME: NAME_with in each rounding mode against the C run under fesetround of that
# mode, on every input. In round-to-nearest the mode-generic function is the plain one: the same digest.
verify_modes16() {
    local f=$1 rounding line plain nearest
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle16-compare-rounding $f mode=$rounding " "$log16") || die "no binary16 comparison of $f in the $rounding mode ran with fma=$mode"
        verify_line16 "$line" "$f (binary16) in the $rounding mode"
        verify_deviations16 "$line" "$f" rounding "$rounding"
        digests+=("$mode $f-rounding-$rounding ${line##* digest=}")
        [[ $rounding == nearest ]] && nearest=${line##* digest=}
    done
    line=$(grep -E "^oracle16-compare $f " "$log16") || die "no binary16 comparison of the plain $f ran with fma=$mode"
    verify_line16 "$line" "the plain $f (binary16)"
    plain=${line##* digest=}
    digests+=("$mode $f-plain $plain")
    [[ $nearest == "$plain" ]] || die "${f}_with::<Nearest> and $f differ in digest with fma=$mode: $nearest, $plain"
}

# verify_status16 NAME: NAME_status in each rounding mode against the result and the exception flags
# the C raises, on every input, and the flags the inputs reached.
verify_status16() {
    local f=$1 rounding line letter name raised
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle16-compare-status $f mode=$rounding " "$log16") || die "no comparison of the exception flags of $f (binary16) in the $rounding mode ran with fma=$mode"
        verify_line16 "$line" "the flags of $f (binary16) in the $rounding mode"
        verify_deviations16 "$line" "$f" status "$rounding"
        for letter in $(table_directive16 "$f" never); do
            name=$(flag_name "$letter")
            [[ $line == *" $name=0 "* ]] || die "the C raised $name in $f (binary16) in the $rounding mode: $line"
        done
        for letter in $(table_directive16 "$f" reaches); do
            name=$(flag_name "$letter")
            raised=$(sed -E "s/.* $name=([0-9]+) .*/\1/" <<<"$line")
            ((raised > 0)) || die "no input raised $name in the flags of $f (binary16) in the $rounding mode: $line"
        done
        digests+=("$mode $f-status-$rounding ${line##* digest=}")
    done
}

# verify_mpfr16 NAME: the port is MPFR's, correctly rounded, in each mode, on every input (results and
# flags), and the C's differences from MPFR are those recorded.
verify_mpfr16() {
    local f=$1 rounding line
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle16-mpfr $f mode=$rounding " "$log16") || die "the port and the C were not compared with MPFR for $f (binary16) in the $rounding mode with fma=$mode"
        verify_line16 "$line" "MPFR and $f (binary16) in the $rounding mode"
        verify_deviations16 "$line" "$f" mpfr "$rounding"
    done
}

# verify_table16 NAME: the C's flags on the table of IEEE 754's (all four modes), and the port's, which
# a test of the crate holds to the same table.
verify_table16() {
    local f=$1 line least rounding listed
    least=$(table_directive16 "$f" min_rows)
    [[ $least =~ ^[0-9]+$ ]] || die "tests/support/binary16/${f}_status.txt has no \`#! min_rows N\`"
    line=$(grep -E "^oracle16-table $f " "$log16") || die "the C was not compared with the table of IEEE 754's flags for $f (binary16) with fma=$mode"
    printf '  %s\n' "$line"
    [[ $line =~ ^oracle16-table\ $f\ rows=([0-9]+)\ modes=4\ mismatches=0\ c_differs=([0-9]+)$ ]] && ((BASH_REMATCH[1] >= least)) ||
        die "the C and the table of IEEE 754's flags for $f (binary16) disagree, or the table is short: $line"
    listed=$(sed -n 's/^#! c_differs //p' "tests/support/binary16/${f}_status.txt" | awk '{ n += NF - 1 } END { print n + 0 }')
    ((BASH_REMATCH[2] == listed)) || die "the C differs from the table of $f (binary16) in ${BASH_REMATCH[2]} entries, and the table lists $listed: $line"
    for rounding in nearest upward downward toward_zero; do
        grep -qE "^test tables16::$f::matches_the_table_in_${rounding}_mode \.\.\. ok$" "$log16" || die "$f's (binary16) status was not held to the table in the $rounding mode with fma=$mode"
    done
}

# verify_binary16: everything above, for each registered binary16 function, once for each build of
# check.sh's loop (it runs inside it, with $log16, $mode and $hardware set).
verify_binary16() {
    local f
    if ((${#registered16[@]} == 0)); then
        # No function is ported yet: the harness alone, whose tests need none.
        [[ ! -s tests/oracle16/functions.txt ]] || die 'tests/oracle16/functions.txt lists functions, but none has a table of exception flags (tests/support/binary16/NAME_status.txt)'
        return 0
    fi
    verify_registry16 "$log16" "binary16, fma=$mode"
    while read -r f _; do
        [[ " ${registered16[*]} " == *" $f "* ]] || die "$f is in tests/oracle16/functions.txt but has no table of exception flags"
    done <tests/oracle16/functions.txt
    for f in "${registered16[@]}"; do
        grep -q "^$f " tests/oracle16/functions.txt || die "$f has a table of exception flags but is not in tests/oracle16/functions.txt"
        [[ -f tests/core-math/functions16/$f.sh ]] || die "tests/core-math/functions16/$f.sh (the controls of $f) does not exist"
        verify_modes16 "$f"
        verify_status16 "$f"
        verify_mpfr16 "$f"
        verify_table16 "$f"
    done
}
