use super::*;
pub(super) fn schema<T: JsonSchema>() -> Value {
    let schema = schemars::schema_for!(T).to_value();
    fn inline(value: &Value, root: &Value) -> Value {
        if let Some(reference) = value
            .get("$ref")
            .and_then(Value::as_str)
            .and_then(|s| s.strip_prefix('#'))
            && let Some(target) = root.pointer(reference)
        {
            return inline(target, root);
        }
        match value {
            Value::Array(values) => Value::Array(values.iter().map(|v| inline(v, root)).collect()),
            Value::Object(fields) => Value::Object(
                fields
                    .iter()
                    .filter(|(k, _)| !matches!(k.as_str(), "$schema" | "$defs"))
                    .map(|(k, v)| (k.clone(), inline(v, root)))
                    .collect(),
            ),
            value => value.clone(),
        }
    }
    inline(&schema, &schema)
}
impl Definition {
    pub(super) fn new<Q: JsonSchema, R: JsonSchema>(
        operation: Operation,
        path: &'static str,
        name: &'static str,
        description: &'static str,
    ) -> Result<Self> {
        let query_schema = schema::<Q>();
        let validator = jsonschema::options()
            .should_validate_formats(true)
            .build(&query_schema)?;
        Ok(Self {
            operation,
            path,
            name,
            description,
            schema: query_schema,
            response: schema::<R>(),
            validator,
        })
    }
}
