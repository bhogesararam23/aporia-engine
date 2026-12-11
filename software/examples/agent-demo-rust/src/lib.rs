//! Summary statistics for a window of sensor readings.
//!
//! The project documents the **median** as the usual one: the middle reading when the count is
//! odd, and the average of the two middle readings when it is even. The even case below is the
//! defect.

/// The arithmetic mean of the readings. Panics on an empty window.
pub fn mean(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "no readings");
    values.iter().sum::<f64>() / values.len() as f64
}

/// The median of the readings. Panics on an empty window.
pub fn median(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "no readings");
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("readings are numbers"));
    sorted[sorted.len() / 2]
}
