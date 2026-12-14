// An APORIA external program in C++: one line in, one line out.
//
// The Python example proves the protocol is not a Rust API: it writes the wire format from scratch.
// A C++ program is here for properties Python and Rust cannot show, because they come from compiling
// native code:
//
//   1. THE COMPILER IS PART OF THE ARITHMETIC. `a * b - 1.0` is two roundings in the source, and one (a
//      fused multiply-add) in a build that contracts it. The same source, built two ways, answers
//      differently. `kernel` below is chosen so that the two answers differ in sign, which turns a
//      compiler flag into a verdict: build it with -ffp-contract=off and `require y >= 0` holds
//      everywhere; build it with contraction on a machine with FMA and it fails for every e > 2^-40.
//      On AArch64, GCC contracts by default, so the "same" build differs between an x86-64 and an
//      ARM laptop. A native program under test has to be treated as part of the experiment.
//
//   2. A NATIVE PROGRAM CAN DIE BY SIGNAL. `crash` mode raises SIGSEGV at one point, the way an
//      out-of-range index in a solver does. The caller must report "the program stopped answering" and
//      keep what it had, not hang and not lose the run.
//
//   3. THE C LOCALE IS A GLOBAL. A C++ program starts in the "C" locale, but a program that honours the
//      user's locale (setlocale(LC_ALL, ""), which any localised tool does, and so do many libraries it
//      links) then writes `1,25` in a German locale, and a comma is not JSON. This program does what such
//      a tool does and then pins the numeric locale back to "C" before it reads or writes a number.
//      (Compile with -DNO_LOCALE_PIN to see what happens without the pin: the tests do, and require it
//      to break.)
//
// Number encoding is written here and not borrowed: the shortest decimal string that reads back as the
// identical double (the protocol's rule), found by trying 1 to 17 significant digits, and non-finite
// values as strings, because the bare tokens NaN and Infinity are not JSON.
//
// Build (strict arithmetic, what the model's own evaluator does):
//     c++ -O2 -ffp-contract=off -o solver-strict solver.cpp
// Build (the compiler may fuse; add -march=native on x86-64 so FMA is available to it):
//     c++ -O2 -ffp-contract=fast -march=native -o solver-fused solver.cpp
//
// Run through the instrument:
//     aporia run software/examples/cpp-solver/fma.ap --program "./solver-strict"
//
// Modes, by APORIA_PROGRAM_MODE: `answer` (default), `nan` (answers NaN), `crash` (SIGSEGV when x > 4e-9),
// `locale` (answers 1.25, so a locale that writes decimal commas is visible).

#include <clocale>
#include <csignal>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>

// Not inlined and not constant-folded: the arithmetic must reach the code generator as written.
//
// `e` is first quantised to a multiple of 2^-40, so that 1 + e and 1 - e are exact doubles and
// (1 + e)(1 - e) = 1 - e^2 exactly, with e^2 a multiple of 2^-80. Then the two builds differ
// deterministically and by a known amount: strictly, the product rounds to 1 for every e below 7.4e-9
// and the answer is 0; fused, the answer is exactly -e^2. Without the quantisation the rounding of 1 + e
// and 1 - e (about 1e-16) would swamp e^2 and the fused answer's sign would wander (found by running it).
__attribute__((noinline)) static double kernel(double x) {
    const double e = std::ldexp(std::floor(std::ldexp(x, 40)), -40);
    const double a = 1.0 + e;
    const double b = 1.0 - e;
    return a * b - 1.0;  // two roundings strictly; one if the compiler contracts it
}

static std::string encode(double value) {
    if (std::isnan(value)) return "\"NaN\"";
    if (std::isinf(value)) return value > 0 ? "\"Infinity\"" : "\"-Infinity\"";
    char text[64];
    for (int digits = 1; digits <= 17; ++digits) {
        std::snprintf(text, sizeof text, "%.*e", digits - 1, value);
        if (std::strtod(text, nullptr) == value) break;  // the shortest that reads back identically
    }
    return text;  // "%e" output is a valid JSON number: 5e-324 is "5e-324", 1.5 is "1.5e+00"
}

// The request is `{"x":[<number>]}`. A single-input model is all this example needs; a general program
// would read as many numbers as the model declares inputs.
static bool read_x(const std::string& line, double& x) {
    const char* open = std::strchr(line.c_str(), '[');
    if (!open) return false;
    char* end = nullptr;
    x = std::strtod(open + 1, &end);
    return end != open + 1;
}

int main() {
    std::setlocale(LC_ALL, "");  // what a localised program does: take the user's locale
#ifndef NO_LOCALE_PIN  // only the test turns this off, to show what the pin is for
    std::setlocale(LC_NUMERIC, "C");  // property 3: numbers are always "C", before any is read or written
#endif
    const char* mode_env = std::getenv("APORIA_PROGRAM_MODE");
    const std::string mode = mode_env ? mode_env : "answer";
    std::string line;
    char buffer[4096];
    // fgets, not getline: stdout is a pipe and block-buffered, so every answer is flushed explicitly.
    while (std::fgets(buffer, sizeof buffer, stdin)) {
        line = buffer;
        double x;
        if (!read_x(line, x)) {
            std::printf("{\"error\":\"the request has no x\"}\n");
            std::fflush(stdout);
            continue;
        }
        if (mode == "crash" && x > 4e-9) std::raise(SIGSEGV);  // property 2
        // `locale` mode answers 1.25, a value with a decimal point, so a locale that writes commas shows.
        const double y = mode == "nan" ? std::nan("") : mode == "locale" ? 1.25 : kernel(x);
        std::printf("{\"y\":[%s],\"steps\":3}\n", encode(y).c_str());
        std::fflush(stdout);
    }
    return 0;
}
