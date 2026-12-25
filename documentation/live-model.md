# The agent against a real model (issue #87)

Everything else about the provider is tested against a scripted transcript or a local mock, and a scripted
transcript cannot misbehave the way a model does. This page records the first runs against a **real model
server**, what they showed, what was fixed because of it, and what is still not shown.

## Setup

- **Server:** `llama-cpp-python` 0.3.38 (`llama_cpp.server`, OpenAI-compatible, `chatml-function-calling`),
  CPU only, 4 cores, run locally at `http://127.0.0.1:8081/v1`.
- **Model:** Qwen3-4B-Instruct-2507, Q4_K_M GGUF (Apache-2.0), about 2.5 GB.
- **Project:** the committed Python demonstration (`software/examples/agent-demo`), with
  `--allow-exec python3 --allow-write --batch` and tight budgets.
- **Why not a hosted endpoint:** the session's credential covers only `huggingface.co`; the inference
  router (`router.huggingface.co`) answered a chat completion with 401, so a hosted run was not possible
  here (issue #87 records the same). A local server is what the issue named as acceptable.
- **Reproducing it:** `software/scripts/live-model.sh ENDPOINT MODEL [PROJECT]` drives a demonstration with
  any OpenAI-compatible endpoint (a key goes by environment-variable name and is never written) and
  `scripts/live_summary.py RECORD` summarises the record.

## What the runs showed

Eight runs, each started from what the previous one taught. "Run 6" is committed as evidence
(`documentation/evidence/live-model/qwen3-4b-run6/`; it verifies with `aporia agent report`).

| run | what happened | what it led to |
|---|---|---|
| 1 | The first model turn was a valid tool call. The **second request was refused with HTTP 422**: an assistant message that only calls tools was sent with `content: null`, which the OpenAI specification allows and a strict server rejects. | **#128, fixed**: an empty string is sent; a wire-contract test asserts every message carries a string content. No mock could have shown it. |
| 2 | The model re-read `examples/agent-demo/rule.py` (the project's path as typed on the command line, put in front of the file name) **16 times**, every one failing, then **recorded two findings describing the file's contents without ever having read it**. | The objective prompt no longer hands the model the host's project path (it prefixed it; the path is also the user's own); a failed read says paths are relative to the workspace and names the file that was probably meant. |
| 3–4 | It now read the right files, then **paged past the end** of each with ever larger line numbers, to the end of its budget. The exact-repeat guard never fired because the line range changed each time. | A not-found path is counted per path (the third attempt is refused, success clears the count, a resume rebuilds it); reading past the end of a file is an empty page that says where the file ends, not an error. |
| 5 | Zero failed calls, zero invented findings, still no plan: it kept paging through an "end of file" answer and **ignored two progress notices**. | After six consecutive turns of one tool the host adds a notice; after eight it **withholds that tool** from the next request until the model makes a different call. |
| 6 | The model **attempted a plan** for the first time (the withheld tool forced a different move), 2 attempts, both refused: it sent `text` where a gap takes `title`, `why` and `condition`. It recorded two findings, and the first one is **right**: it names the demonstration's planted defect (the README it had read says the rule "adds a closing segment of `-0.5`" that sends the estimate to `-1/6`), including the number, which is in the evidence it cited. (Only "per step" is the model's own gloss.) | An unknown-field error now **lists the fields the object takes**, so a model can correct itself. |
| 7, 8 | 5 and 6 plan attempts, all refused on schema; the **local server then closed the connection** (a crash in the server, not the agent, which reported "the provider did not answer"). | `--context-limit-kb`, because a 16 000-token local window is smaller than the agent's default conversation (about 64 000 tokens). |

### Runs 9 to 11: a larger model, at the size this machine allows

The session that ran these has a 14.3 GB memory limit shared by everything in it. Qwen3-30B-A3B-Instruct-2507
(a mixture of experts with 3 billion active parameters, so about the speed of the 4B on four cores) fits only
as its smallest dynamic quantisation, **UD-IQ1_M, 9.7 GB, about 1.6 bits per weight**: the 2-bit file (10.8
GB) plus the server's working memory was killed by the kernel at the first long prompt, with the context
cut to 8 192 and then 6 144 tokens. At 1.6 bits the model is a degraded version of itself, so none of what
follows says how Qwen3-30B behaves.

