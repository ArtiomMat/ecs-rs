use std::io::BufRead;

use crate::amn::SharedLoader;

use super::ParseError;

/// A parser.
pub trait LoadingParser<Marker = ()>: Send + Sync {
    type Parsed: Sync;

    fn parse(&self, r: &mut dyn BufRead, loader: &SharedLoader) -> Result<Self::Parsed, ParseError>;
}
