use std::{
    io::{self, BufRead},
    marker::PhantomData,
};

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

/// `Marker` is for the blanket function implementation, can be ignored.
pub trait Parser<Marker = ()>: Send + Sync {
    type Parsed: Sync;

    fn parse(&self, r: &mut dyn BufRead) -> Result<Self::Parsed, ParseError>;
}

impl<F, Parsed> Parser<PhantomData<fn(&mut dyn BufRead) -> Result<Parsed, ParseError>>> for F
where
    F: Fn(&mut dyn BufRead) -> Result<Parsed, ParseError> + Send + Sync,
    Parsed: Sync,
{
    type Parsed = Parsed;

    fn parse(&self, r: &mut dyn BufRead) -> Result<Self::Parsed, ParseError>
    {
        self(r)
    }
}

/// Always fails with [`ParseError::InvalidFormat`]
pub struct FailingParser<T>(PhantomData<fn() -> T>);

impl<T> FailingParser<T> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> Parser for FailingParser<T>
where
    T: Sync,
{
    type Parsed = T;

    fn parse(&self, _: &mut dyn BufRead) -> Result<T, ParseError> {
        Err(ParseError::InvalidFormat(format!(
            "Failing parser invoked for {}",
            std::any::type_name::<T>()
        )))
    }
}
