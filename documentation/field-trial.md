# The field trial

Can the agent, with a given model, fix a defect in code that nobody here wrote? The field trial answers that for six
defects in published packages, and the model has no part in the grade. The packages, the checks and the script are
in the repository, so you can repeat it with your own model.

## The cases

Each is a real defect that the package's authors fixed in a later release.

| case | package | what a user would report |
|---|---|---|
| `simple-statistics` | simple-statistics 7.9.3, npm | the slope of a regression has the wrong sign when x is a timestamp |
| `humanize-duration` | humanize-duration 3.35.1, npm | 1.13 s cut to two decimals is shown as 1.12 |
| `boltons-isoparse` | boltons 26.1.0, PyPI | a fraction of `.851` seconds is read as 851 microseconds |
| `boltons-xfrange` | boltons 26.1.0, PyPI | a range that counts down is empty |
| `boltons-indexedset` | boltons 26.1.0, PyPI | adding two lists at once fails with an error |
| `bytesize` | bytesize 2.7.1, crates.io | `1.001 KB` is parsed as 1000 bytes |

The model gets the release as published and that report in a sentence. It is not told the cause, the file, or that
a release without the defect exists, and it has no network to find out.

## The grade

A check that the model never sees tries many inputs: 15 for the smallest case, 30,012 for the largest. The grade
compares the inputs that come out wrong with those that came out wrong in the untouched release.

| grade | meaning |
|---|---|
| fixed | every input is right |
| partly fixed | fewer inputs are wrong than before, and none that was right |
| not fixed | the same inputs are wrong |
| broke something | an input that was right is wrong now, whatever else was put right |
| does not run | the project no longer loads, compiles or ends |

A check is only trusted if it can tell the two releases apart. `verify` runs it on both, and a case is refused
unless the check finds the defect in one and nothing wrong in the other. The
[`field-trial` workflow](../.github/workflows/field-trial.yml) does that every week.

## Results

One model so far: Qwen3.6-35B-A3B at 2 bits (UD-Q2_K_XL), thinking turned off, on llama.cpp's server with four processor
cores and a 40,960-token window. December 2026.

| case | grade | wrong before | still wrong | newly wrong | minutes |
|---|---|---|---|---|---|
| `simple-statistics` | **fixed** | 36 of 64 | 0 | 0 | 249 |
| `humanize-duration` | **broke something** | 82 of 15,009 | 0 | 4,965 | 49 |
| `boltons-isoparse` | **broke something** | 9 of 19 | 3 | 3 | 66 |
| `boltons-xfrange` | **fixed** | 49 of 101 | 0 | 0 | 44 |
| `boltons-indexedset` | **fixed** | 8 of 15 | 0 | 0 | 75 |
| `bytesize` | **fixed** | 554 of 30,012 | 0 | 0 | 79 |

Four of six are fixed. In the other two the model reported a success, and every program it ran after its change had
exited 0. That is why there is a grade.

The table has the first run of each case that was not stopped by the host or by hand. `humanize-duration` and
`boltons-isoparse` each had an earlier attempt like that, without a fix, and `aporia` was improved between the runs.
`humanize-duration` was tried twice more afterwards, first with what the change altered shown to the model and then with
what the README says about it, and broke the same inputs both times. `simple-statistics` was interrupted once and went on from its record.
[The agent against a real model](live-model.md) tells the story of each run, and
[the records](evidence/live-model/README.md) can be verified.

## Repeat it

You need Linux or macOS, Python 3.12, Node.js and Rust, and a model behind an address `aporia` can use.

```sh
cd software
cargo build --release -p aporia-cli
python3 scripts/field_trial.py verify
python3 scripts/field_trial.py run boltons-isoparse --provider http://127.0.0.1:8080/v1 --model NAME
```

`run` downloads the package, starts `aporia agent` with `--batch`, and prints the grade and where the record is.
Flags after `--` go to `aporia agent`, for example `-- --context-limit-kb 96` for a model with a small context.
`resume CASE RUN` goes on with a run that was interrupted, by a server that stopped or a reply that took too long.
`table` puts the results of several runs side by side. `grade CASE DIRECTORY` grades any copy of the project, so a
fix made in another way can be graded too.

The packages are fetched once from their registries and refused if their SHA-256 is not the one in
[the catalogue](../software/field-trial/cases.json). The check runs in [`aporia sandbox`](cli.md#aporia-sandbox),
because the code it loads was changed by a model.

## What it does not show

- Six cases are few, and they were chosen: small packages, one defect each, a report that names the function, and a
  check that could be written. Larger projects and vaguer reports are harder.
- "Fixed" means right on every input the check tries. It says nothing about style, or whether the authors would
  accept the change.
- The fixes are public, so a model trained after them could have seen them. For the packages here the oldest is from
  September 2026; compare that with your model's date.
- One run per case is an observation. The rate over the six is a rate for these six.
