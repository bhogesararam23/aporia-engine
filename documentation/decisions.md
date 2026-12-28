# Decisions

The choices a maintainer would otherwise have to rediscover from commit messages, each with what it cost
and the evidence it rests on. An entry is **not** a promise: where the evidence changes, the entry is
amended in a new dated paragraph and the old one stays, so the reasoning can be read in order. The
roadmap ([roadmap.md](roadmap.md)) says what is next; this says why things are the way they are.

## D1. The Windows boundary is an AppContainer, not a restricted token (2026-12)

**Context.** Windows had a job object (tree teardown, tree-wide limits) and nothing that restricted files
or the network, so the sandbox refused to run there. #86 asks for a boundary.

**Decision.** Build the filesystem and network boundary on an `AppContainer`: a package SID granted access
path by path, with no network capability unless granted, started by the launcher with only its three
standard handles, inside the existing job object, and **probed from inside before every command**.

**Why not a restricted token.** A restricted token narrows what the *user* may open, but it has no
network denial: the only unprivileged way on Windows to take away a process's network (loopback
included) is the AppContainer's capability model. A boundary that cannot deny the network cannot
back the claim the project makes about untrusted code, and firewall rules need administrator rights.

**Consequences.** Access is granted by editing the host's DACLs for the command's lifetime and revoked
afterwards; a host killed in between leaves entries, which the next command by the same user sweeps from
a journal (D3). Names and attributes of files outside the view may stay visible where an ancestor's DACL
lets `ALL APPLICATION PACKAGES` through. No system-call filter, no private root.

**Evidence.** `aporia-sandbox/tests/appcontainer.rs` (17 tests, run natively and in parallel, in the
`Windows AppContainer boundary` job): token, outside read and write refused, workspace writable, real
profile unlistable, no network including loopback, no leaked handle, grants revoked, a child inside the
same view, the `internetClient` grant connecting.

## D2. On Windows the container is built in the strict mode only (2026-12)

