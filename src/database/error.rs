use sea_orm::DbErr;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Database connection error: {0}")]
    ConnectionError(String),

    #[error("Migration error: {0}")]
    MigrationError(String),

    #[error("Query error: {0}")]
    QueryError(String),

    #[error("Transaction error: {0}")]
    TransactionError(String),

    #[error("Record not found: {0}")]
    NotFound(String),

    #[error("Duplicate record: {0}")]
    DuplicateKey(String),

    #[error("Foreign key constraint violation: {0}")]
    ForeignKeyViolation(String),

    #[error("Database error: {0}")]
    Other(String),
}

impl From<DbErr> for DatabaseError {
    fn from(err: DbErr) -> Self {
        match err {
            DbErr::ConnectionAcquire(e) => DatabaseError::ConnectionError(e.to_string()),
            DbErr::TryIntoErr { from, into, source } => {
                DatabaseError::Other(format!(
                    "Type conversion error from {} to {}: {}",
                    from, into, source
                ))
            }
            DbErr::Conn(e) => DatabaseError::ConnectionError(e.to_string()),
            DbErr::Exec(e) => {
                let err_str = e.to_string();
                // Try to classify the error
                if err_str.contains("UNIQUE") || err_str.contains("duplicate") {
                    DatabaseError::DuplicateKey(err_str)
                } else if err_str.contains("FOREIGN KEY") || err_str.contains("foreign key") {
                    DatabaseError::ForeignKeyViolation(err_str)
                } else {
                    DatabaseError::QueryError(err_str)
                }
            }
            DbErr::Query(e) => DatabaseError::QueryError(e.to_string()),
            DbErr::RecordNotFound(e) => DatabaseError::NotFound(e),
            DbErr::Custom(e) => DatabaseError::Other(e),
            DbErr::Type(e) => DatabaseError::Other(e),
            DbErr::Json(e) => DatabaseError::Other(e),
            DbErr::Migration(e) => DatabaseError::MigrationError(e),
            _ => DatabaseError::Other(err.to_string()),
        }
    }
}

// Result type alias for database operations
pub type DbResult<T> = Result<T, DatabaseError>;
