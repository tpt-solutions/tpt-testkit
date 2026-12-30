//! Tests the allocation-failure path of allocator-backed code on the host, using a fixed budget.
//!
//! ```text
//! cargo run -p tpt-testkit --example nostd_budget --features nostd
//! ```

use tpt_testkit::nostd::Budget;

/// Code under test: allocates a buffer for `frames` frames of `frame_len` bytes each.
fn allocate_frames(budget: &Budget, frames: usize, frame_len: usize) -> Result<usize, String> {
    let buffer = budget
        .alloc_vec::<u8>(frames * frame_len, 0)
        .map_err(|e| e.to_string())?;
    Ok(buffer.len())
}

fn main() {
    // A 4 KiB heap, as an embedded target might have.
    let budget = Budget::new(4096);

    println!("small request: {:?}", allocate_frames(&budget, 8, 64));
    println!("large request: {:?}", allocate_frames(&budget, 64, 256));
}
