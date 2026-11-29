use std::{io::BufRead, marker::PhantomData};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Invalid format")]
    InvalidFormat(String),

}

/// `Marker` is for the blanket function implementation, can be ignored.
pub trait Parser<Marker = ()> {
    type Parsed;

    fn parse<R>(&mut self, r: R) -> Self::Parsed
    where
        R: BufRead;
}

impl<F, A, Parsed> Parser<PhantomData<fn(A) -> Parsed>> for F
where
    F: FnMut(A) -> Parsed,
    A: BufRead,
{
    type Parsed = Parsed;

    fn parse<R>(&mut self, r: R) -> Self::Parsed
    where
        R: BufRead,
    {
        self.parse(r)
    }
}
