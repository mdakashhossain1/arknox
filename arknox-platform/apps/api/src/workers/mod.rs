//! Background jobs. Mail is queued by Loco; app-specific workers are registered in `app.rs`.

pub mod jobs;
pub mod staff_mail;
