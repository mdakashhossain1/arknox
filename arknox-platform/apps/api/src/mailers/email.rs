#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;

static test: Dir<'_> = include_dir!("src/mailers/email/test");

/// The message a test send writes, to the signed-in staff member only.
#[must_use]
pub const fn test_template() -> &'static Dir<'static> {
    &test
}
