//! The tests the project has: they check the mean and the median of an odd window, not the even case.

use windowstats::{mean, median};

#[test]
fn the_mean_of_1_2_3_is_2() {
    assert_eq!(mean(&[1.0, 2.0, 3.0]), 2.0);
}

#[test]
fn the_median_of_an_odd_window_is_the_middle_reading() {
    assert_eq!(median(&[9.0, 1.0, 5.0]), 5.0);
}

#[test]
fn the_median_ignores_order() {
    assert_eq!(median(&[3.0, 1.0, 2.0]), median(&[1.0, 2.0, 3.0]));
}
