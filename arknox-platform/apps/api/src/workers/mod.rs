//! Background jobs. App-specific workers are registered in `app.rs`.
//!
//! Everything goes through the jobs outbox (`crate::jobs`); `jobs::JobWorker` is the
//! only Loco worker, and it carries a job pid and nothing else.

pub mod jobs;
