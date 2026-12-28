use serde_json::Value;

/// Resolves a JSON Pointer against `root`, with `*` as a wildcard matching
/// every element of an array (or every value of an object) at any depth.
/// Returns all matched nodes in document order.
pub fn resolve<'a>(root: &'a Value, pointer: &str) -> Vec<&'a Value> {
    if pointer.is_empty() || pointer == "/" {
        return vec![root];
    }
    let p = pointer.strip_prefix('/').unwrap_or(pointer);
    let mut cur: Vec<&Value> = vec![root];
    for raw in p.split('/') {
        let seg = raw.replace("~1", "/").replace("~0", "~");
        let mut next: Vec<&Value> = Vec::new();
        for node in cur {
            if seg == "*" {
                match node {
                    Value::Array(a) => next.extend(a.iter()),
                    Value::Object(o) => next.extend(o.values()),
                    _ => {}
                }
            } else {
                match node {
                    Value::Array(a) => {
                        if let Ok(i) = seg.parse::<usize>() {
                            if let Some(v) = a.get(i) {
                                next.push(v);
                            }
                        }
                    }
                    Value::Object(o) => {
                        if let Some(v) = o.get(&seg) {
                            next.push(v);
                        }
                    }
                    _ => {}
                }
            }
        }
        cur = next;
        if cur.is_empty() {
            break;
        }
    }
    cur
}

/// Converts a JSON scalar to its string form. Null -> "", containers -> compact JSON.
pub fn scalar_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn wildcard_anywhere() {
        let doc = json!({
            "data": {"items": [
                {"full_name": "A", "contacts": [{"value": "1"}, {"value": "2"}]},
                {"full_name": "B", "contacts": [{"value": "3"}]}
            ]},
            "results": [{"person": {"name": "C"}}]
        });
        let items = resolve(&doc, "/data/items/*");
        assert_eq!(items.len(), 2);
        assert_eq!(resolve(items[0], "/full_name"), vec![&json!("A")]);
        let contacts = resolve(items[0], "/contacts/*/value");
        assert_eq!(contacts.len(), 2);
        let names = resolve(&doc, "/results/*/person/name");
        assert_eq!(names, vec![&json!("C")]);
        assert!(resolve(&doc, "/nope/*").is_empty());
        assert_eq!(resolve(&doc, "/data/items/1/full_name"), vec![&json!("B")]);
    }
}
