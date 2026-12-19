//! The mail settings contract; it mirrors `apps/admin/src/data/mail.ts`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::staff::timestamp;
use crate::{
    email::{MailState, Purpose},
    models::{mail_connections, mail_senders},
};

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SecretResponse {
    pub set: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LastSendResponse {
    pub at: String,
    pub ok: bool,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailConnectionResponse {
    pub pid: String,
    pub name: String,
    pub host: String,
    pub port: i32,
    pub encryption: String,
    pub username: String,
    /// Whether a password is stored; the password itself is never sent back.
    pub password: SecretResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_send: Option<LastSendResponse>,
}

impl MailConnectionResponse {
    #[must_use]
    pub fn new(row: &mail_connections::Model) -> Self {
        Self {
            pid: row.pid.to_string(),
            name: row.name.clone(),
            host: row.host.clone(),
            port: row.port,
            encryption: row.encryption.clone(),
            username: row.username.clone(),
            password: SecretResponse {
                set: true,
                updated_at: Some(timestamp(row.password_updated_at)),
            },
            last_send: row
                .last_send_at
                .zip(row.last_send_ok)
                .map(|(at, ok)| LastSendResponse {
                    at: timestamp(at),
                    ok,
                }),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailSenderResponse {
    pub pid: String,
    pub from_name: String,
    pub from_address: String,
    /// Empty when replies go to the from address.
    pub reply_to: String,
    /// The public id of its connection.
    pub connection: String,
    pub is_default: bool,
    pub on: bool,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailSettingsResponse {
    pub connections: Vec<MailConnectionResponse>,
    pub senders: Vec<MailSenderResponse>,
    /// Purpose to the public id of its sender; a purpose left out uses the default.
    pub purposes: BTreeMap<String, String>,
}

impl MailSettingsResponse {
    #[must_use]
    pub fn new(state: &MailState) -> Self {
        let sender = |row: &mail_senders::Model| MailSenderResponse {
            pid: row.pid.to_string(),
            from_name: row.from_name.clone(),
            from_address: row.from_address.clone(),
            reply_to: row.reply_to.clone().unwrap_or_default(),
            connection: state
                .connection(row.connection_id)
                .map(|connection| connection.pid.to_string())
                .unwrap_or_default(),
            is_default: row.is_default,
            on: row.enabled,
        };
        Self {
            connections: state
                .connections
                .iter()
                .map(MailConnectionResponse::new)
                .collect(),
            senders: state.senders.iter().map(sender).collect(),
            purposes: Purpose::ALL
                .into_iter()
                .filter_map(|purpose| {
                    state
                        .assigned(purpose)
                        .map(|row| (purpose.as_str().to_owned(), row.pid.to_string()))
                })
                .collect(),
        }
    }
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailSenderInput {
    pub from_name: String,
    pub from_address: String,
    #[serde(default)]
    pub reply_to: String,
    pub connection: String,
    pub on: bool,
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailConnectionInput {
    pub name: String,
    pub host: String,
    pub port: i64,
    pub encryption: String,
    pub username: String,
    /// Left out to keep the stored password. Needed when the server, port, username
    /// or encryption changes, so a stored password never goes to a new place.
    #[serde(default)]
    #[ts(optional)]
    pub password: Option<String>,
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MailPurposesInput {
    pub purposes: BTreeMap<String, String>,
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CodeInput {
    pub code: String,
}
