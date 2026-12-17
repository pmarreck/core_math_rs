/* Test-only oracle: CORE-MATH's own C, run on the inputs tests/oracle/main.rs
   sends, so the Rust port can be compared with it bit for bit. This program
   is built only by the check that runs those tests; the library never
   contains it. The check writes functions.h from functions.txt: one
   FUNCTION1(name), FUNCTION2(name) or FUNCTION1P(name) line per function,
   naming cr_name (FUNCTION1P: a function of one argument that writes two
   results through pointers, `void cr_name(double, double *, double *)`, as
   cr_sincos does).

   oracle parse OUT   reads a CORE-MATH worst-case file (hexadecimal floats,
                       one per line, # comments, as support/check_worst_uni.c
                       reads them) on stdin; writes the bits of each value as
                       a 64-bit native-endian integer to the file OUT.
   oracle parse2 OUT   the same for two arguments per line, "x,y", as
                       support/check_worst.c reads them; writes x then y.
   oracle eval NAME OUT
                       reads 64-bit native-endian binary64 bit patterns on
                       stdin (one per call, or two for a function of two
                       arguments); writes the bits of cr_NAME of each to OUT
                       (for a function of two results, both of each call, the
                       first result and then the second).
   oracle evalm MODE NAME OUT
                       the same with the hardware rounding mode set (fesetround)
                       to MODE before the first call: nearest, upward,
                       downward or towardzero. The C is built with
                       -frounding-math, as upstream's Makefiles do, so that the
                       compiler does not fold its arithmetic for round-to-nearest.
   oracle evalf MODE NAME OUT
                       the same, and also the exception flags each call raised:
                       OUT holds two 64-bit words per input, the bits of the
                       result and then the flags (for a function of two
                       results, three: both results and then the flags), which the
                       harness reads as a set of five bits (below). The flags are cleared
                       (feclearexcept) just before each call and read
                       (fetestexcept) just after it, so they are the C's own.

   oracle evalsign [MODE] NAME OUT
                       the same as eval, but OUT holds, for each input, the value
                       the C left in the global signgam (a 64-bit signed integer,
                       0 where the function does not set it): only lgamma sets
                       it. The sign is not a result of the function, so the port
                       checks its own computation of it against this.

   The results go to the file OUT and nowhere else. The C of CORE-MATH may
   print to its standard output and error (atan2 does, and a fortified build
   turns printf into puts and __printf_chk, fprintf into __fprintf_chk and so
   on), so neither is ever used for results: the harness gives each its own
   captured log and shows it when a run fails.

   A few CORE-MATH functions give up on an input they cannot round: they
   print a request to report it and call exit(1) (atan2 does, on inputs of its
   own worst-case file). The check compiles them with exit renamed to
   oracle_exit below, so that such a call does not end the program: eval
   writes BAILED in place of the result, and the test requires the port to
   report an unproven rounding on exactly those inputs. A second build, the
   continuing oracle, makes exit return instead (tests/oracle/continue.h), so
   that the C finishes its conversion: the port's approximation must be the
   result. */
#define _POSIX_C_SOURCE 200809L
#include <fenv.h>
#include <stdint.h>
#include <stdio.h>
#include <setjmp.h>
#include <stdlib.h>
#include <string.h>

#define FUNCTION1(name) double cr_##name(double);
#define FUNCTION2(name) double cr_##name(double, double);
#define FUNCTION1P(name) void cr_##name(double, double *, double *);
#include "functions.h"
#undef FUNCTION1
#undef FUNCTION2
#undef FUNCTION1P

/* The sign of the gamma function that the C library's lgamma and CORE-MATH's cr_lgamma leave here. */
extern int signgam;

typedef union { double f; uint64_t u; } bits_t;

/* What eval writes for an input on which the C function gave up: a signaling
   NaN with a payload that no function returns. */
#define BAILED UINT64_C(0x7ff0dead0c0de001)

static jmp_buf giving_up;

/* The file the results go to. */
static FILE *results;

/* The C's exit, in the functions that give up on an input, returns to eval. */
void oracle_exit(int status) __attribute__((noreturn));
void oracle_exit(int status) {
  (void)status;
  longjmp(giving_up, 1);
}

/* The C's exit in the continuing oracle (tests/oracle/continue.h): it returns
   to the function, which finishes the conversion it gave up on. */
