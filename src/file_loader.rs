use std::{fs, io, path::Path};

use crate::source::Source;

pub fn read_file(path: &Path) -> Result<Source, io::Error> {
    let src = fs::read(path)?;
    Ok(Source::new(src, path.display().to_string()))
}
