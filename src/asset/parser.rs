use std::{io::{self, BufRead}, marker::PhantomData};

#[derive(thiserror::Error, Debug)]
pub enum ParserError {
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
    #[error("IO error: {0}")]
    Reader(#[from] io::Error),
}

/// `Marker` is for the blanket function implementation, can be ignored.
pub trait Parser<Marker = ()>: Send + Sync {
    type Parsed: Sync;

    fn parse(&mut self, r: &mut dyn BufRead) -> Result<Self::Parsed, ParserError>;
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

    fn parse(&mut self, _: &mut dyn BufRead) -> Result<T, ParserError> {
        Err(ParserError::InvalidFormat(format!("Failing parser invoked for {}", std::any::type_name::<T>())))
    }

}
