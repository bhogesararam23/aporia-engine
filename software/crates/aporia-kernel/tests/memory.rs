//! The assembly reads and writes only what it was given: every length of a sum of products, with buffers that are no
//! longer than they have to be. It asserts nothing about the numbers, so that it can run under valgrind, which does not
//! change the processor's rounding mode but does watch every byte that is read or written. CI does.

use aporia_kernel::{Ends, Term, products};

#[test]
fn every_length_stays_inside_its_buffers() {
    // Also more terms than are handed over at once.
    for terms in [0, 1, 2, 3, 31, 32, 33, 64, 65, 100] {
        for n in 0..=9 {
            let sources: Vec<Box<[Ends]>> = (0..terms)
                .map(|t| {
                    let from = f64::from(t) + 1.0;
                    (0..n).map(|j| [from, from + f64::from(j)]).collect()
                })
                .collect();
            let list: Box<[Term<'_>]> = sources
                .iter()
                .map(|s| Term { s, by: [0.5, 1.5] })
                .collect();
            let mut acc: Box<[Ends]> = (0..n).map(|j| [0.0, f64::from(j)]).collect();
            products(&mut acc, &list);
            assert!(acc.iter().all(|e| !e[0].is_nan() && !e[1].is_nan()));
        }
    }
}
