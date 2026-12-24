//! The ZIP of a month: its rows as CSV, and a manifest to check them by.

use std::{
    fmt::Write as _,
    io::{Cursor, Read, Write as _},
};

use chrono::SecondsFormat;
use loco_rs::prelude::*;
use sea_orm::{QueryOrder, QuerySelect};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

use super::{Month, BATCH};
use crate::models::_entities::activity_events;

const MANIFEST: &str = "manifest.json";
const CSV_HEADER: &str = "pid,event,count,first_at,last_at,actor_kind,actor_pid,\
                          organization_pid,subject_pid,network,country,device,over_limit\n";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    format: u8,
    month: String,
    /// Which file of this month it is, from 1.
    version: i32,
    /// Whether the month's days were over: no later version follows.
    last: bool,
    time_zone: String,
    file: String,
    rows: i64,
    bytes: u64,
    sha256: String,
}

pub(super) struct Packed {
    pub bytes: Vec<u8>,
    pub rows: i64,
    /// When its first and last rows happened.
    pub times: Option<(DateTimeWithTimeZone, DateTimeWithTimeZone)>,
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

fn csv_name(month: &str) -> String {
    format!("activity-{month}.csv")
}

/// Every field is an id, a fixed word, a number, a time or a network, so none needs quotes.
fn csv_line(row: &activity_events::Model) -> String {
    let time = |at: DateTimeWithTimeZone| at.to_utc().to_rfc3339_opts(SecondsFormat::Micros, true);
    let pid = |pid: Option<Uuid>| pid.map_or_else(String::new, |pid| pid.to_string());
    format!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
        row.pid,
        row.event,
        row.count,
        time(row.created_at),
        time(row.last_at),
        row.actor_kind,
        row.actor_pid,
        pid(row.organization_pid),
        pid(row.subject_pid),
        row.network.as_deref().unwrap_or_default(),
        row.country.as_deref().unwrap_or_default(),
        row.device.as_deref().unwrap_or_default(),
        row.over_limit,
    )
}

pub(super) async fn pack(
    db: &DatabaseConnection,
    month: Month,
    version: i32,
    is_last: bool,
) -> Result<Packed> {
    let broken = |err: &dyn std::fmt::Display| Error::Message(format!("could not zip: {err}"));
    let options = SimpleFileOptions::default().large_file(true);
    let name = csv_name(&month.name());
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut digest = Sha256::new();
    let mut size = 0;
    let mut rows = 0;
    let mut last = 0;
    let mut times: Option<(DateTimeWithTimeZone, DateTimeWithTimeZone)> = None;
    zip.start_file(name.as_str(), options)
        .map_err(|err| broken(&err))?;
    let mut text = CSV_HEADER.to_owned();
    loop {
        let batch = activity_events::Entity::find()
            .filter(month.rows())
            .filter(activity_events::Column::Id.gt(last))
            .order_by_asc(activity_events::Column::Id)
            .limit(BATCH)
            .all(db)
            .await?;
        for row in &batch {
            text.push_str(&csv_line(row));
            last = row.id;
            rows += 1;
            let (from, to) = times.unwrap_or((row.created_at, row.last_at));
            times = Some((from.min(row.created_at), to.max(row.last_at)));
        }
        digest.update(text.as_bytes());
        size += text.len() as u64;
        zip.write_all(text.as_bytes()).map_err(|err| broken(&err))?;
        text.clear();
        if (batch.len() as u64) < BATCH {
            break;
        }
    }
    let manifest = Manifest {
        format: 1,
        month: month.name(),
        version,
        last: is_last,
        time_zone: "UTC".to_owned(),
        file: name,
        rows,
        bytes: size,
        sha256: hex(&digest.finalize()),
    };
    zip.start_file(MANIFEST, options)
        .map_err(|err| broken(&err))?;
    zip.write_all(&serde_json::to_vec_pretty(&manifest)?)
        .map_err(|err| broken(&err))?;
    let bytes = zip.finish().map_err(|err| broken(&err))?.into_inner();
    Ok(Packed { bytes, rows, times })
}

/// The rows of an archive's CSV, when its manifest says the same.
pub(super) fn counted(zip: &[u8], month: &str) -> Option<i64> {
    let mut zip = ZipArchive::new(Cursor::new(zip)).ok()?;
    let manifest: Manifest = serde_json::from_reader(zip.by_name(MANIFEST).ok()?).ok()?;
    let mut csv = zip.by_name(&csv_name(month)).ok()?;
    let mut digest = Sha256::new();
    let (mut size, mut lines) = (0_u64, 0_i64);
    let mut chunk = vec![0_u8; 64 * 1024];
    loop {
        let read = csv.read(&mut chunk).ok()?;
        if read == 0 {
            break;
        }
        digest.update(&chunk[..read]);
        size += read as u64;
        lines += chunk[..read]
            .iter()
            .map(|byte| i64::from(*byte == b'\n'))
            .sum::<i64>();
    }
    let rows = lines - 1;
    (manifest.month == month
        && manifest.rows == rows
        && manifest.bytes == size
        && manifest.sha256 == hex(&digest.finalize()))
    .then_some(rows)
}
