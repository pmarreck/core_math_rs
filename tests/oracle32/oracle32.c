/* Test-only oracle for binary32: CORE-MATH's own C for float, run on the
   inputs tests/oracle32 sends (and, for the exhaustive campaign of
   tools/exhaustive32, on all of them), so that the Rust port can be compared
   with it bit for bit. It is built only by the check that runs those tests
   (tests/core-math/oracle-build.sh); the library never contains it. The build
   writes functions.h from functions.txt: one FUNCTION1(name) or FUNCTION2(name) line per
   function, naming cr_name, `float cr_name(float)` or `float cr_name(float, float)` (the
   arguments in the C's order: atan2f(y, x), powf(x, y)).

   Words are 32-bit native-endian integers: the bits of a float. A function of two arguments
   reads two words for each call (the first argument, then the second).

   oracle32 parse2 OUT
       reads a CORE-MATH worst-case file of two arguments per line, `x,y` (hexadecimal or
       decimal floats, inf, nan, +snan and -snan, # comments, as support/check_worst.c reads
       them) on standard input and writes the bits of each pair, x then y, to OUT.

   oracle32 eval NAME OUT
       reads binary32 bit patterns on stdin and writes the bits of cr_NAME of
       each to OUT.
   oracle32 evalm MODE NAME OUT
       the same with the hardware rounding mode set (fesetround) to MODE
       (nearest, upward, downward or towardzero) before the first call. The C is
       built with -frounding-math, as upstream's Makefiles do, so that the
       compiler does not fold its arithmetic for round-to-nearest.
   oracle32 evalf MODE NAME OUT
       the same, and also the exception flags each call raised: OUT holds two
       words per input, the bits of the result and then the flags as a set of
       five bits (1 invalid, 2 divide by zero, 4 overflow, 8 underflow, 16
       inexact: the encoding of tests/oracle/oracle.c). The flags are cleared
       (feclearexcept) just before each call and read (fetestexcept) just
       after it, so they are the C's own.
   oracle32 digest MODE NAME FIRST LAST
       for each chunk from FIRST to LAST (decimal) of the 2^24 inputs
       CHUNK << 24 ... CHUNK << 24 | 0xffffff, one line on the standard output:
       `digest NAME MODE CHUNK HASH nan=N flags=I,Z,O,U,X`. HASH is FNV-1a (64
       bits) over the inputs in order, taking for each the 64-bit word
       RESULT << 8 | FLAGS where RESULT is the bits of the result with every NaN
       replaced by 0x7fc00000 (a NaN is equal to any NaN here; the NaN rule is
       checked on the Rust side), N counts the NaN results and the five numbers
       count the inputs that raised each flag.
   oracle32 dump MODE NAME CHUNK OUT
       the results and flags of one chunk as eval would write them with flags,
       for the comparison of a chunk whose digests differ.

   The results go to the file OUT or the standard output of `digest` and
   nowhere else: the C of CORE-MATH may print (a fortified build turns printf
   into puts and __printf_chk and so on). */
#define _POSIX_C_SOURCE 200809L
#include <fenv.h>
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define FUNCTION1(name) float cr_##name(float);
#define FUNCTION2(name) float cr_##name(float, float);
#include "functions.h"
#undef FUNCTION1
#undef FUNCTION2

typedef union { float f; uint32_t u; } bits_t;

/* What eval writes for an input on which the C function gave up (compoundf's accurate path exits
   the process where its own rounding test fails): a signaling NaN with a payload that no function
   returns. The build renames the C's `exit` to `oracle_exit`, which returns to `call`. */
#define BAILED UINT32_C(0x7fa0dead)

static jmp_buf giving_up;

void oracle_exit(int status) __attribute__((noreturn));
void oracle_exit(int status) {
  (void)status;
  longjmp(giving_up, 1);
}

