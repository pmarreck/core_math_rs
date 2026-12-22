/* The timing program of the binary32 math benchmark (run32.sh), the C side of
   examples/perf32.rs, which mirrors it operation for operation: the binary32
   counterpart of benchmarks/math/perf.c, with the same fixed-seed inputs from
   a function's usual domain (CORE-MATH's src/generic/NAME/random_under_test.h,
   drawn in double and converted to float), generated before the timing, and
   the loops of CORE-MATH's support/perf_common.h (throughput: independent
   calls; latency: accu = f(x + 0 * accu)).

   perf32 MODE LO_BITS HI_BITS COUNT REPEAT SAMPLES [ROUNDING]

   LO_BITS and HI_BITS are the bits of the floats, in hexadecimal. ROUNDING is
   nearest (the default), upward, downward or towardzero: the hardware mode
   the function runs under (fesetround, checked with fegetround), set after the
   inputs are generated and before anything is timed. A directed mode needs the
   program built with -frounding-math (run32.sh does).

   Built with -DFUNCTION=cr_NAME -DNAME=\"NAME\". Prints one JSON line. */
#define _POSIX_C_SOURCE 200809L
#include <fenv.h>
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

float FUNCTION(float);

typedef union { float f; uint32_t u; } bits_t;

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

static uint32_t bits(float x) { bits_t b = {.f = x}; return b.u; }

static uint64_t kernel_throughput(const float *x, size_t n, size_t repeat) {
  uint64_t acc = 0;
  for (size_t r = 0; r < repeat; r++)
    for (size_t i = 0; i < n; i++) acc ^= bits(FUNCTION(x[i]));
  return acc;
}

static uint64_t kernel_latency(const float *x, size_t n, size_t repeat) {
  float acc = 0.0f;
  for (size_t r = 0; r < repeat; r++)
    for (size_t i = 0; i < n; i++) acc = FUNCTION(x[i] + 0.0f * acc);
  return bits(acc);
}

int main(int argc, char **argv) {
  if (argc != 7 && argc != 8) {
    fprintf(stderr, "usage: perf32 MODE LO_BITS HI_BITS COUNT REPEAT SAMPLES [ROUNDING]\n");
    return 2;
  }
  const char *rounding = argc == 8 ? argv[7] : "nearest";
  int fe_mode;
  if (strcmp(rounding, "nearest") == 0) fe_mode = FE_TONEAREST;
  else if (strcmp(rounding, "upward") == 0) fe_mode = FE_UPWARD;
  else if (strcmp(rounding, "downward") == 0) fe_mode = FE_DOWNWARD;
  else if (strcmp(rounding, "towardzero") == 0) fe_mode = FE_TOWARDZERO;
  else {
    fprintf(stderr, "perf32: unknown rounding %s\n", rounding);
    return 2;
  }
  const char *mode = argv[1];
  bits_t lo, hi;
  lo.u = (uint32_t)strtoul(argv[2], NULL, 16);
  hi.u = (uint32_t)strtoul(argv[3], NULL, 16);
  size_t count = strtoul(argv[4], NULL, 10), repeat = strtoul(argv[5], NULL, 10), samples = strtoul(argv[6], NULL, 10);
  uint64_t (*kernel)(const float *, size_t, size_t) = strcmp(mode, "throughput") == 0 ? kernel_throughput : kernel_latency;
  float *x = malloc(count * sizeof *x);
  for (size_t i = 0; i < count; i++)
    x[i] = (float)((double)lo.f + ((double)hi.f - (double)lo.f) * ((double)(next_u64() >> 11) / 9007199254740992.0));
  if (fesetround(fe_mode) != 0 || fegetround() != fe_mode) {
    fprintf(stderr, "perf32: cannot set the rounding mode %s\n", rounding);
    return 1;
  }
  uint64_t digest = UINT64_C(0xcbf29ce484222325);
  for (size_t i = 0; i < count; i++) digest = (digest ^ bits(FUNCTION(x[i]))) * UINT64_C(0x100000001b3);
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
