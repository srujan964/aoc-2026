use std::{fs::File, io::Read, path::PathBuf};

use anyhow::{Result, anyhow};

pub fn read_input(filename: &str) -> Result<Vec<u8>> {
    let mut file = File::open(PathBuf::from("src/inputs").join(filename))?;
    let mut buf: Vec<u8> = vec![];
    file.read_to_end(&mut buf)?;
    Ok(buf)
}

pub fn as_string(buf: Vec<u8>) -> Result<String> {
    String::from_utf8(buf).map_err(|_| anyhow!("input data needs to be a utf8 string"))
}
