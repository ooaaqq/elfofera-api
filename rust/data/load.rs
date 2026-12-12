use super::*;
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EventsFile {
    events: Vec<Event>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WorksFile {
    works: Vec<Work>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PerformancesFile {
    performances: Vec<Performance>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordingsFile {
    recordings: Vec<Recording>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PlansFile {
    days: Vec<Plan>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangesFile {
    changes: Vec<Change>,
}

pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let mut deserializer = serde_json::Deserializer::from_slice(&bytes);
    let data = serde_path_to_error::deserialize(&mut deserializer)
        .with_context(|| format!("invalid JSON {}", path.display()))?;
    deserializer
        .end()
        .with_context(|| format!("trailing data in {}", path.display()))?;
    Ok(data)
}
impl Dataset {
    pub fn read(directory: &Path) -> Result<Self> {
        let mut files = std::fs::read_dir(directory)?
            .map(|e| e.map(|e| e.path()))
            .collect::<std::io::Result<Vec<_>>>()?;
        files.sort();
        let mut data = Self::default();
        for path in files {
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .with_context(|| format!("invalid input filename {}", path.display()))?;
            ensure!(
                path.is_file(),
                "unexpected input directory {}",
                path.display()
            );
            if name == "README.md" {
                continue;
            }
            if name == "songs.json" {
                data.works.extend(read_json::<WorksFile>(&path)?.works);
            } else if name == "plans.json" {
                data.plans.extend(read_json::<PlansFile>(&path)?.days);
            } else if file_period(name, "events-", 7) {
                data.events.extend(read_json::<EventsFile>(&path)?.events);
            } else if file_period(name, "performances-", 7) {
                data.performances
                    .extend(read_json::<PerformancesFile>(&path)?.performances);
            } else if file_period(name, "recordings-", 4) {
                data.recordings
                    .extend(read_json::<RecordingsFile>(&path)?.recordings);
            } else if file_period(name, "schedule-changes-", 7) {
                data.changes
                    .extend(read_json::<ChangesFile>(&path)?.changes);
            } else {
                anyhow::bail!("unrecognized archive input {}", path.display());
            }
        }
        ensure!(
            directory.join("songs.json").is_file() && directory.join("plans.json").is_file(),
            "missing songs.json or plans.json"
        );
        Ok(data)
    }
}

fn file_period(name: &str, prefix: &str, length: usize) -> bool {
    let Some(period) = name
        .strip_prefix(prefix)
        .and_then(|s| s.strip_suffix(".json"))
    else {
        return false;
    };
    if period.len() != length {
        return false;
    }
    let date = if length == 7 {
        format!("{period}-01")
    } else {
        format!("{period}-01-01")
    };
    chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_ok_and(|parsed| {
        parsed
            .format(if length == 7 { "%Y-%m" } else { "%Y" })
            .to_string()
            == period
    })
}