void oracle_continue(int status);
void oracle_continue(int status) { (void)status; }

static void die(const char *message) {
  fprintf(stderr, "oracle: %s\n", message);
  exit(2);
}

static void put(uint64_t u) {
  if (fwrite(&u, sizeof u, 1, results) != 1) die("write failed");
}

/* One value as support/check_worst_uni.c reads it: glibc does not read snan. */
static int value(const char *text, uint64_t *u) {
  bits_t v;
  if (strncmp(text, "snan", 4) == 0 || strncmp(text, "+snan", 5) == 0) {
    *u = UINT64_C(0x7ff4000000000000);
    return 1;
  }
  if (strncmp(text, "-snan", 5) == 0) {
    *u = UINT64_C(0xfff4000000000000);
    return 1;
  }
  if (sscanf(text, "%la", &v.f) != 1) return 0;
  *u = v.u;
  return 1;
}

static int parse(int arguments) {
  char *line = NULL;
  size_t size = 0;
  ssize_t n;
  while ((n = getline(&line, &size, stdin)) >= 0) {
    if (n > 0 && line[0] == '#') continue;
    uint64_t u, w;
    if (arguments == 1) {
      if (value(line, &u)) put(u);
    } else {
      char *comma = strchr(line, ',');
      if (comma == NULL) continue;
      *comma = 0;
      if (value(line, &u) && value(comma + 1, &w)) {
        put(u);
        put(w);
      }
    }
  }
  free(line);
  return 0;
}

/* The exception flags of the C library's fenv.h as the harness reads them: one
   bit each, in this order (tests/oracle/status.rs). */
#define FLAG_INVALID 1
#define FLAG_DIVIDE_BY_ZERO 2
#define FLAG_OVERFLOW 4
#define FLAG_UNDERFLOW 8
#define FLAG_INEXACT 16

/* The flags raised since the last feclearexcept, in the harness's encoding. */
static uint64_t raised(void) {
  int f = fetestexcept(FE_ALL_EXCEPT);
  uint64_t r = 0;
  if (f & FE_INVALID) r |= FLAG_INVALID;
  if (f & FE_DIVBYZERO) r |= FLAG_DIVIDE_BY_ZERO;
  if (f & FE_OVERFLOW) r |= FLAG_OVERFLOW;
  if (f & FE_UNDERFLOW) r |= FLAG_UNDERFLOW;
  if (f & FE_INEXACT) r |= FLAG_INEXACT;
  return r;
}

/* One call, or BAILED if the function gave up. When FLAGS is not NULL, the
   flags the call raised go to *FLAGS (0 where the function gave up: its
   flags mean nothing). */
static uint64_t call(double (*f1)(double), double (*f2)(double, double), uint64_t x, uint64_t y,
                     uint64_t *flags) {
  bits_t a, b, r;
  a.u = x;
  b.u = y;
  if (flags) *flags = 0;
  if (setjmp(giving_up)) return BAILED;
  if (flags) feclearexcept(FE_ALL_EXCEPT);
  r.f = f1 ? f1(a.f) : f2(a.f, b.f);
  if (flags) *flags = raised();
  return r.u;
}

/* The hardware rounding mode named MODE, or -1. */
static int rounding_mode(const char *mode) {
  if (strcmp(mode, "nearest") == 0) return FE_TONEAREST;
  if (strcmp(mode, "upward") == 0) return FE_UPWARD;
  if (strcmp(mode, "downward") == 0) return FE_DOWNWARD;
  if (strcmp(mode, "towardzero") == 0) return FE_TOWARDZERO;
  return -1;
}

/* A function of one argument with two results: for each input, the bits of
   both results and, with flags, the flags the call raised (cleared just
   before it). The harness reads them as three words (two without flags). */
static int eval_pair(void (*fp)(double, double *, double *), int with_flags) {
  uint64_t buffer[65536];
  size_t n;
  while ((n = fread(buffer, sizeof buffer[0], 65536, stdin)) > 0) {
    for (size_t i = 0; i < n; i++) {
      bits_t a, s, c;
      a.u = buffer[i];
      if (with_flags) feclearexcept(FE_ALL_EXCEPT);
      fp(a.f, &s.f, &c.f);
      uint64_t flags = with_flags ? raised() : 0;
      put(s.u);
      put(c.u);
      if (with_flags) put(flags);
    }
  }
  return 0;
}

