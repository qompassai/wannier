//! Enterprise-Managed Authorization lab shape — the managed-
//! config pattern from modelcontextprotocol/access @ 82051a5
//! (no LICENSE file in that tree: pattern re-derived from the
//! README's described behaviour only, no code or text taken).
//! Access is described as data, reviewed as a change, validated
//! before apply, and applied by a separate act; hand edits are
//! drift the next apply reverts — so the template's job is
//! validate + plan (preview), never silent apply.
use std::collections::BTreeMap;

pub const EXT_ID: &str = "io.modelcontextprotocol/enterprise-managed-authorization";

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub id: String,
    pub roles: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ManagedConfig {
    pub roles: Vec<String>,
    pub members: Vec<Member>,
    /// (repository, team, permission) grants.
    pub grants: Vec<(String, String, String)>,
}

pub fn perm_rank(p: &str) -> Option<u8> {
    match p {
        "pull" => Some(1),
        "triage" => Some(2),
        "push" => Some(3),
        "maintain" => Some(4),
        "admin" => Some(5),
        _ => None,
    }
}

pub fn validate(cfg: &ManagedConfig) -> Result<(), String> {
    let mut seen = Vec::new();
    for m in &cfg.members {
        if seen.contains(&m.id) {
            return Err(format!("duplicate member {}", m.id));
        }
        seen.push(m.id.clone());
        for r in &m.roles {
            if !cfg.roles.contains(r) {
                return Err(format!("member {} names unknown role {r}", m.id));
            }
        }
    }
    let mut grant_rank: BTreeMap<(&str, &str), u8> = BTreeMap::new();
    for (repo, team, perm) in &cfg.grants {
        let rank = perm_rank(perm).ok_or_else(|| format!("unknown permission {perm}"))?;
        let key = (repo.as_str(), team.as_str());
        if let Some(prev) = grant_rank.get(&key) {
            if *prev == rank {
                return Err(format!("duplicate grant {repo}/{team}"));
            }
        }
        grant_rank.insert(key, rank);
    }
    Ok(())
}

/// The plan is the Pulumi-preview analogue: a pure diff from
/// current to desired. Applying it is a separate, reviewed act
/// outside this template.
pub fn plan(current: &ManagedConfig, desired: &ManagedConfig) -> Vec<String> {
    let mut out = Vec::new();
    for m in &desired.members {
        match current.members.iter().find(|c| c.id == m.id) {
            None => out.push(format!("+ member {}", m.id)),
            Some(c) if c.roles != m.roles => out.push(format!(
                "~ member {} roles {:?} -> {:?}",
                m.id, c.roles, m.roles
            )),
            _ => {}
        }
    }
    for m in &current.members {
        if !desired.members.iter().any(|d| d.id == m.id) {
            out.push(format!("- member {}", m.id));
        }
    }
    out.sort();
    out
}

/// Plain shape: ad-hoc grants made by hand in a provider UI —
/// no validation, no preview, no record.
pub fn plain_adhoc_grant(grants: &mut Vec<String>, grant: &str) {
    grants.push(grant.to_string());
}

pub fn describe() -> String {
    format!("{{\"name\":\"managed-config\",\"extension\":\"{EXT_ID}\",\"stage\":\"stable-deferred-in-estate\"}}")
}

pub fn handle_line(line: &str) -> Option<String> {
    if line.contains("\"ping\"") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{}}".to_string());
    }
    if line.contains("tools/list") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{\"tools\":[{\"name\":\"config_validate\"},{\"name\":\"config_plan\"}]}}".to_string());
    }
    Some(
        "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32601,\"message\":\"method not found\"}}"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cfg() -> ManagedConfig {
        ManagedConfig {
            roles: vec!["operators".into(), "auditors".into()],
            members: vec![Member {
                id: "site-lead".into(),
                roles: vec!["operators".into()],
            }],
            grants: vec![("fleet".into(), "operators".into(), "push".into())],
        }
    }
    // validation half
    #[test]
    fn valid_config_and_plan() {
        let cur = cfg();
        validate(&cur).unwrap();
        let mut des = cfg();
        des.members.push(Member {
            id: "relief".into(),
            roles: vec!["auditors".into()],
        });
        assert_eq!(plan(&cur, &des), vec!["+ member relief".to_string()]);
    }
    // adversarial half
    #[test]
    fn unknown_role_refused() {
        let mut c = cfg();
        c.members[0].roles = vec!["superuser".into()];
        assert!(validate(&c).is_err());
    }
    #[test]
    fn duplicate_member_and_grant_refused() {
        let mut c = cfg();
        let m = c.members[0].clone();
        c.members.push(m);
        assert!(validate(&c).is_err());
        let mut c2 = cfg();
        let g = c2.grants[0].clone();
        c2.grants.push(g);
        assert!(validate(&c2).is_err());
    }
    #[test]
    fn unknown_permission_refused() {
        let mut c = cfg();
        c.grants[0].2 = "owner".into();
        assert!(validate(&c).is_err());
    }
}
