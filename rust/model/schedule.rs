use super::*;

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct ClockTime(#[schemars(regex(pattern = r"^([01][0-9]|2[0-3]):[0-5][0-9]$"))] String);
impl<'de> Deserialize<'de> for ClockTime {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        let time =
            chrono::NaiveTime::parse_from_str(&value, "%H:%M").map_err(serde::de::Error::custom)?;
        if time.format("%H:%M").to_string() != value {
            return Err(serde::de::Error::custom("expected HH:MM"));
        }
        Ok(Self(value))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Participation {
    Individual,
    Collaboration,
    Group,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Room {
    pub account_id: Option<std::num::NonZeroU64>,
    pub host_member: Option<Member>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum TimeRelation {
    SameAsOriginal,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Arrangement {
    pub planned_time: Option<ClockTime>,
    pub planned_end_time: Option<ClockTime>,
    pub title: Option<String>,
    pub members: Vec<Member>,
    pub format_label: Option<String>,
    pub participation: Option<Participation>,
    pub host_member: Option<Member>,
    pub room_id: Option<std::num::NonZeroU64>,
    pub room: Option<Room>,
    pub member_count: Option<std::num::NonZeroU8>,
    pub delay_minutes: Option<std::num::NonZeroU32>,
    pub time_relation: Option<TimeRelation>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Schedule {
    pub date: Option<NaiveDate>,
    pub rest_day: Option<bool>,
    pub events: Vec<Arrangement>,
    pub non_stream_activities: Vec<String>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub notes: Vec<String>,
}
