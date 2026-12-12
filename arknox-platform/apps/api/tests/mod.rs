// The test server is not Sync, and tests never move these futures across threads.
#![allow(clippy::future_not_send)]

mod models;
mod requests;
mod tasks;
mod workers;
