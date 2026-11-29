use std::{io::BufRead, marker::PhantomData};

use crate::asset::parser::Parser;

/// `Marker` is for the blanket function implementation, can be ignored.
pub trait Streamer<Marker = ()> {
    type Parsed;

    fn stream<P>(&mut self, parser: &mut dyn Parser<Parsed = P>) ->
}
