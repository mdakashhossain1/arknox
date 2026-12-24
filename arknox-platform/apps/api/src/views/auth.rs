use serde::{Deserialize, Serialize};

use crate::{
    activity::Device,
    birthdays::Birthday,
    dtos::staff::timestamp,
    models::_entities::{client_sign_ins, users},
};

/// The signed-in person as the panel reads it. Each flag is its own fact the panel shows.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Deserialize, Serialize)]
pub struct CurrentResponse {
    pub pid: String,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
    pub language: String,
    /// The person's own phone number in E.164 form.
    pub phone: Option<String>,
    /// Whether the number was checked with a texted code.
    pub phone_verified: bool,
    /// The ISO 3166 alpha-2 country the number was entered under.
    pub phone_country: Option<String>,
    /// Whether `GET /auth/current/avatar` has a photo to show.
    pub has_avatar: bool,
    /// The birthday the person gave, if any: month, day and maybe the year.
    pub birthday: Option<Birthday>,
    /// Whether a wish is mailed on the birthday.
    pub birthday_mail: bool,
}

impl CurrentResponse {
    #[must_use]
    pub fn new(user: &users::Model) -> Self {
        Self {
            pid: user.pid.to_string(),
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified: user.email_verified_at.is_some(),
            language: user.language.clone(),
            phone: user.phone.clone(),
            phone_verified: user.phone_verified_at.is_some(),
            phone_country: user.phone_country.clone(),
            has_avatar: user.avatar_file_id.is_some(),
            birthday: Birthday::of(user),
            birthday_mail: user.birthday_mail,
        }
    }
}

/// One of the person's own sign-ins, with no address of any kind.
#[derive(Debug, Serialize)]
pub struct SignInResponse {
    pub at: String,
    /// ISO 3166 alpha-2, which the panel names in its language; `null` when not known.
    pub country: Option<String>,
    pub device: Option<Device>,
}

impl From<client_sign_ins::Model> for SignInResponse {
    fn from(row: client_sign_ins::Model) -> Self {
        Self {
            at: timestamp(row.created_at),
            country: row.country,
            device: row.device.as_deref().and_then(Device::parse),
        }
    }
}
