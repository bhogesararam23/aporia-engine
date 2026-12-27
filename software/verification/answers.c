/* rounding.h in binary64, answering for the test that holds it against the Rust: a line "s A B" asks for the sum
 * of two numbers given by their bits, and p, q, u and d for a product, a quotient, and a root up and down.
 */
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#define T double
#define U uint64_t
#define FMA(a, b, c) fma(a, b, c)
#define ROOT(x) sqrt(x)
#define SMALL 0x1p-900
#define LARGE 0x1p400
#define BY 0x1p600
#define HALF_BY 0x1p300
#define LARGEST 0x1.fffffffffffffp1023
#include "rounding.h"

int main(void) {
    char what;
    uint64_t x, y;
    while (scanf(" %c %" SCNx64 " %" SCNx64, &what, &x, &y) == 3) {
        double a = from(x), b = from(y);
        double r = what == 's' ? sum_up(a, b) : what == 'p' ? product_up(a, b) : what == 'q' ? quotient_up(a, b)
                 : what == 'u' ? root_up(a) : root_down(a);
        printf("%" PRIx64 "\n", raw(r + 0.0));
    }
    return 0;
}
