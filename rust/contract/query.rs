use super::*;
fn default_limit() -> usize {
    20
}
fn default_include() -> String {
    "events,plans,recordings,changes".to_owned()
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchQuery {
    #[schemars(length(min = 1, max = 200))]
    pub q: Option<String>,
    #[schemars(length(min = 1, max = 200))]
    pub artist: Option<String>,
    #[serde(default = "default_limit")]
    #[schemars(range(min = 1, max = 100))]
    pub limit: usize,
    #[serde(default)]
    #[schemars(range(max = 100000))]
    pub offset: usize,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryQuery {
    pub from: Option<NaiveDate>,
    pub through: Option<NaiveDate>,
    pub member: Option<Member>,
    #[serde(default = "default_limit")]
    #[schemars(range(min = 1, max = 100))]
    pub limit: usize,
    #[serde(default)]
    #[schemars(range(max = 100000))]
    pub offset: usize,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatisticsQuery {
    pub from: Option<NaiveDate>,
    pub through: Option<NaiveDate>,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineQuery {
    pub from: NaiveDate,
    pub through: NaiveDate,
    pub member: Option<Member>,
    #[serde(default = "default_include")]
    pub include: String,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkPath {
    #[schemars(length(min = 1, max = 200))]
    pub work_id: String,
}
pub(super) trait Validate {
    fn validate(&self) -> Result<()>;
}
impl Validate for SearchQuery {
    fn validate(&self) -> Result<()> {
        for text in [&self.q, &self.artist].into_iter().flatten() {
            ensure!(
                !text.chars().any(char::is_control),
                "search must not contain control characters"
            );
            ensure!(
                !normalize(text.trim()).is_empty(),
                "search must contain letters or numbers"
            );
        }
        Ok(())
    }
}
fn ordered(from: Option<NaiveDate>, through: Option<NaiveDate>) -> Result<()> {
    ensure!(
        from.zip(through).is_none_or(|(a, b)| a <= b),
        "from must precede through"
    );
    Ok(())
}
impl Validate for HistoryQuery {
    fn validate(&self) -> Result<()> {
        ordered(self.from, self.through)
    }
}
impl Validate for StatisticsQuery {
    fn validate(&self) -> Result<()> {
        ordered(self.from, self.through)
    }
}
impl Validate for TimelineQuery {
    fn validate(&self) -> Result<()> {
        ensure!(
            (0..31).contains(&(self.through - self.from).num_days()),
            "use an ordered range of at most 31 days"
        );
        let categories = self.include.split(',').collect::<Vec<_>>();
        ensure!(
            categories
                .iter()
                .all(|s| ["events", "plans", "performances", "recordings", "changes"].contains(s))
                && categories.iter().collect::<HashSet<_>>().len() == categories.len(),
            "include must contain distinct supported categories"
        );
        Ok(())
    }
}
impl Definition {
    pub fn parse(&self, query: Option<&str>) -> Result<Input> {
        let mut object = serde_json::Map::new();
        for (key, value) in url::form_urlencoded::parse(query.unwrap_or("").as_bytes()) {
            ensure!(
                !object.contains_key(key.as_ref()),
                "duplicate query parameter {key}"
            );
            let schema = &self.schema["properties"][key.as_ref()];
            let integer = schema["type"] == "integer";
            let value = if integer {
                json!(
                    value
                        .parse::<u64>()
                        .context("expected nonnegative integer")?
                )
            } else {
                json!(value.as_ref())
            };
            object.insert(key.into_owned(), value);
        }
        let value = Value::Object(object);
        self.validator
            .validate(&value)
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        fn parsed<T: DeserializeOwned + Validate>(v: Value) -> Result<T> {
            let input: T = serde_json::from_value(v)?;
            input.validate()?;
            Ok(input)
        }
        Ok(match self.operation {
            Operation::Timeline => Input::Timeline(parsed(value)?),
            Operation::Search => Input::Search(parsed(value)?),
            Operation::History => Input::History(parsed(value)?),
            Operation::Statistics => Input::Statistics(parsed(value)?),
        })
    }
}
pub enum Input {
    Timeline(TimelineQuery),
    Search(SearchQuery),
    History(HistoryQuery),
    Statistics(StatisticsQuery),
}
