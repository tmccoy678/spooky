use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::process::ExitCode;

mod assertions;
mod claims;
mod oracle;
mod schema;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Kind {
    Socket,
    Checked,
    Assembly,
    Held,
    Pointer,
    Credit,
    Frontier,
}

impl Kind {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "socket" => Some(Self::Socket),
            "checked" => Some(Self::Checked),
            "assembly" => Some(Self::Assembly),
            "held" => Some(Self::Held),
            "pointer" => Some(Self::Pointer),
            "credit" => Some(Self::Credit),
            "frontier" => Some(Self::Frontier),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Socket => "SOCKET",
            Self::Checked => "CHECKED",
            Self::Assembly => "ASSEMBLY",
            Self::Held => "HELD",
            Self::Pointer => "POINTER",
            Self::Credit => "CREDIT",
            Self::Frontier => "FRONTIER",
        }
    }

    fn admits(self, status: &str) -> bool {
        match self {
            Self::Socket => matches!(status, "materialized" | "leased" | "released" | "expired"),
            Self::Checked | Self::Held => matches!(status, "proved" | "refuted"),
            Self::Assembly => matches!(status, "passed" | "pending"),
            Self::Pointer => matches!(status, "published" | "missing"),
            Self::Credit => matches!(status, "credited" | "missing"),
            Self::Frontier => {
                matches!(
                    status,
                    "proved" | "refuted" | "open" | "none_checked" | "unknown"
                )
            }
        }
    }
}

