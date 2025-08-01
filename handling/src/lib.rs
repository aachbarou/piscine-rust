use std::fs::OpenOptions;
use std::io::{ Write};
use std::path::Path;
use std::io;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}