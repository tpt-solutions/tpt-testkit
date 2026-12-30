//! Golden test: the parser's output must match the committed fixture.
//!
//! To accept a new output, run `TPT_UPDATE_GOLDEN=1 cargo test`, then review `tests/fixtures/`
//! in the diff before committing.

use tpt_testkit::tpt_assert_golden;
use {{crate_ident}}::parse_pairs;

#[test]
fn parsed_pairs_match_fixture() {
    let input = "# config\nname = tpt\nversion=1.0\n";
    let pairs = parse_pairs(input).expect("valid input");
    let rendered: String = pairs.iter().map(|(key, value)| format!("{key}: {value}\n")).collect();
    tpt_assert_golden!(rendered, "parse_pairs.expected.txt");
}
