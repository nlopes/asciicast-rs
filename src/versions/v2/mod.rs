//! asciicast [v2](https://docs.asciinema.org/manual/asciicast/v2/).
//!
//! A v2 recording is newline-delimited JSON: a header object on the first line
//! followed by one `[time, code, data]` event array per line.

use std::{borrow::Cow, io::BufRead};

use serde::{Deserialize, Deserializer, de};

use crate::{
    Asciicast, Error, Reader,
    versions::{
        Streamable, V2,
        common::{Env, Resize, Theme, deserialize_env, deserialize_non_negative_f64},
    },
};

/// A convenient alias for a fully parsed v2 recording.
pub type Recording = Asciicast<V2>;

/// The header (first line) of a v2 recording.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Header {
    /// Format version; always `2`.
    pub version: u8,
    /// Terminal width in columns.
    pub width: u16,
    /// Terminal height in rows.
    pub height: u16,
    /// Unix timestamp (seconds) of the recording's start.
    #[serde(default)]
    pub timestamp: Option<i64>,
    /// Total recording duration in seconds.
    #[serde(default)]
    pub duration: Option<f64>,
    /// Maximum inactivity duration a player should honour, in seconds.
    #[serde(default)]
    pub idle_time_limit: Option<f64>,
    /// The recorded command.
    #[serde(default)]
    pub command: Option<String>,
    /// The recording's title.
    #[serde(default)]
    pub title: Option<String>,
    /// Captured environment variables.
    #[serde(default, deserialize_with = "deserialize_env")]
    pub env: Option<Env>,
    /// Terminal colour scheme.
    // Custom deserializer to play nice with non-conforming
    // tools; see `deserialize_theme`.
    #[serde(default, deserialize_with = "deserialize_theme")]
    pub theme: Option<Theme>,
}

/// Deserialize an optional [`Theme`], treating an empty object (`{}`) as absent.
///
/// The v2 spec requires `fg`, `bg`, and `palette` whenever `theme` is present, so
/// `{}` is non-conforming. It is tolerated for interoperability: asciinema-edit
/// writes it (see asciinema/agg#106), and upstream asciinema reads it as no theme.
/// Any non-empty object must still be a complete [`Theme`].
fn deserialize_theme<'de, D>(deserializer: D) -> Result<Option<Theme>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<serde_json::Value>::deserialize(deserializer)?
        .filter(|value| !value.as_object().is_some_and(serde_json::Map::is_empty))
        .map(|value| Theme::deserialize(value).map_err(de::Error::custom))
        .transpose()
}

#[cfg(feature = "chrono")]
impl Header {
    /// The recording's start time as a UTC datetime, if a `timestamp` is present.
    #[must_use]
    pub fn timestamp_datetime(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.timestamp
            .and_then(|seconds| chrono::DateTime::from_timestamp(seconds, 0))
    }
}

/// The event type identifier for a v2 event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub enum EventCode {
    /// Output written to the terminal (`o`).
    #[serde(rename = "o")]
    Output,
    /// User keyboard input (`i`).
    #[serde(rename = "i")]
    Input,
    /// A marker / navigation point (`m`).
    #[serde(rename = "m")]
    Marker,
    /// A terminal resize (`r`).
    #[serde(rename = "r")]
    Resize,
    /// An event code this crate does not interpret.
    #[serde(other)]
    Unknown,
}

/// The internal wire shape of an event line: `[time, code, data]`.
#[derive(Deserialize)]
struct RawEvent<'a>(
    #[serde(deserialize_with = "deserialize_non_negative_f64")] f64,
    #[serde(borrow)] Cow<'a, str>,
    serde_json::Value,
);

/// A typed v2 event payload.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum EventPayload {
    /// Output written to the terminal.
    Output(String),
    /// User keyboard input.
    Input(String),
    /// A marker with a (possibly empty) label.
    Marker(String),
    /// A terminal resize to new dimensions.
    Resize(Resize),
    /// An event whose code is not known to this crate.
    Unknown {
        /// The complete event code.
        code: String,
        /// The event data as a JSON value.
        data: serde_json::Value,
    },
}

/// A single v2 event.
///
/// `time` is the number of seconds elapsed since the start of the recording.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Non-negative seconds since the start of the recording.
    pub time: f64,
    /// The typed payload for this event.
    pub payload: EventPayload,
}