**Context.** The first full Windows run, once the container was real, failed the Rust and Node
demonstrations: `cargo` could not start `rustc` ("failed to open NUL device for child stdin: Access is
denied").

**Decision.** With `--allow-degraded-sandbox` a Windows command runs unboxed, as before, and the record
says why; the strict default builds the container. The limit is pinned by tests (every spelling of the
device, read and write, is refused) so that it is measured, not assumed.

**Why not widen access.** The only fix is a grant on the `\Device\Null` device, a system object. A
sandbox does not edit the access list of a system device to make its own tests pass.

**Consequences.** A project that needs a toolchain that opens NUL for a child cannot be boxed on Windows
today and runs degraded by explicit permission. This is the first item of the Windows work left in the
roadmap; the likely way forward is a different design, to be measured, not a patch to this one.

## D3. A killed host's access entries are cleaned up by the next command, from a journal (2026-12)

**Context.** Granting access means editing DACLs; a host that dies mid-command cannot revoke them.

**Decision.** Each view writes a journal (the container's name and SID, then every path, flushed before
the grant) in the user's temp directory and removes it after revoking. The next view revokes the
entries of journals whose process has ended and deletes their profiles. A journal whose process id is
running, including one that has been reused, is left alone: cleanup may be delayed, never wrong.

**Evidence.** `what_a_killed_host_left_granted_is_revoked_by_the_next_command`: grants as a process that
then ended, runs one ordinary command, and finds the entry gone from the access list.

## D4. `--ask-network` is a ceiling that grants nothing by itself (2026-12)

**Context.** `--allow-network` gives the host's network to every program from the start, which is
unfit for a project that only needs it once, to fetch dependencies.

**Decision.** `--ask-network` lets a *plan* ask (`scope.allow_network`) and a person decide with the rest
of the scope. It excludes `--allow-network`; `investigate`, which has no approved scope, refuses it; a
plan that asks without the flag is refused naming the flag; a revision that newly asks is a scope
expansion put to the person again. The recorded isolation config gains `ask_network` only when set,
and `allow_network` is optional on read, so every older record reads as it ran.

**What it does not do.** Narrow the network: the grant is still the host's whole network. Per-host
filtering needs a proxy, which was a different project and has been built since (`--allow-host`).

## D5. Readers of untrusted input get a deterministic mutation test (2026-12)

**Context.** A mutation fuzz of the compiler front end found a panic in minutes (#124), in a tool whose
point is that its records can be checked.

**Decision.** Each reader of untrusted input (DSL, JSON, plans, findings, provider answers, archives,
records, the command line) has a seeded mutation test in the ordinary suite, small enough to run every
time, with the long runs behind a variable. Seeded, so a failure reproduces and CI and a laptop run the
same inputs; counted, so "no panic" always says over how many inputs.

## D6. Portability beyond the four tested platforms is type-checked, never claimed (2026-12)

**Decision.** musl, FreeBSD and Windows on ARM64 are compiled (`cargo check`) in CI so a change cannot
quietly break them; the roadmap says nothing runs there. The type-check found a real compile break on
aarch64 musl (#126). A full build on musl and FreeBSD is blocked on the target's OpenSSL for the HTTPS
provider (`native-tls`).

**OpenSSL is inside of the Linux archives** (2026-12, #279). They were built against the system's, and the first try on clean machines
showed why not: Ubuntu 22.04, Ubuntu 24.04 and Debian 12 have `libssl.so.3`, and the newest Fedora does not. So the release builds with
`--features vendored-tls`. The price is that a hole in OpenSSL is a hole in the archive until there is a new release. The weekly
check against RustSec's list covers the crate that brings it. The certificates are still the system's, and a build from source uses the
system's library as before. Nothing was published yet, so this can still be decided otherwise.

## D7. Speed work is argued from a profile, held to a digest, and done in Rust (2026-12)

**Context.** A request to add C++, assembly and "machine code" for heavy computing. The repository's own
rule is that a hand-written kernel is admitted only with a measured advantage over compiler output, and that
a new language earns its place by demonstrating a different boundary property.

**Decision.** Measure first. `callgrind` on the corpus gate and a harness in the repository
(`aporia-bench/examples/perf.rs`) say where the time goes; every change to how a model is evaluated is held
to a pinned digest of the evaluator's output (`aporia-bench/tests/evaluator_digest.rs`); the changes made
are safe Rust (no per-block allocation in the interpreter, a deterministic parallel grid walk). Result:
`bench verify` ×2.0 to ×2.5, the loop-heavy evaluator ×1.2.

**What the evidence said about native code.** The grid walk is 76% of a bench run and the interpreter is
under 1% of a campaign; about 43% of instructions were allocation, not arithmetic. A hand-written AVX2
routine for the evaluator's inner step (`software/microbenchmarks/asm-kernel`) is 0.78× to 1.02× of the
compiler's own output and the kernel is bound by the divide/square-root unit. A compiled or vectorised
evaluator is bounded by Amdahl at 1.8× on `verify` and 1.05× on a campaign. So no assembly, no C++ linked in,
no second evaluator; each is recorded with its bound in `performance.md`.

**Where C++ does belong, and is done.** As an *external program under test* (`software/examples/cpp-solver`),
where it shows three things only native code has: the compiler is part of the arithmetic (one source, two
builds, opposite verdicts, each bit-identical to Rust's own one- and two-rounding forms), a native program
can die by signal, and a localised program can write a decimal comma. That is the architecture's own
polyglot boundary, and it needs no `unsafe` in the workspace.

**Consequences.** The digest is pinned for the exactly-rounded models on every platform and for all models
only on x86-64 Linux, because another platform's maths library may differ in the last bit; CI showed that
even the "exact" subset needed the *source* read as well as the instructions, since the front end folds
constants such as `sin(0.5)` at compile time.

## D8. A real model's failures are answered by generic host rules, not by special cases (2026-12)

**Context.** The first runs of the agent against a real model server (#87) showed behaviours no script can:
a strict server refusing `content: null` (#128), the same wrong path re-read sixteen times, endless paging,
ignored notices, schema fields that do not exist.

**Decision.** Each failure is answered by a rule that holds for any model and any tool, and is a pure
function of the conversation so a resume reaches the same verdict: a path reported missing twice is
refused; reading past the end of a file is an empty page; six turns of one tool earn a notice and eight
withhold that tool until the model makes a different call; an unknown field is refused with the list of
the fields the object takes; the prompt does not hand the model the host's project path. None is tuned to
the 4B model that exposed it.

**What it does not claim.** No run got a plan approved, so #87 stays open. A finding is checked for the
evidence ids it cites and, since #129, for quantities that appear in none of that evidence (recorded and
reported, never a refusal; the full text of each result is held in memory and rebuilt from the journal on a
resume). The check was first described as catching run 6's "-0.5"; running it over the committed record
showed that number is in the README the model read, so the description was wrong and is corrected here and in
`live-model.md`. What the check cannot see is content invented without a number.

## D9. A parallel walk must return the serial walk's answer (2026-12)

**Decision.** `par::map_indexed` splits an indexed walk into chunks taken by scoped threads and puts the
results back in index order, so the output is the vector a serial loop builds, bit for bit, whatever the
thread count. It is tested against the serial walk, for exactly-once visiting and for a panic reaching the
caller; `bench verify --grid 130` prints identical output on one and four threads. `APORIA_THREADS` sets the
count and 1 spawns nothing. Parallelism here is a way of finishing sooner, never a way of getting a
different answer; a place where order could change a result does not get it.

## D10. A host allow-list is a proxy the view cannot go around, not a firewall rule (2026-12)

**Context.** `--allow-network` hands over the host's whole network, which is more than "this build may fetch
from crates.io" needs. The usual ways to narrow it each failed a requirement: packet filters
(`nftables`, `iptables`) need privilege the unprivileged view does not have; a variable such as
`HTTPS_PROXY` alone is advice a program is free to ignore; a seccomp filter cannot read a host name out of a
`connect` call; and filtering by resolved address is wrong the day a host changes address.

**Decision.** Keep the view's empty network namespace, which is already measured, and make the one way out
of it a loopback port that the launcher relays to a Unix socket where the *host* runs an HTTP `CONNECT`
proxy. The decision is made in the host, on the name the program asked for, before a lookup; the host
resolves the name itself, and refuses an address that is not on the public internet so that an allowed name
cannot be a way back to the machine's own services. A program that ignores the proxy variables has no
network and no resolver, so ignoring them cannot widen anything, only break the program. Where the host
itself needs an `http://` proxy to reach the internet, the proxy chains through it, and the report says the
address check is then that proxy's.

**Found by the first run.** The kernel refuses a process any new thread once it has asked for a new PID
namespace, so the relay's threads are started first, in a pool, and drop their capabilities. The launcher
is a separate process from the command, outside its mount and PID namespaces and inside its network
namespace, which is why the command cannot reach the relay's own descriptors or the host socket path.

**macOS.** There is no namespace to empty, so the same proxy listens on a loopback port and the Seatbelt
profile gets exactly one network rule, for that port; the probe that already checked a non-loopback address
and another listener on the host's loopback now also requires the proxy's port to be reachable. It passed on
a macOS runner the first time it ran.

**What it does not claim.** Windows cannot do it without widening the container (an AppContainer reaches the
host's loopback only through an exemption), so a program that asks for it there is refused, not run with
more. The proxy cannot see inside the tunnel, so an allowed host that
relays for others, or that a program can write what it read to, is a way out, and the report lists that. It
serves `CONNECT` only: plain HTTP is refused.

## D11. When a plan is overdue, the host takes the other tools away (2026-12)

**Context.** Fifteen live runs, by a 4B and a 30B model, showed models that read and searched for their whole
budget and never proposed a plan, alternating tools so that the repeated-tool notice and withholding (D8)
never fired. Telling them (the notice said "call `propose_plan` now") did not work; the first version of
the remedy, a list of tools to withhold, missed two that also only look.

**Decision.** After a third of the turn budget (never fewer than six turns) with no plan attempted, and
before any plan is approved, the request offers only `propose_plan`, `revise_plan`, `record_finding`,
`propose_experiment` and `finish`, and says why once. An allowlist and not a denylist, because a
denylist is wrong the day a tool is added. A refused attempt gives the other tools back and restarts the count (the model is then correcting a plan and
may read again, and is forced again after another stretch of looking). A call to a tool the request left
out is refused, not run: leaving it out of the list is all a grammar-building server needs, and a server
without one can still be sent the call. It is a pure function of the conversation, so a resume reaches the same list.

**What it costs and what it shows.** A model that needs more than a third of its budget to understand a
project is forced to plan from less than it wanted: a plan is revisable and the person approves it, which is
the point of putting a person there, but it is a real constraint and the fraction is a judgement, not a
measurement. With it a 4B model's run 15 was the first to reach approval and run a program in the sandbox;
that is one run, and its change then broke the experiment, so nothing is claimed about quality.

**Found on the way.** The detailed plan schema that was meant to help (D8's follow-on) made a grammar
compiler abort, because `maxLength: 4096` is expanded into nested repetition: a bound in a schema is a
promise to the server's generator as well as to the validator, and the schema now carries none that a
generator expands.

## D12. A closing summary is held to what ran after the last change (2026-12)

**Context.** Live run 15 rewrote `rule.py` from memory and lost two functions the experiment imports. The
experiment was run, failed with an `ImportError`, and the model closed two calls later with a summary saying
the experiment confirmed the fix. The journal held everything needed to contradict it. A person reading the
report would have had to notice.

**Decision.** The host follows two things it already records, in order: the changes, and the programs run after
the last one. From them it derives one of five verdicts and prints it ahead of the model's words. `finish` is
refused once while the verdict is `failing` or `not_run`; the second time it is accepted only with something in
`unresolved`. The refusal is not permanent, because an investigation that ends in "this does not work" is a
result and must be possible to deliver; and it is not skippable on the first call by an unrelated
`unresolved` entry, because the model has then not been told what is wrong.

**A changed test that nothing ran** is its own verdict, `test_not_run`. Run 22 fixed the rule correctly, measured
it, added a test that raises a `NameError`, and closed; everything that had run was clean, and saying only that
would have been true and misleading. A test is the one kind of file whose only purpose is to be run. It is known
by the names runners use, and a runner (`pytest`, `cargo test`, `npm test`) is taken at its word.

**What counts as a run** was narrowed after a review found the check calling correct fixes `FAILING`. A command
that never started, or was given a script that is not there, says nothing about the change (unless the change is
what removed the script). A run under another environment is another run, except that a module
found once `PYTHONPATH` or the like is set takes back the failure to find it. The latest instrument run of a model
stands. A test counts as run only when something *executes* it: reading or compiling it does not. An exact call
that failed twice may be made again after a file has changed, since it is the run the host asks for. And a
`finish` on the last turn is accepted, with the verdict beside it, because refusing it would only lose the
summary.

**What it does not claim.** Exit 0 is not correctness, and the wording says so. A program that tests nothing
passes. A command can itself alter files, which the ledger does not see (the workspace check at report time
does). A change that is put back needs nothing run.

**Why not judge the summary's text.** Whether a sentence agrees with a traceback is a comprehension problem, and
the thing that would judge it is the thing being judged. The order of two recorded facts is not.

## Look at the field first, and measure an idea before building it

**What was found.** Reading the pages of thirty-three tools and thirty-four papers ([the field](landscape.md),
[related research](related-research.md)) turned up our own ideas under other names. Running a check on the original
files too (#162) had been published in July 2026, with measurements. The hash-chained record exists three times,
signed or with a witness.

**Decision.** The comparison is kept as data, each entry with the page it is from and the day it was read, and the tables are made
from it. "Not looked up" is written where nothing was looked up. A comparison in which we win every row would be worth
nothing, and one from memory less.

**An idea is measured before it is built** when it can be. The roadmap has an item to show what else a
change altered. Before writing any of it, 163 functions with a known defect were used to ask how much it would show
that a documented example does not ([change-sweep](../software/research/change-sweep/README.md)). It is worth building,
and the measurement gave a rule that nobody had thought of: most of the misses had only an empty list or an empty text
as their example, so the program has to say "nothing to vary" and must not say "no difference".

**What it does not decide.** The defects were put in by hand and are plain. Whether the sweep would have helped the
model in runs 32 and 35 is not known, and the published result says that telling the model may change little. It is
for the person who reads the report.

## A roadmap in the order of what a wrong answer costs

**What was there.** Four lists beside each other, finished and open items mixed, and hardly anything about daily use.

**Decision.** What is finished moved to [a page of its own](status.md). What is open is in milestones, each with a
last line that can be tested. They are ordered by what goes wrong without them: first the answer that looks right and is
not, then the time lost on finding things out, then the person who cannot step in, then experiments, and last the ways to
reach the program from elsewhere. Features that other agents have were taken in where they serve one of those, and are
left out where they do not; [feature by feature](landscape.md#feature-by-feature) says which.

**What the comparison turned up in our own program.** Asking who protects a `.env` led to trying it here: the file is
copied, the model can read it, and its text goes to the model server (#179). It was the first item for that reason, and
is done.

## Two scales of one unit do not add up

**Context.** `km + m` was a warning, because a factor between two scales is often a conversion that somebody means. Then a
model with that sum was *proven*, with a number that was wrong by a factor of 500, and exit status 0.

**Decision.** It is an error, and a conversion is written: `a to m`. One entry of the corpus is about exactly this mistake and has published
measurements, so the corpus is still read the old way.

**Why not convert silently,** as some languages do? Because the number that is calculated would not be the one in the text, and
the second reading of a proof is about the numbers that are calculated.

## Assembly where Rust may not go, and nowhere else

**Context.** Hand-written assembly was measured for ordinary arithmetic and was no faster, so none was admitted. Rounding toward
infinity is different: the processor can do it, and in Rust it is undefined behaviour.

**Decision.** One crate, one operation, two processors, and a reference in Rust that gives the same bits. What cannot be compared
with a reference bit for bit does not go in. The four single operations stay in Rust, because switching the rounding mode for each
would cost more than it saves, and because their text can be proven.

## Functions are written out, and not a thing of the intermediate form

**Context.** Constants, functions, sums and numbered loops could have been instructions. Then the interpreter, the reference, the
prover, the certificate, the second checker and the exporter to Lean would each have to understand them the same way.

**Decision.** They are written out in the syntax tree before anything else sees the model, and the tests ask that the short form gives
the same instructions as the long one, bit for bit. A formula with cases is the exception: no other instruction can say it.

## A rule is a list of comparisons of which one has to hold

**Context.** `or`, `implies`, `not` and `assume` could each have been a thing of its own in six places: the lowering, the runs, the prover, the
certificate, the second checker and the text in Lean.

**Decision.** Every formula of comparisons has a conjunctive normal form, so a rule becomes several, and each of them is a list of
comparisons of which one has to hold. That an input does not meet an assumption is one more entry in that list. The prover then
has one question for a box: does one of these hold on all of it?

**What it costs.** `x != 0 implies y > 1` is reported as two rules. And a comparison with something that has no value is false, which is
not the comparison turned around, so an entry can be denied and is not rewritten.

## What a model uses is copied, and not referred to

**Context.** A law of the catalogue may change, and a file beside the model as well. A digest would show that an old result cannot be repeated.

**Decision.** The text of what is used goes behind the model, into the archive and the certificate. So it can be repeated, and the second checker
needs no other file. The price is a longer text.

## Mathematics first

**The question.** The roadmap had six milestones about the agent. The owner asked for mathematics as the ground of everything
else, with Lean, and for many more fields. Is that a detour?

**Decision.** No, and it comes first. The instrument and all of its fields ask the same kind of question, for which values an
inequality holds. A prover answers it for every field at once: 47 of them needed no code of their own. The six
milestones about the agent follow, unchanged and in their old order, and the first of them goes on beside the mathematics,
because people use the agent now.

**What was decided about Lean.** It is the judge and not the language people have to write. The prover here finds the region
and writes a certificate; Lean's kernel is what makes it a proof for others. A prover of our own for general mathematics
would be decades behind.

**What is a region good for?** The answer "true up to 1/2" repairs a false statement, and it tests a true one: a slip of the
pen in a law with a known border passes in 9% of the cases, and in 29% if the law holds everywhere, or 9% once the border is
looked for. This was measured before
it was planned.

**What was refused.** Text in Lean that nobody has compiled. Lean could not be installed where this was built, so at first there
was no export, and the pages said so. Later CI compiled every line of it.

## A checker in Lean, and no proof text

**The question.** How does a region that was found in Rust become a theorem in Lean? One way writes a proof of tactics for each
box. The other writes a program in Lean that decides a box, proves once that it is right, and lets the kernel run it.

**Decision.** The second. A text of tactics is long, breaks with each version of Mathlib, and says nothing about why it works. The
checker is about 2000 lines, its correctness is proven once, and a theorem about a law is then a name, a range and a
number. It works on whole numbers of units of 2⁻³²⁰, because the kernel multiplies whole numbers quickly.

**What it cost.** Lean's kernel is made for proofs and not for calculating. It puts off work until a result is looked at, and copies
what it put off, so the first version filled the memory. Now each bound is worked out at once, a loop with `n` rounds is gone
through once for all `n`, and a long calculation is cut into theorems of a few seconds.

**What was refused.** `native_decide`, which is much faster and has everybody believe the compiler. And theorems that
might not build: the same steps are tried in Rust first, and what fails there is written as a statement and not as a theorem.

## A note beside the loop, and not a new instruction

**The question.** Proofs about the solutions of an equation and about differential equations need to know the equation. The
interpreters, the one that runs models and the one that is the reference, only need something they can carry out.

**Decision.** `solve` and `flow` become ordinary loops: one counts changes of sign, the other is the Runge–Kutta method. A
*meaning* is written beside the loop in the representation, and only the prover reads it. No interpreter was changed, archives
of other models are the same to the byte, and `aporia run` measures the same model that `aporia prove` decides. The price is
that the two answer different questions, about the method and about the equation, and the pages say which.

**What was refused.** A step from "the solver settled" to "there is a solution", and a bound of the rounding errors for a
model with a differential equation: the distance there is mostly the method's and not the machine's.

## Exact numbers, written here

**The question.** Inequalities that touch need fractions without rounding, and there are good libraries for those.

**Decision.** Whole numbers, fractions and polynomials are some 1,200 lines in this repository, without their tests. The workspace has 17 packages of its
own and hardly any from outside, and what a proof rests on should be short enough to read. How much of this arithmetic one
attempt may do is counted in digits and not in seconds, so that the same proof comes out on a slow machine.

## Names instead of codes

**What was there.** Pages for readers spoke of `E1.3b`, `E2` and `H1`. They were exact, and nobody outside could read them.

**Decision.** An experiment, a theorem, an algorithm and a unit are called by their names: the channel ablation, Brouwer's
fixed-point theorem, the pascal. The codes stay where they are part of a frozen file, and
[one table](../software/benchmarks/results/README.md) connects the two.

## Ideas nobody ships have to earn their place like any other

**The question.** What could this do that no other tool does? The searches found eleven things worth planning that no
product was seen to do whole. [The frontier](frontier.md) lists them with the searches and with what comes nearest.

**Decision.** They are on the roadmap where the person needs them and not in a list of wonders at its end, and one
milestone is new: *knowledge that outlives the session*. It comes before reaching people in other programs, because it is
what the agent and the instrument can only do together.

**What was tried first.** Three were cheap to try. A sentence about where a change alters the result works for about half
of the changes: planned, with its score shown. A grade for how strong a check is does hardly better than counting lines:
left out, although it had been planned as a line of every report. A map of a numerical change can be drawn, but random
points with the answer of the nearest one draw it better than our instrument does today: planned, with that as the first
thing to beat.

**What was corrected.** Comparing the old and the new code on many inputs (#171) was described as if it stood alone.
Others had published it for pull requests, with measurements. The pages and the issue say so now. Two ideas were
first written down as found nowhere, until a second search turned up a tool and two people who come near. That is why the
table has a column for the nearest thing.

## Proved is not the same as useful here

**The question.** Which old results would make an agent's answers better, and are used by nobody? There are many, and each
comes with a proof or with years of evidence.

**Decision.** They are tried on our own ground first, like everything else. Eight were. Five are planned: a solver beside
the sweep, the worth of "no difference", a rule for looking at timings, sealed data, and a made-up solution for solvers.

**What the trials changed.**
- *The simple remedy won over the clever one.* The ladder keeps chance out of a score that is asked again and again. Data
  that are opened once do so as well, and do not slow real progress.
- *A proof can be wrong about the question.* The solver called a defective function equal, because the script had told it
  that an argument is a float. For floats it was. The report has to name the types.
- *What works in a paper's setting need not work here.* Running old and new at the same moment was no better than taking turns.
- *Somebody had looked already.* Suspicious lines, found by which tests run them, were on our list until a study with a
  placebo turned up: few failures point anywhere, and rewriting just those lines does worse than a fresh attempt.

## Which difference is shown first was settled by a repair that went wrong

**The question.** `try_inputs` finds hundreds of differences after an ordinary repair, and a person looks at a few. Which?

**What was measured.** Changes that repair one thing and break another ([combined](../software/research/combined/README.md)): one
example of each kind of difference shows a broken result far more often than examples in any order. So it was built.

**What a real repair showed.** Held against live run 32, the first version found 260 differences and showed none of the broken
ones. It was filled with inputs that raise an error before and after. Three things changed. Where the old version raised
an error there was nothing to break, so those come last. Numbers inside a text are changed as numbers. And an example
that gives the *same* as before marks a place where nothing was meant to change, so what differs near it comes first. Now
the broken result is on the first line.

**What it does not prove.** That order was made on one repair. The measured set does not contain examples that stay the
same, so it has to be measured on the rate of #175. The other failure of the field trial is JavaScript, and waits for #230.

**What was refused.** Letting a model judge which differences were intended, as others do. The best published judge has an
F1 of 0.6, and its error would be invisible here. The person sees the input and both results.
