use chrono::{DateTime, Utc};

#[derive(Debug)]
pub struct Snapshot<T> {
    pub value: T,
    pub timestamp: DateTime<Utc>,
}