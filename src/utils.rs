use std::{
    fs::{create_dir_all, exists, metadata},
    path::Path
};

pub fn ensure_dir(path: &Path) {
    if !exists(path).unwrap() {
        create_dir_all(path).unwrap();
    }
    if !metadata(path).unwrap().is_dir() {
        panic!("{} is not a directory", path.display());
    }
}
