use super::*;
use std::collections::HashSet;
fn identities<'a>(keys: impl Iterator<Item = &'a str>) -> Result<BTreeMap<String, usize>> {
    let mut map = BTreeMap::new();
    for (index, key) in keys.enumerate() {
        ensure!(
            !key.is_empty() && key.trim() == key,
            "empty or padded identity"
        );
        ensure!(
            map.insert(key.to_owned(), index).is_none(),
            "duplicate identity {key}"
        );
    }
    Ok(map)
}
fn http_url(value: &str) -> Result<()> {
    let url = url::Url::parse(value).context("invalid URL")?;
    ensure!(
        matches!(url.scheme(), "http" | "https") && url.host_str().is_some(),
        "expected HTTP URL"
    );
    ensure!(
        url.username().is_empty() && url.password().is_none(),
        "credentials are forbidden in source URLs"
    );
    Ok(())
}
fn sources(values: &[Source]) -> Result<()> {
    let mut urls = HashSet::new();
    for source in values {
        http_url(&source.url)?;
        ensure!(urls.insert(&source.url), "duplicate source URL");
    }
    Ok(())
}
fn unique<T: Eq + std::hash::Hash>(values: &[T], label: &str) -> Result<()> {
    ensure!(
        values.iter().collect::<HashSet<_>>().len() == values.len(),
        "duplicate {label}"
    );
    Ok(())
}
fn assets(values: &[Asset]) -> Result<()> {
    for asset in values {
        match asset {
            Asset::Video { part_numbers, .. } => unique(part_numbers, "video part reference")?,
            Asset::Link { url, .. } => http_url(url)?,
        }
    }
    Ok(())
}

