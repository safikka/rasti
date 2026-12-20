use thiserror::Error;

#[derive(Debug, Error)]
pub enum RastiError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Invalid request payload: {0}")]
    InvalidRequest(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Telecom link inactive or route not found: {0}")]
    LinkUnavailable(String),

    #[error("Transaction timed out after {0}s")]
    Timeout(u64),

    #[error("Internal protocol/codec error: {0}")]
    Internal(String),
}

impl RastiError {
    /// Mapping error to clarification int JSON
    pub fn telemetry_code(&self) -> i32 {
        match self {
            RastiError::InvalidRequest(_) => 1, // ErrUserInvalidHit
            RastiError::Database(_) => 2,       // ErrDatabaseIssue
            _ => 3,                             // ErrInternalCrash
        }
    }
}
