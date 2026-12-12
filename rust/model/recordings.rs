use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TitleSession {
    pub date: NaiveDate,
    #[schemars(range(max = 23))]
    pub hour: Option<u8>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Uploader {
    pub name: Option<String>,
    pub account_id: Option<std::num::NonZeroU64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordingPart {
    pub number: std::num::NonZeroU32,
    pub content_id: Option<std::num::NonZeroU64>,
    pub title: String,
    pub duration_seconds: Option<u32>,
    pub version: Option<String>,
    pub segment: Option<std::num::NonZeroU32>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Recording {
    #[schemars(regex(pattern = r"^BV[0-9A-Za-z]{10}$"))]
    pub bvid: Bvid,
    #[schemars(length(min = 1))]
    pub title: String,
    pub title_session: TitleSession,
    pub uploader: Uploader,
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_seconds: Option<u32>,
    pub format_label: Option<String>,
    #[serde(default)]
    pub parts: Vec<RecordingPart>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub notes: Vec<String>,
}
