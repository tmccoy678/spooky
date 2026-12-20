use std::collections::BTreeSet;

use crate::schema;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Carrier {
    Preserved,
    Lossy,
    Unknown,
}

impl Carrier {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "preserved" => Some(Self::Preserved),
            "lossy" => Some(Self::Lossy),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Frame {
    Supplied,
    NotNeeded,
    Missing,
    Incompatible,
}

impl Frame {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "supplied" => Some(Self::Supplied),
            "not_needed" => Some(Self::NotNeeded),
            "missing" => Some(Self::Missing),
            "incompatible" => Some(Self::Incompatible),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Selector {
    Lawful,
    NotNeeded,
    Missing,
    Unsound,
}

impl Selector {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "lawful" => Some(Self::Lawful),
            "not_needed" => Some(Self::NotNeeded),
            "missing" => Some(Self::Missing),
            "unsound" => Some(Self::Unsound),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verifier {
    Passed,
    Failed,
    Missing,
}

impl Verifier {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "passed" => Some(Self::Passed),
            "failed" => Some(Self::Failed),
            "missing" => Some(Self::Missing),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Question {
    id: String,
    candidates: usize,
    carrier: Carrier,
    frame: Frame,
    selector: Selector,
    verifier: Verifier,
    named_state: Option<String>,
}

fn optional(raw: &str) -> Option<String> {
    (raw != "-" && !raw.is_empty()).then(|| raw.to_owned())
}

fn evaluate(question: &Question) -> (&'static str, &'static str, String) {
    let premature = question.named_state.is_some()
        && (question.carrier != Carrier::Preserved
            || !matches!(question.frame, Frame::Supplied | Frame::NotNeeded)
            || !matches!(question.selector, Selector::Lawful | Selector::NotNeeded)
            || question.verifier != Verifier::Passed);
    if premature {
        return (
            "PIN",
            "PREMATURE_ANSWER",
            "a named state appears before every interface gate passes".into(),
        );
    }

    match question.carrier {
        Carrier::Unknown => {
            return (
                "OPEN",
                "CARRIER_PRESERVATION",
                "prove that the carrier preserves the declared candidate body".into(),
            );
        }
        Carrier::Lossy => {
            return (
                "REFUTED",
                "CARRIER_LOSS",
                "the proposed carrier loses declared candidate information".into(),
            );
        }
        Carrier::Preserved => {}
    }

    if question.candidates > 1 && question.frame == Frame::NotNeeded {
        return (
            "PIN",
            "FRAME_ERASURE",
            format!(
                "{} live candidates remain but the record declares no frame necessary",
                question.candidates
            ),
        );
    }
    match question.frame {
        Frame::Missing => {
            return (
                "OPEN",
                "FRAME_REQUIRED",
                "supply the datum that resolves the remaining symmetry".into(),
            );
        }
        Frame::Incompatible => {
            return (
                "REFUTED",
                "FRAME_INCOMPATIBLE",
                "the proposed frame does not act on the preserved carrier".into(),
            );
        }
        Frame::Supplied | Frame::NotNeeded => {}
    }

    if question.candidates > 1 && question.selector == Selector::NotNeeded {
        return (
            "PIN",
            "SELECTOR_ERASURE",
            format!(
                "{} live candidates remain but the record declares no selector necessary",
                question.candidates
            ),
        );
    }
    match question.selector {
        Selector::Missing => {
            return (
                "OPEN",
                "SELECTOR_REQUIRED",
                "supply a lawful selector for the declared question".into(),
            );
        }
        Selector::Unsound => {
            return (
                "REFUTED",
                "SELECTOR_UNSOUND",
                "the proposed selector does not preserve the declared answer relation".into(),
            );
        }
        Selector::Lawful | Selector::NotNeeded => {}
    }

    match question.verifier {
        Verifier::Missing => (
            "OPEN",
            "VERIFIER_REQUIRED",
            "supply an exact checker for the selected state".into(),
        ),
        Verifier::Failed => (
            "REFUTED",
            "VERIFIER_REJECTED",
            "the exact checker rejected the selected state".into(),
        ),
        Verifier::Passed => match &question.named_state {
            Some(state) => ("ANSWER", "VERIFIED_STATE", state.clone()),
            None => (
                "PIN",
                "MISSING_ANSWER",
                "every interface gate passes but no named state is recorded".into(),
            ),
        },
    }
}

pub fn audit(input: &str) -> Result<(String, bool), String> {
    schema::require(input)?;
    let mut lines = input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'));
    let (_, header) = lines.next().ok_or("oracle input has no header")?;
    if header != "question_id\tcandidates\tcarrier\tframe\tselector\tverifier\tnamed_state" {
        return Err("oracle header does not match ORACLE.md".into());
    }

    let mut ids = BTreeSet::new();
    let mut out = String::new();
    let mut pinned = false;
    let mut count = 0;
    for (index, line) in lines {
        let line_number = index + 1;
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 7 {
            return Err(format!(
                "line {line_number}: expected 7 tab-separated oracle fields"
            ));
        }
        let id = fields[0].to_owned();
        if id.is_empty() || !ids.insert(id.clone()) {
            return Err(format!(
                "line {line_number}: question_id must be nonempty and unique"
            ));
        }
        let candidates = fields[1]
            .parse::<usize>()
            .map_err(|_| format!("line {line_number}: candidates must be a positive integer"))?;
        if candidates == 0 {
            return Err(format!(
                "line {line_number}: candidates must be a positive integer"
            ));
        }
        let question = Question {
            id,
            candidates,
            carrier: Carrier::parse(fields[2])
                .ok_or_else(|| format!("line {line_number}: unknown carrier {}", fields[2]))?,
            frame: Frame::parse(fields[3])
                .ok_or_else(|| format!("line {line_number}: unknown frame {}", fields[3]))?,
            selector: Selector::parse(fields[4])
                .ok_or_else(|| format!("line {line_number}: unknown selector {}", fields[4]))?,
            verifier: Verifier::parse(fields[5])
                .ok_or_else(|| format!("line {line_number}: unknown verifier {}", fields[5]))?,
            named_state: optional(fields[6]),
        };
        let (level, code, detail) = evaluate(&question);
        pinned |= level == "PIN";
        out.push_str(&format!("{level}\t{code}\t{}\t{detail}\n", question.id));
        count += 1;
    }
    Ok((format!("SPOOKY oracle_questions={count}\n{out}"), pinned))
}

pub fn pair(a: i64, b: i64) -> String {
    let a = i128::from(a);
    let b = i128::from(b);
    let sum = a + b;
    let gap = (a - b).abs();
    let forward = b <= a;
    let decoded = if forward {
        ((sum + gap) / 2, (sum - gap) / 2)
    } else {
        ((sum - gap) / 2, (sum + gap) / 2)
    };
    format!(
        "CARRIER\tsum={sum}\tgap={gap}\nFRAME\tforward={forward}\nDECODE\ta={}\tb={}\n",
        decoded.0, decoded.1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_carrier_reconstructs_and_is_swap_invariant() {
        for a in -12..=12 {
            for b in -12..=12 {
                let ab = pair(a, b);
                let ba = pair(b, a);
                assert!(ab.contains(&format!("DECODE\ta={a}\tb={b}")));
                assert_eq!(ab.lines().next(), ba.lines().next());
            }
        }
    }

    #[test]
    fn complete_interface_returns_answer() {
        let (out, pinned) = audit(include_str!("../examples/oracle-answer.tsv")).unwrap();
        assert!(!pinned);
        assert!(out.contains("ANSWER\tVERIFIED_STATE"));
    }

    #[test]
    fn missing_frame_stays_open() {
        let (out, pinned) = audit(include_str!("../examples/oracle-open.tsv")).unwrap();
        assert!(!pinned);
        assert!(out.contains("OPEN\tFRAME_REQUIRED"));
    }

    #[test]
    fn premature_answer_is_pinned() {
        let (out, pinned) = audit(include_str!("../examples/oracle-premature.tsv")).unwrap();
        assert!(pinned);
        assert!(out.contains("PIN\tPREMATURE_ANSWER"));
    }
}
