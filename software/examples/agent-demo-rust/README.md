# windowstats

Summary statistics for a window of sensor readings: `mean` and `median`. The median is the usual one: the
middle reading of an odd window, and the average of the two middle readings of an even one.

| file | what it is |
|---|---|
| `src/lib.rs` | the library |
| `tests/stats.rs` | the tests |
| `examples/check.rs` | compares the library's output with the exact values for eight readings, as JSON |
| `Cargo.toml` | no dependencies, so nothing is downloaded |

```sh
cargo test --offline                      # the tests
cargo run --offline --example check       # the comparison, as JSON
```
