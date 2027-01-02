# The command line

Every command, flag, variable and exit status of `aporia`. A test compares this page with the program's own help, so
a flag that is missing here or no longer exists fails the build. `aporia help`, and `--help` after a command, say
the same in the terminal.

| command | what it does | uses a model |
|---|---|---|
| [`aporia doctor`](#aporia-doctor) | checks this machine: sandbox, toolchains, model | asks it for one tool call, with `--model` |
| [`aporia demo`](#aporia-demo) | a complete investigation of a small built-in project | no, a script |
| [`aporia sandbox DIR -- PROGRAM`](#aporia-sandbox) | runs one command in the box an investigation uses | no |
| [`aporia agent PROJECT`](#aporia-agent) | investigates a project | **yes** |
| [`aporia agent list, report, status, diff, export, resume`](#after-an-investigation) | works with the record | only `resume` |
| [`aporia run MODEL`](#aporia-run) | maps where a computation can be trusted | no |
| [`aporia prove MODEL`](#aporia-prove) | decides a model's rules for every input | no |
| [`aporia examine MODEL`](#aporia-examine) | says a model's statement back, and where it stops being true | no |
| [`aporia domains`](#aporia-domains) | laws with a name, as models: list, print or prove them | no |
| [`aporia compile MODEL`](#aporia-compile) | writes a model as C, and compares the two bit for bit | no |
| [`aporia flags FILE`](#aporia-flags) | which compiler flag changes what a rule says, and where | no |
| [`aporia replay, report, compare`](#archives) | works with the archive of a run | no |
| [`aporia bench`](#aporia-bench) | the measurement harness of this repository | no |
| [`aporia investigate`](#aporia-investigate) | the earlier, one-pass form of `agent` | **yes** |
| `aporia help`, `aporia version` | the help; which build this is | no |

## `aporia doctor`

```sh
aporia doctor
aporia doctor --provider http://127.0.0.1:8080/v1 --model qwen3
```

Starts each toolchain it finds inside the sandbox and looks for a model server on this machine (Ollama on port
11434, LM Studio on 1234, llama.cpp on 8080, vLLM on 8000). With `--model` it asks that model for one tool call.
Takes the [model flags](#the-model). Status `0` means ready and `3` that something is missing.

It also compares this machine's `exp`, `sin` and the like with true values at 10,500 places, and says how far the library is off, in
units in the last place. The proofs about binary64 allow 8. If a function is further off than that, it says which, where, and that a
proof which uses it does not hold on this machine. This does not change the status: nothing else depends on it.

## `aporia demo`

```sh
aporia demo
```

Writes a small project to `.aporia/demo` and investigates it. The model's replies are a script; the plan, the
sandbox, the measurements and the record are real. Needs Python or Node.js. Takes `--batch`, `--step` and
`--allow-degraded-sandbox`, as below. Status `1` is the expected end, because it finds a critical defect.

## `aporia new`

```sh
aporia new stopping
```

It writes `stopping.ap`: a small model with a comment beside each line, whose rule is proven as it stands and broken by the change
that its last comment invites. It never writes over a file that is there. The [language](language.md) is on one page.

## `aporia check`

```sh
aporia check model.ap other.ap
```

It compiles each file and says what is wrong with it, and neither proves nor runs anything. The status is `0` if all of them
compile and `3` if one does not.

## `aporia fmt`

```sh
aporia fmt model.ap other.ap
aporia fmt --check model.ap
aporia fmt - < model.ap
```

It writes each file down in the one form that a model has: two spaces for each block, one around `=`, `:` and a comparison, at most
one empty line, and comments of neighbouring lines below each other. It changes nothing else, and says so if it cannot: the words are
compared before and after, and so is the compiled model. A space around `*` and `/` stays as it is, because `2 m/s` and `2 m / t` mean
different things. With `--check` nothing is written, and the status is `8` if a file has another form. `-` reads standard input
and writes standard output.

## `aporia language-server`

An editor starts it. It speaks the [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) over standard input and
output: messages of the compiler, whether each rule is proven a moment after you stop typing, the unit and the meaning of what is
under the cursor, names to complete, and formatting. [Editors](editors.md) says how to set yours up.

## `aporia sandbox`

```sh
aporia sandbox . -- python3 -m pytest
aporia sandbox . --timeout 600000 -- cargo test
```

Runs one command as an investigation would, without a model: in a copy of the directory, in the same view, with the
same limits and environment, and with no network. Use it to find out whether your tests work in there before you
start an investigation. The copy is removed afterwards, so nothing the program does reaches your project. What the
program printed is shown when it ends, and the last line on standard error says how it was confined.

| flag | meaning | default |
|---|---|---|
| `--timeout MS` | stop the program after this long | 120000 (2 minutes) |
| `--no-dependencies` | do not show it what is installed for the project | it is shown |

It also takes `--allow-network`, `--allow-host`, `--allow-private-addresses`, `--expose-ro`, `--require-hardening`,
`--seccomp-profile`, `--include-file` and `--allow-degraded-sandbox`, which mean [what they mean for `agent`](#what-a-program-may-see-and-reach).

The status is the program's own. `124` means that it ran out of time, `125` that `aporia` could not run it (the
reason is printed), and `128` plus a signal's number that the signal ended it.

## `aporia agent`

```sh
aporia agent PROJECT --objective "what to find out" --allow-exec python3 --allow-write
```

It reads the project, proposes a plan and waits for your approval, then works in a copy.
[The agent workbench](agent-workbench.md) describes the session, its tools and its record.

### What it may do

| flag | meaning | default |
|---|---|---|
| `--objective TEXT` | what to investigate; required | |
| `--allow-exec PROGRAM` | a program a plan may run, by bare name; repeat for more | none |
| `--allow-write` | a plan may edit the investigation's copy | it may not |
| `--include-file NAME` | copy this file although it [holds credentials](agent-workbench.md#files-that-hold-credentials), for programs that need it; repeat for more | such files stay out |
| `--batch` | do not ask: grant every approval inside these limits | ask |
| `--step` | stop after every turn and wait for a line | on when input is a pipe |
| `--workdir DIR` | where records are kept | `.aporia/investigations` |

### The model

| flag | meaning | default |
|---|---|---|
| `--provider PROVIDER` | `http://host:port/v1`, `https://host/v1`, or `scripted:FILE` | `APORIA_PROVIDER` |
| `--model NAME` | the model to ask for; needed with `http` and `https` | `APORIA_MODEL` |
| `--api-key-env VARIABLE` | the *name* of the variable that holds the key; `https` only | `APORIA_API_KEY_ENV` |
| `--ca-file FILE` | one more PEM root certificate to trust; `https` only | none |
| `--provider-timeout MS` | the longest that one reply may take; raise it for a slow model | 120000 (2 minutes) |
| `--context-limit-kb N` | keep at most N KiB of conversation, 8 to 4096 | 256, about 64,000 tokens |

The variables are read only when `--provider` is not given, so that a key meant for one server cannot reach another.

### Budgets

| flag | meaning | default |
|---|---|---|
| `--max-turns N` | turns the model may take | 80 |
| `--max-tool-calls N` | tool calls in all | 160 |
| `--timeout MS` | the whole investigation | 7200000 (2 hours) |

### What a program may see and reach

By default a program sees its workspace, the system and the toolchains, and has no network. Some of these flags give it
more and some less. [The sandbox](agent-workbench.md#the-sandbox-honestly) says what is
enforced on which system.

| flag | meaning |
|---|---|
| `--allow-host HOST` | let programs reach this host only; repeat for more. `crates.io`, `*.crates.io`, `host:8443`, or a toolchain's registry: `@rust`, `@python`, `@node`, `@go`. Linux and macOS |
| `--allow-private-addresses` | let an allowed host resolve to a private address |
| `--ask-network` | give programs the network only if the plan you approve asks for it |
| `--allow-network` | give every program the host's network |
| `--expose-ro DIR` | make one more directory readable, such as a dependency cache |
| `--no-dependencies` | do not give programs what is installed for the project |
| `--no-comparison` | after a change, do not run a command on the original files as well to say what differs |
| `--private-home` | an empty `HOME` in degraded mode too; under the sandbox it always is |
| `--allow-degraded-sandbox` | where the sandbox cannot be built, run programs with resource limits only and say so on every result. Without it the program is not run |
| `--require-hardening` | refuse to run a program unless Landlock and seccomp both applied (Linux) |
| `--seccomp-profile NAME` | `denylist` (default), or `allowlist`, which refuses every system call that ordinary builds were not measured to use (Linux) |

### During a session

A line you type is a message to the model and is read before its next turn. These are for the program:

| | |
|---|---|
| `/plan` `/gaps` `/findings` `/experiments` | what it knows and intends |
| `/changes` `/diff` | what it changed in its copy |
| `/status` `/tools` | where it stands and what it may use |
| `/pause` `/quit` | leave; `aporia agent resume latest` goes on |
| `/cancel` | end the investigation and write its report |
| `/help` | this list |

### After an investigation

`RECORD` is an id from `agent list`, a directory, or `latest`. `report`, `status` and `diff` take the newest when you
name none. All take `--workdir DIR`. Only `resume` runs anything.

| command | what it does |
|---|---|
| `aporia agent list` | the investigations in the work directory |
| `aporia agent report [RECORD]` | checks a finished record and prints its report; status `5` if it was altered |
| `aporia agent status [RECORD]` | where an investigation stands |
| `aporia agent diff [RECORD]` | what it changed, as a unified diff against the files it copied |
| `aporia agent export RECORD --out FILE` | writes that diff to a file, after asking. `--yes`: do not ask. `--force`: replace `FILE` |
| `aporia agent resume RECORD` | goes on with an open one. Takes the [model flags](#the-model), `--batch` and `--step`; the limits it started with are kept, and finished work is not run again |

## `aporia run`

```sh
aporia run model.ap --archive run-1
```

Compiles a model, spends a budget of evaluations on it, and prints a map of where its results can be trusted.
[The instrument](instrument.md) explains the output and the language.

| flag | meaning | default |
|---|---|---|
| `--budget N` | how many evaluations to spend | 640 |
| `--archive DIR` | write everything the run did to a new directory | no archive |
| `--program "PROGRAM ARGS"` | the program that computes the model's `output` values ([protocol](adapter-protocol.md)) | none |
| `--timeout MS` | the longest that program may take for one answer | 5000 |
| `--numerical-every N` | re-run every Nth point in 32-bit arithmetic; 0 turns it off | 11 |
| `--differential-every N` | re-run every Nth point in higher precision; 0 turns it off | 11 |

## `aporia prove`

```sh
aporia prove model.ap
```

Decides every `require` of a model for all inputs of its domain, not for samples: proven, proven to be broken, or
undecided, and where. [Proofs](instrument.md#proofs-instead-of-samples) explains how. A `-` in place of the file reads
the model from standard input.

| flag | meaning | default |
|---|---|---|
| `--reading real` | read the model as mathematics, in the real numbers | |
| `--reading binary64` | read it as the machine calculates it (IEEE 754, double precision) | |
| `--reading both` | both, one after the other | `both` |
| `--boxes N` | how many boxes of inputs to judge for one rule before the rest is called undecided | 20000 |
| `--certificate FILE` | also write the proof about the real numbers to a new file, [for another program to check](instrument.md#a-proof-somebody-else-can-check) | |
| `--lean FILE` | also write the model to a new file as [statements in Lean](instrument.md#in-lean), with theorems where Lean can confirm them | |
| `--json` | the same as one JSON document, for a program | text |

What a model [assumes](language.md#conditions) stands behind `given`, and what it [uses](language.md#another-model-in-this-one) behind `uses`. In the
JSON document, `assumption_false` is the share of the domain that the model is not about; it is part of `holds`.

Status `0`: every rule is proven. `1`: a rule is proven to be broken somewhere. `9`: none is, and something is
undecided.

## `aporia examine`

```sh
aporia examine model.ap
```

A proof shows that a statement is true, and not that it is the one that was meant. This command says the statement back in
words and with its unit, gives a counterexample if there is one, and shows what a slip gives away: an input that makes no
difference, a bound that is never nearly reached, and where beyond its range the statement stops being true
([how it was measured](../software/research/mathematics/README.md)). With `--json` it is one JSON document. The status is that
of `aporia prove`.

## `aporia domains`

```sh
aporia domains
aporia domains show kepler-equation > my.ap
aporia domains prove geometry
```

The [catalogue of laws](domains.md): textbook laws from number theory to economics, each as a small model.

| command | what it does |
|---|---|
| `aporia domains [NAME]` | lists all of them, or those whose field or name matches |
| `aporia domains show NAME` | prints one as a model |
| `aporia domains prove [NAME]` | decides them for every input, and compares with what is known. Status `1` if one does not agree |

## `aporia compile`

```sh
aporia compile model.ap -o model.c
aporia compile model.ap --check
```

Writes the model as a C function that gives the same bits as `aporia` calculates; `--check` builds it and compares the two.
[From a model to C](compile.md) says what the function is and why it gives the same bits.

| flag | meaning | default |
|---|---|---|
| `-o FILE` | write the C to this file | printed, unless `--check` is given |
| `--check` | build the C with each compiler and compare it with the model | off |
| `--cc "COMMAND"` | a compiler for `--check`; may be repeated | `gcc` and `clang`, else `cc` |
| `--run "PREFIX"` | what starts the built program, for example `qemu-aarch64` | none |
| `--samples N` | how many inputs to draw for `--check` | 3000 |

Status `0`: written, or the same bits in every build. `1`: a build gives other bits. `3`: the model cannot be written as C.
`4`: a build failed, or what was built did not answer.

## `aporia flags`

```sh
aporia flags model.ap
aporia flags solver.cpp --model model.ap
```

Builds the model's C, without what keeps a compiler from changing it, or [a C or C++ program of your own](compile.md#a-program-of-your-own),
with one set of compiler flags after another, and names the first that changes what a rule says, with the inputs at which it does.

| flag | meaning | default |
|---|---|---|
| `--model M.ap` | the rules to judge a program of your own by | |
| `--cc "COMMAND"` | a compiler; may be repeated | `gcc` and `clang` (`g++` and `clang++` for C++), else `cc` (`c++`) |
| `--run "PREFIX"` | what starts the built program, for example `qemu-aarch64` | none |
| `--samples N` | how many inputs to draw | 3000 |

Status `0`: no build changes a verdict at the inputs that were tried. `1`: one does. `4`: no build answers. A program of your
own runs as you, outside any sandbox.

## `aporia recognise`

```sh
aporia recognise 1.6449340668482264365
aporia recognise 0.60792710185402662866 --with pi,e,log2
```

Names the constants a number is made of: the first is `pi^2 / 6`, the second `6 / pi^2`. It looks for a relation with small
whole numbers between the number, or one over it, and powers of the constants, by reducing a lattice with the algorithm of
Lenstra, Lenstra and Lovász in whole numbers only, so nothing is rounded on the way.

With few digits and many constants some relation can always be found, so the answer says how surprising this one is: of the
digits you gave, how many the whole numbers in it take, how many choosing it among all the forms tried takes, and how many
are left over. Fewer than six left over and nothing is said. What is said is **a conjecture**: it agrees to the digits given,
and no further is claimed. The way to test one is to calculate more digits and give them to `--confirm`.

| flag | meaning | default |
|---|---|---|
| `--with LIST` | the constants, of `pi`, `e`, `log2`, `log3`, `log5`, `sqrt2`, `sqrt3`, `sqrt5`, `phi`, `zeta3`, `catalan`, `gamma` | all of them |
| `--degree N` | the highest power of each, up to 4 | 2 |
| `--together N` | how many constants one form may have, up to 3 | 2 |
| `--confirm DIGITS` | more digits of the same number, to try the form against | none |
| `--json` | the same for a program | |

Status `0`: a form was found. `9`: none was. `1`: one was found and does not hold to the digits of `--confirm`. A number
needs at least six significant digits, and with the default constants usually about fifteen to be recognised.

## `aporia antiderivative`

```sh
aporia antiderivative "atan(x)" --of "1 / (1 + x^2)" --from -3 --to 3
aporia antiderivative "2 / sqrt(3) * atan(tan(x / 2) / sqrt(3))" --of "1 / (2 + cos(x))" --from 0 --to 6
```

Checks a closed form, wherever it came from: a table, a computer algebra system, a model's answer. The first is right. The
second is the one a computer algebra system may give: its derivative is the integrand at every point where it has one, and it
is still wrong from 0 to 6, because the tangent has a pole at π and the formula jumps there. The answer is `wrong`, that it
breaks near x = 3.14159, and that it is right on each side of it.

Two things are asked, both in interval arithmetic, so that what is found is proven: is the formula defined, and with that
continuous, over the whole range; and is there a point where its derivative and the integrand certainly differ, at any of
4001 points. **Right** is said only when both come out well and the derivative is then proven to be the integrand. Otherwise
the answer is `not shown either way`, which is what some true identities of sines and cosines get. The formula may use the
language's arithmetic, `abs`, roots, powers, and the exponential, logarithm, trigonometric and hyperbolic functions.

| flag | meaning | default |
|---|---|---|
| `--of F` | the integrand | required |
| `--from A`, `--to B` | the range | required |
| `--variable NAME` | what is integrated over | `x` |
| `--json` | the same for a program | |

Status `0`: right. `1`: wrong. `9`: not shown either way.

## `aporia decide`

```sh
aporia decide software/examples/finite/ramsey-3-3-on-5.ap
aporia decide software/examples/finite/ramsey-3-3-on-6.ap --proof r33.lrat --cnf r33.cnf
aporia decide software/examples/finite/ramsey-3-3-on-6.ap --check r33.lrat
```

For a model whose inputs have few values each: counts (`input e : count in [0, 1]`) or a list (`input b in {2.5, 3.5}`).
It asks whether there are values at which **every** rule and assumption holds, which is the question of a graph, a code or
a schedule. The other commands ask it the other way around, whether each rule holds for every input.

Each rule is calculated at every combination of the values of the inputs that it uses, and a combination at which it is
false becomes a clause that forbids it. The clauses go to a solver of our own. **Found**: the values are put back into the
model before they are printed. **None**: the solver writes a refutation in the LRAT format, and a checker that shares no
code with the solver accepts it before the answer is printed.

The clauses are written in the DIMACS format with `--cnf`, and the proof with `--proof`, so that another solver or checker
can have them. `--check` reads a proof, makes the clauses from the model again and checks the one against the other; a proof
with a line taken out is refused.

| flag | meaning |
|---|---|
| `--cnf FILE` | write the clauses |
| `--proof FILE` | write the refutation, when there is one |
| `--check FILE` | check a proof instead of solving |
| `--json` | the same for a program |

Status `0`: found, or the proof checks. `1`: there are none, or the proof is refused. `9`: not decided: too hard for this
solver, which gives up after a million conflicts, or a rule that cannot be told at some values.

An input may have 256 values. One comparison may use inputs with 65 536 combinations between them. A rule that is an `or`
of comparisons may use many more, since each alternative is then encoded by itself; any other rule about a hundred inputs has
to be written as several about few.

## Archives

| command | what it does |
|---|---|
| `aporia replay DIR` | checks the archive's integrity (status `5`), then repeats its run (status `6` if a result differs) |
| `aporia report DIR` | prints the stored run without executing anything |
| `aporia compare A B` | says what differs between two stored runs; `--json` for a machine |

## `aporia bench`

The harness that produced [the measurements](../software/benchmarks/results/README.md). It needs a checkout of this
repository.

| command | what it does | flags |
|---|---|---|
| `list` | the corpus: entries, faults and declared regions | |
| `verify` | checks the declarations against direct evaluation | `--grid N` |
| `audit` | checks the corpus itself: duplicates, difficulty, values that map to nothing | `--grid N` |
| `reach` | whether the atlas can enclose what each entry declares | |
| `run` | sweeps, archives and writes a results file | below |
| `verdict FILE` | the comparison from a recorded run | |
| `scan ENTRY` | where the model's own rule switches | `--samples N` |
| `explain ENTRY` | one run opened up | `--budget N` `--strategy NAME` `--seed N` |
| `e2 FULL ARM...` | compares ablation arms with the full one | `--json` |

`bench run` takes `--budgets`, `--strategies` (`adaptive`, `levelset`, `stratified`, `random`), `--seeds` and `--only`
as comma-separated lists; `--grid N`, `--out DIR`, `--archive DIR`, `--numerical-every N` and `--differential-every N`;
`--ablate` with the channels to silence; or `--plan FILE` with `--arm NAME`, and `--pilot`, for an experiment whose
definition is frozen. With `--plan`, a flag that would change what is measured is refused.

## `aporia investigate`

The first form of the agent: inspect, propose one plan, run it, report. It cannot change a project or be resumed. Use
`aporia agent` instead; this stays for scripts that call it. It takes `--approve` in place of a prompt, and of the
flags above `--objective`, `--allow-exec`, `--workdir`, the model flags but `--context-limit-kb`, the budgets,
`--allow-network`, `--allow-degraded-sandbox`, `--require-hardening`, `--seccomp-profile` and `--expose-ro`.
`aporia investigate report DIR` checks and prints a record. [More](agent-workflow.md).

## Environment variables

| variable | read by | meaning |
|---|---|---|
| `APORIA_PROVIDER` | `agent`, `doctor`, `investigate` | the default for `--provider` |
| `APORIA_MODEL` | the same | the default for `--model`, if the provider came from `APORIA_PROVIDER` |
| `APORIA_API_KEY_ENV` | the same | the *name* of the variable that holds the key, under the same condition |
| `HTTPS_PROXY`, `NO_PROXY` | the same | an HTTP proxy for `https` providers, and the hosts that go without it |
| `VIRTUAL_ENV` | `agent` | the Python environment that is active in your shell |
| `APORIA_THREADS` | `bench` | how many threads `verify` and `audit` use |
| `APORIA_KERNEL` | `prove`, `examine` | `reference` calculates sums of products of intervals in Rust and not in assembly. The answers are the same to the last bit, and it takes longer |
| `APORIA_BENCHMARKS` | `bench` | where the corpus is |

## Exit statuses

| status | from | meaning |
|---|---|---|
| 0 | all | finished; nothing to report. For `compare`: identical. For `prove`: every rule is proven |
| 1 | `run` | suspicious regions were found |
| | `prove` | a rule is proven to be broken for some inputs |
| | `agent`, `demo` | finished with a critical or high finding, or with a change whose last check failed |
| | `bench` | nothing was measured, because a declared region did not hold |
| | `compile`, `flags` | a build gives other bits than the model, or a flag changes a verdict |
| 2 | all | the command line was not understood |
| 3 | all | the model, project or workspace cannot be used, or, for `doctor`, something is missing |
| 4 | `run` | the external program stopped answering; the map is incomplete |
| | `compile`, `flags` | a build failed, or what was built did not answer |
| 5 | `replay`, `compare`, `agent` | a record or archive is not the one that was written |
| 6 | `replay` | the archive is intact and its run did not reproduce |
| 7 | `run` | the run finished and its archive could not be written |
| 8 | `compare` | the archives differ |
| 9 | `compare` | nothing differed in what could be compared, and something could not be |
| | `prove` | no rule is proven to be broken, and something was left undecided |
| 10 | `agent`, `investigate` | the plan was refused |
| 11 | `agent`, `investigate` | the model's server failed |
| 12 | `agent`, `investigate` | a budget ran out; the record says it is incomplete |
| 13 | `agent`, `investigate` | the record could not be written |
