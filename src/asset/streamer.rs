use std::{io::BufRead};

#[derive(thiserror::Error, Debug, Clone)]
pub enum StreamError {
    #[error("Path '{0}' was not found")]
    NotFound(String)
}

pub trait Streamer: Send {
    fn stream(&mut self, path: &String) -> Result<Box<dyn BufRead>, StreamError>;
}
