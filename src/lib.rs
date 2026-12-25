//! A headless library for patching Rust standard library.
//!
//! # Usage
//! In your library create:
//!
//! ```rust
//! use std::path::PathBuf;
//!
//! const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
//!
//! pub fn patches_dir() -> PathBuf {
//!     PathBuf::from(CRATE_DIR).join("std-patches")
//! }
//! ```
//!
//! It is important that `env!("CARGO_MANIFEST_DIR")` is located in the same library which defines
//! patches.
//!
//! Create a script for patching:
//!
//! ```rust
//! use std_patch::{
//!     patch::Patch,
//!     patcher::{Patcher, PatcherConfig}
//! };
//!
//! fn main() {
//!     let mut patcher = Patcher::new(Patcher::default_std_src(), Patcher::default_out_dir());
//!     let patches_dir = your_library::std_patch::patches_dir();
//!     patcher.add_patches(Patch::read_from_dir(&patches_dir));
//!     let patched = patcher.patch(&PatcherConfig::default());
//!     println!("{}", patched);
//! }
//! ```
//!
//! Set `__CARGO_TESTS_ONLY_SRC_ROOT` environment variable to value printed by the script (it may
//! print relative path and Cargo requires absolute).
//!
//! In `.cargo/config.toml`:
//!
//! ```toml
//! [unstable]
//! build-std = ["core", "std", "whatever_standard_library_crate_you_patched"]
//! ```

pub mod fingerprint;
pub mod patch;
pub mod patcher;
mod utils;
