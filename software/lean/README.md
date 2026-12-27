# APORIA in Lean

A project for [Lean](https://lean-lang.org) 4.37.0 with Mathlib of the same version. It holds a checker for rules about real
numbers that is written in Lean and proven there, so that nobody has to believe APORIA: what Lean's kernel accepts depends on
Lean and on the statement alone.

| file | what is in it |
|---|---|
| `Aporia/Interval.lean` | bounds of real numbers as whole numbers of units of 2⁻¹²⁸, and why they hold |

With Lean installed, which its version manager `elan` does:

```bash
cd software/lean && lake exe cache get && lake build
```

Without: the workflow `lean` builds it on every change. Started by hand on GitHub with a text, it compiles that text against
the same versions.
