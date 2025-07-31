use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::Path;

pub fn open_or_create<P: AsRef<Path>>(path: P, content: &str) -> File {
    let file_result = File::open(&path);
    match file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {
                let mut file = File::create(&path).expect("Failed to create the file.");
                file.write_all(content.as_bytes())
                    .expect("failed to write file.");
                file
            }
            other_error => {
                panic!("kayn Error  {:?}", other_error);
            }
        },
    }
}