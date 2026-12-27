/* For CBMC, the bounded model checker for C: the sum of every two numbers of binary32, rounded up, is what the
 * processor gives when it rounds toward plus infinity. CBMC has the rounding mode as a variable, and turns the
 * question into one for a SAT solver. No number is tried: all of them are covered at once.
 *
 *   cbmc sum.c -DGOAL=1 --external-sat-solver cadical
 *
 * GOAL 1: never below the exact sum (every finite pair).   GOAL 2: and exactly the next number above it.
 * GOAL 3, in binary64: next_up gives the next number, with nothing in between.
 */
#include <math.h>
#include <stdint.h>
#if GOAL == 3
#define T double
#define U uint64_t
#define LARGEST 0x1.fffffffffffffp1023
#else
#define T float
#define U uint32_t
#define LARGEST 0x1.fffffep127f
#endif
/* Not used by a sum. */
#define FMA(a, b, c) ((a) * (b) + (c))
#define ROOT(x) (x)
#define SMALL ((T)0)
#define LARGE ((T)0)
#define BY ((T)1)
#define HALF_BY ((T)1)
#include "rounding.h"

T any(void);
#define FINITE(x) ((x) > -(T)INFINITY && (x) < (T)INFINITY)

int main(void) {
    T a = any(), b = any();
    __CPROVER_assume(FINITE(a) && FINITE(b));
#if GOAL == 3
    __CPROVER_assume(a < b);
    __CPROVER_assert(a < next_up(a), "next_up is above");
    __CPROVER_assert(next_up(a) <= b, "nothing is in between");
    __CPROVER_assert(next_down(b) < b && next_down(b) >= a, "next_down is the same the other way");
#else
    T ours, processor;
    __CPROVER_rounding_mode = 0;
    ours = sum_up(a, b);
    __CPROVER_rounding_mode = 2;
    processor = a + b;
#if GOAL == 1
    __CPROVER_assert(ours >= processor, "never below the exact sum");
#else
    __CPROVER_assert(ours == processor, "the next number above it");
#endif
#endif
    return 0;
}