impl TryFrom<RawEvent<'_>> for Event {
    type Error = Error;

    fn try_from(raw: RawEvent<'_>) -> Result<Self, Self::Error> {
        let RawEvent(time, code, data) = raw;
        let payload = match code.as_ref() {
            "o" => EventPayload::Output(serde_json::from_value(data)?),
            "i" => EventPayload::Input(serde_json::from_value(data)?),
            "m" => EventPayload::Marker(serde_json::from_value(data)?),
            "r" => {
                let data = serde_json::from_value::<String>(data)?;
                EventPayload::Resize(Resize::parse(&data)?)
            }
            "" => return Err(Error::MalformedEvent("missing event code".to_owned())),
            _ => EventPayload::Unknown {
                code: code.into_owned(),
                data,
            },
        };
        Ok(Self { time, payload })
    }
}

impl Event {
    /// The event type identifier.
    ///
    /// Unknown events return [`EventCode::Unknown`]; their complete code is stored in
    /// [`EventPayload::Unknown`].
    #[must_use]
    pub fn code(&self) -> EventCode {
        match self.payload {
            EventPayload::Output(_) => EventCode::Output,
            EventPayload::Input(_) => EventCode::Input,
            EventPayload::Marker(_) => EventCode::Marker,
            EventPayload::Resize(_) => EventCode::Resize,
            EventPayload::Unknown { .. } => EventCode::Unknown,
        }
    }

    /// The output text, if this is an output event.
    #[must_use]
    pub fn as_output(&self) -> Option<&str> {
        match &self.payload {
            EventPayload::Output(s) => Some(s),
            EventPayload::Input(_)
            | EventPayload::Marker(_)
            | EventPayload::Resize(_)
            | EventPayload::Unknown { .. } => None,
        }
    }

    /// The input text, if this is an input event.
    #[must_use]
    pub fn as_input(&self) -> Option<&str> {
        match &self.payload {
            EventPayload::Input(s) => Some(s),
            EventPayload::Output(_)
            | EventPayload::Marker(_)
            | EventPayload::Resize(_)
            | EventPayload::Unknown { .. } => None,
        }
    }

    /// The marker label, if this is a marker event.
    #[must_use]
    pub fn as_marker(&self) -> Option<&str> {
        match &self.payload {
            EventPayload::Marker(s) => Some(s),
            EventPayload::Output(_)
            | EventPayload::Input(_)
            | EventPayload::Resize(_)
            | EventPayload::Unknown { .. } => None,
        }
    }

    /// The new dimensions, if this is a resize event.
    #[must_use]
    pub fn as_resize(&self) -> Option<Resize> {
        match &self.payload {
            EventPayload::Resize(r) => Some(*r),
            EventPayload::Output(_)
            | EventPayload::Input(_)
            | EventPayload::Marker(_)
            | EventPayload::Unknown { .. } => None,
        }
    }
}

impl Streamable for V2 {
    const SKIP_COMMENTS: bool = false;

    fn header_version(header: &Header) -> u8 {
        header.version
    }

    fn parse_event(line: &str) -> Result<Event, Error> {
        if let Some(raw) = super::text_event::parse(line) {
            let payload = match raw.code {
                "o" => EventPayload::Output(raw.data.into_owned()),
                "i" => EventPayload::Input(raw.data.into_owned()),
                "m" => EventPayload::Marker(raw.data.into_owned()),
                "r" => EventPayload::Resize(Resize::parse(&raw.data)?),
                _ => EventPayload::Unknown {
                    code: raw.code.to_owned(),
                    data: serde_json::Value::String(raw.data.into_owned()),
                },
            };
            return Ok(Event {
                time: raw.time,
                payload,
            });
        }
        Event::try_from(serde_json::from_str::<RawEvent>(line)?)
    }
}

/// Parse the header of a v2 recording and return a [`Reader`] that streams its
/// events lazily.
///
/// A convenience wrapper over [`Reader::open`] that infers the version, so you
/// can write `v2::stream(reader)` instead of `Reader::<V2, _>::open(reader)`.
///
/// # Errors
///
/// Returns an [`Error`] if reading the header fails, it is not valid JSON, or
/// the declared version is not 2.
pub fn stream<R: BufRead>(reader: R) -> Result<Reader<V2, R>, Error> {
    Reader::open(reader)
}

/// Parse a v2 recording from a buffered reader.
pub(crate) fn parse<R: BufRead>(reader: R) -> Result<Asciicast<V2>, Error> {
    Reader::<V2, R>::open(reader)?.into_recording()
}
