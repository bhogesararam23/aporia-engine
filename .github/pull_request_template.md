## What and why

<!-- What changes, and the reason. Link the issue: "Fixes #N". -->

## How it was checked

<!-- Run from software/. Tick what you ran; say which one could not run and why. -->

- [ ] `cargo check --workspace --all-targets`
- [ ] `cargo test --release --workspace`
- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --release --workspace --all-targets`
- [ ] a test that fails without this change

## User-visible effects

- [ ] usage text, README or `documentation/` updated where a user would read about it
- [ ] `CHANGELOG.md` has an entry (and a "Record schemas" entry if a written record changed)
- [ ] exit statuses and record formats are unchanged, or the change is described above
