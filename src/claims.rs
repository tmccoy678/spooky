use std::collections::BTreeSet;

use crate::schema;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Scope {
    Instance,
    BoundedFamily,
    AllEncodedInputs,
    Universal,
}

impl Scope {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "instance" => Some(Self::Instance),
            "bounded_family" => Some(Self::BoundedFamily),
            "all_encoded_inputs" => Some(Self::AllEncodedInputs),
            "universal" => Some(Self::Universal),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Evidence {
    Witness,
    Refutation,
    Exhaustive,
    CheckedProof,
    SolverCertificate,
    Reduction,
    AnalyzerTrace,
    Metatheorem,
}

impl Evidence {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "witness" => Some(Self::Witness),
            "refutation" => Some(Self::Refutation),
            "exhaustive" => Some(Self::Exhaustive),
            "checked_proof" => Some(Self::CheckedProof),
            "solver_certificate" => Some(Self::SolverCertificate),
            "reduction" => Some(Self::Reduction),
            "analyzer_trace" => Some(Self::AnalyzerTrace),
            "metatheorem" => Some(Self::Metatheorem),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResultWord {
    Sat,
    Unsat,
    Unresolved,
    FixedPoint,
    Undecidable,
    NpComplete,
    PolynomialTime,
    Conditional,
    Proved,
    Refuted,
    Open,
}

impl ResultWord {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "SAT" => Some(Self::Sat),
            "UNSAT" => Some(Self::Unsat),
            "UNRESOLVED" => Some(Self::Unresolved),
            "FIXED_POINT" => Some(Self::FixedPoint),
            "UNDECIDABLE" => Some(Self::Undecidable),
            "NP_COMPLETE" => Some(Self::NpComplete),
            "POLYNOMIAL_TIME" => Some(Self::PolynomialTime),
            "CONDITIONAL" => Some(Self::Conditional),
            "PROVED" => Some(Self::Proved),
            "REFUTED" => Some(Self::Refuted),
            "OPEN" => Some(Self::Open),
            _ => None,
        }
    }

    fn required(self) -> &'static [&'static str] {
        match self {
            Self::Sat | Self::Unsat => &["semantic_verdict"],
            Self::Unresolved => &["analyzer_exhausted"],
            Self::FixedPoint => &["terminal_for_transition"],
            Self::Undecidable => &["no_total_decider"],
            Self::NpComplete => &["membership_np", "all_np_reduce"],
            Self::PolynomialTime => &["uniform_decider", "correctness", "polynomial_bound"],
            Self::Conditional => &["antecedent", "implication"],
            Self::Proved => &["checked_derivation"],
            Self::Refuted => &["checked_counterexample"],
            Self::Open => &["residual_named"],
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Sat => "SAT",
            Self::Unsat => "UNSAT",
            Self::Unresolved => "UNRESOLVED",
            Self::FixedPoint => "FIXED_POINT",
            Self::Undecidable => "UNDECIDABLE",
            Self::NpComplete => "NP_COMPLETE",
            Self::PolynomialTime => "POLYNOMIAL_TIME",
            Self::Conditional => "CONDITIONAL",
            Self::Proved => "PROVED",
            Self::Refuted => "REFUTED",
            Self::Open => "OPEN",
        }
    }
}

#[derive(Debug)]
struct Claim {
    id: String,
    model: String,
    scope: Scope,
    relation: String,
    evidence: Evidence,
    result: ResultWord,
    transition: Option<String>,
    residual: Option<String>,
    resource: Option<String>,
    obligations: BTreeSet<String>,
    consequence: Option<String>,
}

fn optional(raw: &str) -> Option<String> {
    (raw != "-" && !raw.is_empty()).then(|| raw.to_owned())
}

fn parse_set(raw: &str) -> BTreeSet<String> {
    if raw == "-" || raw.is_empty() {
        BTreeSet::new()
    } else {
        raw.split(',').map(str::to_owned).collect()
    }
}

