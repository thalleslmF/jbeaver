use crate::db::types::*;
use crate::db::error::DbError;

pub struct QueryExecutor;

impl QueryExecutor {
    pub fn validate(sql: &str) -> Result<(), DbError> {
        let trimmed = sql.trim();
        if trimmed.is_empty() {
            return Err(DbError::Other("Empty SQL query".to_string()));
        }
        Ok(())
    }

    pub fn wrap_count_query(sql: &str) -> String {
        format!("SELECT COUNT(*) FROM ({}) AS _count_wrapper", sql.trim().trim_end_matches(';'))
    }
}
