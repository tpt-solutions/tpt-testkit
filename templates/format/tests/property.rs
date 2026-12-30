//! Property tests: every record must survive encode then decode, for any id and any UTF-8 label.
//! `valid_utf8` comes from tpt-testkit and also generates labels with tricky Unicode.

use proptest::prelude::*;
use tpt_testkit::property::{check_round_trip, valid_utf8};
use {{crate_ident}}::{Record, decode, encode};

proptest! {
    #[test]
    fn records_round_trip(id in any::<u32>(), label in valid_utf8()) {
        let record = Record { id, label };
        let outcome = check_round_trip(&record, encode, decode);
        prop_assert!(outcome.is_ok(), "{outcome:?}");
    }
}
