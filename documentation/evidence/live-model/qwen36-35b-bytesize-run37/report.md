# Investigation report

Objective: "1.001 KB".parse::<ByteSize>() gives 1000 bytes and not 1001. Find out why, fix it, and check the fix.
Status: completed
Provider: openai-compatible http://127.0.0.1:8081/v1/chat/completions model qwen3.6-35b-a3b (timeout 3600000 ms)
Turns: 27, tool calls: 27

## What the host recorded

- tool calls: 27
- findings accepted: 2
- backlog items: 0 (0 with an outcome)
- approvals asked: 1
- artefacts registered: 0
- workspace files changed: 6

## Findings

- [interpretation / critical] The bug is in src/parse.rs in the FromStr impl for ByteSize. When parsing a string like "1.001 KB", the code extracts the numeric part "1.001" as an f64, then multiplies by the unit factor (1000 for KB), and casts to u64. The f64 representation of 1.001 is approximately 1.00099999999999988897... Due to floating-point precision loss, 1.001 * 1000.0 = 1000.99999999999988897..., which when cast to u64 truncates to 1000 instead of 1001. The fix should use rounding (e.g., adding 0.5 before truncation, or using .round()) instead of direct cast. (evidence: I2, I3)
  uncertainty: The exact f64 representation of 1.001 should be verified by running a small test, but the logic is clear from the code path.
  NOT FOUND IN THE CITED EVIDENCE: 0.5 (the host compared the finding's numbers with the evidence it cites; these appear in none of it)
- [observation / critical] The fix is verified: `"1.001 KB".parse::<ByteSize>()` now correctly returns 1001 bytes instead of 1000. The change was a single-line edit in src/parse.rs line 32: `(v * u) as u64` → `(v * u).round() as u64`. All 39 existing tests pass, all 5 doc tests pass, and the verification example confirmed correct rounding behavior for fractional byte sizes. (evidence: I8, I12, I13, I15, I20, I23, I24)
  uncertainty: None - the fix is confirmed working.

## Experiment backlog

The backlog is empty.

## The project as it was run

Programs can read the crates already downloaded to `/root/.cargo/registry`.

## Changes in the workspace

- src/parse.rs (modified): 7207518de94d0e8fa33dcbe4858e31dd2648a16962c851c1fd1e3e5222361767 -> e5edfb9a9f7ae875e568910ef0773933277fdb6b6a519a98083c3451f85122a5
- src/parse.rs (modified): e5edfb9a9f7ae875e568910ef0773933277fdb6b6a519a98083c3451f85122a5 -> bdc6627ab001d29062ff2f30fb57aba4e6667682b2649b3ee6c309835babc702
- examples/verify_fix.rs (created): absent -> 4d030507e7dc3012f69934a71b99a856877b6086223416333844191d86900d33
- Cargo.toml (modified): 3dac20bd7cf835248a7501a67ec11b2dfdb2bf961baa65b76301cce1ab35da54 -> 3cf151bd1dedf77fd0e53db4f7199b3628515a06bec76af9559ccf48a7f7253e
- examples/verify_fix.rs (deleted): 4d030507e7dc3012f69934a71b99a856877b6086223416333844191d86900d33 -> absent
- Cargo.toml (modified): 3cf151bd1dedf77fd0e53db4f7199b3628515a06bec76af9559ccf48a7f7253e -> 3dac20bd7cf835248a7501a67ec11b2dfdb2bf961baa65b76301cce1ab35da54

Checked by the host: every program run after the last change exited 0 the last time it ran: `cargo test` [I24] (an exit status, not a proof that the change is right).

The original project was never written. To take these changes home, review and
authorise an export: `aporia agent export <this-directory> --out <patch-file>`.

## Approvals

- plan: approve

## Artefacts

No artefact was registered.

## Delivery (the model's own closing summary)

The text below was written by the model when it finished. The host did not verify it; the sections above are what the host recorded, and where they differ the sections above are right.

> Fixed the parsing bug in `bytesize` where `"1.001 KB".parse::<ByteSize>()` returned 1000 bytes instead of 1001.
> 
> **Root cause:** In `src/parse.rs`, when parsing fractional byte sizes (e.g., `"1.001 KB"`), the code parsed the numeric part as an `f64`, multiplied by the unit factor (1000 for KB), and cast directly to `u64`. The f64 representation of `1.001` is approximately `1.00099999999999988897...`, so `1.001 * 1000.0 = 1000.99999999999988897...`, which truncates to `1000` when cast to `u64`.
> 
> **Fix:** Changed line 32 of `src/parse.rs` from `(v * u) as u64` to `(v * u).round() as u64`, so the f64 result is rounded to the nearest integer before truncation.
> 
> **Verification:** All 39 unit tests and 5 doc tests pass. A verification example confirmed `"1.001 KB"` → 1001 bytes, `"1.0005 KB"` → 1001 bytes, and `"1.0004 KB"` → 1000 bytes (correct rounding behavior).


Next steps:
- No further steps needed - the fix is complete and verified.

Unresolved:
- none

## Record

Investigation directory: /home/user/aporia-engine/software/target/field-trial/runs/bytesize-20261225-152648/investigations/inv-1798212414
Journal: 154 events, head `0c7829e5675bbb291f39ba0ea9833e03b0556827f2109edbc5bacecaf5bb1081`
The journal, the plan and the artefacts are in that directory. The report is generated from them; the model's own words appear only in the section headed Delivery, and are not the source of any fact in the others.

To inspect this record without executing anything:
- `aporia agent report <this-directory>` prints this report after verifying the journal.
- `aporia agent status <this-directory>` prints the session checkpoint.
- The workspace copy is `workspace/` inside the directory; `sandbox.json` lists every copied file with its digest.
