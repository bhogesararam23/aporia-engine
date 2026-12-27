/* The four rounded operations every verdict rests on, as they are in crates/aporia-kernel/src/up.rs, for any
 * binary floating-point format of IEEE 754. Only basic operations rounded to the nearest number are used.
 *
 * Before including this, define
 *   T          the format
 *   U          an unsigned integer of the same size
 *   FMA(a,b,c) a * b + c, rounded once
 *   ROOT(x)    the square root, rounded once
 *   SMALL      a power of two: below it the error of a product may fall below the smallest number
 *   LARGE      a power of two: a divisor from there on needs no care
 *   BY         an even power of two that brings SMALL well away from the smallest number
 *   HALF_BY    its square root
 *   LARGEST    the largest finite number
 */
#ifndef INFINITE
#define INFINITE(x) ((x) == (T)INFINITY || (x) == -(T)INFINITY)
#endif
#define SIZE(x) ((x) < (T)0 ? -(x) : (x))

#ifndef NEXT_IS_GIVEN
static U raw(T x) { union { T f; U u; } v; v.f = x; return v.u; }
static T from(U u) { union { T f; U u; } v; v.u = u; return v.f; }

/* The smallest number above zero, the next larger number, and the next smaller one. */
static T smallest(void) { return from(1); }
static T next_up(T x) {
    if (x != x || x == (T)INFINITY) return x;
    if (x == 0) return smallest();
    return x > 0 ? from(raw(x) + 1) : from(raw(x) - 1);
}
static T next_down(T x) { return -next_up(-x); }
#endif

/* a + b, rounded up. The error is Knuth's TwoSum. */
static T sum_up(T a, T b) {
    T s = a + b, bb, error;
    if (s != s) return (T)INFINITY;
    if (INFINITE(a) || INFINITE(b)) return s;
    if (INFINITE(s)) return s > 0 ? s : -LARGEST;
    bb = s - a;
    error = (a - (s - bb)) + (b - bb);
    if (error != error) {
        a = a / 2; b = b / 2; s = s / 2;
        bb = s - a;
        error = (a - (s - bb)) + (b - bb);
        return error > 0 ? 2 * next_up(s) : 2 * s;
    }
    return error > 0 ? next_up(s) : s;
}

/* a * b, rounded up. Zero times an unbounded end is zero. */
static T product_up(T a, T b) {
    T p = a * b, error;
    if (a == 0 || b == 0) return (T)0;
    if (INFINITE(a) || INFINITE(b)) return p;
    if (INFINITE(p)) return p > 0 ? p : -LARGEST;
    if (p == 0) return (a > 0) == (b > 0) ? smallest() : (T)0;
    if (SIZE(p) < SMALL) {
        T small = SIZE(a) < SIZE(b) ? a : b, large = SIZE(a) < SIZE(b) ? b : a;
        error = FMA((T)(small * BY), large, (T)-(T)(p * BY));
    } else {
        error = FMA(a, b, -p);
    }
    return error > 0 ? next_up(p) : p;
}

/* a / b, rounded up, for b that is not zero. */
static T quotient_up(T a, T b) {
    T q = a / b, rest;
    if (q != q) return (a > 0) == (b > 0) ? (T)INFINITY : (T)0;
    if (INFINITE(a) || INFINITE(b) || a == 0) return q;
    if (INFINITE(q)) return q > 0 ? q : -LARGEST;
    if (SIZE(a) < SMALL && SIZE(b) < LARGE) { a = a * BY; b = b * BY; }
    rest = FMA(-q, b, a);
    return (b > 0 ? rest > 0 : rest < 0) ? next_up(q) : q;
}

/* The square root of x >= 0, rounded up and rounded down. */
static T root_error(T x, T r) {
    if (x < SMALL) return FMA((T)-(T)(r * HALF_BY), (T)(r * HALF_BY), (T)(x * BY));
    return FMA(-r, r, x);
}
static T root_up(T x) {
    T r = ROOT(x);
    return x == 0 || INFINITE(x) || !(root_error(x, r) > 0) ? r : next_up(r);
}
static T root_down(T x) {
    T r = ROOT(x);
    return x == 0 || INFINITE(x) || !(root_error(x, r) < 0) ? r : next_down(r);
}