fn validate(claim: &Claim, line: usize) -> Result<(), String> {
    if claim.id.is_empty() || claim.model.is_empty() || claim.relation.is_empty() {
        return Err(format!(
            "line {line}: claim_id, model, and relation are required"
        ));
    }

    for obligation in claim.result.required() {
        if !claim.obligations.contains(*obligation) {
            return Err(format!(
                "line {line}: {} requires obligation {obligation}",
                claim.result.label()
            ));
        }
    }

    match claim.result {
        ResultWord::Sat | ResultWord::Unsat => {
            if !matches!(claim.scope, Scope::Instance | Scope::BoundedFamily) {
                return Err(format!(
                    "line {line}: SAT/UNSAT are instance or bounded-family semantic verdicts"
                ));
            }
            let evidence_ok = match claim.result {
                ResultWord::Sat => matches!(
                    claim.evidence,
                    Evidence::Witness
                        | Evidence::Exhaustive
                        | Evidence::CheckedProof
                        | Evidence::SolverCertificate
                ),
                ResultWord::Unsat => matches!(
                    claim.evidence,
                    Evidence::Refutation
                        | Evidence::Exhaustive
                        | Evidence::CheckedProof
                        | Evidence::SolverCertificate
                ),
                _ => unreachable!(),
            };
            if !evidence_ok {
                return Err(format!(
                    "line {line}: {} cannot be established by {:?} evidence",
                    claim.result.label(),
                    claim.evidence
                ));
            }
        }
        ResultWord::Unresolved => {
            if claim.evidence != Evidence::AnalyzerTrace
                || claim.transition.is_none()
                || claim.residual.is_none()
            {
                return Err(format!(
                    "line {line}: UNRESOLVED requires analyzer_trace, a transition relation, and a residual"
                ));
            }
        }
        ResultWord::FixedPoint => {
            if claim.transition.is_none() {
                return Err(format!(
                    "line {line}: FIXED_POINT requires its declared transition relation"
                ));
            }
        }
        ResultWord::Undecidable => {
            if claim.scope != Scope::Universal
                || !matches!(
                    claim.evidence,
                    Evidence::CheckedProof | Evidence::Metatheorem
                )
            {
                return Err(format!(
                    "line {line}: UNDECIDABLE requires universal scope and checked_proof or metatheorem evidence"
                ));
            }
        }
        ResultWord::NpComplete => {
            if claim.scope != Scope::AllEncodedInputs {
                return Err(format!(
                    "line {line}: NP_COMPLETE requires all_encoded_inputs scope"
                ));
            }
            if !matches!(
                claim.evidence,
                Evidence::CheckedProof | Evidence::Metatheorem
            ) {
                return Err(format!(
                    "line {line}: NP_COMPLETE requires checked_proof or metatheorem evidence"
                ));
            }
        }
        ResultWord::PolynomialTime => {
            if claim.scope != Scope::AllEncodedInputs || claim.resource.is_none() {
                return Err(format!(
                    "line {line}: POLYNOMIAL_TIME requires all_encoded_inputs scope and a resource bound"
                ));
            }
            if !matches!(
                claim.evidence,
                Evidence::CheckedProof | Evidence::Metatheorem
            ) {
                return Err(format!(
                    "line {line}: POLYNOMIAL_TIME requires checked_proof or metatheorem evidence"
                ));
            }
        }
        ResultWord::Conditional => {
            if claim.consequence.is_none() {
                return Err(format!(
                    "line {line}: CONDITIONAL requires its theorem-edge consequence"
                ));
            }
            if claim.evidence != Evidence::CheckedProof {
                return Err(format!(
                    "line {line}: CONDITIONAL requires checked_proof evidence"
                ));
            }
        }
        ResultWord::Open => {
            if claim.residual.is_none() {
                return Err(format!("line {line}: OPEN requires a named residual"));
            }
        }
        ResultWord::Proved => {
            if claim.evidence != Evidence::CheckedProof {
                return Err(format!(
                    "line {line}: PROVED requires checked_proof evidence"
                ));
            }
        }
        ResultWord::Refuted => {
            if !matches!(
                claim.evidence,
                Evidence::CheckedProof | Evidence::Refutation
            ) {
                return Err(format!(
                    "line {line}: REFUTED requires checked_proof or refutation evidence"
                ));
            }
        }
    }
    Ok(())
}

pub fn audit(input: &str) -> Result<String, String> {
    schema::require(input)?;
    let mut lines = input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'));
    let (_, header) = lines.next().ok_or("claim input has no header")?;
    let expected = concat!(
        "claim_id\tmodel\tscope\trelation\tevidence\tresult\ttransition\tresidual\t",
        "resource\tobligations\tconsequence"
    );
    if header != expected {
        return Err("claim header does not match CLAIMS.md".into());
    }

    let mut ids = BTreeSet::new();
    let mut count = 0;
    for (index, line) in lines {
        let line_number = index + 1;
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 11 {
            return Err(format!(
                "line {line_number}: expected 11 tab-separated claim fields"
            ));
        }
        let scope = Scope::parse(fields[2])
            .ok_or_else(|| format!("line {line_number}: unknown scope {}", fields[2]))?;
        let evidence = Evidence::parse(fields[4])
            .ok_or_else(|| format!("line {line_number}: unknown evidence {}", fields[4]))?;
        let result = ResultWord::parse(fields[5])
            .ok_or_else(|| format!("line {line_number}: unknown result {}", fields[5]))?;
        let claim = Claim {
            id: fields[0].to_owned(),
            model: fields[1].to_owned(),
            scope,
            relation: fields[3].to_owned(),
            evidence,
            result,
            transition: optional(fields[6]),
            residual: optional(fields[7]),
            resource: optional(fields[8]),
            obligations: parse_set(fields[9]),
            consequence: optional(fields[10]),
        };
        if !ids.insert(claim.id.clone()) {
            return Err(format!(
                "line {line_number}: duplicate claim_id {}",
                claim.id
            ));
        }
        validate(&claim, line_number)?;
        count += 1;
    }

    Ok(format!(
        "SPOOKY claims={count}\nCLEAR\tclaim grammar exact\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_claim_family_is_admitted() {
        assert!(audit(include_str!("../examples/claims-exact.tsv")).is_ok());
    }

    #[test]
    fn unresolved_cannot_become_unsat() {
        assert!(audit(include_str!("../examples/claims-unresolved-as-unsat.tsv")).is_err());
    }

    #[test]
    fn fixed_point_needs_its_relation() {
        assert!(
            audit(include_str!(
                "../examples/claims-fixed-point-without-relation.tsv"
            ))
            .is_err()
        );
    }

    #[test]
    fn polynomial_time_needs_uniform_correct_bound() {
        assert!(
            audit(include_str!(
                "../examples/claims-polynomial-without-bound.tsv"
            ))
            .is_err()
        );
    }
}
