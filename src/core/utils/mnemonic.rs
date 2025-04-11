use bdk_wallet::bip39::Mnemonic;

use crate::drivers::random;

/// Generates a new mnemonic with the specified word count
pub fn generate_mnemonic(word_count: u16) -> Mnemonic {
	// Determine the entropy size based on word count
	// 16 bytes (128 bits) for 12 words
	// 32 bytes (256 bits) for 24 words
	let entropy_size = match word_count {
		12 => 16,
		24 => 32,
		_ => 32, // Default to 24 words
	};

	// Generate random entropy
	let mut entropy = [0u8; 32]; // Max size
	let entropy_slice = &mut entropy[0..entropy_size];

	// Fill with random data
	for byte in entropy_slice.iter_mut() {
		*byte = random::random_u32() as u8;
	}

	// Log the entropy size to verify
	log::debug!(
		"Using entropy_slice of size {} for {}-word mnemonic",
		entropy_slice.len(),
		word_count
	);

	// Use a separate scope to limit the lifetime of temporary objects
	let mnemonic_result = { Mnemonic::from_entropy(entropy_slice) };

	match mnemonic_result {
		Ok(mnemonic) => {
			// Log the first few words of the mnemonic for debugging
			let mnemonic_str = mnemonic.to_string();
			let words: Vec<&str> = mnemonic_str.split_whitespace().collect();
			log::info!(
				"Generated {} word mnemonic (actual words: {})",
				word_count,
				words.len()
			);

			// Log the first few words to verify
			if !words.is_empty() {
				let preview = if words.len() > 3 {
					format!(
						"{}... (and {} more)",
						words[0..3].join(" "),
						words.len() - 3
					)
				} else {
					words.join(" ")
				};
				log::debug!("Mnemonic preview: {}", preview);
			}

			mnemonic
		}
		Err(e) => {
			log::error!("Failed to generate mnemonic: {}", e);
			// Fallback to a default mnemonic (should never happen)
			Mnemonic::from_entropy(&[0; 32]).unwrap()
		}
	}
}