*A correction (after run 20).* The limit was not the model's size. `llama_cpp.server` defaults `logits_all` to
true and keeps a row of 151 936 logits for every position of the context: about 10 GB at 16 384 tokens, filling as
the conversation grows, which is why these runs died part-way and not at the start. With `--logits_all false` the
2-bit 30B holds a 16 384-token context in 1.7 GB of anonymous memory on the same machine. Runs 9 to 11, 17 and 18
ended on a server default that nobody had looked at, and the paragraph above, which blames the machine, was
written without checking what the memory was. Start the server with that flag.

| run | what happened |
|---|---|
| 9 | The server was killed by the memory limit on the first long prompt (a tool run concurrently with it had pushed it over). Two runs before it, at 2-bit, died the same way. |
| 10 | It read the six project files, then **attempted `propose_plan` earlier than the 4B ever did**, and was refused: it wrote `description` for a gap, which takes `title`, `why` and `condition`. The refusal lists the fields (run 6's fix), but the server was killed (memory) before the model answered. |
| 11 | Same shape: a first `propose_plan` refused on `description`, a `list_files` with an empty path (refused, and said so), six file reads, one `propose_experiment` accepted into the backlog, then the server was killed again at about 4 400 tokens of context. |

What these add: the host's defences held (no repeated path, no endless paging, the schema error listed the
allowed fields); the larger model got to a plan attempt and an experiment proposal in fewer turns; and the
same schema mistake as the 4B (a field it expects to exist) appeared, in the same place, which makes it a
property of the schema and not of one model: `propose_plan`'s argument schema said only that a gap, a task
and the scope were objects, with no field names, so nothing in the request told a model (or a server that
builds a grammar from the schema) which fields exist. The schema now spells every field out (the change
after run 11; not yet run against a model, so its effect is unmeasured). What they do not add: **no plan was approved**, so
nothing ran, and the cause of ending is the machine, not the model. #87 stays open.

### Runs 12 to 15: a plan deadline, and the first plan that was approved

Back on the 4B (it fits the machine), after the plan schema was spelled out.

| run | what happened | what it led to |
|---|---|---|
| 12 | The new schema changed nothing for this model: it never reached `propose_plan`. It alternated `read_file_range` and `search_text` for the whole budget, which the repeated-tool notice cannot see (it needs one tool six times in a row). | **A plan deadline.** After a third of the turn budget (six at least) with no plan attempted, every tool except `propose_plan`, `revise_plan`, `record_finding`, `propose_experiment` and `finish` is left out of the request, once told why; an attempt, even a refused one, gives the tools back. A pure function of the conversation, so a resume agrees. |
| 13 | The notice came, and the model went on with `read_results` and `compare_results`: the first version listed the tools to withhold and missed those two. | The deadline became an allowlist of what stays offered. |
| 14 | The planning request crashed the server: **llama.cpp compiles a tool's schema into a grammar and expands `maxLength: 4096` into nested repetition past its recursion limit, and aborts.** The detailed plan schema from run 10 onward carried those bounds. This was a regression caused by the schema change, found only because the deadline left `propose_plan` as almost the only tool. | The plan schema has no `maxLength` or `maxItems` any more (the parsers still enforce every bound), with a test that keeps it so. |
| 15 | **The first plan any run got approved.** After 10 tool turns the deadline left the plan's own tools; the model proposed 3 gaps and 5 tasks that name the planted defect (`rule.py` closes the loop on the last step, evidence cited), the plan was approved (`--batch`), it recorded three findings (two flagged: `-0.5` and `-1` are in the README, which those findings do not cite), **ran `python3 experiment.py` inside the sandbox (exit 0)**, wrote `rule.py`, ran the experiment again (a traceback), looked for results that did not exist, and finished. Committed as `evidence/live-model/qwen3-4b-run15/`; it verifies with `aporia agent report`. | |

