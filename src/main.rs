//! Hash Performance Comparison Library
//! 
//! This library provides utilities for benchmarking SHAKE, SHA2, and SHA3 hash functions.
//! The actual benchmarks are located in the `benches/` directory.

use sha2::{Digest, Sha224, Sha256, Sha384, Sha512};
use sha3::{Sha3_224, Sha3_256, Sha3_384, Sha3_512, Shake128, Shake256};
use sha3::digest::{ExtendableOutput, Update, XofReader};

/// Generate random test data of the specified size
pub fn generate_test_data(size: usize) -> Vec<u8> {
    use rand::{thread_rng, RngCore};
    let mut data = vec![0u8; size];
    thread_rng().fill_bytes(&mut data);
    data
}

/// Hash data using SHA2-224
pub fn hash_sha2_224(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha224::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Hash data using SHA2-256
pub fn hash_sha2_256(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Hash data using SHA2-384
pub fn hash_sha2_384(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha384::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Hash data using SHA2-512
pub fn hash_sha2_512(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha512::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Hash data using SHA3-224
pub fn hash_sha3_224(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha3_224::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Hash data using SHA3-256
pub fn hash_sha3_256(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha3_256::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Hash data using SHA3-384
pub fn hash_sha3_384(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha3_384::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Hash data using SHA3-512
pub fn hash_sha3_512(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha3_512::new();
    Digest::update(&mut hasher, data);
    hasher.finalize().to_vec()
}

/// Generate output using SHAKE128
pub fn shake128_generate(data: &[u8], output_len: usize) -> Vec<u8> {
    let mut hasher = Shake128::default();
    Update::update(&mut hasher, data);
    let mut output = vec![0u8; output_len];
    hasher.finalize_xof().read(&mut output);
    output
}

/// Generate output using SHAKE256
pub fn shake256_generate(data: &[u8], output_len: usize) -> Vec<u8> {
    let mut hasher = Shake256::default();
    Update::update(&mut hasher, data);
    let mut output = vec![0u8; output_len];
    hasher.finalize_xof().read(&mut output);
    output
}

fn main() {
    println!("Hash Performance Comparison Library");
    println!("===================================");
    println!();
    println!("This is a library for benchmarking hash functions.");
    println!("To run benchmarks, use:");
    println!("  cargo bench");
    println!();
    println!("To run a quick test:");
    
    let test_data = generate_test_data(1024);
    
    println!("Generated {} bytes of test data", test_data.len());
    
    let sha2_256_result = hash_sha2_256(&test_data);
    let sha3_256_result = hash_sha3_256(&test_data);
    let shake128_result = shake128_generate(&test_data, 32);
    
    println!("SHA2-256 result (first 8 bytes): {:02x?}", &sha2_256_result[..8]);
    println!("SHA3-256 result (first 8 bytes): {:02x?}", &sha3_256_result[..8]);
    println!("SHAKE128 result (first 8 bytes): {:02x?}", &shake128_result[..8]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_functions() {
        let test_data = b"Hello, World!";
        
        // Test that all hash functions produce output
        assert!(!hash_sha2_224(test_data).is_empty());
        assert!(!hash_sha2_256(test_data).is_empty());
        assert!(!hash_sha2_384(test_data).is_empty());
        assert!(!hash_sha2_512(test_data).is_empty());
        assert!(!hash_sha3_224(test_data).is_empty());
        assert!(!hash_sha3_256(test_data).is_empty());
        assert!(!hash_sha3_384(test_data).is_empty());
        assert!(!hash_sha3_512(test_data).is_empty());
        assert!(!shake128_generate(test_data, 32).is_empty());
        assert!(!shake256_generate(test_data, 32).is_empty());
    }

    #[test]
    fn test_output_lengths() {
        let test_data = b"Test data";
        
        assert_eq!(hash_sha2_224(test_data).len(), 28);  // 224 bits = 28 bytes
        assert_eq!(hash_sha2_256(test_data).len(), 32);  // 256 bits = 32 bytes
        assert_eq!(hash_sha2_384(test_data).len(), 48);  // 384 bits = 48 bytes
        assert_eq!(hash_sha2_512(test_data).len(), 64);  // 512 bits = 64 bytes
        assert_eq!(hash_sha3_224(test_data).len(), 28);  // 224 bits = 28 bytes
        assert_eq!(hash_sha3_256(test_data).len(), 32);  // 256 bits = 32 bytes
        assert_eq!(hash_sha3_384(test_data).len(), 48);  // 384 bits = 48 bytes
        assert_eq!(hash_sha3_512(test_data).len(), 64);  // 512 bits = 64 bytes
        
        // SHAKE functions can generate arbitrary length output
        assert_eq!(shake128_generate(test_data, 16).len(), 16);
        assert_eq!(shake128_generate(test_data, 64).len(), 64);
        assert_eq!(shake256_generate(test_data, 16).len(), 16);
        assert_eq!(shake256_generate(test_data, 64).len(), 64);
    }

    #[test]
    fn test_deterministic() {
        let test_data = b"Deterministic test";
        
        // Same input should always produce same output
        assert_eq!(hash_sha2_256(test_data), hash_sha2_256(test_data));
        assert_eq!(hash_sha3_256(test_data), hash_sha3_256(test_data));
        assert_eq!(shake128_generate(test_data, 32), shake128_generate(test_data, 32));
    }
}