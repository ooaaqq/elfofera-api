use super::*;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum WorkKind {
    Song,
    OriginalSong,
    DanceMedley,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Credit {
    pub name: String,
    pub role: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Work {
    #[schemars(length(min = 1))]
    pub id: String,
    #[schemars(length(min = 1))]
    pub title: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub original_artists: Vec<String>,
    pub kind: Option<WorkKind>,
    pub series: Option<String>,
    #[serde(default)]
    pub credits: Vec<Credit>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub notes: Vec<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PerformanceKind {
    Singing,
    Dance,
    SingingAndDance,
    Instrumental,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PerformanceRole {
    Singing,
    Dance,
    Instrumental,
    SingingAndInstrumental,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemberRole {
    pub member: Member,
    pub role: PerformanceRole,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Performance {
    #[schemars(length(min = 1))]
    pub id: String,
    pub date: NaiveDate,
    #[schemars(length(min = 1))]
    pub event_id: String,
    #[schemars(length(min = 1))]
    pub work_id: String,
    #[serde(rename = "type")]
    pub kind: PerformanceKind,
    #[serde(default)]
    pub credited_members: Vec<Member>,
    pub credited_group: Option<String>,
    #[serde(default)]
    pub credited_performers: Vec<String>,
    #[serde(default)]
    pub video_credited_members: Vec<Member>,
    #[serde(default)]
    pub member_roles: Vec<MemberRole>,
    pub stage_name: Option<String>,
    pub instrument: Option<String>,
    pub reference_artist: Option<String>,
    pub assets: Vec<Asset>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub notes: Vec<String>,
}
