# Fifty open problems

The measure of [milestone 7](../../../documentation/roadmap.md#7-from-a-guess-to-a-theorem) (#251): open problems,
drawn at random, with the prediction written down first, and every attempt published, whatever came out.

## The rules, fixed before the draw was looked at

- **Population.** The statements marked `research open` in [Formal Conjectures](https://arxiv.org/abs/2605.13171)
  that are not variants of another, from the Hugging Face mirror `nielsr/formal-conjectures` (Apache-2.0) at one pinned
  commit: 1632 statements.
- **Draw.** 50 of them, by `draw.py`, with a seed that is the dataset's commit and so was not chosen.
- **Prediction.** `predictions.md`, committed before any attempt.
- **Attempt.** Only APORIA decides: a model in its language, and `aporia prove` or `aporia decide`. A script may write
  models; it may not answer. Each problem gets at most 15 minutes of machine time.
- **What counts.** Settled means the Lean statement is proven or refuted. Nothing else is called progress.

**What came out:** [none of the fifty settled](results.md), as predicted; a finite part of seven decided.

The statements belong to the authors of Formal Conjectures (Apache-2.0); `drawn.json` holds the fifty that were drawn.
