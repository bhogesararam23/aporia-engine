// Every pair of numbers of a small format: 4.3 thousand million pairs for each of a sum, a product and a
// quotient, and every square root.
//
// The format is bfloat16, with 8 significant digits and the range of binary32. binary16 would not do: its range is
// so narrow that the error of a product has no room below it, which is no trouble in binary64. The text that is
// tried is the same one, rounding.h, so what is shown is that the method is right, special cases included. That it
// is right in binary64 too rests on its steps not depending on the number of digits, and on the constants, which
// against.rs tries at the edges.
//
//   c++ -O3 -march=x86-64-v3 -pthread every_pair.cpp -o every_pair && ./every_pair
//
// With a number N it takes every N-th first number only, which is enough to see that a wrong text is wrong.
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <thread>
#include <vector>

// A number of 16 bits, kept as the binary32 number it is. Every operation is done in binary32, which has more
// than twice the digits and two, and then rounded to 8 digits, a half to the even one.
struct Small {
    float v;
    Small() = default;
    template <class N> Small(N n) : v(rounded(static_cast<float>(n))) {}
    static float rounded(float x) {
        std::uint32_t u;
        std::memcpy(&u, &x, 4);
        u = (u + 0x7fff + (u >> 16 & 1)) & 0xffff0000u;
        std::memcpy(&x, &u, 4);
        return x;
    }
    static Small exactly(float x) { Small s; s.v = x; return s; }
};
#define OP(op) \
    static inline Small operator op(Small a, Small b) { return Small::exactly(Small::rounded(a.v op b.v)); }
OP(+) OP(-) OP(*) OP(/)
#undef OP
#define COMPARE(op) \
    static inline bool operator op(Small a, Small b) { return a.v op b.v; }
COMPARE(<) COMPARE(>) COMPARE(==) COMPARE(!=) COMPARE(>=)
#undef COMPARE
static inline Small operator-(Small a) { return Small::exactly(-a.v); }

#define T Small
#define U std::uint16_t
#define FMA(a, b, c) Small(static_cast<double>((a).v) * (b).v + (c).v)
#define ROOT(x) Small(std::sqrt((x).v))
#define SMALL Small(0x1p-100f)
#define LARGE Small(0x1p40f)
#define BY Small(0x1p60f)
#define HALF_BY Small(0x1p30f)
#define LARGEST Small::exactly(0x1.fep127f)
// The union in the header would see 32 bits, so the two are written here.
#define NEXT_IS_GIVEN
static inline Small next_up(Small x) {
    std::uint32_t u;
    std::memcpy(&u, &x.v, 4);
    u = x.v == 0 ? 0x10000u : x.v > 0 ? u + 0x10000u : u - 0x10000u;
    Small out;
    std::memcpy(&out.v, &u, 4);
    return x.v == INFINITY ? x : out;
}
static inline Small next_down(Small x) { return -next_up(-x); }
static inline Small smallest() { return Small::exactly(0x1p-133f); }
#include "rounding.h"

static Small number(unsigned bits) {
    std::uint32_t u = bits << 16;
    Small s;
    std::memcpy(&s.v, &u, 4);
    return s;
}

// Is r the smallest number that is not below the exact value? `below(v)` says whether v is below it, exactly:
// binary64 holds each of the products, and a difference of two numbers as close as those of a sum.
template <class Below> static bool right(Small r, Below below) {
    bool enough = r.v == INFINITY || !below(static_cast<double>(r.v));
    Small under = r.v == INFINITY ? LARGEST : next_down(r);
    return enough && (r.v == -LARGEST.v || below(static_cast<double>(under.v)));
}

struct Count { unsigned long pairs = 0, sums = 0, products = 0, quotients = 0, roots = 0; };

static void look(unsigned part, unsigned parts, Count &out) {
    Count n;
    for (unsigned i = part; i < 0x10000; i += parts) {
        Small a = number(i);
        if (!std::isfinite(a.v)) continue;
        double x = a.v;
        for (unsigned j = 0; j < 0x10000; j++) {
            Small b = number(j);
            if (!std::isfinite(b.v)) continue;
            double y = b.v;
            n.pairs++;
            double more = std::fabs(x) >= std::fabs(y) ? x : y, less = more == x ? y : x;
            // Next to a - a is the smallest number, whose distance from a has more digits than binary64.
            n.sums += !right(sum_up(a, b), [&](double v) { return x == -y ? v < 0 : v - more < less; });
            n.products += !right(product_up(a, b), [&](double v) { return v < x * y; });
            if (y != 0)
                n.quotients += !right(quotient_up(a, b), [&](double v) { return y > 0 ? v * y < x : v * y > x; });
        }
        if (x >= 0) {
            double up = root_up(a).v, down = root_down(a).v;
            double under = next_down(root_up(a)).v, over = next_up(root_down(a)).v;
            n.roots += up * up < x || (up > 0 && under * under >= x) || down * down > x || over * over <= x;
        }
    }
    out = n;
}

int main(int count, char **words) {
    unsigned parts = std::max(1u, std::thread::hardware_concurrency());
    unsigned stride = count > 1 ? parts * std::atoi(words[1]) : parts;
    std::vector<Count> counts(parts);
    std::vector<std::thread> all;
    for (unsigned p = 0; p < parts; p++) all.emplace_back(look, p, stride, std::ref(counts[p]));
    Count sum;
    for (unsigned p = 0; p < parts; p++) {
        all[p].join();
        sum.pairs += counts[p].pairs;
        sum.sums += counts[p].sums;
        sum.products += counts[p].products;
        sum.quotients += counts[p].quotients;
        sum.roots += counts[p].roots;
    }
    std::printf("%lu pairs of numbers; wrong: %lu sums, %lu products, %lu quotients, %lu roots\n", sum.pairs, sum.sums,
                sum.products, sum.quotients, sum.roots);
    return sum.sums + sum.products + sum.quotients + sum.roots != 0;
}