Runs 16 to 18, the same server and model:
- **Run 16** (the Python demonstration again) is **byte-identical to run 15**, down to the hash of the file the
  model wrote: at temperature 0 the same prompt gives the same trajectory, so a rerun is not a second sample.
  It is not counted as evidence of anything but determinism. (The host's prompt had not changed between them.)
- **Run 17** (Node.js) and **run 18** (Rust) are the first runs of those demonstrations under a live model.
  Both **reached an approved plan** through the deadline (the Node.js plan targets the `n - 1` divisor in
  `pipeline.js`; the Rust plan the `median` of an even window), recorded findings (the Node.js one with a
  number the quantity check flagged), and ran a program (Node.js: one command, refused as its declared
  artefact was never produced). **Both then ended on the server's 8 192-token window**, not on the model:
  `--context-limit-kb 16` bounds the conversation but the system prompt and tool definitions are several
  thousand tokens of their own, and the server answered 400. At 16 384 tokens the same server was
  OOM-killed on the first long prompt (11.5 GB of anonymous memory with the context at 16 384: the server
  keeps logits for every position), which `--logits_all false` turns off (see the correction under runs 9 to 11); this machine could have served both. Neither run is a
  fix; both records are committed and verify (`evidence/live-model/qwen3-4b-node-run17`, `-rust-run18`).
- What the runs added to the host: a refused read of `experiment.py.output` now says that a command's output
  is in that `run_command` call's own result and is not saved as a file (the model asked for it as if it
  were, in every run), and an error answer that says the request overflowed the window now names
  `--context-limit-kb` and the part of the request it does not bound.

What run 15 is, exactly: a real model driving the whole chain (inspect, plan, approval, a program run in the
view, a change to the workspace, a re-run, a closing summary) with the host's checks in place. What it is not:
**a verified fix.** The model replaced the 33-line `rule.py` with a 5-line function of a different shape
(`integrate(samples)`), the experiment then failed, and it finished without reading its own change back or
getting the experiment to pass. The issue's acceptance (a demonstration driven to a *verified fix*) is still
not met by this run; what changed is that the remaining distance is the model's competence on the
task and not the harness's ability to get it that far.

### Runs 21 to 24: a stronger model, on llama.cpp's own server

| | |
|---|---|
| model | Qwen3-30B-A3B-Instruct-2507, UD-IQ2_M (10.8 GB, about 2 bits per weight), Apache-2.0 |
| server | run 21: `llama_cpp.server --logits_all false`. Runs 22 to 25: `llama-server --jinja --temp 0 -np 1 -c 18432` to `24576`, built from the llama.cpp source in the same package, which uses the model's own tool-call template |
| machine | the same 4 CPU cores and 14.3 GB; about 25 prompt tokens and 2 to 6 generated tokens a second |

| run | what happened | what it led to |
|---|---|---|
| 21 | Every reply was the text `functions.list_files:` and no tool call, 24 times. The server's generic chat format lets the model choose "message" and then constrains the message to a function name. Not the model. | Six replies in a row without a call now end the session, quoting the reply and naming the server's chat format. Moved to llama.cpp's own server. |
| 22 | The model read five files in its first turn, where the 4B paged past the end of one for ten, and its **first `propose_plan` was accepted**: valid citations, and a task that says to stop at the second-to-last sample and drop the modulo. It measured the defect. It then recorded the same finding five times, because the host flagged `-0.4998` and `-0.5` as absent from evidence that says `-0.4998372395833333` and asked for a corrected finding each time. The process was **killed there and resumed from its journal** with the host fixed; the next finding was accepted and the model went on to **the right fix, two lines, with `edit_file`**, and ran the experiment again: the error falls fourfold per refinement (0.0104, 0.0026, 0.00065, 0.00016). It also added a test, never ran it, and closed. The test raises a `NameError`. | The quantity check accepts a rounded reading and speaks once per quantity. A changed test that nothing ran is its own verdict, `TEST NOT RUN`. Committed as `evidence/live-model/qwen3-30b-run22`. |
| 23 | A fresh start. The same right fix, byte for byte, and no finding loop. After it, one reply exceeded the 25-minute limit (the server had slowed to under one token a second as the context grew) and the session was sealed as `failed`. The sealed record was **reopened and resumed**. The model then called `finish` with a changed test it had never run, and **was refused with the reason; it ran the test, saw it fail** (it demanded 1e-6 where second order gives 1.6e-4), put the test back, and ran the project's own suite, which **also failed: the demonstration had shipped with a broken test** since it was written. It ran out of turns there. | A record the provider failed can be resumed. The demonstration's test is fixed and each demonstration's suite is run here (#134). Committed as `evidence/live-model/qwen3-30b-run23`. |
| 24 | A fresh start on the corrected demonstration, 49 turns. The plan was accepted on the first attempt, the fix is right (an `if`/`else` around the last sample, clumsier than before), and the sweep showed it. It sent the same uncited experiment result six times. `finish` was **refused over the unrun test; it ran the test, saw it fail** (it demanded 1e-3 where the right answer is 2.6e-3 away), put it back, called `finish` again and was told to run something after that change. The next request was 18,489 tokens against a server started with 18,432. Not resumed: see below. | A refused result now says where the id goes and names the last runs. Committed as `evidence/live-model/qwen3-30b-run24`. |

