use std::io;

#[derive(thiserror::Error, Debug, Clone)]
pub enum ParseError {
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
    #[error("IO error: {0}")]
    Reader(io::ErrorKind),
}

impl From<io::Error> for ParseError {
    fn from(value: io::Error) -> Self {
        ParseError::Reader(value.kind())
    }
}
