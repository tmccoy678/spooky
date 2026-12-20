use std::collections::BTreeSet;

use crate::schema;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AssertionKind {
    Scope,
    Support,
}

impl AssertionKind {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "scope" => Some(Self::Scope),
            "support" => Some(Self::Support),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Scope {
    Record,
    Proposition,
    CauseCard,
    Version,
    Program,
    Global,
}

impl Scope {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "record" => Some(Self::Record),
            "proposition" => Some(Self::Proposition),
            "cause_card" => Some(Self::CauseCard),
            "version" => Some(Self::Version),
            "program" => Some(Self::Program),
            "global" => Some(Self::Global),
            _ => None,
        }
    }
    fn rank(self) -> u8 {
        match self {
            Self::Record => 0,
            Self::Proposition => 1,
            Self::CauseCard => 2,
            Self::Version => 3,
            Self::Program => 4,
            Self::Global => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Status {
    None,
    Question,
    Leased,
    InProgress,
    Unresolved,
    Checked,
    Held,
    Passed,
    Refuted,
}

impl Status {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "none" => Some(Self::None),
            "question" => Some(Self::Question),
            "leased" => Some(Self::Leased),
            "in_progress" => Some(Self::InProgress),
            "unresolved" => Some(Self::Unresolved),
            "checked" => Some(Self::Checked),
            "held" => Some(Self::Held),
            "passed" => Some(Self::Passed),
            "refuted" => Some(Self::Refuted),
            _ => None,
        }
    }
    fn conclusive(self) -> bool {
        matches!(
            self,
            Self::Checked | Self::Held | Self::Passed | Self::Refuted
        )
    }
}

#[derive(Debug)]
struct Assertion {
    id: String,
    kind: AssertionKind,
    claimed_scope: Scope,
    evidence_scope: Scope,
    claimed_status: Status,
    evidence_status: Status,
    certified: bool,
    evidence_ids: Vec<String>,
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_ids(raw: &str) -> Vec<String> {
    if raw == "-" || raw.is_empty() {
        Vec::new()
    } else {
        raw.split(',').map(str::to_owned).collect()
    }
}

fn evaluate(a: &Assertion) -> Option<(&'static str, String)> {
    match a.kind {
        AssertionKind::Scope if a.claimed_scope.rank() > a.evidence_scope.rank() => Some((
            "SCOPE_ERASURE",
            format!(
                "prose scope {:?} outruns evidence scope {:?}",
                a.claimed_scope, a.evidence_scope
            ),
        )),
        AssertionKind::Support
            if a.claimed_status.conclusive()
                && (!a.evidence_status.conclusive() || !a.certified) =>
        {
            Some((
                "EVIDENCE_TYPE_ERASURE",
                format!(
                    "prose status {:?} cites {:?} evidence (certified={})",
                    a.claimed_status, a.evidence_status, a.certified
                ),
            ))
        }
        _ => None,
    }
}

pub fn audit(input: &str) -> Result<(String, bool), String> {
    schema::require(input)?;
    let mut lines = input
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'));
    let (_, header) = lines.next().ok_or("assertion input has no header")?;
    if header
        != "assertion_id\tkind\tclaimed_scope\tevidence_scope\tclaimed_status\tevidence_status\tcertified\tevidence_ids"
    {
        return Err("assertion header does not match ASSERTIONS.md".into());
    }
    let mut seen = BTreeSet::new();
    let mut out = String::new();
    let mut pinned = false;
    let mut count = 0;
    for (index, line) in lines {
        let n = index + 1;
        let f: Vec<_> = line.split('\t').collect();
        if f.len() != 8 {
            return Err(format!(
                "line {n}: expected 8 tab-separated assertion fields"
            ));
        }
        if f[0].is_empty() || !seen.insert(f[0].to_owned()) {
            return Err(format!(
                "line {n}: assertion_id must be nonempty and unique"
            ));
        }
        let a = Assertion {
            id: f[0].to_owned(),
            kind: AssertionKind::parse(f[1])
                .ok_or_else(|| format!("line {n}: unknown kind {}", f[1]))?,
            claimed_scope: Scope::parse(f[2])
                .ok_or_else(|| format!("line {n}: unknown claimed_scope {}", f[2]))?,
            evidence_scope: Scope::parse(f[3])
                .ok_or_else(|| format!("line {n}: unknown evidence_scope {}", f[3]))?,
            claimed_status: Status::parse(f[4])
                .ok_or_else(|| format!("line {n}: unknown claimed_status {}", f[4]))?,
            evidence_status: Status::parse(f[5])
                .ok_or_else(|| format!("line {n}: unknown evidence_status {}", f[5]))?,
            certified: parse_bool(f[6])
                .ok_or_else(|| format!("line {n}: certified must be true or false"))?,
            evidence_ids: parse_ids(f[7]),
        };
        if a.evidence_ids.is_empty() {
            return Err(format!("line {n}: at least one evidence_id is required"));
        }
        if let Some((code, detail)) = evaluate(&a) {
            pinned = true;
            out.push_str(&format!(
                "PIN\t{code}\t{}\t{detail}\tevidence={}\n",
                a.id,
                a.evidence_ids.join(",")
            ));
        } else {
            out.push_str(&format!(
                "CLEAR\t{}\tassertion is scoped to its evidence\n",
                a.id
            ));
        }
        count += 1;
    }
    Ok((format!("SPOOKY assertions={count}\n{out}"), pinned))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn global_prose_from_cause_card_is_pinned() {
        let (out, pin) = audit(include_str!("../examples/profile-scope.tsv")).unwrap();
        assert!(pin && out.contains("PIN\tSCOPE_ERASURE"));
    }
    #[test]
    fn completed_prose_from_leases_is_pinned() {
        let (out, pin) = audit(include_str!("../examples/equal-lead-evidence.tsv")).unwrap();
        assert!(pin && out.contains("PIN\tEVIDENCE_TYPE_ERASURE"));
    }
    #[test]
    fn scoped_zero_is_clear() {
        let (out, pin) = audit(include_str!("../examples/profile-scoped-clear.tsv")).unwrap();
        assert!(!pin && out.contains("CLEAR\tprofile-zero-scoped"));
    }
}
