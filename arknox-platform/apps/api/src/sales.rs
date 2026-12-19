//! The sales service: leads and quotations. It calls billing and the platform core only
//! through functions and never reads billing tables.

pub mod acceptance;
pub mod content;
pub mod leads;
pub mod link;
pub mod mail;
pub mod quotations;
pub mod render;
