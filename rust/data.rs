mod load;
mod validate;
use crate::model::*;
use anyhow::{Context, Result, ensure};
pub use load::read_json;
use std::{collections::BTreeMap, path::Path};
use unicode_normalization::UnicodeNormalization;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct DayIndex {
    pub events: Vec<usize>,
    pub performances: Vec<usize>,
    pub plans: Vec<usize>,
    pub recordings: Vec<usize>,
    pub changes: Vec<usize>,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Archive {
    pub by_date: BTreeMap<chrono::NaiveDate, DayIndex>,
    pub data: Dataset,
    pub events: BTreeMap<String, usize>,
    pub works: BTreeMap<String, usize>,
    pub by_work: BTreeMap<String, Vec<usize>>,
    pub by_recording: BTreeMap<Bvid, Vec<usize>>,
    pub sorted_works: Vec<usize>,
    pub search: Vec<(Vec<String>, Vec<String>)>,
}
impl Archive {
    pub fn new(mut data: Dataset) -> Result<Self> {
        data.events
            .sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
        data.works.sort_by(|a, b| a.id.cmp(&b.id));
        data.performances
            .sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
        data.recordings.sort_by(|a, b| a.bvid.cmp(&b.bvid));
        data.plans
            .sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
        data.changes.sort_by(|a, b| a.id.cmp(&b.id));

        let validate::Relations {
            events,
            works,
            by_work,
            by_recording,
        } = validate::validate(&data)?;
        let collator = icu_collator::Collator::try_new(
            icu_locale::locale!("zh-CN").into(),
            Default::default(),
        )
        .context("Chinese collation data")?;
        let mut sorted_works = (0..data.works.len()).collect::<Vec<_>>();
        sorted_works.sort_by(|a, b| {
            collator
                .compare(&data.works[*a].title, &data.works[*b].title)
                .then_with(|| data.works[*a].id.cmp(&data.works[*b].id))
        });
        let search = data
            .works
            .iter()
            .map(|work| {
                (
                    std::iter::once(&work.title)
                        .chain(&work.aliases)
                        .map(|title| normalize(title))
                        .collect(),
                    work.original_artists
                        .iter()
                        .map(|name| normalize(name))
                        .collect(),
                )
            })
            .collect();
        let mut by_date: BTreeMap<chrono::NaiveDate, DayIndex> = BTreeMap::new();
        for (i, row) in data.events.iter().enumerate() {
            for date in row.dates() {
                by_date.entry(date).or_default().events.push(i);
            }
        }
        for (i, row) in data.performances.iter().enumerate() {
            by_date.entry(row.date).or_default().performances.push(i);
        }
        for (i, row) in data.plans.iter().enumerate() {
            by_date.entry(row.date).or_default().plans.push(i);
        }
        for (i, row) in data.recordings.iter().enumerate() {
            let dates = match by_recording.get(&row.bvid) {
                Some(events) => events
                    .iter()
                    .flat_map(|index| data.events[*index].dates())
                    .collect::<std::collections::BTreeSet<_>>(),
                None => std::collections::BTreeSet::from([row.title_session.date]),
            };
            for date in dates {
                by_date.entry(date).or_default().recordings.push(i);
            }
        }
        for (i, row) in data.changes.iter().enumerate() {
            for date in row.dates()? {
                by_date.entry(date).or_default().changes.push(i);
            }
        }
        for day in by_date.values_mut() {
            day.events.sort_by_key(|i| &data.events[*i].id);
            day.changes.sort_by_key(|i| &data.changes[*i].id);
        }
        Ok(Self {
            by_date,
            data,
            events,
            works,
            by_work,
            by_recording,
            sorted_works,
            search,
        })
    }
    pub fn read(directory: &Path) -> Result<Self> {
        Self::new(Dataset::read(directory)?)
            .with_context(|| format!("invalid confirmed archive {}", directory.display()))
    }
}
pub fn normalize(value: &str) -> String {
    value
        .nfkc()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}
