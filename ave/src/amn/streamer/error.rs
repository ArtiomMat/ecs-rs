#[derive(thiserror::Error, Debug, Clone)]
pub enum StreamError {
    #[error("Path '{0}' was not found")]
    NotFound(String),
}
