use std::io::BufRead;

use super::StreamError;

pub trait Streamer: Send {
    fn stream(&self, path: &String) -> Result<Box<dyn BufRead>, StreamError>;
}
