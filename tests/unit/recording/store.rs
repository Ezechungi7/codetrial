//! The SQL conditions the recording statements share.

use super::*;
use crate::recording::Failure;

/// The condition spells the reason inside SQL. If it drifted from the one a
/// failed delivery writes, no retry would find its row.
#[test]
fn reopenable_names_the_reason_a_failed_delivery_records() {
    let reason = format!("'{}'", Failure::Drive.as_str());
    assert!(REOPENABLE.contains(&reason), "{REOPENABLE}");
}
