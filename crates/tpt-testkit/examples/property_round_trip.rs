//! Checks an encode and decode pair with `check_round_trip`, once with a correct codec and once
//! with a codec that writes little-endian and reads big-endian.
//!
//! ```text
//! cargo run -p tpt-testkit --example property_round_trip --features property
//! ```

use tpt_testkit::property::check_round_trip;

fn decode(bytes: &[u8]) -> Result<u32, String> {
    let array = <[u8; 4]>::try_from(bytes).map_err(|e| e.to_string())?;
    Ok(u32::from_be_bytes(array))
}

fn main() {
    let value: u32 = 0xDEAD_BEEF;

    let correct = check_round_trip(&value, |v: &u32| v.to_be_bytes().to_vec(), decode);
    println!("correct codec: {correct:?}");

    let broken = check_round_trip(&value, |v: &u32| v.to_le_bytes().to_vec(), decode);
    println!("broken codec: {broken:?}");
}
