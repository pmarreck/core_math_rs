# The oracles of check.sh, sourced by it: CORE-MATH's C built for the tests.
# CORE-MATH's C, as an oracle.
# Fortified, as the Nix compiler builds C by default, wherever this runs: a
# fortified build turns the C's printf into puts and __printf_chk and so on.
cflags=(-O2 -ffp-contract=off -fno-fast-math -frounding-math -mfma -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3)
mkdir "$work/oracle"
objects=()
while read -r f arity mark rest; do
    printf 'FUNCTION%s(%s)\n' "$arity" "$f" >>"$work/oracle/functions.h"
    # A function marked `inexact` is built with -DCORE_MATH_CHECK_INEXACT, the documented way to ask the C to
    # raise the inexact flag. asinpi raises it explicitly after integer arithmetic.
    # hypot needs the incoming flags saved before its first floating-point operation.
    extra=(); [[ " $mark $rest " == *" inexact "* ]] && extra=(-DCORE_MATH_CHECK_INEXACT)
    # exit is renamed so that a function that gives up on an input (atan2's
    # "Unexpected worst-case found") returns to the oracle instead of ending
    # it; the oracle writes its results to a file, never to the standard
    # output the C prints on; see tests/oracle/oracle.c.
    cc "${cflags[@]}" "${extra[@]}" -Dexit=oracle_exit -I"$core_math/src/binary64/$f" -c "$core_math/src/binary64/$f/$f.c" -o "$work/oracle/$f.o"
    objects+=("$work/oracle/$f.o")
done <tests/oracle/functions.txt
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/oracle" -o "$work/oracle/oracle" tests/oracle/oracle.c \
    "${objects[@]}" -lm
export CORE_MATH_ORACLE=$work/oracle/oracle
# The continuing oracle: the functions marked `continues`, with an exit that
# returns (tests/oracle/continue.h), so that each finishes the conversion it
# gave up on. The tests require the port to approximate with that result.
mkdir "$work/continue"
objects=()
while read -r f arity mark; do
    [[ $mark == continues ]] || continue
    printf 'FUNCTION%s(%s)\n' "$arity" "$f" >>"$work/continue/functions.h"
    cc "${cflags[@]}" -include tests/oracle/continue.h -I"$core_math/src/binary64/$f" -c "$core_math/src/binary64/$f/$f.c" -o "$work/continue/$f.o"
    objects+=("$work/continue/$f.o")
