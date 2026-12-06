use std::{io::{self, BufRead}, marker::PhantomData};

#[derive(thiserror::Error, Debug, Clone)]
pub enum ParseError {
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
    #[error("IO error: {0}")]
    Reader(io::ErrorKind),
}

impl Into<ParseError> for io::Error {
    fn into(self) -> ParseError {
        ParseError::Reader(self.kind())
    }
}

/// `Marker` is for the blanket function implementation, can be ignored.
pub trait Parser<Marker = ()>: Send + Sync {
    type Parsed: Sync;

    fn parse(&self, r: &mut dyn BufRead) -> Result<Self::Parsed, ParseError>;
}

// impl<F, Parsed> Parser<PhantomData<fn(&mut dyn BufRead) -> Result<Parsed, ParserError>>> for F
// where
//     F: FnMut(&mut dyn BufRead) -> Result<Parsed, ParserError>,
//     Parsed: Sync,
// {
//     type Parsed = Parsed;
//
//     fn parse(&mut self, r: &mut dyn BufRead) -> Result<Self::Parsed, ParserError>
//     {
//         self(r)
//     }
// }

pub struct FailingParser<T>(PhantomData<fn() -> T>);

/// Always fails with [`ParserError::InvalidFormat`]
impl<T> FailingParser<T> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> Parser for FailingParser<T> where T: Sync {
    type Parsed = T;

    fn parse(&self, _: &mut dyn BufRead) -> Result<T, ParseError> {
        Err(ParseError::InvalidFormat(format!("Failing parser invoked for {}", std::any::type_name::<T>())))
    }
}
