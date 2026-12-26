# Roadmap

What comes next, in the order in which it will be done. What is finished, with its evidence, is on a page of its own:
[what works today](status.md). This file is kept in the repository so that it changes in the same commit as the code; most
items have an issue with their design, and the tracking issue (#89) points here.

## Where it is going

A person has a project that half works. They start `aporia agent` in it, with a model on their own computer if they like.
It knows the project's own rules, looks at what is there, and says what it would try. They agree. It works in a copy,
shows what it is doing, says what it expects before it measures, runs the experiments and compares them. At the end they
hold a change, the measurements behind it, a sentence about what else the change altered, and what is still open; and
somebody else can run all of it again without trusting the model, the person or us. A month later, when the code changes,
what was learned is still there and is checked.

The middle of that chain works today: the plan, the agreement, the copy, the runs, the comparison and a record that can be
checked. The two ends do not yet. What is missing decides the order:

1. [An answer that can be checked](#1-an-answer-that-can-be-checked), because a wrong change that looks right is the worst
   thing this program can hand over, and it has done so.
2. [At home in a project](#2-at-home-in-a-project), because time and context are now lost on finding things out that the
   project says.
3. [A session one can steer](#3-a-session-one-can-steer), because a person who cannot see or take back a step has to wait
   for the end to disagree.
4. [Experiments, and not only repairs](#4-experiments-and-not-only-repairs), which is what the
   [charter](product-charter.md) wants APORIA for.
5. [Knowledge that outlives the session](#5-knowledge-that-outlives-the-session), because an answer that is forgotten has
   to be found again, and because this is what an agent *and* an instrument can do together.
6. [Where people already work](#6-where-people-already-work), last, because it multiplies whatever is there by then.

The sandbox, the platforms and the science go on [beside this](#beside-the-milestones) and do not wait for it.

**How it is decided.** What can be measured first is measured first, on the [field trial](field-trial.md) or on public
defects, and is not built when the number does not move ([why](decisions.md)). Several items below were found in no
product as they are described; [the frontier](frontier.md) says which, what comes nearest, and what was tried. A milestone is
finished when its last line is true, through the real binary, and not when its boxes are ticked. There are no dates: this
has one maintainer.

## 1. An answer that can be checked

*Two of the six repairs in the field trial changed results that had been right, and the report called both a success.*

- [ ] **A project's own list of what the model must not see** (#220): `.aporiaignore`. Files that hold credentials by their
      name stay out [already](status.md#the-agent).
- [ ] **What else did the change alter, in Node.js?** (#230) For Python functions [this is done](agent-workbench.md#what-else-a-change-alters):
      a thousand inputs, the old and the new function, and one example of each kind of difference.
- [ ] **Said in words** (#200): "every list with a repeated value", with how often the sentence is right on inputs it was
      not made from. [Tried](../software/research/frontier/README.md): it works for about half of the changes that alter
      only some results. For the others the report says that there is no short description.
- [ ] **What counts as a difference** (#223). For numbers nobody has to guess a tolerance: the host measures how far the
      program's own rounding moves the result, and reports what moves further.
- [ ] **A solver looks too** (#218): CrossHair, for Python functions with known types, finds an input that differs or says that
      there is none for these types. [Tried](../software/research/proven/README.md): together with the sweep it
      shows 53 or 54 of those 57 wrong changes.
- [ ] **What "no difference" is worth** (#212). That fewer than 0.3% of such inputs differ is said already. Missing is what
      "such" leaves out: the pairs of options that were never tried together.
- [ ] **Which edits are needed** (#213). Taken away one by one: what no check misses is either not needed or not tested, and
      the report names it.
- [ ] **No repair without a problem that was seen** (#202). The host has seen the problem on the original files and has
      seen it gone, or the report says in its first line that it has not. "There is nothing to repair" is a result.
- [ ] **What was read** (#172): the report lists the files the model opened and how much of each.
- [ ] **The project's own checks after each edit** (#180): does it still compile, what do its type checker and linter say
      that they did not say before.
- [ ] **Where a number came from** (#174): the run and the line, beside the number.
- [ ] **A record that was rewritten whole is noticed** (#173): first against a head the reader has kept, then by a
      signature.
- [ ] **A rate** (#175). Forty live runs are observations. On a set of public defects, with the check kept from the model
      and a very small agent beside ours for comparison, they become a number. Everything after this point is judged by it.

**Finished when** the two wrong repairs of the field trial are run again and a reader of the report, who has not seen the
code, can tell that they changed results they should not have.

## 2. At home in a project

*A model with a small context spends most of it on finding its way.*

- [ ] **The project's instructions** (#181): `AGENTS.md` is read at the start, and the nearest one when work moves into a
      directory. It informs the model and permits nothing.
- [ ] **A map of the code** (#182): what is defined where, cut to a size the model can afford.
- [ ] **Notebooks** (#183): read and edited by cell, without the pictures, and run in order, so that a result in a notebook
      can be compared before and after like any other.
- [ ] **Settings that are kept** (#184), the person's own and per project, instead of ten flags. A file inside a project can
      ask for something and never grant it.
- [ ] **Start with the model that is running** (#187): `aporia agent .` finds the local server and lets the person choose.

**Finished when** somebody with a local model starts with a directory and one sentence, and the rate of milestone 1 has
gone up or the turns to the first plan have gone down.

## 3. A session one can steer

*With a local model a turn takes minutes. The screen says `turn 3`.*

- [ ] **See it happen** (#186): the reply as it is written, and after each turn the time, the tokens and how full the
      context is.
- [ ] **Go back a step** (#185): `/steps` and `/back N`. What was undone stays in the record as tried and taken back.
- [ ] **A long session does not forget what it measured** (#188): when the conversation is shortened, a page made from the
      record takes the place of what was cut.
- [ ] **One question with an input** (#203): "`unique([5, 3, 5])` gives `[3, 5, 5]` after the change. Is that what you
      want?" The answer is kept as a test, and later changes are held against it.
- [ ] **What would sink the plan, first** (#229). A plan has one line that says when it is in vain, and the cheapest command that
      would show it. That runs before the rest. First it is measured whether a local model names anything that matters.
- [ ] **What it had read when it asked** (#204): a request for the network names the files and outputs that came in since
      the last approval, and where they are from.
- [ ] **Ask a stronger model one thing** (#205), after the person has seen the text that would leave the machine. First
      it is measured how many more defects a small model repairs that way.
- [ ] **Take the change home as a branch** (#189), with the measurements in the commit message, and without touching the
      branch that is checked out.

**Finished when** a session of a hundred turns can be watched, corrected twice, taken back once and brought home, and its
record still passes its check.

## 4. Experiments, and not only repairs

*An improvement that is smaller than the noise is not one.*

- [ ] **Measure more than once** (#190), old and new in turn, and say *not told apart* when the runs do not show
      more. How long is decided by a rule that allows looking after every pair (#214). Without one, equal programs are
      called different in [24% of the sessions](../software/research/proven/README.md).
- [ ] **Sealed test data** (#215). The person names them, the box does not contain them, and the host opens them once at the
      end. The best of many runs is measured again with fresh seeds.
- [ ] **Seeds that nobody chose** (#228), worked out from the change and the prediction, so that nobody can look for a lucky one,
      and anybody with the record can work them out again.
- [ ] **What is expected, before it runs** (#206). The host keeps the prediction of each explanation and prints it beside
      the result. An experiment for which all of them expect the same is pointed out before it costs an hour, and a
      measure on which a constant answer does as well is no measure.
- [ ] **No result is passed over** (#227). What contradicts a prediction or an earlier run stays open until an experiment
      explains it, or a sentence does. The report says which of the two it was.
- [ ] **A parameter sweep as one experiment** (#191): one approval, one table, one plot, and the observed order of
      convergence worked out by the host.
- [ ] **A conclusion with the choices it depends on** (#225): "better in 21 of 24 ways to analyse it, and not when the first 100
      samples are kept". With nothing to find, the best of 24 ways finds something in
      [19% of the studies](../software/research/combined/README.md).
- [ ] **A solver checked against a solution that was made up** (#216). The agent does the algebra, the host judges how fast
      the error falls. Of twelve planted mistakes this finds twelve, where the usual looks find six and three.
- [ ] **Go on from what was left open** (#194): the backlog of earlier investigations is offered at the start, each item
      with its evidence, and marked when the files have changed since.
- [ ] **Several attempts beside each other** (#192), each in its own copy, compared by the same measurements. The person
      chooses, or answers one question about one input that decides between them (#224).
- [ ] **A second reader** (#193): a new conversation, or another model, reads the finished change and says what it doubts.
      Beside it, unmarked, it gets copies with a small planted mistake (#207), so that the report can say how many of
      those it found.
- [ ] **The instrument against the published method nearest to it** (#177), AK-MCS, on the same corpus.

Attempts, second reader and AK-MCS cost time per run. They are built only if they beat one attempt that is
given the same time.

**Finished when** a study with a sweep, a repeated measurement and a rejected idea is done from one objective, and its
tables can be put into a paper as they are.

## 5. Knowledge that outlives the session

*The instrument finds where a computation stops being right, and the next commit does not know.*

- [ ] **A map of a change** (#201): for code with numbers as inputs, the region in which the new version differs by more
      than the person accepts. Today's instrument can be asked that without a change to it, and
      [a plain method draws the better map](../software/research/frontier/README.md). It has to beat that first.
- [ ] **A valid range beside the code** (#209), measured, in a file made to be read and reviewed. In CI it is measured
      again, and a change that shrinks it is told where: "it used to hold up to 60 N and now holds up to 45". For one
      parameter a tool does something near to this, and it is worth learning from.
- [ ] **A report its reader can run again** (#208). `--rerun` repeats the measurements of a record in the box, without a
      model: the same, within its spread, different, or cannot be run here.
- [ ] **A failed idea gets a second chance** (#226). It is kept with the check that refuted it. When the code it depended on has
      changed, the check can be run again, without a model.
- [ ] **A prediction with a date nobody can move back** (#217): a hash that the person stamps, or a service does if they
      allow it.
- [ ] **A probability that was counted** (#210), and "I do not know" below a line the person draws. A question until the
      runs of #175 exist.

**Finished when** a commit that shrinks the valid range of a real numerical function is stopped in CI and told where, and
somebody with nothing but the record of that session runs its report again on another machine.

## 6. Where people already work

- [ ] **Progress and result for programs** (#195): one event per line, with a versioned schema. The rest of this list stands
      on it.
- [ ] **In the editor** (#196), through the Agent Client Protocol: the plan is approved and the change is shown there.
- [ ] **For other agents** (#197): the sandbox, the comparison with the original, the check of a record and the instrument
      are offered as tools over MCP, so that a person can keep the agent they have.
- [ ] **With other tools** (#198): databases, literature search and laboratory software behind MCP servers, each started in
      the box and named in the plan.
- [ ] **Procedures one can add** (#199): a convergence study, an ablation, repeating a published number, as folders with a
      `SKILL.md`.
- [ ] **A release to install.** The workflow builds, unpacks and tries the binaries on four platforms. Publishing the first
      one is the owner's decision, and it need not wait for this milestone.

**Finished when** somebody who has never cloned this repository uses it from their editor, and somebody else uses only the
sandbox from another agent.

## Beside the milestones

### The sandbox

What each system enforces today is in a [table](status.md#execution-security-what-a-program-the-model-starts-can-and-cannot-do).
Open, in order of value:

1. **Windows with real toolchains** (#176). cargo cannot start rustc inside the AppContainer, because the NUL device is
   refused there, and the Node.js demonstration fails too; so the demonstrations run in the degraded mode, unboxed. Two
   designs to measure: a restricted token with an integrity level, and a local account of its own behind a firewall
   filter. Then the same adversarial tests as elsewhere (named pipes, the registry) and other versions of Windows.
2. **Older kernels, really.** Landlock is tested at every ABI level on one kernel, which is the same code with a lower
   number. A kernel below 5.13 needs a virtual machine in CI. Until then those rows are untested and said to be.
3. **The allowlist, traced on aarch64.** It was measured on x86-64 and is checked on aarch64 by running the toolchains
   under it. Trace there, and add Go, Java and Ruby if they are to be supported.
4. **macOS without a deprecated command.** `sandbox-exec` is deprecated by Apple; calling `sandbox_init` would remove the
   dependency. The view also shares the host's process list and `/tmp`.
5. **Named hosts on Windows**, where a container cannot reach the host's loopback without an exemption that would widen it;
   and tools that take their proxy only from a configuration file.
6. **A kernel of its own**, for people who need that: a small virtual machine or a user-space kernel, selectable, with the
   same report of what is enforced.

### Platforms

- Reproducing the published measurements on a second platform. The tests passing there does not imply it.
- A full build on musl or FreeBSD. The HTTPS provider needs the target's OpenSSL; a vendored one or another TLS library is
  a packaging decision for the owner.

### The science

- Take the fusion apart (calibration, the discount for correlated evidence), which E2 did not (E3, E4).
- What `TRUSTED` means is unresolved after E1.3b, E1.4 and E1.5. The next pre-registration should ask the question about the
  mechanism that E1.5 could not compute.
- No ladder has used an external program yet: the adapter is tested and not measured.
- Regions narrower than a leaf at depth 12 cannot be reached (3 of 9 geometry entries). Decide between a finer policy and
  reporting per region before the corpus grows.
- After a boundary in an expression is found, offer a more accurate form of it, with the gain measured.

### For the owner

**The name.** `aporia` is taken on PyPI, crates.io and npm, and a research prototype for programming with agents has it as
well ([details](landscape.md#the-name)). Before the first release, decide whether to keep it, with packages called
`aporia-engine` for example, or to choose another. It gets dearer with every user.

**Settings.** Branch protection on `main`, private vulnerability reporting and Dependabot's security updates are repository settings. They
were refused through the API (HTTP 403), so they are **not enabled**; they are under Settings (#85). For branch protection,
require these checks (the job names in `.github/workflows/ci.yml`): `fmt and clippy`, `minimum supported Rust (1.88)`,
`documentation links`, `corpus gate`, `test (ubuntu-latest, release)`, `test (ubuntu-latest, debug)`, `test
(ubuntu-24.04-arm, release)`, `test (macos-latest, release)`, `test (windows-latest, release)`, `every commit builds`; and
forbid force-pushes and deletion.

## Left out on purpose

- **What was shown to work and did not here, or not yet.** Repairing just the suspicious lines, a rule for giving up and
  starting again, timing old and new at the same moment, a list of general properties, units for every number. The reasons
  are [on the frontier](frontier.md#proven-and-hardly-used).
- **A mode without limits.** `--batch` answers the questions in advance, inside the limits given on the command line. There
  will be no switch that removes the limits.
- **A grade for a check, counted by planted mistakes.** Tried, and hardly better than counting the lines that ran
  ([measurement](../software/research/frontier/README.md)).
- **Notes a model writes for itself between sessions.** Nobody can check them. What carries over is the record (#194), and a
  check that runs (#226).
- **Planted requests that test whether the person still reads.** Airports do it to their screeners. A program that asks to be
  trusted should not deceive the person who sits in front of it.
- **Teams of agents.** On one computer with one local model they wait for each other. Several attempts and a second reader
  are the two cases with a question behind them, and both have to earn their time.
- **A hosted service, schedules, chat connectors, voice, control of a browser or a desktop.** Others do these well, and none
  of them makes an answer easier to check.
- **Pictures as input**, for now: the local models this has been run with read text.

If one of these is wrong for you, an issue that says what you were trying to do is the way to change it.
