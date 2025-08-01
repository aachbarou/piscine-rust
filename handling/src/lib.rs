use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)         
        .create(true)       
        .truncate(true)      
        .open(path).unwrap();

    file.write_all(content.as_bytes());
    Ok(())
}
