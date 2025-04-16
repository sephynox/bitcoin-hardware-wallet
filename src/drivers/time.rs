extern "C" {
	fn micro_seconds() -> i64;
}

/// Get the current time in microseconds
pub fn get_micro_second_time() -> u64 {
	unsafe { micro_seconds() as u64 }
}
