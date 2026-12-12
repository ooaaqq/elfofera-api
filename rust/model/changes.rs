use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ChangeImpact {
    Dates { dates: Vec<NaiveDate> },
    Range { from: NaiveDate, through: NaiveDate },
    Ongoing { from: NaiveDate },
    Undated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeAction {
    Cancellation,
    Reschedule,
    Postponement,
    Absence,
    TentativeAbsence,
    LineupChange,
    ScheduleAnnouncement,
    TimeChange,
    FormatChange,
    ScheduleRevision,
    AdditionalStream,
    RoomChange,
    ActivityPause,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Change {
    #[schemars(length(min = 1))]
    pub id: String,
    pub action: ChangeAction,
    pub impact: ChangeImpact,
    pub announced_on: Option<NaiveDate>,
    pub title: Option<String>,
    pub text: Option<String>,
    pub members: Vec<Member>,
    pub before: Vec<Schedule>,
    pub after: Vec<Schedule>,
    pub event_ids: Vec<String>,
    pub announcement_event_ids: Vec<String>,
    pub plan_ids: Vec<String>,
    pub plan_entry_ids: Vec<String>,
    #[serde(default)]
    pub replaces_change_ids: Vec<String>,
    pub notes: Vec<String>,
    pub sources: Vec<Source>,
}
impl Change {
    pub fn validate(&self) -> anyhow::Result<()> {
        use anyhow::ensure;
        let members = self
            .members
            .iter()
            .collect::<std::collections::HashSet<_>>();
        ensure!(
            members.len() == self.members.len(),
            "change {} repeats a member",
            self.id
        );
        match self.action {
            ChangeAction::Absence
            | ChangeAction::TentativeAbsence
            | ChangeAction::ActivityPause => {
                ensure!(
                    !self.members.is_empty(),
                    "change {} has no affected member",
                    self.id
                );
            }
            ChangeAction::Cancellation => {
                ensure!(
                    !self.before.is_empty(),
                    "cancellation {} has no original arrangement",
                    self.id
                );
            }
            ChangeAction::Reschedule
            | ChangeAction::ScheduleRevision
            | ChangeAction::LineupChange => {
                ensure!(
                    !self.before.is_empty() && !self.after.is_empty(),
                    "change {} needs original and revised arrangements",
                    self.id
                );
            }
            ChangeAction::TimeChange => {
                ensure!(
                    self.after
                        .iter()
                        .flat_map(|s| &s.events)
                        .any(|e| e.planned_time.is_some()),
                    "time change {} has no revised time",
                    self.id
                );
            }
            ChangeAction::FormatChange => {
                ensure!(
                    self.after.iter().flat_map(|s| &s.events).any(|e| e
                        .format_label
                        .as_ref()
                        .is_some_and(|label| !label.trim().is_empty())),
                    "format change {} has no revised format",
                    self.id
                );
            }
            ChangeAction::RoomChange => {
                ensure!(
                    self.after
                        .iter()
                        .flat_map(|s| &s.events)
                        .any(|e| e.room.is_some() || e.host_member.is_some()),
                    "room change {} has no revised room",
                    self.id
                );
            }
            ChangeAction::AdditionalStream => {
                ensure!(
                    !self.after.is_empty(),
                    "additional stream {} has no arrangement",
                    self.id
                );
            }
            ChangeAction::ScheduleAnnouncement | ChangeAction::Postponement => {}
        }
        for schedule in self.before.iter().chain(&self.after) {
            for event in &schedule.events {
                let members = event
                    .members
                    .iter()
                    .collect::<std::collections::HashSet<_>>();
                ensure!(
                    members.len() == event.members.len(),
                    "change {} arrangement repeats a member",
                    self.id
                );
                if let Some(count) = event.member_count {
                    ensure!(
                        usize::from(count.get()) >= event.members.len(),
                        "change {} has conflicting member count",
                        self.id
                    );
                }
            }
        }
        Ok(())
    }
    pub fn dates(&self) -> anyhow::Result<Vec<NaiveDate>> {
        use anyhow::{Context, ensure};
        let dates =
            match &self.impact {
                ChangeImpact::Dates { dates } => {
                    ensure!(!dates.is_empty(), "change {} has no impact dates", self.id);
                    let unique = dates.iter().collect::<std::collections::HashSet<_>>();
                    ensure!(
                        unique.len() == dates.len(),
                        "change {} repeats an impact date",
                        self.id
                    );
                    dates.clone()
                }
                ChangeImpact::Range { from, through } => {
                    ensure!(
                        from <= through,
                        "change {} has reversed impact range",
                        self.id
                    );
                    from.iter_days()
                        .take_while(|date| date <= through)
                        .collect()
                }
                ChangeImpact::Ongoing { from } => vec![*from],
                ChangeImpact::Undated => vec![self.announced_on.with_context(|| {
                    format!("undated change {} has no announcement date", self.id)
                })?],
            };
        Ok(dates)
    }
}
