use std::fs::File;
use std::io::{self, Write, ErrorKind};
use std::path::Path;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) -> io::Result<()> {
    match File::open(path) {
        Ok(mut file) => {
            file.write_all(content.as_bytes())?;
        }
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                let mut file = File::create(path)?;
                file.write_all(content.as_bytes())?;
            } else {
                return Err(error);
            }
        }
    }
    Ok(())
}
