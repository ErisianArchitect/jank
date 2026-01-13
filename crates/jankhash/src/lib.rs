use jankcore::lowlevel::align::Align8;


#[derive(Debug, Clone)]
pub struct Hasher { 
    hasher: blake3::Hasher,
}

impl Hasher {
    pub fn new() -> Self {
        // Default hasher is just fine for this use-case.
        Self { hasher: blake3::Hasher::new() }
    }
    
    pub fn update(&mut self, bytes: &[u8]) -> &mut Self {
        self.hasher.update(bytes);
        self
    }
    
    pub fn reset(&mut self) -> &mut Self {
        self.hasher.reset();
        self
    }
    
    pub fn finish(&self) -> u64 {
        self.hasher.finalize();
        let mut xof = self.hasher.finalize_xof();
        let mut buf = Align8([0u8; 8]);
        xof.fill(&mut buf.0);
        // from_be_bytes so that the output matches hex representation.
        u64::from_be_bytes(buf.0)
    }
    
    /// Updates the hasher with `bytes`, gets the hash for return, and finally resets if `reset` is `true`..
    pub fn oneshot(&mut self, bytes: &[u8], reset: bool) -> u64 {
        self.update(bytes);
        let result = self.finish();
        if reset {
            self.reset();
        }
        result
    }
}

// fn test() {
//     let mut hasher = blake3::Hasher::new();
//     hasher.update(b"test-key");
//     let mut xof = hasher.finalize_xof();
//     let mut buf = [0u8; 8];
//     xof.fill(&mut buf);
//     let hash_id = u64::from_be_bytes(buf);
// }

#[cfg(test)]
mod tests {
    use super::*;
    
    const SIZE: usize = size_of::<Hasher>();
    
    #[test]
    #[ignore]
    fn quick_sandbox() {
        // Delete code after use.
        println!("{SIZE}");
    }
    
    #[test]
    fn hasher_test() {
        let mut hasher = Hasher::new();
        let hash = hasher.oneshot(b"really-long-key-that-would-be-rare, but nonetheless, I would like to test it.", true);
        for _ in 0..10 {
            let next_hash = hasher.oneshot(b"really-long-key-that-would-be-rare, but nonetheless, I would like to test it.", true);
            assert_eq!(hash, next_hash);
        }
    }
}