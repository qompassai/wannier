//! Snippet: embed a JSON payload in the dashboard page without
//! letting data close the script block — escape `<` in the
//! serialized payload before substitution.

use serde_json::{Value, json};

pub fn embed_payload(page_template: &str, payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    page_template.replace("__DASHBOARD_PAYLOAD__", &safe)
}

fn main() {
    let page = embed_payload(
        "<script type=\"application/json\">__DASHBOARD_PAYLOAD__</script>",
        &json!({"x": "</script><script>alert(1)</script>"}),
    );
    assert_eq!(page.matches("</script>").count(), 1);
    assert!(page.contains("\\u003c/script>"));
}
