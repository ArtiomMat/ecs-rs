use std::{io::BufRead, marker::PhantomData};

use super::{ParseError, BasicParser};

/// Always fails with [`ParseError::InvalidFormat`]
pub struct FailingParser<T>(PhantomData<fn() -> T>);

impl<T> FailingParser<T> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> BasicParser for FailingParser<T>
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
