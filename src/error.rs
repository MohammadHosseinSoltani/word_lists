use thiserror::Error;

#[derive(Error, Debug)]
pub enum WordListsError {
    #[error("Unknown category: '{0}'. Available: {1}")]
    UnknownCategory(String, String),
    #[error("Count must be a positive integer, got {0}")]
    InvalidCount(usize),
    #[error("Requested {requested} unique words, but category '{category}' only has {available}")]
    TooManyUniqueRequested {
        requested: usize,
        category: String,
        available: usize,
    },
    #[error("Pattern list cannot be empty")]
    EmptyPattern,
    #[error("Unknown theme: {0}")]
    UnknownTheme(String),
    #[error("Length must be between 2 and 5, got {0}")]
    InvalidLength(usize),
    #[error("Failed to generate compatible alias after {0} attempts")]
    RetryExhausted(usize),
}
