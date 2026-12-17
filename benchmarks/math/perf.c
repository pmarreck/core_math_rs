/* The timing program of the math benchmark (run.sh), the C side of
   examples/perf.rs, which mirrors it operation for
   operation: the same fixed-seed inputs from a function's usual domain
   (CORE-MATH's src/generic/NAME/random_under_test.h), generated before the
   timing, and the same loops as CORE-MATH's support/perf_common.h
   (throughput: independent calls; latency: accu = f(x + 0 * accu)).

   perf MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES [ROUNDING]

   ROUNDING is nearest (the default), upward, downward or towardzero: the
   hardware mode the function runs under (fesetround, checked with fegetround),
   set after the inputs are generated and before anything is timed. A directed
   mode needs the program built with -frounding-math (run.sh does).

   Built with -DFUNCTION=cr_NAME -DNAME=\"NAME\" and, for a function of two
   arguments, -DARITY=2 (the second domain is then required), and, for a
   function of one argument with two results through pointers, -DPAIR. The inputs of a
   function of two arguments are pairs, the first value drawn from the first
   domain and then the second from the second, as perf_bivariate.c of
   CORE-MATH draws them; the latency loop feeds the previous result into the
   first argument. Prints one JSON line. */
#define _POSIX_C_SOURCE 200809L
#include <fenv.h>
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#ifndef ARITY
#define ARITY 1
#endif
#ifdef PAIR
/* A function with two results through pointers (sincos): the call returns
   the greater of the two, which both results feed (CORE-MATH's perf_sincos.c
   feeds x + y back; a sum would round in the hardware mode of the C and in
   round-to-nearest in Rust, and the maximum is exact in every mode). */
void FUNCTION(double, double *, double *);
static inline double call_pair(double a) {
  double s, c;
  FUNCTION(a, &s, &c);
  return fmax(s, c);
}
#define STRIDE 1
#define CALL(i, first) call_pair(first)
#elif ARITY == 2
double FUNCTION(double, double);
#define STRIDE 2
/* CALL(i, first): the i-th call, `first` standing for its first argument. */
#define CALL(i, first) FUNCTION(first, x[STRIDE * (i) + 1])
#else
double FUNCTION(double);
#define STRIDE 1
#define CALL(i, first) FUNCTION(first)
#endif

typedef union { double f; uint64_t u; } bits_t;

static uint64_t state = UINT64_C(0x434f52454d415448);

static uint64_t next_u64(void) {
  state += UINT64_C(0x9e3779b97f4a7c15);
  uint64_t z = state;
  z = (z ^ (z >> 30)) * UINT64_C(0xbf58476d1ce4e5b9);
  z = (z ^ (z >> 27)) * UINT64_C(0x94d049bb133111eb);
  return z ^ (z >> 31);
}

static double now_ns(void) {
  struct timespec t;
  if (clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t) != 0) { perror("clock_gettime"); exit(1); }
  return t.tv_sec * 1e9 + t.tv_nsec;
}

static uint64_t bits(double x) { bits_t b = {.f = x}; return b.u; }

static uint64_t kernel_throughput(const double *x, size_t n, size_t repeat) {
  uint64_t acc = 0;
  for (size_t r = 0; r < repeat; r++)
    for (size_t i = 0; i < n; i++) acc ^= bits(CALL(i, x[STRIDE * i]));
  return acc;
}

static uint64_t kernel_latency(const double *x, size_t n, size_t repeat) {
  double acc = 0.0;
  for (size_t r = 0; r < repeat; r++)
    for (size_t i = 0; i < n; i++) acc = CALL(i, x[STRIDE * i] + 0.0 * acc);
  return bits(acc);
}

int main(int argc, char **argv) {
  if (argc != 5 + 2 * ARITY && argc != 6 + 2 * ARITY) {
    fprintf(stderr, "usage: perf MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES [ROUNDING]\n");
    return 2;
  }
  const char *rounding = argc == 6 + 2 * ARITY ? argv[5 + 2 * ARITY] : "nearest";
  int fe_mode;
  if (strcmp(rounding, "nearest") == 0) fe_mode = FE_TONEAREST;
  else if (strcmp(rounding, "upward") == 0) fe_mode = FE_UPWARD;
  else if (strcmp(rounding, "downward") == 0) fe_mode = FE_DOWNWARD;
  else if (strcmp(rounding, "towardzero") == 0) fe_mode = FE_TOWARDZERO;
  else {
    fprintf(stderr, "perf: unknown rounding %s\n", rounding);
    return 2;
  }
  const char *mode = argv[1];
  bits_t lo[ARITY], hi[ARITY];
  for (int a = 0; a < ARITY; a++) {
    lo[a].u = strtoull(argv[2 + 2 * a], NULL, 16);
    hi[a].u = strtoull(argv[3 + 2 * a], NULL, 16);
  }
  size_t count = strtoul(argv[2 + 2 * ARITY], NULL, 10), repeat = strtoul(argv[3 + 2 * ARITY], NULL, 10),
         samples = strtoul(argv[4 + 2 * ARITY], NULL, 10);
  uint64_t (*kernel)(const double *, size_t, size_t) =
      strcmp(mode, "throughput") == 0 ? kernel_throughput : kernel_latency;
  double *x = malloc(STRIDE * count * sizeof *x);
  for (size_t i = 0; i < count; i++)
    for (int a = 0; a < ARITY; a++)
      x[STRIDE * i + a] = lo[a].f + (hi[a].f - lo[a].f) * ((double)(next_u64() >> 11) / 9007199254740992.0);
  if (fesetround(fe_mode) != 0 || fegetround() != fe_mode) {
    fprintf(stderr, "perf: cannot set the rounding mode %s\n", rounding);
    return 1;
  }
  uint64_t digest = UINT64_C(0xcbf29ce484222325);
  for (size_t i = 0; i < count; i++) digest = (digest ^ bits(CALL(i, x[STRIDE * i]))) * UINT64_C(0x100000001b3);
  volatile uint64_t sink = kernel(x, count, repeat); /* warm-up */
  double *times = malloc(samples * sizeof *times);
  for (size_t s = 0; s < samples; s++) {
    double t0 = now_ns();
    sink ^= kernel(x, count, repeat);
    times[s] = (now_ns() - t0) / ((double)count * (double)repeat);
  }
  printf("{\"impl\":\"c\",\"function\":\"" NAME "\",\"mode\":\"%s\",\"rounding\":\"%s\",\"count\":%zu,\"repeat\":%zu,"
         "\"digest\":\"%016" PRIx64 "\",\"sink\":\"%016" PRIx64 "\",\"samples_ns\":[", mode, rounding, count, repeat, digest, (uint64_t)sink);
  for (size_t s = 0; s < samples; s++) printf("%s%.4f", s ? "," : "", times[s]);
  printf("]}\n");
  return 0;
}