#[derive(Debug)]
struct Record {
    kind: Kind,
    proposition: String,
    id: String,
    status: String,
    aliases: Vec<String>,
    refs: Vec<String>,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Finding {
    level: &'static str,
    code: &'static str,
    proposition: String,
    detail: String,
}

fn split_list(raw: &str) -> Vec<String> {
    if raw == "-" || raw.is_empty() {
        Vec::new()
    } else {
        raw.split(',').map(str::to_owned).collect()
    }
}

fn parse(input: &str) -> Result<Vec<Record>, String> {
    schema::require(input)?;
    let mut lines = input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'));
    let (_, header) = lines.next().ok_or("input has no header")?;
    if header != "kind\tproposition\trecord_id\tstatus\taliases\trefs" {
        return Err(
            "header must be: kind<TAB>proposition<TAB>record_id<TAB>status<TAB>aliases<TAB>refs"
                .into(),
        );
    }

    let mut records = Vec::new();
    let mut ids = BTreeSet::new();
    for (index, line) in lines {
        let line_number = index + 1;
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 6 {
            return Err(format!(
                "line {line_number}: expected 6 tab-separated fields"
            ));
        }
        let kind = Kind::parse(fields[0])
            .ok_or_else(|| format!("line {line_number}: unknown kind {}", fields[0]))?;
        if !kind.admits(fields[3]) {
            return Err(format!(
                "line {line_number}: status {} is invalid for {}",
                fields[3],
                kind.label()
            ));
        }
        if fields[1].is_empty() || fields[2].is_empty() {
            return Err(format!(
                "line {line_number}: proposition and record_id are required"
            ));
        }
        if !ids.insert(fields[2].to_owned()) {
            return Err(format!(
                "line {line_number}: duplicate record_id {}",
                fields[2]
            ));
        }
        records.push(Record {
            kind,
            proposition: fields[1].to_owned(),
            id: fields[2].to_owned(),
            status: fields[3].to_owned(),
            aliases: split_list(fields[4]),
            refs: split_list(fields[5]),
        });
    }
    Ok(records)
}

fn audit(records: &[Record]) -> Vec<Finding> {
    let ids: BTreeSet<_> = records.iter().map(|record| record.id.as_str()).collect();
    let mut by_prop: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    let mut aliases: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut findings = BTreeSet::new();

    for record in records {
        by_prop.entry(&record.proposition).or_default().push(record);
        for alias in &record.aliases {
            aliases
                .entry(alias)
                .or_default()
                .insert(&record.proposition);
        }
        for reference in &record.refs {
            if !ids.contains(reference.as_str()) {
                findings.insert(Finding {
                    level: "PIN",
                    code: "DANGLING_REFERENCE",
                    proposition: record.proposition.clone(),
                    detail: format!("{} refers to absent record {}", record.id, reference),
                });
            }
        }
    }

    for (alias, propositions) in aliases {
        if propositions.len() > 1 {
            findings.insert(Finding {
                level: "PIN",
                code: "ALIAS_COLLISION",
                proposition: propositions.iter().copied().collect::<Vec<_>>().join(","),
                detail: format!("alias {alias} names multiple proposition keys"),
            });
        }
    }

    for (proposition, group) in by_prop {
        let proved = group
            .iter()
            .any(|r| matches!(r.kind, Kind::Checked | Kind::Held) && r.status == "proved");
        let refuted = group
            .iter()
            .any(|r| matches!(r.kind, Kind::Checked | Kind::Held) && r.status == "refuted");
        let checked_or_held = proved || refuted;

        if proved && refuted {
            findings.insert(Finding {
                level: "PIN",
                code: "VERDICT_CONFLICT",
                proposition: proposition.to_owned(),
                detail: "proved and refuted records coexist".into(),
            });
        }

        if checked_or_held
            && group.iter().any(|r| {
                r.kind == Kind::Frontier && matches!(r.status.as_str(), "open" | "none_checked")
            })
        {
            findings.insert(Finding {
                level: "PIN",
                code: "STALE_FRONTIER",
                proposition: proposition.to_owned(),
                detail: "frontier denies a checked or held result".into(),
            });
        }

        if checked_or_held
            && !group
                .iter()
                .any(|r| r.kind == Kind::Credit && r.status == "credited")
        {
            findings.insert(Finding {
                level: "OPEN",
                code: "MISSING_CREDIT",
                proposition: proposition.to_owned(),
                detail: "checked or held result has no credited edge".into(),
            });
        }

        if group.iter().any(|r| r.kind == Kind::Checked)
            && !group
                .iter()
                .any(|r| r.kind == Kind::Pointer && r.status == "published")
        {
            findings.insert(Finding {
                level: "OPEN",
                code: "MISSING_POINTER",
                proposition: proposition.to_owned(),
                detail: "public checked result has no published pointer".into(),
            });
        }

        for record in &group {
            if record.kind == Kind::Assembly && record.status == "passed" && record.refs.is_empty()
            {
                findings.insert(Finding {
                    level: "PIN",
                    code: "ASSEMBLY_WITHOUT_CHILDREN",
                    proposition: proposition.to_owned(),
                    detail: format!("{} is passed but names no child records", record.id),
                });
            }
        }
    }

    findings.into_iter().collect()
}

fn run() -> Result<bool, String> {
    let args: Vec<_> = env::args().collect();
    if args.len() == 2 && matches!(args[1].as_str(), "--help" | "-h") {
        println!(concat!(
            "Spooky: typed proposition-record reconciliation\n\n",
            "USAGE:\n",
            "  spooky audit <records.tsv>\n",
            "  spooky assertions <assertions.tsv>\n",
            "  spooky claims <claims.tsv>\n",
            "  spooky oracle <questions.tsv>\n",
            "  spooky pair <a> <b>\n\n",
            "EXIT STATUS:\n",
            "  0  reconciled / exact / answered or typed OPEN/REFUTED\n",
            "  2  one or more contradictions pinned\n",
            "  3  malformed input or invocation\n"
        ));
        return Ok(false);
    }
    if args.len() == 2 && matches!(args[1].as_str(), "--version" | "-V") {
        println!("spooky {}", env!("CARGO_PKG_VERSION"));
        return Ok(false);
    }
    if args.len() == 4 && args[1] == "pair" {
        let a = args[2]
            .parse::<i64>()
            .map_err(|_| "pair values must be signed 64-bit integers")?;
        let b = args[3]
            .parse::<i64>()
            .map_err(|_| "pair values must be signed 64-bit integers")?;
        print!("{}", oracle::pair(a, b));
        return Ok(false);
    }
    if args.len() != 3
        || !matches!(
            args[1].as_str(),
            "audit" | "assertions" | "claims" | "oracle"
        )
    {
        return Err(concat!(
            "usage: spooky audit <records.tsv> | spooky assertions <assertions.tsv> | ",
            "spooky claims <claims.tsv> | spooky oracle <questions.tsv> | spooky pair <a> <b>"
        )
        .into());
    }
    let input = fs::read_to_string(&args[2])
        .map_err(|error| format!("cannot read {}: {error}", args[2]))?;
    if args[1] == "claims" {
        print!("{}", claims::audit(&input)?);
        return Ok(false);
    }
    if args[1] == "assertions" {
        let (output, pinned) = assertions::audit(&input)?;
        print!("{output}");
        return Ok(pinned);
    }
    if args[1] == "oracle" {
        let (output, pinned) = oracle::audit(&input)?;
        print!("{output}");
        return Ok(pinned);
    }
    let records = parse(&input)?;
    let findings = audit(&records);

    println!(
        "SPOOKY records={} propositions={}",
        records.len(),
        records
            .iter()
            .map(|r| &r.proposition)
            .collect::<BTreeSet<_>>()
            .len()
    );
    for finding in &findings {
        println!(
            "{}\t{}\t{}\t{}",
            finding.level, finding.code, finding.proposition, finding.detail
        );
    }
    if findings.is_empty() {
        println!("CLEAR\trecords reconcile");
    }
    Ok(findings.iter().any(|finding| finding.level == "PIN"))
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::from(2),
        Ok(false) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("MALFORMED\t{error}");
            ExitCode::from(3)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_never_overrides_checked_result() {
        let records = parse(concat!(
            "# spooky-schema: 1\n",
            "kind\tproposition\trecord_id\tstatus\taliases\trefs\n",
            "socket\tp\ts\tmaterialized\tL_p.lean\t-\n",
            "checked\tp\tv\tproved\tOG.P\t-\n",
            "credit\tp\tc\tcredited\tContributor-A\tv\n",
            "pointer\tp\tu\tpublished\thttps://example.invalid\tv\n",
            "frontier\tp\tf\tproved\tcard\tv\n",
        ))
        .unwrap();
        assert!(audit(&records).is_empty());
    }

    #[test]
    fn stale_frontier_is_pinned() {
        let records = parse(include_str!("../examples/socket-frontier.tsv")).unwrap();
        let findings = audit(&records);
        assert!(findings.iter().any(|f| f.code == "STALE_FRONTIER"));
    }

    #[test]
    fn malformed_status_is_rejected() {
        let input = concat!(
            "# spooky-schema: 1\n",
            "kind\tproposition\trecord_id\tstatus\taliases\trefs\n",
            "socket\tp\ts\tproved\tL_p.lean\t-\n",
        );
        assert!(parse(input).is_err());
    }

    #[test]
    fn held_result_keeps_identity_without_public_pointer() {
        let records = parse(concat!(
            "# spooky-schema: 1\n",
            "kind\tproposition\trecord_id\tstatus\taliases\trefs\n",
            "held\tp\th\tproved\tprotected-result\t-\n",
            "credit\tp\tc\tcredited\tContributor-A\th\n",
            "frontier\tp\tf\tproved\tinternal-ledger\th\n",
        ))
        .unwrap();
        assert!(audit(&records).is_empty());
    }
}
