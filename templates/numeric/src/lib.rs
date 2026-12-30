//! Numeric code under test: scaling vectors to unit length.

/// Returns `v / |v|`, or `None` when the vector is empty, all zeros, or not finite.
#[must_use]
pub fn unit_vector(v: &[f64]) -> Option<Vec<f64>> {
    let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm == 0.0 || !norm.is_finite() {
        return None;
    }
    Some(v.iter().map(|x| x / norm).collect())
}
