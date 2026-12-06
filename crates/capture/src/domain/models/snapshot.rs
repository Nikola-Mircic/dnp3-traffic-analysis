use chrono::{DateTime, Utc};

pub struct Snapshot<T> {
    pub value: T,
    pub timestamp: DateTime<Utc>,
}