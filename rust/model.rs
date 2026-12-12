use chrono::NaiveDate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
mod events;
pub use events::*;
mod works;
pub use works::*;
mod recordings;
pub use recordings::*;
mod plans;
pub use plans::*;
mod schedule;
pub use schedule::*;
mod changes;
pub use changes::*;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Member {
    Luzao,
    Youen,
    Yumo,
    Waner,
    Minuo,
}
pub const MEMBERS: [Member; 5] = [
    Member::Luzao,
    Member::Youen,
    Member::Yumo,
    Member::Waner,
    Member::Minuo,
];

impl Member {
    pub fn label(self) -> &'static str {
        match self {
            Self::Luzao => "露早",
            Self::Youen => "柚恩",
            Self::Yumo => "虞莫",
            Self::Waner => "莞儿",
            Self::Minuo => "米诺",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct Bvid(#[schemars(regex(pattern = r"^BV[0-9A-Za-z]{10}$"))] String);
impl Bvid {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl std::str::FromStr for Bvid {
    type Err = anyhow::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        anyhow::ensure!(
            value.len() == 12
                && value.starts_with("BV")
                && value.bytes().skip(2).all(|b| b.is_ascii_alphanumeric()),
            "invalid BV identity"
        );
        Ok(Self(value.to_owned()))
    }
}
impl<'de> Deserialize<'de> for Bvid {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}
impl std::fmt::Display for Bvid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::borrow::Borrow<str> for Bvid {
    fn borrow(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Asset {
    Video {
        #[schemars(regex(pattern = r"^BV[0-9A-Za-z]{10}$"))]
        bvid: Bvid,
        #[serde(default, rename = "partNumbers")]
        part_numbers: Vec<std::num::NonZeroU32>,
        role: Option<String>,
        #[serde(default)]
        notes: Vec<String>,
    },
    Link {
        url: String,
        role: Option<String>,
        #[serde(default)]
        notes: Vec<String>,
    },
}
impl Asset {
    pub fn bvid(&self) -> Option<&Bvid> {
        match self {
            Self::Video { bvid, .. } => Some(bvid),
            Self::Link { .. } => None,
        }
    }
    pub fn part_numbers(&self) -> &[std::num::NonZeroU32] {
        match self {
            Self::Video { part_numbers, .. } => part_numbers,
            Self::Link { .. } => &[],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Source {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    pub events: Vec<Event>,
    pub works: Vec<Work>,
    pub performances: Vec<Performance>,
    pub recordings: Vec<Recording>,
    pub plans: Vec<Plan>,
    pub changes: Vec<Change>,
}