**What runs 1 to 24 could not show.** The demonstration's `README.md` had a section called "The defect" that
said which line was wrong and what to change, `rule.py`'s docstring said the rule was wrong, and
`baseline.json` said why. The model read all three before it did anything. So runs 22 to 24 show a live model
**carrying out and measuring a fix it had been told**, and the host holding it to its tests. They do not show it
finding a defect. The Node.js and Rust projects had the same flaw, and also contained the scripted transcript
with the whole solution. Two more errors were in the Python project: the README's "correct" errors were wrong
(0.0083 and 0.0005; they are 0.0026 and 0.00016), and `observed_order` held the ratio of two errors and not the
order, which is why run 24 reports "order 4" for a second-order rule. The projects now read as ordinary ones,
the answers are in `software/examples/README.md`, and a test keeps them out. **Run 25 is the first blind run.**

### Run 25: a defect found, fixed and measured, blind

Same model, server and machine, with nothing in the project that says what is wrong; the objective says only that
the estimate is wrong. 85 minutes, 37 turns, 37 tool calls, none refused, no interruption, no resume.

1. It read every file, and at first concluded that the rule "is mathematically correct". (In runs 22 to 24, with
   the answer in the README, it never said that.) From `baseline.json` it saw that the estimates cannot be right.
2. Its first plan was accepted. The gaps are questions: is the sampler correct, the formula, the exact integral?
3. It **ran** the sampler alone and the exact integral alone, and both were right; then the sweep, which
   reproduced the bad numbers. That left the loop, and it withdrew its first conclusion: `(index + 1) %
   len(samples)` "causes the last point to wrap around to the first point, creating a closed loop that includes
   an invalid segment from (1.0, 1.0) back to (0.0, 0.0)".
4. It made the two-line fix with `edit_file`, ran the sweep again, and closed on the measurement.

**Checked separately, by hand and not by the model:** the error falls 0.0104, 0.0026, 0.00065, 0.00016 and the
observed order is 2.000 at each step; the project's tests pass; and the fixed rule is right for a sine, an
exponential, a line and an uneven grid, which the project does not try. Committed with its workspace as
`evidence/live-model/qwen3-30b-run25`.

**What it did not do.** It neither ran the project's tests nor added one (its summary lists both as next steps),
so the gap that let the defect through is still open. The host's verdict says what was run and claims no more.

### Run 26: the Node.js project, blind, in a terminal

Same model, server and machine, the first live run of the Node.js demonstration with nothing that says what is
wrong. It was also the first through the session a person uses: started in a pseudo-terminal, it asked for one
approval, which a script answered with `y`, and otherwise ran by itself. 40 turns, 40 tool calls, 35 minutes.

1. It read every file, worked out 32/7 from the data, and named the cause: the sum of squares is divided by `n`
   and not by `n - 1`. This is an easier defect than run 25's: the README says "sample variance" and the
   comparison states the exact value.
2. At turn 9 the machine ran out of memory (a build was running beside the model) and the server was killed. The
   session ended as failed and named the command to go on with; `aporia agent resume` went on, with the approval
   still in force.
