use std::fmt;
use std::io::{Cursor, Write};

use base64::{Engine, engine::general_purpose::STANDARD};
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagingError(String);

impl fmt::Display for PackagingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ZIP package cannot be written: {}", self.0)
    }
}

impl std::error::Error for PackagingError {}

pub fn package(xml_file_name: &str, xml: &str) -> Result<String, PackagingError> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    archive
        .start_file(xml_file_name, options)
        .and_then(|()| archive.write_all(xml.as_bytes()).map_err(ZipError::Io))
        .and_then(|()| archive.finish())
        .map(|zip| STANDARD.encode(zip.into_inner()))
        .map_err(|error| PackagingError(error.to_string()))
}
