# Carrier–frame–selector oracle interface

Spooky carries an exact universal interface, not a universal decision
procedure:

```text
invariant carrier
      +
minimal frame datum
      +
independent lawful selector
      +
exact verifier
      ->
named exact state
```

The carrier preserves the candidate body. The frame resolves the symmetry the
carrier intentionally forgets. The selector chooses the live branch for the
declared question. The verifier alone permits `ANSWER`.

If an organ is absent, Spooky returns its typed `OPEN`. If an organ is lossy,
incompatible, unsound, or rejected, she returns `REFUTED`. If the record claims
an answer before the gates pass, or erases a necessary frame/selector while
multiple candidates remain, she returns `PIN`.

## Pair necklace

The executable integer instantiation mirrors the checked Lean theorem:

```bash
cargo run -- pair -7 11
```

It carries `(a,b)` as `(a+b, |a-b|)`, adds the bit `[b <= a]`, and reconstructs
the ordered pair exactly. Swapping the inputs preserves the carrier and changes
only the frame/decoded order.

Lean proves the theorem over every linear ordered field. The Rust command is an
exact signed-64-bit integer instantiation; it is not a replacement for the
Lean proof.

## Finite oracle gate

```bash
cargo run -- oracle examples/oracle-answer.tsv
```

Header:

It follows the required first line `# spooky-schema: 1`.

```text
question_id	candidates	carrier	frame	selector	verifier	named_state
```

Values:

- carrier: `preserved`, `lossy`, `unknown`;
- frame: `supplied`, `not_needed`, `missing`, `incompatible`;
- selector: `lawful`, `not_needed`, `missing`, `unsound`;
- verifier: `passed`, `failed`, `missing`;
- named state: exact state name, or `-`.

`not_needed` is admitted only when one candidate remains. A named state before
all gates pass is `PIN PREMATURE_ANSWER`.

## Pinned theorem authority

The public release carries the checked Lean source at
[`formal/CarrierFrame.lean`](formal/CarrierFrame.lean) and the executable
integer instantiation. The source is byte-identical to the reviewed authority
at extraction; its SHA-256 is pinned below.

| Source | SHA-256 |
|---|---|
| `formal/CarrierFrame.lean` | `bfc9ed8350ffc46fdd7e0d186b8da0e2bc818c48d6f204ce1b4e15cb93f78aea` |

The authority states the exact boundary: the reconstruction law is universal
at its algebraic type; domain-specific carrier maps, frames, selectors,
termination/resource theorems, and final verifiers remain separate
obligations.

Reproduce in any Mathlib project with the compatible Lean classes:

```bash
lake env lean formal/CarrierFrame.lean
```