done <tests/oracle/functions.txt
((${#objects[@]})) || die 'no function is marked continues in tests/oracle/functions.txt'
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/continue" -o "$work/continue/oracle" tests/oracle/oracle.c \
    "${objects[@]}" -lm
export CORE_MATH_CONTINUE_ORACLE=$work/continue/oracle
# The test-only MPFR program (tests/mpfr/atan2.c): atan2 correctly rounded to binary64 in each
# rounding mode, with the exception flags: the independent reference for atan2's table of the inputs
# the C gives up on and (as CORE_MATH_ADJUDICATOR_ATAN2) its adjudicator.
mkdir "$work/mpfr"
cc -O2 -Wall -Wextra -Werror -o "$work/mpfr/atan2" tests/mpfr/atan2.c -lmpfr -lgmp
export CORE_MATH_MPFR_ATAN2=$work/mpfr/atan2
export CORE_MATH_ADJUDICATOR_ATAN2=$work/mpfr/atan2
# The same for the functions whose C is held to MPFR where the port differs from it
# (tests/oracle/adjudicate.rs): the result and the exception flags in each rounding mode.
cc -O2 -Wall -Wextra -Werror -o "$work/mpfr/pow" tests/mpfr/pow.c -lmpfr -lgmp
export CORE_MATH_ADJUDICATOR_POW=$work/mpfr/pow
# The same for log2p1 and log10p1 (tests/mpfr/logp1.c, built once for each function).
for f in log2p1 log10p1; do
    cc -O2 -Wall -Wextra -Werror -DMPFR_LOGP1_FUNCTION=mpfr_$f -o "$work/mpfr/$f" tests/mpfr/logp1.c -lmpfr -lgmp
done
export CORE_MATH_ADJUDICATOR_LOG2P1=$work/mpfr/log2p1
export CORE_MATH_ADJUDICATOR_LOG10P1=$work/mpfr/log10p1
# The test-only MPFR program for sinpi, cospi and tanpi (tests/mpfr/trigpi.c): built here so that it keeps
# compiling; it is the reference for any difference between those ports and the C.
cc -O2 -Wall -Wextra -Werror -o "$work/mpfr/trigpi" tests/mpfr/trigpi.c -lmpfr -lgmp
# The test-only MPFR programs of atanpi, asinpi, acospi and atan2pi (tests/mpfr/invpi.c), the adjudicators of
# the differences between those ports and the C.
for f in atanpi asinpi acospi; do
    cc -O2 -Wall -Wextra -Werror -DFUNCTION=$f -o "$work/mpfr/$f" tests/mpfr/invpi.c -lmpfr -lgmp
done
cc -O2 -Wall -Wextra -Werror -DFUNCTION=atan2pi -DARITY=2 -o "$work/mpfr/atan2pi" tests/mpfr/invpi.c -lmpfr -lgmp
export CORE_MATH_ADJUDICATOR_ATANPI=$work/mpfr/atanpi CORE_MATH_ADJUDICATOR_ASINPI=$work/mpfr/asinpi
export CORE_MATH_ADJUDICATOR_ACOSPI=$work/mpfr/acospi CORE_MATH_ADJUDICATOR_ATAN2PI=$work/mpfr/atan2pi
# The binary32 oracle (tests/oracle32): CORE-MATH's C of src/binary32 for the functions of
# tests/oracle32/functions.txt (NAME DIR [ARITY]: cr_NAME in DIR/NAME.c, of one argument unless the third
# column is 2), built with the same flags, and the test-only MPFR programs that adjudicate a difference
# between the port and the C: tests/mpfr/univariate32.c (one binary32 argument, built once for each
# function) and tests/mpfr/bivariate32.c (two arguments, built once for each function).
# The status oracle needs inexact even where the C defaults to result-only arithmetic.
cflags32=("${cflags[@]}" -DCORE_MATH_CHECK_INEXACT)
mkdir "$work/oracle32"
objects=()
while read -r f dir arity; do
    printf 'FUNCTION%s(%s)\n' "${arity:-1}" "$f" >>"$work/oracle32/functions.h"
    # exit is renamed so that a function that gives up on an input (compoundf's accurate path exits where its
    # rounding test fails) returns to the oracle instead of ending it; see tests/oracle32/oracle32.c.
    cc "${cflags32[@]}" -Dexit=oracle_exit -I"$core_math/src/binary32/$dir" -c "$core_math/src/binary32/$dir/$f.c" -o "$work/oracle32/$f.o"
    objects+=("$work/oracle32/$f.o")
    if [[ ${arity:-1} == 2 ]]; then
        cc -O2 -Wall -Wextra -Werror -DBIVARIATE_$f -o "$work/mpfr/$f" tests/mpfr/bivariate32.c -lmpfr -lgmp
    else
        cc -O2 -Wall -Wextra -Werror -DMPFR_FUNCTION=mpfr_$dir -o "$work/mpfr/$f" tests/mpfr/univariate32.c -lmpfr -lgmp
    fi
    var=CORE_MATH_ADJUDICATOR_${f^^}
    export "$var=$work/mpfr/$f"
done <tests/oracle32/functions.txt
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/oracle32" -o "$work/oracle32/oracle32" tests/oracle32/oracle32.c \
    "${objects[@]}" -lm
export CORE_MATH_ORACLE32=$work/oracle32/oracle32
# The binary16 oracle (tests/oracle16): CORE-MATH's C of src/binary16 for the functions of
# tests/oracle16/functions.txt (NAME DIR: cr_NAME in DIR/NAME.c), built with the same flags (GCC converts a
# float to _Float16 with libgcc's __truncsfhf2 here, and with vcvtps2ph on x86-64-v3: both honor the rounding
# mode and give the same results and flags on every input, docs/plan_context/binary16.md), and the test-only
# MPFR program of the functions of one binary16 argument (tests/mpfr/univariate16.c, built once for each
# function), the reference both the C and the port are held to.
mkdir "$work/oracle16"
: >"$work/oracle16/functions.h"
objects=()
while read -r f dir; do
    printf 'FUNCTION1(%s)\n' "$f" >>"$work/oracle16/functions.h"
    cc "${cflags[@]}" -I"$core_math/src/binary16/$dir" -c "$core_math/src/binary16/$dir/$f.c" -o "$work/oracle16/$f.o"
    objects+=("$work/oracle16/$f.o")
    reference16=(-DMPFR_FUNCTION=mpfr_"$dir")
    if [[ $f == rsqrtf16 ]]; then
        reference16=(-DMPFR_FUNCTION=mpfr_rec_sqrt -DRECIPROCAL_ROOT)
    fi
    cc -O2 -Wall -Wextra -Werror "${reference16[@]}" -o "$work/mpfr/$f" tests/mpfr/univariate16.c -lmpfr -lgmp
    var=CORE_MATH_ADJUDICATOR_${f^^}
    export "$var=$work/mpfr/$f"
done <tests/oracle16/functions.txt
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/oracle16" -o "$work/oracle16/oracle16" tests/oracle16/oracle16.c \
    "${objects[@]}" -lm
export CORE_MATH_ORACLE16=$work/oracle16/oracle16
# A second oracle whose C prints on standard output and error in every way and
# gives up on one argument (tests/oracle/chatty.c): the results must be the same.
mkdir "$work/chatty"
printf 'FUNCTION1(chatty)\n' >"$work/chatty/functions.h"
cc "${cflags[@]}" -Dexit=oracle_exit -c tests/oracle/chatty.c -o "$work/chatty/chatty.o"
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/chatty" -o "$work/chatty/oracle" tests/oracle/oracle.c \
    "$work/chatty/chatty.o" -lm
export CORE_MATH_CHATTY_ORACLE=$work/chatty/oracle
export CORE_MATH_WORST_CASES=$core_math/src/binary64
export CORE_MATH_WORST_CASES32=$core_math/src/binary32
