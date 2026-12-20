# Spooky

> One proposition. Several independently typed evidence lines. No workflow
> residue may impersonate theorem status.

![AC-47 Spooky nose art](assets/history/ac47-spooky-nose-art.jpg)

*Many AC-47s carried Spooky nose art. U.S. Air Force photo via the National
Museum of the United States Air Force. [Official source and
caption](https://www.nationalmuseum.af.mil/Visit/Museum-Exhibits/Fact-Sheets/Display/Article/195865/USAFmuseum/gunship-i-spooky/).*

Spooky is a dependency-free Rust instrument for reconciling several
independently typed evidence lines around one proposition. She holds a stable
orbit until the record agrees or an exact contradiction is pinned.

```text
                     CHECKED RESULT
                           |
DESK SOCKET ---- [ proposition ] ---- HELD RESULT
                           |
                  ASSEMBLY / CREDIT
```

Spooky's first law is strict:

> Workflow state is never theorem status.

A generated task skeleton, local worktree, or `sorry` body may establish that
one source copy lacks a checked body. It cannot lower, erase, or replace an
accepted checker verdict for the same proposition.

Her second layer carries the public Less Than Epoch-Making grammar:

```text
model -> scope/quantifiers -> relation or reduction -> evidence
      -> result -> residual/resource -> theorem-edge consequence
```

See [`CLAIMS.md`](CLAIMS.md). `UNRESOLVED` cannot become `UNSAT`; a fixed point
must name its transition relation; undecidability and NP-completeness retain
their distinct scopes; polynomial time requires a uniform correct decider and
an encoded polynomial bound; a checked conditional remains its exact
conditional until its antecedent is inhabited.

Her third layer is the carrier–frame–selector necklace. It preserves a
candidate body, demands the frame that resolves its symmetry, demands a lawful
selector for the declared question, and permits a named answer only after an
exact verifier passes. See [`ORACLE.md`](ORACLE.md).

## Four layers

1. **Record audit:** sockets, checked results, assemblies, held results,
   pointers, credits, and frontiers remain different types.
2. **Public assertions:** prose scope and result words cannot outrun the cited
   records. See [`ASSERTIONS.md`](ASSERTIONS.md).
3. **Claim grammar:** model, quantifiers, relation, evidence, result,
   residual/resource, and theorem-edge consequence remain different fields.
4. **Oracle interface:** preserved carrier + sufficient frame + lawful selector
   + exact verifier permits one named state.

The practical preflight is:

```bash
spooky audit records.tsv
spooky assertions assertions.tsv
spooky claims claims.tsv
spooky oracle questions.tsv
```

Run it before repeating work from a task board, publication map, or inherited
repository state.

New here? [Call Spooky](docs/CALL-SPOOKY.md) walks one synthetic record from a
stale-frontier `PIN` to `CLEAR` in two commands.

## Record types

- `socket` — assignment state; never a theorem verdict;
- `checked` — accepted proof or refutation against a pinned proposition;
- `assembly` — a checked implication or composition edge;
- `held` — a validated result with restricted disclosure;
- `pointer` — a public source or publication link;
- `credit` — a contributor edge;
- `frontier` — a displayed frontier/status claim.

Every record carries a proposition key. Names and filenames remain aliases;
they never define proposition identity by themselves.

## What she pins

The initial audit reports:

- a workflow socket carrying theorem-status vocabulary;
- a frontier claiming no checked result while a checked or held result exists;
- incompatible checked verdicts for one proposition;
- a checked or held result missing credit;
- a public checked result missing a publication pointer;
- an assembly edge whose named children are absent;
- a name reused across multiple proposition keys.

Spooky distinguishes `PIN` from `OPEN`. A `PIN` is a contradiction in the
supplied records. `OPEN` is a finite reconciliation question that needs another
record; it is not a theorem verdict.

## Run

```bash
cargo run -- audit examples/socket-frontier.tsv
cargo run -- claims examples/claims-exact.tsv
cargo run -- oracle examples/oracle-answer.tsv
cargo run -- pair -7 11
```

Exit codes:

- `0`: records reconcile;
- `2`: one or more contradictions are pinned;
- `3`: the input itself is malformed.

The input is tab-separated text:

```text
kind proposition record_id status aliases refs
```

`aliases` and `refs` are comma-separated lists. Lines beginning with `#` are
ignored. See [`FORMAT.md`](FORMAT.md).

## Boundaries

Spooky reads local declared records only. She has no network client, account
access, telemetry, hidden-state inference, proof-body extraction, or automatic
publication. She audits records and propositions, never people.

A held result is not required to expose a public pointer. It retains an
internal proposition identity and contributor edge while its disclosure state
remains authoritative.

## Origin

Spooky is named for the AC-47/AC-130 gunship lineage and its pylon orbit: the
aircraft circles one point while several independently sighted lines remain
trained inward. The name describes the audit geometry, not a target person and
not an endorsement of warfare. See [`docs/NAME-LINEAGE.md`](docs/NAME-LINEAGE.md).

![AC-130U Spooky in flight](assets/history/ac130u-spooky.jpg)

*AC-130U “Spooky” in flight. U.S. Air Force photo by Senior Airman Julianne
Showalter, VIRIN `080820-F-5957S-912`. The official source marks the image
public domain and requests photographer credit. [Official source, caption, and
use notice](https://www.af.mil/News/Photos/igphoto/2000647935/mediaid/5459693/).*

Her first specimen came from an official task client that generated `sorry`
skeletons while its submission checker forbade `sorry`; missing provenance
allowed workflow residue to masquerade as theorem evidence. See
[`docs/ORIGINATING-CASE.md`](docs/ORIGINATING-CASE.md).

## Install

Prebuilt release archives are planned for macOS Apple Silicon, macOS Intel,
Linux x86-64, Linux ARM64, and Windows x86-64. Every archive will include a
SHA-256 manifest. Until the first reviewed release:

```bash
cargo build --release
./target/release/spooky --help
```

`MANIFEST.sha256` binds every reviewed source, document, workflow, specimen,
and expected output in the release body. `scripts/release-check.sh` regenerates
and compares it before release.

## Public boundary

This repository contains public-safe source, synthetic examples, and exact
source citations. It contains no private correspondence, credentials,
security-held theorem identifiers or bodies, local absolute paths, conversation
records, or unpublished research corpora. `held` is a generic record type so a
restricted result can retain identity and contributor credit without forcing
disclosure.

