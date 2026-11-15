use std::{fs, io, path::Path};

use crate::source::Source;

pub fn read_file(path: &Path) -> Result<Source, io::Error> {
    let src = fs::read(path)?;
    Ok(Source::new(src, path.display().to_string()))
}

pub fn write_file(path: &Path, content: String) -> Result<(), io::Error> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, content)?;
    Ok(())
}
