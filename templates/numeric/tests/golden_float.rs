//! Float-tolerant golden test. Fixture values may differ by up to `epsilon` (absolute or relative)
//! so the test passes on every platform. Use the smallest epsilon that passes; a larger one can
//! hide a regression.

use tpt_testkit::tpt_assert_golden_float;
use {{crate_ident}}::unit_vector;

#[test]
fn unit_vector_matches_fixture() {
    let v = unit_vector(&[3.0, 4.0, 12.0]).expect("non-zero input");
    tpt_assert_golden_float!(v, "unit_vector.expected.json", epsilon = 1e-9);
}