static int eval(const char *mode, const char *name, int with_flags) {
  if (mode != NULL) {
    int m = rounding_mode(mode);
    if (m < 0 || fesetround(m) != 0) die("cannot set the rounding mode");
    if (fegetround() != m) die("the rounding mode did not stick");
  }
  double (*f1)(double) = NULL;
  double (*f2)(double, double) = NULL;
  void (*fp)(double, double *, double *) = NULL;
#define FUNCTION1(n) if (strcmp(name, #n) == 0) f1 = cr_##n;
#define FUNCTION2(n) if (strcmp(name, #n) == 0) f2 = cr_##n;
#define FUNCTION1P(n) if (strcmp(name, #n) == 0) fp = cr_##n;
#include "functions.h"
#undef FUNCTION1
#undef FUNCTION2
#undef FUNCTION1P
  if (f1 == NULL && f2 == NULL && fp == NULL) die("unknown function");
  if (fp != NULL) return eval_pair(fp, with_flags);
  uint64_t buffer[65536];
  uint64_t answers[2 * 65536];
  size_t n, step = f1 ? 1 : 2;
  while ((n = fread(buffer, sizeof buffer[0], 65536, stdin)) > 0) {
    if (n % step) die("partial argument list");
    size_t calls = n / step, width = with_flags ? 2 : 1;
    for (size_t i = 0; i < n; i += step) {
      uint64_t flags;
      answers[width * (i / step)] =
          call(f1, f2, buffer[i], step == 2 ? buffer[i + 1] : 0, with_flags ? &flags : NULL);
      if (with_flags) answers[2 * (i / step) + 1] = flags;
    }
    if (fwrite(answers, sizeof answers[0], width * calls, results) != width * calls) die("write failed");
  }
  return 0;
}

/* signgam after each call of NAME (zero before it, so that a function that does not set it shows 0). */
static int eval_sign(const char *name) {
  double (*f1)(double) = NULL;
  (void)name; /* unused in an oracle built without a function of one argument */
#define FUNCTION1(n) if (strcmp(name, #n) == 0) f1 = cr_##n;
#define FUNCTION2(n)
#define FUNCTION1P(n)
#include "functions.h"
#undef FUNCTION1
#undef FUNCTION2
#undef FUNCTION1P
  if (f1 == NULL) die("unknown function, or not of one argument");
  uint64_t buffer[65536];
  uint64_t answers[65536];
  size_t n;
  while ((n = fread(buffer, sizeof buffer[0], 65536, stdin)) > 0) {
    for (size_t i = 0; i < n; i++) {
      signgam = 0;
      (void)call(f1, NULL, buffer[i], 0, NULL);
      answers[i] = (uint64_t)(int64_t)signgam;
    }
    if (fwrite(answers, sizeof answers[0], n, results) != n) die("write failed");
  }
  return 0;
}

int main(int argc, char **argv) {
  int status = 2;
  if (argc >= 3) {
    results = fopen(argv[argc - 1], "wb");
    if (results == NULL) die("cannot open the output file");
  }
  if (argc == 3 && strcmp(argv[1], "parse") == 0) status = parse(1);
  else if (argc == 3 && strcmp(argv[1], "parse2") == 0) status = parse(2);
  else if (argc == 4 && strcmp(argv[1], "eval") == 0) status = eval(NULL, argv[2], 0);
  else if (argc == 5 && strcmp(argv[1], "evalm") == 0) status = eval(argv[2], argv[3], 0);
  else if (argc == 5 && strcmp(argv[1], "evalf") == 0) status = eval(argv[2], argv[3], 1);
  else if (argc == 4 && strcmp(argv[1], "evalsign") == 0) status = eval_sign(argv[2]);
  else if (argc == 5 && strcmp(argv[1], "evalsign") == 0) {
    int m = rounding_mode(argv[2]);
    if (m < 0 || fesetround(m) != 0) die("cannot set the rounding mode");
    status = eval_sign(argv[3]);
  }
  else die("usage: oracle parse OUT | oracle parse2 OUT | oracle eval NAME OUT | oracle evalm MODE NAME OUT | oracle evalf MODE NAME OUT | oracle evalsign [MODE] NAME OUT");
  if (fclose(results) != 0) die("write failed");
  return status;
}
