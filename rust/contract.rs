mod query;
mod schema;
use crate::{data::normalize, model::Member, views::*};
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
pub use query::*;
use schema::schema;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::HashSet;

pub(crate) fn validation_error(error: jsonschema::ValidationError<'_>) -> anyhow::Error {
    let path = error.instance_path().as_str();
    if path.is_empty() {
        anyhow::anyhow!("{}", error.masked())
    } else {
        anyhow::anyhow!("{path}: {}", error.masked())
    }
}

#[derive(Clone, Copy)]
pub enum Operation {
    Timeline,
    Search,
    History,
    Statistics,
}
pub struct Definition {
    pub operation: Operation,
    pub path: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub schema: Value,
    pub response: Value,
    pub validator: jsonschema::Validator,
}
pub struct Contract {
    pub definitions: Vec<Definition>,
    pub openapi: Value,
    pub tools: Value,
    pub work_path: jsonschema::Validator,
}
impl Contract {
    pub fn new() -> Result<Self> {
        let definitions = vec![
            Definition::new::<TimelineQuery, TimelineResponse>(
                Operation::Timeline,
                "/v1/timeline",
                "elfofera_timeline",
                "查询日期范围的活动、计划、变更、录播和表演。相对日期按 Asia/Shanghai 计算。全体成员一次查询；问歌单时包含 performances。",
            )?,
            Definition::new::<SearchQuery, SearchResponse>(
                Operation::Search,
                "/v1/works",
                "elfofera_search_works",
                "按歌名或原唱搜索作品。未明确原唱填 artist=null；先搜索获取真实 workId，同名作品先核对原唱和来源。",
            )?,
            Definition::new::<HistoryQuery, HistoryResponse>(
                Operation::History,
                "/v1/works/{workId}/history",
                "elfofera_work_history",
                "查询作品的表演明细。先搜索获取 workId，读取 total 和 hasMore，完整明细需要翻完页。问次数使用统计工具。",
            )?,
            Definition::new::<StatisticsQuery, StatisticsResponse>(
                Operation::Statistics,
                "/v1/works/{workId}/statistics",
                "elfofera_work_statistics",
                "查询作品总表演次数及五位成员署名次数，一次返回所有成员。合唱计入各署名成员，成员次数之和不是总表演数。",
            )?,
        ];
        let path_schema = schema::<WorkPath>();
        let work_path = jsonschema::options().build(&path_schema)?;
        let mut paths = serde_json::Map::new();
        let mut tools = Vec::new();
        for d in &definitions {
            let mut parameters = Vec::new();
            let mut tool_schema = d.schema.clone();
            let required = d.schema["required"].as_array().cloned().unwrap_or_default();
            for (key, field) in d.schema["properties"]
                .as_object()
                .context("query properties")?
            {
                let is_required = required.contains(&json!(key));
                parameters
                    .push(json!({"name":key,"in":"query","required":is_required,"schema":field}));
                if !is_required {
                    tool_schema["properties"][key] = json!({"anyOf":[field,{"type":"null"}]});
                }
            }
            let has_path = d.path.contains("{workId}");
            if has_path {
                let field = &path_schema["properties"]["workId"];
                parameters
                    .push(json!({"name":"workId","in":"path","required":true,"schema":field}));
                tool_schema["properties"]["workId"] = field.clone();
            }
            tool_schema["required"] = json!(
                tool_schema["properties"]
                    .as_object()
                    .context("tool properties")?
                    .keys()
                    .collect::<Vec<_>>()
            );
            tools.push(json!({"name":d.name,"description":format!("{}资料仅覆盖已确认记录，空结果不能证明从未发生。回答保留来源或录播链接，区分计划与实际，不能把上传者当成演唱者。未知原唱与不使用的筛选填 null，不猜测。",d.description),"path":d.path,"pathParameters":if has_path {vec!["workId"]} else {vec![]},"parameters":tool_schema}));
            let mut responses = json!({"200":{"description":"Known confirmed records","content":{"application/json":{"schema":d.response}}},"400":{"description":"Invalid query","content":{"application/json":{"schema":schema::<ErrorBody>()}}}});
            if has_path {
                responses["404"] = json!({"description":"Work not found","content":{"application/json":{"schema":schema::<ErrorBody>()}}});
            }
            paths.insert(d.path.to_owned(),json!({"get":{"operationId":d.name,"summary":d.description,"parameters":parameters,"responses":responses}}));
        }
        paths.insert("/health".to_owned(),json!({"get":{"responses":{"200":{"description":"Validated archive available","content":{"application/json":{"schema":schema::<Health>()}}}}}}));
        Ok(Self {
            definitions,
            openapi: json!({"openapi":"3.1.0","info":{"title":"Elfofera API","version":env!("CARGO_PKG_VERSION")},"paths":paths}),
            tools: json!(tools),
            work_path,
        })
    }
}
#[derive(Serialize, JsonSchema)]
pub struct ErrorBody {
    pub error: String,
}
#[derive(Serialize, JsonSchema)]
pub struct Health {
    pub service: Availability,
}
#[derive(Serialize, JsonSchema)]
pub enum Availability {
    #[serde(rename = "available")]
    Available,
}
