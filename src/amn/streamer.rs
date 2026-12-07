use std::{
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
};

#[derive(thiserror::Error, Debug, Clone)]
pub enum StreamError {
    #[error("Path '{0}' was not found")]
    NotFound(String),
}

pub trait Streamer: Send {
    fn stream(&self, path: &String) -> Result<Box<dyn BufRead>, StreamError>;
}

pub struct FsStreamer {
    path: PathBuf,
}

impl FsStreamer {
    pub fn new<P>(path: P) -> Self
    where
        P: AsRef<Path>,
    {
        Self {
            path: path.as_ref().into(),
        }
    }
}

impl Streamer for FsStreamer {
    fn stream(&self, path: &String) -> Result<Box<dyn BufRead>, StreamError> {
        let f = std::fs::File::open(self.path.join(path))
            .map_err(|_| StreamError::NotFound(path.clone()))?;
        Ok(Box::new(BufReader::new(f)))
    }
}
