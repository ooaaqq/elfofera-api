use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PlanKind {
    Livestream,
    Activity,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanEntry {
    #[schemars(length(min = 1))]
    pub id: String,
    pub kind: PlanKind,
    pub arrangement: Arrangement,
    pub related_event_ids: Vec<String>,
    pub sources: Vec<Source>,
    pub notes: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plan {
    #[schemars(length(min = 1))]
    pub id: String,
    pub date: NaiveDate,
    pub rest_day: Option<bool>,
    #[serde(default)]
    pub entries: Vec<PlanEntry>,
    #[serde(default)]
    pub non_stream_activities: Vec<String>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub notes: Vec<String>,
}
