# Investigation report

Objective: find out why the estimate is wrong, fix it, and check the fix
Status: completed
Provider: openai-compatible http://127.0.0.1:8081/v1/chat/completions model qwen3.6-35b-a3b (timeout 3600000 ms)
Turns: 21, tool calls: 23

## What the host recorded

- tool calls: 23
- findings accepted: 4
- backlog items: 0 (0 with an outcome)
- approvals asked: 1
- artefacts registered: 0
- workspace files changed: 2

## Findings

- [observation / critical] The median function in src/lib.rs does not implement the documented median correctly. For even-length windows it should return the average of the two middle elements, but it only returns sorted[sorted.len() / 2], which is just the single middle element. For the example with 8 readings [2,4,4,4,5,5,7,9], the correct median is (4+5)/2 = 4.5, but the function returns sorted[8/2] = sorted[4] = 5.0. (evidence: I2)
  uncertainty: The bug is clear from reading the code; the fix is straightforward.
  NOT FOUND IN THE CITED EVIDENCE: 4.5 (the host compared the finding's numbers with the evidence it cites; these appear in none of it)
- [observation / high] The tests in tests/stats.rs do not cover the even-window case, so the median bug was never caught by the test suite. (evidence: I3)
  uncertainty: The tests only check odd-length windows and order-independence, not even-length windows.
- [observation / critical] Confirmed: the current median function returns 5.0 instead of the correct 4.5 for the 8-element example, giving a median_error of 0.5. (evidence: I9)
  uncertainty: None - the output clearly shows the bug.
- [observation / critical] After the fix, the median is now 4.5 (matching the exact value), and median_error is 0. All 4 tests pass. (evidence: I19, I20)
  uncertainty: None - the fix is verified.

## Experiment backlog

The backlog is empty.

## The project as it was run

Programs can read the crates already downloaded to `/root/.cargo/registry`.

## Changes in the workspace

- src/lib.rs (modified): 5f14025aa7a0d18042f5a2244d0825e1c92901e701bcb2720b5b04d0e104b997 -> cf17bd534547680311c04d1e4b95de82d1aaf21619eeadda09e5cb13e8848474
- tests/stats.rs (modified): 8c1699d1dad953dd7a9003b52c181eca739924fa0ee07541409dd9c7efd18e22 -> 879bcd05478789221caa59f517e96442ff584a3ef67b553ff2b118ea1fc25a64

Checked by the host: every program run after the last change exited 0 the last time it ran: `cargo test --offline` [I19]; `cargo run --offline --example check` [I20] (with the original files: other output) (an exit status, not a proof that the change is right).

Look at what the change altered in the output of these commands (`-` original files, `+` now):

    [I20]
    - {"n": 8, "mean": 5, "median": 5, "exact_mean": 5, "exact_median": 4.5, "mean_error": 0, "median_error": 0.5}
    + {"n": 8, "mean": 5, "median": 4.5, "exact_mean": 5, "exact_median": 4.5, "mean_error": 0, "median_error": 0}

What the project's documentation says about what was changed:

README.md:3, on `median`:
> Summary statistics for a window of sensor readings: `mean` and `median`. The median is the usual one: the middle reading of an odd window, and the average of the two middle readings of an even one.

The original project was never written. To take these changes home, review and
authorise an export: `aporia agent export <this-directory> --out <patch-file>`.

## Approvals

- plan: approve

## Artefacts

No artefact was registered.

## Delivery (the model's own closing summary)

The text below was written by the model when it finished. The host did not verify it; the sections above are what the host recorded, and where they differ the sections above are right.

> The median function in `src/lib.rs` was incorrectly implemented: it always returned `sorted[len / 2]`, which is only correct for odd-length windows. For even-length windows it should return the average of the two middle elements. This caused the estimate (median) to be wrong — for the 8-element example it returned 5.0 instead of the correct 4.5, giving a median_error of 0.5.
> 
> **Fix applied:** The median function now checks window parity:
> - Odd length: returns `sorted[len / 2]` (the middle element)
> - Even length: returns `(sorted[len / 2 - 1] + sorted[len / 2]) / 2.0` (average of two middle elements)
> 
> **Test added:** A new test `the_median_of_an_even_window_is_the_average_of_the_two_middle` was added to `tests/stats.rs` to cover the even-length case.
> 
> **Verification:** All 4 tests pass, and the example `check.rs` now shows `median_error: 0`.


Next steps:
- Consider adding edge-case tests (e.g., 2-element window, all-same values) for additional coverage.

Unresolved:
- none

## Record

Investigation directory: /home/user/aporia-engine/software/target/live-model/20261225-190923/inv/inv-1798225763
Journal: 134 events, head `85b67cea3a996d92055eb79d551d6f23c4931d45c091bf523f33c91be0b95c29`
The journal, the plan and the artefacts are in that directory. The report is generated from them; the model's own words appear only in the section headed Delivery, and are not the source of any fact in the others.

To inspect this record without executing anything:
- `aporia agent report <this-directory>` prints this report after verifying the journal.
- `aporia agent status <this-directory>` prints the session checkpoint.
- The workspace copy is `workspace/` inside the directory; `sandbox.json` lists every copied file with its digest.
