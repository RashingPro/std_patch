use crate::{fingerprint::Fingerprint, patch::Patch, utils::ensure_dir};
use std::{
    fs::{create_dir_all, read, remove_dir_all, write},
    path::{Path, PathBuf},
    process::Command
};

pub struct Patcher {
    patches: Vec<Patch>,
    std_src: PathBuf,
    out_dir: PathBuf
}

#[derive(Default)]
pub struct PatcherConfig {
    no_cache: bool
}

impl Patcher {
    /// Expected `std_src` format: `<...>/lib/rustlib/src/rust/library`. See
    /// [`Self::default_std_src`].
    pub fn new(std_src: PathBuf, out_dir: PathBuf) -> Self {
        Self {
            patches: Vec::new(),
            std_src,
            out_dir
        }
    }

    pub fn default_std_src() -> PathBuf {
        let sysroot = Command::new("rustc")
            .args(["--print", "sysroot"])
            .output()
            .unwrap();
        if !sysroot.status.success() {
            panic!("failed to get sysroot: {}", sysroot.status);
        }
        PathBuf::from(std::str::from_utf8(&sysroot.stdout[..]).unwrap().trim())
            .join("lib/rustlib/src/rust/library")
    }

    pub fn default_out_dir() -> PathBuf {
        PathBuf::from("./target/std-patch")
    }

    pub fn add_patch(&mut self, patch: Patch) {
        self.patches.push(patch);
    }
    pub fn add_patches(&mut self, patches: impl IntoIterator<Item = Patch>) {
        for patch in patches {
            self.patches.push(patch);
        }
    }

    /// Patches standard library, returning a path to it.
    pub fn patch(self, config: &PatcherConfig) -> PathBuf {
        ensure_dir(&self.std_src);
        ensure_dir(&self.out_dir);

        let mut fingerprint = Fingerprint::new();
        fingerprint.add_byte(0); // Format version
        fingerprint.add_dir(&self.std_src);
        for patch in &self.patches {
            fingerprint.add_file(
                patch.path.to_str().unwrap().as_bytes(),
                &read(&patch.path).unwrap()
            );
        }
        let hash = fingerprint.finalize();
        let hash = hex::encode(hash);

        let out_dir = self.out_dir.clone().join(hash);

        if !Self::validate_cache(&out_dir, config) {
            if out_dir.exists() {
                remove_dir_all(&out_dir).unwrap();
            }
            Self::create_cache(&self.patches, &self.std_src, &out_dir, config);
        }

        out_dir
    }

    fn validate_cache(out_dir: &Path, config: &PatcherConfig) -> bool {
        if config.no_cache {
            return false;
        }
        if !out_dir.exists() {
            return false;
        }

        let hash_file = out_dir.join("hash.txt");
        if !hash_file.exists() {
            return false;
        }
        let actual_hash = read(&hash_file).unwrap();
        let actual_hash = std::str::from_utf8(&actual_hash);
        let Ok(actual_hash) = actual_hash else {
            return false;
        };
        let mut fingerprint = Fingerprint::new();
        fingerprint.add_byte(0); // Format version
        fingerprint.add_dir(&out_dir.join("library"));
        let expected_hash = fingerprint.finalize();
        let expected_hash = hex::encode(expected_hash);

        actual_hash == expected_hash
    }

    fn create_cache(patches: &[Patch], std_src: &Path, out_dir: &Path, _config: &PatcherConfig) {
        ensure_dir(out_dir);

        let library_dir = out_dir.join("library");
        create_dir_all(&library_dir).unwrap();
        fs_extra::dir::copy(
            std_src,
            &library_dir,
            &fs_extra::dir::CopyOptions::new().content_only(true)
        )
        .unwrap();

        for patch in patches {
            patch.apply(&library_dir);
        }

        let mut fingerprint = Fingerprint::new();
        fingerprint.add_byte(0); // Format version
        fingerprint.add_dir(&library_dir);
        let hash = fingerprint.finalize();
        let hash = hex::encode(hash);
        write(out_dir.join("hash.txt"), hash).unwrap()
    }
}
