use std::{env, fs};
use std::path::PathBuf;

fn main() {
    // Tell Cargo that if the given file changes, to rerun this build script.
    println!("cargo:rerun-if-changed=resources/");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest_dir = out_dir.parent().unwrap().parent().unwrap().parent().unwrap().join("resources");

    // Create the destination directory if it doesn't exist
    if !dest_dir.exists() {
        fs::create_dir_all(&dest_dir).unwrap();
    }

    // Copy the resources folder to the target directory
    let resources_path = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("resources");
    if resources_path.exists() {
        for entry in fs::read_dir(&resources_path).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_file() {
                let file_name = path.file_name().unwrap();
                fs::copy(&path, dest_dir.join(file_name)).unwrap();
            }
        }
    }
}
