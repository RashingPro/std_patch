use sha2::{Digest, Sha256};
use std::path::Path;
use walkdir::WalkDir;

pub struct Fingerprint(Sha256);

impl Default for Fingerprint {
    fn default() -> Self {
        Self::new()
    }
}

impl Fingerprint {
    pub fn new() -> Self {
        Self(Sha256::new())
    }

    pub fn add_bytes(&mut self, bytes: &[u8]) {
        Digest::update(&mut self.0, bytes);
    }

    pub fn add_byte(&mut self, byte: u8) {
        self.add_bytes(&[byte]);
    }

    pub fn add_file(&mut self, path: &[u8], content: &[u8]) {
        self.add_bytes(&(path.len() as u64).to_le_bytes());
        self.add_bytes(path);
        self.add_bytes(&(content.len() as u64).to_le_bytes());
        self.add_bytes(content);
    }

    pub fn add_dir(&mut self, path: &Path) {
        for entry in WalkDir::new(path).sort_by_file_name() {
            let entry = entry.unwrap();
            let ty = entry.file_type();

            if ty.is_symlink() {
                panic!("symlinks are not supported");
            }

            if ty.is_file() {
                self.add_file(
                    entry.relative_path().to_str().unwrap().as_bytes(),
                    &std::fs::read(entry.path()).unwrap()
                );
            }
        }
    }

    pub fn finalize(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}
