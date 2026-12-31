/* Test-only oracle for binary16: CORE-MATH's own C for _Float16, run on every
   one of the 65,536 inputs tests/oracle16 sends, in each rounding mode, so that
   the Rust port can be compared with it bit for bit. It is built only by the
   check that runs those tests (tests/core-math/oracle-build.sh); the library
   never contains it. The build writes functions.h from functions.txt: one
   FUNCTION1(name) line per function, naming cr_name, `_Float16 cr_name(_Float16)`.

   Words are 16-bit native-endian integers: the bits of a _Float16 (and, in the
   output of evalf, the flags).

   oracle16 eval NAME OUT
       reads binary16 bit patterns on stdin and writes the bits of cr_NAME of
       each to OUT.
   oracle16 evalm MODE NAME OUT
       the same with the hardware rounding mode set (fesetround) to MODE
       (nearest, upward, downward or towardzero) before the first call. The C is
       built with -frounding-math, as upstream's Makefiles do, so that the
       compiler does not fold its arithmetic for round-to-nearest.
   oracle16 evalf MODE NAME OUT
       the same, and also the exception flags each call raised: OUT holds two
       words per input, the bits of the result and then the flags as a set of
       five bits (1 invalid, 2 divide by zero, 4 overflow, 8 underflow, 16
       inexact: the encoding of tests/oracle/oracle.c). The flags are cleared
       (feclearexcept) just before each call and read (fetestexcept) just
       after it, so they are the C's own.

   The results go to the file OUT and nowhere else: the C of CORE-MATH may print
   (a fortified build turns printf into puts and __printf_chk and so on). */
#define _POSIX_C_SOURCE 200809L
#include <fenv.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define FUNCTION1(name) _Float16 cr_##name(_Float16);
#include "functions.h"
#undef FUNCTION1

typedef union { _Float16 f; uint16_t u; } bits_t;

#define FLAG_INVALID 1
#define FLAG_DIVIDE_BY_ZERO 2
#define FLAG_OVERFLOW 4
#define FLAG_UNDERFLOW 8
#define FLAG_INEXACT 16

static void die(const char *message) {
  fprintf(stderr, "oracle16: %s\n", message);
  exit(2);
}

static uint16_t raised(void) {
  int f = fetestexcept(FE_ALL_EXCEPT);
  uint16_t r = 0;
  if (f & FE_INVALID) r |= FLAG_INVALID;
  if (f & FE_DIVBYZERO) r |= FLAG_DIVIDE_BY_ZERO;
  if (f & FE_OVERFLOW) r |= FLAG_OVERFLOW;
  if (f & FE_UNDERFLOW) r |= FLAG_UNDERFLOW;
  if (f & FE_INEXACT) r |= FLAG_INEXACT;
  return r;
}

static int rounding_mode(const char *mode) {
  if (strcmp(mode, "nearest") == 0) return FE_TONEAREST;
  if (strcmp(mode, "upward") == 0) return FE_UPWARD;
  if (strcmp(mode, "downward") == 0) return FE_DOWNWARD;
  if (strcmp(mode, "towardzero") == 0) return FE_TOWARDZERO;
  return -1;
}

static void set_mode(const char *mode) {
  int m = rounding_mode(mode);
  if (m < 0 || fesetround(m) != 0) die("cannot set the rounding mode");
  if (fegetround() != m) die("the rounding mode did not stick");
}

static _Float16 (*function(const char *name))(_Float16) {
  (void)name; /* unused while no function is registered */
#define FUNCTION1(n) if (strcmp(name, #n) == 0) return cr_##n;
#include "functions.h"
#undef FUNCTION1
  die("unknown function");
  return NULL;
}

/* One call with its flags: the bits of the result, and the flags in *FLAGS. */
static uint16_t call(_Float16 (*f)(_Float16), uint16_t x, uint16_t *flags) {
  bits_t a, r;
  a.u = x;
  feclearexcept(FE_ALL_EXCEPT);
  r.f = f(a.f);
  *flags = raised();
  return r.u;
}

static int eval(const char *mode, const char *name, int with_flags, FILE *results) {
  if (mode != NULL) set_mode(mode);
  _Float16 (*f)(_Float16) = function(name);
  uint16_t buffer[65536];
  uint16_t answers[2 * 65536];
  size_t n;
  while ((n = fread(buffer, sizeof buffer[0], 65536, stdin)) > 0) {
    size_t width = with_flags ? 2 : 1;
    for (size_t i = 0; i < n; i++) {
      uint16_t flags;
      answers[width * i] = call(f, buffer[i], &flags);
      if (with_flags) answers[2 * i + 1] = flags;
    }
    if (fwrite(answers, sizeof answers[0], width * n, results) != width * n) die("write failed");
  }
  return 0;
}

int main(int argc, char **argv) {
  int status = 2;
  if (argc >= 4) {
    FILE *results = fopen(argv[argc - 1], "wb");
    if (results == NULL) die("cannot open the output file");
    if (argc == 4 && strcmp(argv[1], "eval") == 0) status = eval(NULL, argv[2], 0, results);
    else if (argc == 5 && strcmp(argv[1], "evalm") == 0) status = eval(argv[2], argv[3], 0, results);
    else if (argc == 5 && strcmp(argv[1], "evalf") == 0) status = eval(argv[2], argv[3], 1, results);
    else die("usage: oracle16 eval NAME OUT | evalm MODE NAME OUT | evalf MODE NAME OUT");
    if (fclose(results) != 0) die("write failed");
  } else {
    die("usage: oracle16 eval NAME OUT | evalm MODE NAME OUT | evalf MODE NAME OUT");
  }
  return status;
}
