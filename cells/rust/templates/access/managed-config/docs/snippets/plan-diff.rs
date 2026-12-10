// Snippet: the plan is a pure diff. Applying it is a separate
// reviewed act — the template never applies silently.
fn plan(add: &[&str], remove: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = add.iter().map(|a| format!("+ {a}")).collect();
    v.extend(remove.iter().map(|r| format!("- {r}")));
    v
}
fn main() { assert_eq!(plan(&["member relief"], &[]), vec!["+ member relief".to_string()]); }