#define FLAG_INVALID 1
#define FLAG_DIVIDE_BY_ZERO 2
#define FLAG_OVERFLOW 4
#define FLAG_UNDERFLOW 8
#define FLAG_INEXACT 16

static void die(const char *message) {
  fprintf(stderr, "oracle32: %s\n", message);
  exit(2);
}

static uint32_t raised(void) {
  int f = fetestexcept(FE_ALL_EXCEPT);
  uint32_t r = 0;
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

/* A function of the registry: its C function of one or of two arguments. */
typedef struct {
  float (*f1)(float);
  float (*f2)(float, float);
} function_t;

static function_t function(const char *name) {
  function_t r = {NULL, NULL};
#define FUNCTION1(n) if (strcmp(name, #n) == 0) { r.f1 = cr_##n; return r; }
#define FUNCTION2(n) if (strcmp(name, #n) == 0) { r.f2 = cr_##n; return r; }
#include "functions.h"
#undef FUNCTION1
#undef FUNCTION2
  die("unknown function");
  return r;
}

static size_t arity(function_t f) { return f.f1 ? 1 : 2; }

/* One call with its flags: the bits of the result, and the flags in *FLAGS. For a function of one
   argument y is not read. */
static uint32_t call(function_t f, uint32_t x, uint32_t y, uint32_t *flags) {
  bits_t a, b, r;
  a.u = x;
  b.u = y;
  *flags = 0;
  if (setjmp(giving_up)) return BAILED;
  feclearexcept(FE_ALL_EXCEPT);
  r.f = f.f1 ? f.f1(a.f) : f.f2(a.f, b.f);
  *flags = raised();
  return r.u;
}

static int eval(const char *mode, const char *name, int with_flags, FILE *results) {
  if (mode != NULL) set_mode(mode);
  function_t f = function(name);
  size_t stride = arity(f);
  uint32_t buffer[65536];
  uint32_t answers[2 * 65536];
  size_t n;
  /* 65536 words is a whole number of calls for one and for two arguments, and fread returns fewer
     only at the end of the input. */
  while ((n = fread(buffer, sizeof buffer[0], 65536, stdin)) > 0) {
    if (n % stride != 0) die("the input is not a whole number of calls");
    n /= stride;
    size_t width = with_flags ? 2 : 1;
    for (size_t i = 0; i < n; i++) {
      uint32_t flags;
      answers[width * i] = call(f, buffer[stride * i], stride == 2 ? buffer[stride * i + 1] : 0, &flags);
      if (with_flags) answers[2 * i + 1] = flags;
    }
    if (fwrite(answers, sizeof answers[0], width * n, results) != width * n) die("write failed");
  }
  return 0;
}

#define FNV_OFFSET UINT64_C(0xcbf29ce484222325)
#define FNV_PRIME UINT64_C(0x00000100000001b3)

static int is_nan(uint32_t u) { return (u & 0x7fffffffu) > 0x7f800000u; }

static int digest(const char *mode, const char *name, uint32_t first, uint32_t last) {
  set_mode(mode);
  function_t f = function(name);
  if (arity(f) != 1) die("digest: a function of two arguments has no exhaustive campaign");
  for (uint32_t chunk = first; chunk <= last; chunk++) {
    uint64_t h = FNV_OFFSET, nans = 0, count[5] = {0, 0, 0, 0, 0};
    for (uint32_t i = 0; i < (1u << 24); i++) {
      uint32_t flags, r = call(f, chunk << 24 | i, 0, &flags);
      if (is_nan(r)) {
        nans++;
        r = 0x7fc00000u;
      }
      for (int k = 0; k < 5; k++) count[k] += (flags >> k) & 1;
      h = (h ^ ((uint64_t)r << 8 | flags)) * FNV_PRIME;
    }
    printf("digest %s %s %u %016llx nan=%llu flags=%llu,%llu,%llu,%llu,%llu\n", name, mode, chunk,
           (unsigned long long)h, (unsigned long long)nans, (unsigned long long)count[0],
           (unsigned long long)count[1], (unsigned long long)count[2], (unsigned long long)count[3],
           (unsigned long long)count[4]);
    fflush(stdout);
  }
  return 0;
}

static int dump(const char *mode, const char *name, uint32_t chunk, FILE *results) {
  set_mode(mode);
  function_t f = function(name);
  if (arity(f) != 1) die("dump: a function of two arguments has no exhaustive campaign");
  uint32_t answers[2 * 65536];
  for (uint32_t base = 0; base < (1u << 24); base += 65536) {
    for (uint32_t i = 0; i < 65536; i++) {
      uint32_t flags;
      answers[2 * i] = call(f, chunk << 24 | (base + i), 0, &flags);
      answers[2 * i + 1] = flags;
    }
    if (fwrite(answers, sizeof answers[0], 2 * 65536, results) != 2 * 65536) die("write failed");
  }
  return 0;
}

/* One value as support/check_worst.c reads it: glibc does not read snan. */
static int value(const char *text, uint32_t *u) {
  bits_t v;
  if (strncmp(text, "snan", 4) == 0 || strncmp(text, "+snan", 5) == 0) {
    *u = UINT32_C(0x7fa00000);
    return 1;
  }
  if (strncmp(text, "-snan", 5) == 0) {
    *u = UINT32_C(0xffa00000);
    return 1;
  }
  if (sscanf(text, "%a", &v.f) != 1) return 0;
  *u = v.u;
  return 1;
}

/* parse2: the pairs of a worst-case file of two arguments per line. */
static int parse2(FILE *results) {
  char *line = NULL;
  size_t size = 0;
  ssize_t n;
  while ((n = getline(&line, &size, stdin)) >= 0) {
    if (n > 0 && line[0] == '#') continue;
    char *comma = strchr(line, ',');
    if (comma == NULL) continue;
    *comma = 0;
    uint32_t x, y;
    if (value(line, &x) && value(comma + 1, &y)) {
      if (fwrite(&x, sizeof x, 1, results) != 1 || fwrite(&y, sizeof y, 1, results) != 1) die("write failed");
    }
  }
  free(line);
  return 0;
}

static unsigned number(const char *text) {
  char *end;
  unsigned long v = strtoul(text, &end, 10);
  if (*end != 0 || v > 255) die("a chunk is a number below 256");
  return (unsigned)v;
}

int main(int argc, char **argv) {
  int status = 2;
  if (argc == 6 && strcmp(argv[1], "digest") == 0) {
    status = digest(argv[2], argv[3], number(argv[4]), number(argv[5]));
  } else if (argc >= 3) {
    FILE *results = fopen(argv[argc - 1], "wb");
    if (results == NULL) die("cannot open the output file");
    if (argc == 4 && strcmp(argv[1], "eval") == 0) status = eval(NULL, argv[2], 0, results);
    else if (argc == 5 && strcmp(argv[1], "evalm") == 0) status = eval(argv[2], argv[3], 0, results);
    else if (argc == 5 && strcmp(argv[1], "evalf") == 0) status = eval(argv[2], argv[3], 1, results);
    else if (argc == 3 && strcmp(argv[1], "parse2") == 0) status = parse2(results);
    else if (argc == 6 && strcmp(argv[1], "dump") == 0) status = dump(argv[2], argv[3], number(argv[4]), results);
    else die("usage: oracle32 parse2 OUT | eval NAME OUT | evalm MODE NAME OUT | evalf MODE NAME OUT | digest MODE NAME FIRST LAST | dump MODE NAME CHUNK OUT");
    if (fclose(results) != 0) die("write failed");
  } else {
    die("usage: oracle32 parse2 OUT | eval NAME OUT | evalm MODE NAME OUT | evalf MODE NAME OUT | digest MODE NAME FIRST LAST | dump MODE NAME CHUNK OUT");
  }
  return status;
}
