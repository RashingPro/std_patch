use flickzeug::{
    Patch as FPatch,
    fs::{DirApplyOptions, apply_patch_dir}
};
use std::{
    fs::read,
    path::{Path, PathBuf}
};
use walkdir::WalkDir;

pub struct Patch {
    pub path: PathBuf
}

impl Patch {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn apply(&self, library_dir: &Path) {
        let patch_bytes = read(&self.path).unwrap();
        let patch = FPatch::from_bytes(&patch_bytes).unwrap();

        let mut options = DirApplyOptions::default();
        options.apply_config.fuzzy_config.max_fuzz = 0;
        options.write_rejects = false;

        let report = apply_patch_dir(library_dir, &patch, &options).unwrap();

        if report.iter().any(|file| file.outcome.is_failure()) {
            panic!("failed to apply patch {}: {report:#?}", self.path.display());
        }
    }

    pub fn read_from_dir(dir: &Path) -> Vec<Self> {
        let mut result = Vec::new();
        for file in WalkDir::new(dir).sort_by_file_name() {
            let file = file.unwrap();
            if file.file_type().is_symlink() {
                panic!("symlinks are not supported");
            }
            if file.file_type().is_file() {
                result.push(Self::new(file.into_path()));
            }
        }
        result
    }
}
