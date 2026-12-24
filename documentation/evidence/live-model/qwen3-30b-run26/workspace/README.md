# measurements

A small Node.js pipeline that reads one column of measurements from a CSV file and reports its mean and its
**sample** variance (the unbiased estimator).

| file | what it is |
|---|---|
| `pipeline.js` | reads the column and summarizes it |
| `measurements.csv` | eight measurements |
| `experiment.js` | compares the pipeline's output with the exact values for those measurements |
| `tests/test_pipeline.js` | the tests |
| `baseline.json` | the comparison's output, as last recorded |

```sh
node experiment.js                     # the comparison, as JSON
node --test tests/test_pipeline.js     # the tests
```
