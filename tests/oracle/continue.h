/* Test-only: forced (cc -include) into the C of each function that
   tests/oracle/functions.txt marks `continues`, for the continuing oracle of
   tests/core-math/check.sh. Where such a function cannot round an input, it
   prints a request to report the input and calls exit. Here exit returns, so
   the function finishes the conversion it gave up on and returns the closest
   result it reached. The port's approximation must be that result.

   <stdlib.h> comes first, so its noreturn declaration of exit is the real
   one. The C's own #include of it then changes nothing, and its calls of exit
   become calls of oracle_continue (tests/oracle/oracle.c), which returns.

   Mark only a function whose code after the exit is that conversion
   (atan2: tint_tod in tint.h). pow ends at its exit; it is not marked. */
#include <stdio.h>
#include <stdlib.h>

void oracle_continue(int status);
#define exit(status) oracle_continue(status)
