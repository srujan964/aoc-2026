use std::{fs::File, io::Read, path::PathBuf};

use anyhow::Result;

pub fn read_input(filename: &str) -> Result<Vec<u8>> {
    let mut file = File::open(PathBuf::from("src/inputs").join(filename))?;
    let mut buf: Vec<u8> = vec![];
    file.read_to_end(&mut buf)?;
    Ok(buf)
}
