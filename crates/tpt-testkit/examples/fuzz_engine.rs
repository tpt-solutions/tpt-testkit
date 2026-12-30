//! Runs the in-process fuzz engine against a target with a planted bug.
//!
//! The engine has to find the bug by mutating the seed, which has no `"]` pair in it. Run with:
//!
//! ```text
//! cargo run -p tpt-testkit --example fuzz_engine --features fuzz
//! ```

use std::panic;

use tpt_testkit::fuzz::Engine;

fn target(data: &[u8]) -> Vec<u64> {
    if data.windows(2).any(|pair| pair == b"\"]") {
        panic!("unbalanced quote before ]");
    }
    // Report a coarse feature so inputs of new lengths are kept for further mutation.
    vec![data.len().min(64) as u64]
}

fn main() {
    // The target panics on every input that reaches the bug, and the default hook prints each one.
    // Silence it for the run; the crashes are printed below.
    panic::set_hook(Box::new(|_| {}));

    let mut engine = Engine::new(42, vec![b"[\"a\"]".to_vec()]);
    engine.run(50_000, target);

    println!("executions: {}", engine.executions());
    println!("corpus entries: {}", engine.corpus().len());
    println!("distinct features: {}", engine.features_seen());
    let crashes = engine.crashes();
    println!("distinct crashing inputs: {}", crashes.len());
    if let Some(shortest) = crashes.iter().min_by_key(|crash| crash.input.len()) {
        println!(
            "shortest crash: {:?} ({})",
            String::from_utf8_lossy(&shortest.input),
            shortest.message
        );
    }
}
