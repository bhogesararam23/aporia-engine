# A second program that checks the proofs

`aporia_check.py` decides whether a certificate of `aporia prove --certificate FILE` shows what it claims. It is written so
that nobody has to trust `aporia`: another language, its own reading of the model's text, its own arithmetic. It needs
Python 3.9 or newer and nothing else.

```bash
python3 aporia_check.py proof.json model.ap
```

Status `0`: every claim is shown. `1`: at least one is not, or the certificate is about another model. `2`: the files cannot
be read.

## What a certificate holds

One JSON document:

| entry | what it is |
|---|---|
| `schema`, `reading` | `aporia.certificate/1`, and `real`: it is about real numbers |
| `model` | the text of the model, as it was in the file |
| `rules` | one entry for each `require` and `solve`, in the order of the text |

A rule has either `starts` or `induction`.

**`starts`** is one tree for each combination of the inputs that are a list of choices, in the order of the lists. A place in
a tree is a cut, `{"cut": [input, at], "parts": [first, second]}`, or a leaf, `{"holds": true, "by": "bounds"}`. The boxes are
not written down. They follow from the cuts, so there is no way to leave a part of the domain out. For whole numbers the
second part begins one after the cut. `holds` is `true`, `false` or `null`, for a box about which nothing is claimed.

A leaf may carry help, which is checked and not believed:

| entry | what it says | what is checked |
|---|---|---|
| `squares` | the polynomial is `square^2 * rest` | the product, and the sign of `rest` |
| `sums` | it is a sum of `weight * basis' matrix basis` | the sum; that no matrix has a negative eigenvalue; the signs of the weights |
| `variables` | what the variables after the inputs stand for, such as `sqrt` of a polynomial | that the model has them |
| `stretches` | where each stretch of an equation's range ends, and whether its sides are `apart` or have a `slope` | each of them, and that they cover the range |

**`induction`** names the input that counts the rounds of a loop, the number from which the rule holds, and the closed form of
each state that has one. Checked are the start, one round more, and the rule itself.

A polynomial is a list of `[factor, [[variable, power], ...]]`. The factors are fractions, written as text.

## What it does on its own

It looks at a leaf with bounds, then with slopes, and with formulas if the certificate says so. If its bounds are wider than
the prover's it cuts the box again, up to five times. A differential equation is followed again from the start, with 16
coefficients at each step. What it cannot follow is refused and never accepted.

## How it is tested

- `test_checker.py`: `exp` and `ln` against decimal arithmetic with 60 digits, differential equations against their
  solutions, and certificates that are wrong by one number.
- `damage.py FOLDER`: takes certificates that are right and makes each of them claim something false, in eight ways.
- `../scripts/check-proofs.py`: all proofs of the catalogue and the corpus, and then 100 damaged ones. This runs in CI.
- Thirteen mistakes were planted in the checker itself. The tests notice twelve. The last one removes a check of the place
  of a cut, without which nothing false gets through either.

Writing it found a defect before it was finished: a value that was kept from before a loop changed with the loop (#263).
