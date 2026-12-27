# When a statement is not the one that was meant

A proof assistant checks that a proof proves its statement. Whether the statement says what was meant, nobody checks: of
the papers in [mathematics and proofs](../../../documentation/mathematics.md), more are about this than about anything
else. So it was tried here on laws whose answer is known. 27 December 2026, four cores, two minutes, and six with the last table.

`miswritten.py` takes each of the [104 laws](../../../documentation/domains.md) and changes one place in what it
calculates or requires: a sign, a product that becomes a quotient, an exponent, a factor of two, a comparison, or one name
for another. The proof is then asked for the share of the inputs for which the changed law holds, and that is compared
with the known share. There are 1317 such slips, all of them tried.

| | slips | the units refuse it | another share is proven | nobody notices |
|---|---|---|---|---|
| all laws | 1317 | 6% | 75% | **19%** |
| laws with units | 343 | 21% | 70% | 9% |
| laws that hold for every input | 668 | 2% | 69% | **29%** |
| laws with a border, beyond which they fail | 649 | 10% | 81% | **9%** |

The last two rows are the result. "True for every input" says little about what was written down: a bound with a factor of
two too much is still true. **A law whose border is known is three times harder to get wrong without being noticed.** So a
statement that is to be proven should come with the place where it stops being true, and that place should be worked out
twice, by whoever states it and by the machine. This is planned as (#245).

It was measured twice. The first time, with 92 laws, 35% of the slips passed in laws that hold for every input. Nine of those
laws had a small margin then, because both sides are equal somewhere and the prover could not settle that. Without a margin
such a law is noticed more easily when it is wrong. The second run also found a slip that kept the prover busy for more than
five minutes; that search is limited now.

## With the border shown

`aporia examine` was built from this result (#245). It shows whether the two sides of a rule meet, whether there is room between
them, what the rule does not depend on, and where beyond its range it stops being true. The same 1317 slips were tried again,
and one counts as shown when any of these is different from the original law, which is what a source would say.

| | slips | units or proof | only `aporia examine` | nobody notices |
|---|---|---|---|---|
| all laws | 1317 | 81% | 11% | **9%** |
| laws that hold for every input | 668 | 71% | 21% | **9%** |
| laws with a border | 649 | 91% | 0% | 8% |

Many of the 58 slips that are left in the second row change nothing: `k` in the place of `n` after a loop that ran n times. The
measurement compares by program. A person has to have a source, and to look.

What this does not show:

- Slips made by a program are not the mistakes that people or language models make. A missing hypothesis or the wrong
  definition is not among them.
- The known share was worked out by hand. Somebody who does not know the answer notices less.
- Some of the slips change nothing, such as another start value for a sum of whole numbers, so 19% is an upper limit.
- One exponent in the wrong place gives a rule the prover cannot settle; what is undecided counts as not noticed.

```bash
cargo build --release -p aporia-cli && python3 research/mathematics/miswritten.py 5000
```