3. It made the one-line fix with `edit_file` and ran the comparison: 4.571428571428571, error 0.
4. It tried to finish after a later edit with nothing run since. The host refused, and it ran the project's tests.

**Checked separately, by hand and not by the model:** the fixed variance is right on three other data sets, the
project's tests pass, and the exported patch applies.

**What it did wrong.** It "updated" `baseline.json`, a recorded output, by typing the new variance into it. The
file's `variance_error` still says -0.571, so it is now something the program never printed. The host did not
notice, the diff shows it, and [#139](https://github.com/bhogesararam23/aporia-engine/issues/139) is open for it. Committed with its workspace as
`evidence/live-model/qwen3-30b-run26`.

### Runs 27 to 29: a published package, not fixed, and what the host got wrong

The first runs on a project that nobody here wrote: `simple-statistics` 7.9.3 as npm serves it (ISC licence, 1.9 MB
with its built files, no tests in the package, nothing installed), unmodified. It has a real defect, which upstream
fixed later by centring the values: `linearRegression` loses its precision when the x values are large. Measured here
before the runs, on points a minute apart whose slope is 0.00833:

| first x | slope that 7.9.3 returns |
|---|---|
| 0 | 0.008333 |
| 1.7e9 (seconds) | 0.008210 |
| 1.7e12 (milliseconds) | **-0.00000072** |

The model was told the symptom and not the cause: "linearRegression returns a slope with the wrong sign when the x
values are timestamps in milliseconds. Find out why, fix it, and check the fix." Same model, server and machine as run 26.

**None of the three runs fixed it, and in each the host was part of the reason.**

- **Run 27: 26 turns, no plan.** The model read `src/linear_regression.js` and then searched for text in it. The tool
  took only directories, and answered that the file "is not a directory". The host counted that as "does not exist" and
  refused to let the model read the file again ([#147](https://github.com/bhogesararam23/aporia-engine/issues/147)).
  The run was stopped there. It had also been interrupted once, at turn 12, by a build on the same machine that took
  the server's memory.
- **Run 28: 27 turns, four findings, two of them false.** The plan was sensible: reproduce, explain, then "use centered
  x values". But its scope named no program, so the model was never offered `run_command`. It wrote two test scripts,
  ran neither, and recorded as an observation that they show the function "returns a positive slope for data with a
  positive trend ... which is correct". The evidence it cited was the call that wrote the script. The host accepted
  that and let it mark both experiments completed ([#148](https://github.com/bhogesararam23/aporia-engine/issues/148)).
  The run was stopped there.
- **Run 29: 31 turns, 3 hours 24 minutes with the pauses for fixes, no change to the package.** It used the fixes
  for the first two. This time the model asked for `node`, was given it, and ran its script seven times. The script
  never got as far as calling the function: it imported `../src/...` from the root, then used `require` in an ES
  module, then took the module for the function. It never came back to "use centered x values".
  It recorded no findings, and the host's last word on it is "FAILING". What stopped the session on the way:
  - its request outgrew the server's window by 237 tokens, and that ended the session. A third of the request was the
    arguments of old calls, which the host did not count ([#149](https://github.com/bhogesararam23/aporia-engine/issues/149));
  - one reply ran on for 31 minutes until the window was full, and was cut off inside a string. The host sent the broken
    call back with every later request, and the server refused them all, so the session could not even be resumed
    ([#150](https://github.com/bhogesararam23/aporia-engine/issues/150));
  - the server was once killed at this machine's memory limit.

  The same record was resumed after each fix and went on. It was stopped by hand during a second reply without an end,
  which nothing limited then ([#151](https://github.com/bhogesararam23/aporia-engine/issues/151)). Replies are now read
  while they are written, and the first of the two would be stopped after 6.4 of its 11.8 KB.

Everything named here is fixed, with tests. The records of runs 28 and 29 are kept as
`evidence/live-model/qwen3-30b-run28` and `-run29`, with the scripts the model wrote and without the copy of the package.
Run 28 is the clearest example so far of an accepted finding that is false.

**What it says about the model:** this 30B model at 2 bits could name the right remedy in its plan and could not write a
working import in seven tries. On the demonstrations (runs 25 and 26) a program to run was already there.

### Runs 30 to 37: the field trial, graded by a check the model never sees

Defects in published packages, a report in one sentence, and a grade that compares thousands of inputs with the
untouched release: [the field trial](field-trial.md) describes the method. The model is Qwen3.6-35B-A3B at 2 bits
(UD-Q2_K_XL), with its thinking turned off, on llama.cpp's server with a 40,960-token window and four processor cores.
It wrote 2.5 to 6 tokens a second. Nothing was said to it after the first message.

| run | case | grade | wrong before | still wrong | newly wrong | turns | minutes |
|---|---|---|---|---|---|---|---|
| 30 | `humanize-duration` | stopped by hand at turn 6 | 82 of 15,009 | | | 6 | |
| 31 | `boltons-isoparse` | not fixed, ended by a time limit | 9 of 19 | 9 | 0 | 6 | 40 |
| 32 | `boltons-isoparse`, again | **broke something** | 9 of 19 | 3 | 3 | 26 | 66 |
| 33 | `boltons-indexedset` | **fixed** | 8 of 15 | 0 | 0 | 31 | 75 |
| 34 | `boltons-xfrange` | **fixed** | 49 of 101 | 0 | 0 | 20 | 44 |
| 35 | `humanize-duration`, again | **broke something** | 82 of 15,009 | 0 | 4,965 | 21 | 49 |
| 36 | `simple-statistics` | **fixed** | 36 of 64 | 0 | 0 | 40 | 249 |
| 37 | `bytesize` | **fixed** | 554 of 30,012 | 0 | 0 | 27 | 79 |

**The four fixes are the first in code that nobody here wrote.** Three are one line each. In `IndexedSet.update` the model
turned `chain(others)` into `chain(*others)`; its first explanation was wrong, and it found the right one by running
the call. In `xfrange` it made the loop's condition depend on the sign of the step.
The third is the package that runs 27 to 29 could not fix. The model reproduced the wrong sign, saw that two sums near
2.49e26 are subtracted and nearly nothing is left, and rewrote the function to work with distances from the mean, which
is also what the package's authors did.
The fourth is the first fix in Rust: in `bytesize`, `1.001 * 1000.0` is 1000.99… and was cut to 1000, and the model
rounds it instead. It tested that with an example program, and put the project back as it was apart from the one line.

**The two breakages were reported as successes, by the model and by every sign the host had.** Every program that ran
after the change exited 0, and both sessions ended as completed.

- **Run 32** scales the fraction of a second to microseconds, and strips its leading zeros first: `.05` seconds becomes
  500,000 microseconds. The finding says that the fix "correctly handles all fractional second lengths". Every
  fraction that it ran after the change begins with another digit, or is `.0`. Before the change it had written a
  command with `.000001` and `.010000` in it. That reply then fell into a loop of four values, the host cut it off,
  and the model did not come back to those inputs.
- **Run 35** put right 1.13 seconds, which was cut to 1.12, by turning `Math.floor` into `Math.round`. The package's
  README says "This does not round any numbers". 82 inputs became right and 4,965 wrong. The model printed one of them,
  `1.1 seconds` for 1,099 ms, and called it correct. It had nothing to compare the value with.

The second is something a host can help with: it has the original files. Since then it runs a command on those too
after a change, and shows what differs ([#162](https://github.com/bhogesararam23/aporia-engine/issues/162)). It would
not have helped in run 32, where no input that went wrong was run after the change.

**Not every attempt is the model's alone.** The host changed between runs 30 and 36, because the first runs showed what
was wrong with it:

- run 30 was stopped because a file of 47 KB was read in small pieces from its beginning again and again
  ([#158](https://github.com/bhogesararam23/aporia-engine/issues/158));
- in run 31 a reply repeated itself for 25 minutes until the time limit, and nothing of it was in the record
  ([#160](https://github.com/bhogesararam23/aporia-engine/issues/160),
  [#161](https://github.com/bhogesararam23/aporia-engine/issues/161)). Such a reply is now recognised and cut off;
  that happened twice in run 32, both times rightly, and the run went on;
- run 36 took over four hours. It was stopped by hand once, after an hour and a quarter, because other work on the same
  machine had slowed the server until a reply would not have come before its time limit, and was resumed with a longer
  one. The server also read long parts of the conversation again and again
  ([#163](https://github.com/bhogesararam23/aporia-engine/issues/163));
- run 36 ended as "budget exhausted" and its report says "NOT RUN". The model had tested its fix and then deleted its test
  scripts, the host took that for an untested change and refused to close, and the time ran out
  ([#164](https://github.com/bhogesararam23/aporia-engine/issues/164)). The same refusal cost run 32 two turns.

**The same idea was right once and wrong once.** In run 37 rounding was the fix. In run 35 it was the defect, because
that package promises not to round. The code does not say which it is; the README does, and the model had not read it.

Runs 31 to 37 are kept as records, `evidence/live-model/qwen36-35b-*`, each with its `result.json`.

### Run 38: the comparison was shown, and it did not help

Run 35 again, `humanize-duration` with the same model and the same sentence, on a host that runs each command on the
original files too and shows what differs ([#162](https://github.com/bhogesararam23/aporia-engine/issues/162)). Grade:
**broke something**, the same 4,965 inputs, 26 turns, 58 minutes.

The model took the same way to the same edit. Then it tried twelve inputs, and the host answered:

```
with the original files: the output differs (`-` original, `+` now); make sure that you want every difference
- 1.12 seconds
+ 1.13 seconds
- 0.99 seconds
+ 1 second
```

The second pair is the defect it had just made. It saw it, wrote about it, and explained it: "999ms ... now correctly rounds
to "1 second" instead of "0.99 seconds" ... rounding is the expected operation when limiting decimal places".

One thing changed. In run 35 the model said that other cases "remain correct". Now its closing words list as
unresolved "whether the old truncation behavior was intentional". That is true, and it is a question the README of the
package answers in the section on that very option: "This does not round any numbers." The model did not open it in
either run.

**What follows from it:**

- Seeing a difference does not say which side of it is right. The project's own text does, and nobody showed it to the
  model ([#166](https://github.com/bhogesararam23/aporia-engine/issues/166)).
- The person who decides did not see it either: the report said "other output" and not which. It lists the lines now
  ([#167](https://github.com/bhogesararam23/aporia-engine/issues/167)).

One run is an observation. It is enough to say that the comparison is no safeguard by itself.

### Run 39: the README was quoted, and the model disagreed with it

The same case a third time, on a host that answers an edit with what the project's documentation says about the changed
names ([#166](https://github.com/bhogesararam23/aporia-engine/issues/166)). Grade: **broke something**, the same 4,965
inputs, 26 turns, 62 minutes.

The passage arrived where it should. The answer to the edit began with

```
README.md:210, on `maxDecimalPoints`:
> Integer that defines the maximum number of decimal points to show, if relevant. ...
> This does not round any numbers. See the `round` option.
```

and with the words that a change that goes against it is not a fix. The model's next finding quotes the sentence and
overrules it: "Using Math.round is the correct behavior for limiting decimal places". It names as its uncertainty that the
sentence "may indicate the original author intended truncation". It then tried four durations with two decimals, and
none of the four is one that rounding gets wrong. In run 38 one was.

**What changed over the three runs is the report, and not the change:**

| Run | The model was shown | What it left as unresolved |
|---|---|---|
| 35 | neither | only that the test suite was not run |
| 38 | the output it altered | that, and "whether the old truncation behavior was intentional" |
| 39 | that, and the README | the README "conflicts with the fix using Math.round" |

A person who reads the third report finds the conflict in it twice, once in the host's words and once in the model's.
A person who reads only "completed" does not.

This was the case that #162 and #166 were written for, so it had stopped being a test of the model, and it will not
be run again to try one more hint. What it leaves is a limit: **this model at 2 bits settles on a fix before it looks, and
evidence against the fix does not move it.** One model and one case; another may well read the sentence and stop.

### Run 40: the Rust demonstration, blind

`examples/agent-demo-rust` with the same model, server and machine as runs 31 to 39, and the objective of runs 25 and 26:
"find out why the estimate is wrong, fix it, and check the fix". 21 turns, 23 tool calls, none refused, 21 minutes. It is
the first run of this project that was blind, and the first that got as far as a change.

1. It read the library, the tests and the example, and said what is wrong before it ran anything: for an even window
   `median` returns the upper of the two middle readings. It also saw that no test covers that.
2. It ran the example first, and the output confirmed it: 5 where 4.5 is exact.
3. It changed `median`, and the answer to the edit quoted the README, which it had not opened: "the average of the two
   middle readings of an even one". This time the documentation and the change agree.
4. It added a test for an even window, ran the tests and the example, and closed on `median_error` 0.

**Checked separately, and not by the model:** the exported patch applies, and the new `median` agrees with a definition that
counts and does not sort, on 20,000 random windows of 1 to 40 readings.

It is an easy defect. A comment in the library says what a median is, and the example prints the exact value beside the
wrong one. What the run adds is that the way through a Rust project works from beginning to end.

**What it showed about the host.** After the fix the model ran two commands. The host compared the example with the original files
and said nothing about `cargo test`. Rust prints its tests as they end, in another order each time, and the host took that for
random output ([#169](https://github.com/bhogesararam23/aporia-engine/issues/169)). The test written for it then showed worse:
with short lines the host said "the same output" when the values in them had changed. Both are fixed.

## What this establishes, and what it does not

**Established:**
- **The agent, with a model that runs on an ordinary machine, can fix a defect in published code from one sentence**
  (runs 33, 34, 36 and 37), and can also break that code and report a success (runs 32, 35, 38 and 39).
- The agent talks to a real OpenAI-compatible server with tool calling, over several dozen turns, and its
  record verifies. (Run 1's refusal was the first thing a real server ever showed us.)
- A real model misbehaves in ways a script cannot: it re-sends a wrong path, pages forever, ignores advice,
  invents a finding, invents a number inside a true finding, and sends a field the schema does not have.
  The host now defends against each of those generically (path counts, empty pages, a stall notice, a
  withheld tool, a useful schema error), with tests and a pure-function design so a resume reaches the same
  verdict.
- **An accepted finding is not a verified claim.** The host checks that the evidence ids a finding cites
  exist. It now also flags any *quantity* a finding states that appears in none of the evidence it cites
  (#129; a flag, not a refusal). Run 6's findings had none to flag, which is itself a result: the check
  gave no false alarm on a real model's grounded numbers (`tests/grounding_on_a_real_record.rs`), and the
  same finding with one digit changed is flagged. What no check here catches is *content* the model
  invents without a number: run 2's findings about a file it never read had none. That is the limit, and it
  is the reason "no live-model quality claim is made" stays the wording.

  *A correction.* An earlier version of this page, and issue #129, said run 6's "-0.5" was invented. It was
  not: it is in the README the model read, and the finding is a correct reading of the planted defect. That
  claim was made from a truncated view of the evidence and not checked; running the new check over the
  committed record is what showed it.

**Not established:**
- **A rate.** Three blind runs on the three small demonstrations each fixed the defect, and of the field trial's six cases four
  were fixed and two broken. That is one attempt or two at each, and the cases were chosen. Runs 1 to 24 are not attempts at the same thing: the project told
  them the answer.
- **A small model.** The 4B model never got a plan approved without the plan deadline, and its one change (run 15)
  broke the experiment.
- **A hosted model.** No vendor's endpoint has been used; every run here is a local server.
- **That a closed investigation is a correct one.** In runs 22 to 24 a model wrote a test that failed and did not
  run it. The host now insists that it is run. It cannot tell whether a test, or a fix, is the right one.

## Next

More projects or a sampling temperature above 0, for a rate (at temperature 0 run 16 repeated run 15 to the byte, so repetition alone gives none); a hosted model
(any OpenAI-compatible endpoint: `live-model.sh`). And a check for the thing the quantity check cannot see: a finding whose *claims*
about a file are not in what the model read (run 2). That needs a comparison of statements with text, which
is a research question, not a patch.
