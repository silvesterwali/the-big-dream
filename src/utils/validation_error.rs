use validator::ValidationErrors;
pub fn validation_error_map(errors: &ValidationErrors) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for (field, errs) in errors.field_errors().iter() {
        let msgs: Vec<serde_json::Value> = errs
            .iter()
            .map(|e| {
                if let Some(message) = e.message.as_ref() {
                    message.to_string().into()
                } else {
                    // fallback to code name
                    e.code.to_string().into()
                }
            })
            .collect();
        map.insert(field.to_string(), serde_json::Value::Array(msgs));
    }
    serde_json::Value::Object(map)
}
