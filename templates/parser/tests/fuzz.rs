//! Fuzz test: the parser must never panic. The engine runs in-process, so this works on stable.
//!
//! Raise the iteration count locally for a longer search. A crash is reported with the input that
//! caused it, which you can add to `tests/fixtures/` as a regression.

use tpt_testkit::fuzz::Engine;
use {{crate_ident}}::parse_pairs;

#[test]
fn parser_never_panics() {
    let mut engine = Engine::new(1, vec![b"name = tpt\n".to_vec()]);
    engine.run(20_000, |data| {
        // Report the kind of outcome, so inputs that reach a new outcome are kept for mutation.
        match std::str::from_utf8(data) {
            Err(_) => vec![0],
            Ok(text) => match parse_pairs(text) {
                Ok(pairs) => vec![1, pairs.len().min(16) as u64],
                Err(_) => vec![2],
            },
        }
    });
    assert!(
        engine.crashes().is_empty(),
        "parser panicked: {:?}",
        engine.crashes()
    );
}
