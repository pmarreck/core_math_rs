/* Test-only: a function of the shape of CORE-MATH's that prints on standard
   output and standard error with every kind of call a fortified build of the C
   library offers, and gives up (exit) on the argument 13. It is built into a
   second oracle by the check (tests/core-math/check.sh), as the others are,
   to show that nothing a C function prints can reach the results. */
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

double cr_chatty(double x) {
  printf("chatty printf %a\n", x);
  printf("chatty printf without arguments\n");
  puts("chatty puts");
  putchar('c');
  putchar('\n');
  fputs("chatty fputs\n", stdout);
  fprintf(stdout, "chatty fprintf %a\n", x);
  fprintf(stderr, "chatty fprintf to stderr %a\n", x);
  fputs("chatty fputs to stderr\n", stderr);
  fputc('e', stderr);
  fwrite("chatty fwrite\n", 1, 14, stdout);
  errno = ERANGE;
  perror("chatty perror");
  if (write(STDOUT_FILENO, "chatty write\n", 13) != 13) return 0;
  if (x == 13.0) {
    printf("chatty gives up\n");
    exit(1);
  }
  return x * 2.0;
}
