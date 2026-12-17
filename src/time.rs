pub(crate) type Timestamp = time::OffsetDateTime;

pub(crate) fn now() -> Timestamp {
    Timestamp::now_utc()
}

pub(crate) fn from_second(second: i64) -> Result<Timestamp, time::error::ComponentRange> {
    Timestamp::from_unix_timestamp(second)
}

/// Format the signing timestamp like `X-Amz-Date`.
pub(crate) fn format_iso8601(date: &Timestamp) -> String {
    format!(
        "{}T{:02}{:02}{:02}Z",
        format_yyyymmdd(date),
        date.hour(),
        date.minute(),
        date.second()
    )
}

/// Format the signing date like in `X-Amz-Credential`.
pub(crate) fn format_yyyymmdd(date: &Timestamp) -> String {
    format!(
        "{:04}{:02}{:02}",
        date.year(),
        date.month() as u8,
        date.day()
    )
}
