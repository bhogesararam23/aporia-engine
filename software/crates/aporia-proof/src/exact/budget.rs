//! How much exact arithmetic one attempt may do.
//!
//! Numbers without rounding grow. After a few rounds of `x = r * x * (1 - x)` a formula has thousands of
//! digits, and an attempt that would take hours must end like one that finds nothing. The budget is
//! counted in products of two 32-bit digits and not in seconds, so a proof comes out the same on a
//! slow machine.

use std::cell::Cell;

thread_local! {
    static LEFT: Cell<u64> = const { Cell::new(0) };
}

/// Run `f` with this much work allowed. Returns what it found and how much was used.
pub fn with_budget<T>(most: u64, f: impl FnOnce() -> T) -> (T, u64) {
    let before = LEFT.replace(most);
    let out = f();
    let left = LEFT.replace(before);
    (out, most - left)
}

/// Pay for some work, or learn that there is nothing left. It stays that way until the attempt ends.
pub fn spend(work: usize) -> Option<()> {
    LEFT.with(|left| {
        let rest = left.get().checked_sub(work as u64);
        left.set(rest.unwrap_or(0));
        rest.filter(|r| *r > 0).map(|_| ())
    })
}