pub(super) struct Relations {
    pub events: BTreeMap<String, usize>,
    pub works: BTreeMap<String, usize>,
    pub by_work: BTreeMap<String, Vec<usize>>,
    pub by_recording: BTreeMap<Bvid, Vec<usize>>,
}
pub(super) fn validate(data: &Dataset) -> Result<Relations> {
    let events = identities(data.events.iter().map(|e| e.id.as_str()))?;
    let works = identities(data.works.iter().map(|e| e.id.as_str()))?;
    let changes = identities(data.changes.iter().map(|e| e.id.as_str()))?;
    identities(data.performances.iter().map(|e| e.id.as_str()))?;
    identities(data.recordings.iter().map(|e| e.bvid.as_str()))?;
    let plans = identities(data.plans.iter().map(|p| p.id.as_str()))?;
    let plan_entries = identities(
        data.plans
            .iter()
            .flat_map(|p| p.entries.iter().map(|e| e.id.as_str())),
    )?;
    let dates = data.plans.iter().map(|e| e.date).collect::<HashSet<_>>();
    ensure!(dates.len() == data.plans.len(), "duplicate plan date");
    let mut by_work: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut by_recording: BTreeMap<Bvid, Vec<usize>> = BTreeMap::new();
    for (i, event) in data.events.iter().enumerate() {
        (|| -> Result<()> {
            ensure!(!event.title.trim().is_empty(), "empty event title");
            for members in [
                &event.recording_named_members,
                &event.planned_members,
                &event.credited_members,
                &event.announced_members,
                &event.absent_members,
            ] {
                unique(members, "event member")?;
            }
            unique(&event.related_works, "related work")?;
            sources(&event.sources)?;
            assets(&event.assets)?;
            assets(&event.recordings)?;
            ensure!(
                event.kind == EventKind::Announcement || event.basis != EvidenceBasis::Announcement,
                "an announcement alone cannot confirm an actual event"
            );
            if event.kind == EventKind::Livestream {
                ensure!(
                    event.content_type.is_some() && event.dimension.is_some(),
                    "livestream classification is missing"
                );
            } else {
                ensure!(
                    event.content_type.is_none()
                        && event.dimension.is_none()
                        && event.is_unannounced.is_none(),
                    "non-livestream has livestream classification"
                );
            }
            let recordings = event
                .recordings
                .iter()
                .filter_map(Asset::bvid)
                .collect::<HashSet<_>>();
            ensure!(
                recordings.len() == event.recordings.len(),
                "invalid or repeated recording reference"
            );
            if let Some(bvid) = &event.preferred_recording_bvid {
                ensure!(
                    recordings.contains(bvid),
                    "preferred recording is not listed"
                );
            }
            for stage in &event.stages {
                ensure!(
                    stage.recording_bvids.iter().all(|b| recordings.contains(b)),
                    "stage recording is not listed"
                );
            }
            for relation in &event.relations {
                match &relation.target {
                    RecordReference::Event { id } => {
                        ensure!(events.contains_key(id), "missing event relation {id}")
                    }
                    RecordReference::PlanEntry { id } => ensure!(
                        plan_entries.contains_key(id),
                        "missing plan entry relation {id}"
                    ),
                }
            }
            for id in &event.plan_ids {
                ensure!(plans.contains_key(id), "missing plan {id}");
            }
            for claim in &event.recording_date_claims {
                sources(&claim.sources)?;
            }
            for segment in &event.segments {
                sources(&segment.sources)?;
                assets(&segment.assets)?;
                if let Some(id) = &segment.work_id {
                    ensure!(works.contains_key(id), "missing segment work {id}");
                }
            }
            Ok(())
        })()
        .with_context(|| format!("event {}", event.id))?;
        ensure!(
            event.end_date.is_none_or(|d| d >= event.date),
            "reversed event dates {}",
            event.id
        );
        ensure!(
            event.related_works.iter().all(|w| works.contains_key(w)),
            "missing related work {}",
            event.id
        );
        ensure!(
            event.title_hours.iter().all(|h| *h <= 23)
                && event
                    .stages
                    .iter()
                    .all(|s| s.title_hours.iter().all(|h| *h <= 23)),
            "invalid title hour {}",
            event.id
        );
        for guest in &event.guests {
            http_url(&guest.url)
                .with_context(|| format!("event {} has invalid guest URL", event.id))?;
        }
        for asset in &event.recordings {
            if let Some(bvid) = asset.bvid() {
                by_recording.entry(bvid.clone()).or_default().push(i);
            }
        }
    }
    for (i, p) in data.performances.iter().enumerate() {
        (|| -> Result<()> {
            unique(&p.credited_members, "credited member")?;
            unique(&p.video_credited_members, "video credited member")?;
            let role_members = p.member_roles.iter().map(|r| r.member).collect::<Vec<_>>();
            unique(&role_members, "member role")?;
            ensure!(
                role_members.iter().all(|m| p.credited_members.contains(m)),
                "role member lacks performance credit"
            );
            sources(&p.sources)?;
            assets(&p.assets)?;
            Ok(())
        })()
        .with_context(|| format!("performance {}", p.id))?;
        let event = &data.events[*events.get(&p.event_id).with_context(|| {
            format!(
                "performance {} references missing eventId {}",
                p.id, p.event_id
            )
        })?];
        ensure!(
            works.contains_key(&p.work_id),
            "performance {} references missing workId {}",
            p.id,
            p.work_id
        );
        ensure!(
            event.kind != EventKind::Announcement,
            "performance linked to non-actual event {}",
            p.id
        );
        ensure!(
            event.contains_date(p.date),
            "performance date differs from event {}",
            p.id
        );
        by_work.entry(p.work_id.clone()).or_default().push(i);
    }
    for indexes in by_work.values_mut() {
        indexes.sort_by_key(|i| (data.performances[*i].date, &data.performances[*i].id));
    }
    for work in &data.works {
        ensure!(
            !work.title.trim().is_empty(),
            "work {} has empty title",
            work.id
        );
        sources(&work.sources).with_context(|| format!("work {}", work.id))?;
    }
    for plan in &data.plans {
        (|| -> Result<()> {
            sources(&plan.sources)?;
            ensure!(
                plan.rest_day != Some(true) || plan.entries.is_empty(),
                "rest day has planned entries"
            );
            for entry in &plan.entries {
                sources(&entry.sources)?;
                unique(&entry.arrangement.members, "planned member")?;
                if let Some(count) = entry.arrangement.member_count {
                    ensure!(
                        usize::from(count.get()) >= entry.arrangement.members.len(),
                        "planned member count is too small"
                    );
                }
                for id in &entry.related_event_ids {
                    ensure!(events.contains_key(id), "missing related event {id}");
                }
            }
            Ok(())
        })()
        .with_context(|| format!("plan {}", plan.id))?;
    }
    for recording in &data.recordings {
        (|| -> Result<()> {
            sources(&recording.sources)?;
            ensure!(!recording.title.trim().is_empty(), "empty recording title");
            ensure!(
                recording.title_session.hour.is_none_or(|h| h <= 23),
                "invalid title hour"
            );
            let parts = recording.parts.iter().map(|p| p.number).collect::<Vec<_>>();
            unique(&parts, "recording part number")?;
            Ok(())
        })()
        .with_context(|| format!("recording {}", recording.bvid))?;
    }

    for row in &data.changes {
        row.validate()?;
        for id in &row.event_ids {
            ensure!(
                events.contains_key(id),
                "change {} references missing event {id}",
                row.id
            );
        }
        for id in &row.announcement_event_ids {
            let event = events.get(id).with_context(|| {
                format!("change {} references missing announcement {id}", row.id)
            })?;
            ensure!(
                data.events[*event].kind == EventKind::Announcement,
                "change {} references non-announcement {id}",
                row.id
            );
        }
        for id in &row.replaces_change_ids {
            ensure!(
                id != &row.id && changes.contains_key(id),
                "change {} references invalid prior change {id}",
                row.id
            );
        }
        for id in &row.plan_ids {
            ensure!(
                plans.contains_key(id),
                "change {} references missing plan {id}",
                row.id
            );
        }
        for id in &row.plan_entry_ids {
            ensure!(
                plan_entries.contains_key(id),
                "change {} references missing plan entry {id}",
                row.id
            );
        }
        sources(&row.sources).with_context(|| format!("change {}", row.id))?;
        for schedule in row.before.iter().chain(&row.after) {
            sources(&schedule.sources).with_context(|| format!("change {} arrangement", row.id))?;
        }
    }
    for change in &data.changes {
        let mut pending = change.replaces_change_ids.iter().collect::<Vec<_>>();
        let mut visited = HashSet::new();
        while let Some(id) = pending.pop() {
            ensure!(
                id != &change.id,
                "change {} has a cyclic replacement relation",
                change.id
            );
            if visited.insert(id) {
                pending.extend(&data.changes[changes[id]].replaces_change_ids);
            }
        }
    }

    Ok(Relations {
        events,
        works,
        by_work,
        by_recording,
    })
}
