//! Compare the library's output with the exact values for the committed readings.
//! The mean of 2, 4, 4, 4, 5, 5, 7, 9 is 5; its median is (4 + 5) / 2 = 4.5.

use windowstats::{mean, median};

const READINGS: [f64; 8] = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
const EXACT_MEAN: f64 = 5.0;
const EXACT_MEDIAN: f64 = 4.5;

fn main() {
    let (m, med) = (mean(&READINGS), median(&READINGS));
    println!(
        "{{\"n\": {}, \"mean\": {m}, \"median\": {med}, \"exact_mean\": {EXACT_MEAN}, \
         \"exact_median\": {EXACT_MEDIAN}, \"mean_error\": {}, \"median_error\": {}}}",
        READINGS.len(),
        m - EXACT_MEAN,
        med - EXACT_MEDIAN
    );
}
