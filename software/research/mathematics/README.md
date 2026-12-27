# When a statement is not the one that was meant

A proof assistant checks that a proof proves its statement. Whether the statement says what was meant, nobody checks: of
the papers in [mathematics and proofs](../../../documentation/mathematics.md), more are about this than about anything
else. So it was tried here on laws whose answer is known. 27 December 2026, four cores, 26 seconds.

`miswritten.py` takes each of the [92 laws](../../../documentation/domains.md) and changes one place in what it
calculates or requires: a sign, a product that becomes a quotient, an exponent, a factor of two, a comparison, or one name
for another. The proof is then asked for the share of the inputs for which the changed law holds, and that is compared
with the known share. There are 1129 such slips, all of them tried.

| | slips | the units refuse it | another share is proven | nobody notices |
|---|---|---|---|---|
| all laws | 1129 | 7% | 73% | **20%** |
| laws with units | 319 | 20% | 71% | 9% |
| laws that hold for every input | 499 | 2% | 62% | **35%** |
| laws with a border, beyond which they fail | 630 | 10% | 81% | **8%** |

The last two rows are the result. "True for every input" says little about what was written down: a bound with a factor of
two too much is still true. **A law whose border is known is four times harder to get wrong without being noticed.** So a
statement that is to be proven should come with the place where it stops being true, and that place should be worked out
twice, by whoever states it and by the machine. This is planned as (#245).

What this does not show:

- Slips made by a program are not the mistakes that people or language models make. A missing hypothesis or the wrong
  definition is not among them.
- The known share was worked out by hand. Somebody who does not know the answer notices less.
- Some of the slips change nothing, such as another start value for a sum of whole numbers, so 20% is an upper limit.
- One exponent in the wrong place gives a rule the prover cannot settle; what is undecided counts as not noticed.

```bash
cargo build --release -p aporia-cli && python3 research/mathematics/miswritten.py 5000
```
