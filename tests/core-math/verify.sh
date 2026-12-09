# What check.sh requires of the log of a test run, sourced by it.
#
# The functions with rounding modes and exception status are the registry:
# each has a table of its flags, tests/support/NAME_status.txt, whose `#!`
# directives hold what the check requires of it (see tests/support/functions.rs
# and docs/plan_context/full-port.md, "Adding a function's modes and status").
# The tests must be exactly those of the registered functions: a table without
# tests, or tests without a table, fail the check.

rounding_modes=(nearest upward downward towardzero)
mapfile -t registered < <(find tests/support -maxdepth 1 -name '*_status.txt' | sed -E 's|.*/([a-z0-9_]+)_status\.txt$|\1|' | sort)
((${#registered[@]})) || die 'no function has a table of exception flags (tests/support/NAME_status.txt)'

# table_directive NAME KEY: the words after `#! KEY` in the table of NAME.
table_directive() { sed -n "s/^#! $2 //p" "tests/support/$1_status.txt"; }
# flag_name LETTER: the name of a flag of the table, as the oracle's lines print it.
flag_name() {
    case $1 in
        I) echo invalid ;;
        Z) echo divide_by_zero ;;
        O) echo overflow ;;
        U) echo underflow ;;
        X) echo inexact ;;
        *) die "the letter $1 is not a flag of a table of exception flags" ;;
    esac
}

# verify_registry LOG LABEL: the tests of LOG with rounding modes and with status are those of the
# registered functions, and each is held to its table.
verify_registry() {
    local log=$1 label=$2 expected found kind pattern
    expected=$(printf '%s\n' "${registered[@]}")
    for kind in modes exception_status; do
        found=$(sed -nE "s/^test $kind::([a-z0-9_]+)::[a-z0-9_]+ \.\.\. ok\$/\1/p" "$log" | sort -u)
        [[ $found == "$expected" ]] ||
            die "the $kind tests ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    done
    for pattern in 'matches_the_table_in_nearest_mode' 'matches_the_table_in_upward_mode' \
        'matches_the_table_in_downward_mode' 'matches_the_table_in_toward_zero_mode'; do
        found=$(sed -nE "s/^test ([a-z0-9_]+)::$pattern \.\.\. ok\$/\1/p" "$log" | sort -u)
        [[ $found == "$expected" ]] ||
            die "the tests of the tables in the $pattern ($label) are those of: $(tr '\n' ' ' <<<"$found")but the tables are those of: $(tr '\n' ' ' <<<"$expected")"
    done
}

# verify_line LINE DESCRIPTION MIN_RANDOM: the line of a comparison ran with the FMA of this run
# (`hardware`), without mismatches, on at least MIN_RANDOM random inputs.
verify_line() {
    local line=$1 what=$2 least=$3 total
    printf '  %s\n' "$line"
    [[ $line == *" hardware_fma=$hardware "* ]] || die "$what ran with the wrong FMA: $line"
    [[ $line == *' mismatches=0 '* ]] || die "$what has mismatches: $line"
    total=$(sed -E 's/.* random=([0-9]+) .*/\1/' <<<"$line")
    ((total >= least)) || die "$what compared fewer than $least random inputs: $line"
}

# verify_modes NAME: NAME_with in each rounding mode against the C run under fesetround of that
# mode: every mode ran, on the function's minimum of random inputs and more, without a mismatch.
# In round-to-nearest the mode-generic function is the plain one: the same digest.
verify_modes() {
    local f=$1 rounding line least plain nearest
    least=$(table_directive "$f" min_random)
    [[ $least =~ ^[0-9]+$ ]] || die "tests/support/${f}_status.txt has no \`#! min_random N\`"
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle-compare-rounding $f mode=$rounding " "$log") || die "no comparison of $f in the $rounding mode ran with fma=$mode"
        verify_line "$line" "$f in the $rounding mode" "$least"
        digests+=("$mode $f-$rounding ${line##* digest=}")
        [[ $rounding == nearest ]] && nearest=${line##* digest=}
    done
    plain=$(printf '%s\n' "${digests[@]}" | sed -n "s/^$mode $f //p")
    [[ $nearest == "$plain" ]] || die "${f}_with::<Nearest> and $f differ in digest with fma=$mode: $nearest, $plain"
}

# verify_status NAME: NAME_status in each rounding mode against the result and the exception flags
# the C raises under fesetround of that mode: every mode ran, on the function's minimum of random
# inputs and more, without a mismatch; the inputs reached each flag the table says the function can
# raise (`#! reaches`) and the C never raised one it says it cannot (`#! never`).
verify_status() {
    local f=$1 rounding line least letter name raised
    least=$(table_directive "$f" min_random)
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle-compare-status $f mode=$rounding " "$log") || die "no comparison of the exception flags of $f in the $rounding mode ran with fma=$mode"
        verify_line "$line" "the flags of $f in the $rounding mode" "$least"
        for letter in $(table_directive "$f" never); do
            name=$(flag_name "$letter")
            [[ $line == *" $name=0 "* ]] || die "the C raised $name in $f in the $rounding mode: $line"
        done
        for letter in $(table_directive "$f" reaches); do
            name=$(flag_name "$letter")
            raised=$(sed -E "s/.* $name=([0-9]+) .*/\1/" <<<"$line")
            ((raised > 0)) || die "no input raised $name in the flags of $f in the $rounding mode: $line"
        done
        digests+=("$mode $f-status-$rounding ${line##* digest=}")
    done
}

# verify_table NAME: the C's flags on the table of IEEE 754's (all four modes), and the port's, which
# a test of the crate holds to the same table.
verify_table() {
    local f=$1 line least rounding
    least=$(table_directive "$f" min_rows)
    [[ $least =~ ^[0-9]+$ ]] || die "tests/support/${f}_status.txt has no \`#! min_rows N\`"
    line=$(grep -E "^oracle-table $f " "$log") || die "the C was not compared with the table of IEEE 754's flags for $f with fma=$mode"
    printf '  %s\n' "$line"
    [[ $line =~ ^oracle-table\ $f\ rows=([0-9]+)\ modes=4\ mismatches=0$ ]] && ((BASH_REMATCH[1] >= least)) ||
        die "the C and the table of IEEE 754's flags for $f disagree, or the table is short: $line"
    for rounding in nearest upward downward toward_zero; do
        grep -qE "^test $f::matches_the_table_in_${rounding}_mode \.\.\. ok$" "$log" || die "$f's status was not held to the table in the $rounding mode with fma=$mode"
    done
}

# verify_agreement: every digest of the FMA run is the libm::fma run's.
verify_agreement() {
    local entry key a b fma_count libm_count
    fma_count=$(printf '%s\n' "${digests[@]}" | grep -c '^fma ')
    libm_count=$(printf '%s\n' "${digests[@]}" | grep -c '^libm ')
    ((fma_count == libm_count)) || die "the FMA run has $fma_count digests and the libm::fma run $libm_count"
    for entry in "${digests[@]}"; do
        [[ $entry == 'fma '* ]] || continue
        key=${entry#fma }
        a=${key##* }
        key=${key%% *}
        b=$(printf '%s\n' "${digests[@]}" | sed -n "s/^libm $key //p")
        [[ -n $a && $a == "$b" ]] || die "$key: the FMA and libm::fma builds disagree ($a, $b)"
    done
}
