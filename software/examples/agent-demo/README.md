# trapezoid

A small numerical integration package: a trapezoid rule over sampled points, and a convergence sweep that
measures it against an integral known exactly.

| file | what it is |
|---|---|
| `rule.py` | the trapezoidal integration rule, and the helpers that sample a function |
| `params.json` | the parameters the sweep uses |
| `experiment.py` | the convergence sweep: one JSON document of estimates, errors and observed order |
| `tests/test_rule.py` | the tests |
| `baseline.json` | the sweep's output, as last recorded |

A trapezoid rule is second order: halving the step should divide the error by about four, so
`observed_order` should be close to 2.

```sh
python experiment.py            # the sweep, as JSON
python tests/test_rule.py       # the tests
```
