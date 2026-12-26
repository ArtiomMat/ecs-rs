use std::{io::BufRead};

use crate::amn::SharedLoader;

use super::{LoadingParser, ParseError};

/// A simple variant of the parser trait if you don't care about recursive loading.
///
/// `Marker` is for the blanket function implementation, can be ignored.
pub trait BasicParser<Marker = ()>: Send + Sync {
    type Parsed: Sync;

    fn parse(&self, r: &mut dyn BufRead) -> Result<Self::Parsed, ParseError>;
}
//
// impl<F, Parsed> Parser<PhantomData<fn(&mut dyn BufRead) -> Result<Parsed, ParseError>>> for F
// where
//     F: Fn(&mut dyn BufRead) -> Result<Parsed, ParseError> + Send + Sync,
//     Parsed: Sync,
// {
//     type Parsed = Parsed;
//
//     fn parse(&self, r: &mut dyn BufRead) -> Result<Self::Parsed, ParseError> {
//         self(r)
//     }
// }

impl<T, M> LoadingParser<M> for T where T: BasicParser<M> {
    type Parsed = T::Parsed;

    fn parse(
        &self,
        r: &mut dyn BufRead,
        _loader: &SharedLoader,
    ) -> Result<Self::Parsed, ParseError> {
        self.parse(r)
    }
}
