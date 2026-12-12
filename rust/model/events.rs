use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Guest {
    pub account_id: std::num::NonZeroU64,
    pub name: String,
    pub url: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Dimension {
    #[serde(rename = "1d")]
    One,
    #[serde(rename = "2d")]
    Two,
    #[serde(rename = "3d")]
    Three,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ContentType {
    Talk,
    Singing,
    Dance,
    Radio,
    Game,
    Lesson,
    Celebration,
    Special,
    Mixed,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EventKind {
    Livestream,
    Activity,
    Publication,
    Announcement,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceBasis {
    Recording,
    Publication,
    Announcement,
    OfficialPost,
    Source,
    Clip,
    Report,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Stage {
    pub title: String,
    pub dimension: Dimension,
    #[schemars(inner(range(max = 23)))]
    pub title_hours: Vec<u8>,
    pub recording_bvids: Vec<Bvid>,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum RelationKind {
    Related,
    Announces,
    ChangesPlan,
    ExcerptFrom,
    Cancels,
    PerformanceFrom,
    SupplementsTicketing,
    Changes,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RecordReference {
    Event { id: String },
    PlanEntry { id: String },
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EventRelation {
    pub kind: RelationKind,
    pub target: RecordReference,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DateClaim {
    pub date: NaiveDate,
    pub sources: Vec<Source>,
    pub notes: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SegmentKind {
    PlaybackIncident,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Segment {
    pub title: String,
    #[serde(rename = "type")]
    pub kind: Option<SegmentKind>,
    pub work_id: Option<String>,
    pub credited_performers: Vec<String>,
    pub assets: Vec<Asset>,
    pub sources: Vec<Source>,
    pub notes: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Event {
    #[schemars(length(min = 1))]
    pub id: String,
    pub date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    #[schemars(length(min = 1))]
    pub title: String,
    pub kind: EventKind,
    pub basis: EvidenceBasis,
    #[serde(default)]
    pub recording_named_members: Vec<Member>,
    #[serde(default)]
    pub planned_members: Vec<Member>,
    #[serde(default)]
    pub credited_members: Vec<Member>,
    #[serde(default)]
    pub announced_members: Vec<Member>,
    #[serde(default)]
    pub absent_members: Vec<Member>,
    #[serde(default)]
    pub credited_performers: Vec<String>,
    pub credited_group: Option<String>,
    pub host_member: Option<Member>,
    #[serde(default)]
    pub related_works: Vec<String>,
    #[serde(default)]
    pub relations: Vec<EventRelation>,
    #[serde(default)]
    pub plan_ids: Vec<String>,
    #[serde(default)]
    pub recordings: Vec<Asset>,
    #[serde(default)]
    pub assets: Vec<Asset>,
    #[schemars(regex(pattern = r"^BV[0-9A-Za-z]{10}$"))]
    pub preferred_recording_bvid: Option<Bvid>,
    pub content_type: Option<ContentType>,
    pub dimension: Option<Dimension>,
    pub series: Option<String>,
    pub is_unannounced: Option<bool>,
    pub location: Option<String>,
    pub text: Option<String>,
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
    pub announcement_published_at: Option<chrono::DateTime<chrono::Utc>>,
    pub planned_time: Option<ClockTime>,
    pub planned_room_id: Option<std::num::NonZeroU64>,
    #[serde(default)]
    pub title_hours: Vec<u8>,
    #[serde(default)]
    pub guests: Vec<Guest>,
    #[serde(default)]
    pub stages: Vec<Stage>,
    #[serde(default)]
    pub recording_date_claims: Vec<DateClaim>,
    #[serde(default)]
    pub segments: Vec<Segment>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub notes: Vec<String>,
}
impl Event {
    pub fn dates(&self) -> impl Iterator<Item = NaiveDate> + '_ {
        let last = self.end_date.unwrap_or(self.date);
        self.date.iter_days().take_while(move |date| *date <= last)
    }
    pub fn contains_date(&self, date: NaiveDate) -> bool {
        self.date <= date && date <= self.end_date.unwrap_or(self.date)
    }
}
