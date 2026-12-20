# Exact computational claim grammar

Spooky's claim layer carries the Less Than Epoch-Making rule natively:

```text
model -> scope/quantifiers -> relation or reduction -> evidence
      -> result -> transition/residual/resource -> theorem-edge consequence
```

Run:

```bash
cargo run -- claims examples/claims-exact.tsv
```

The tab-separated header is:

It follows the required first line `# spooky-schema: 1`.

```text
claim_id	model	scope	relation	evidence	result	transition	residual	resource	obligations	consequence
```

Use `-` for an inapplicable optional field. Comma separates obligations.

## Native categories

- scopes: `instance`, `bounded_family`, `all_encoded_inputs`, `universal`;
- evidence: `witness`, `refutation`, `exhaustive`, `checked_proof`,
  `solver_certificate`, `reduction`, `analyzer_trace`, `metatheorem`;
- results: `SAT`, `UNSAT`, `UNRESOLVED`, `FIXED_POINT`, `UNDECIDABLE`,
  `NP_COMPLETE`, `POLYNOMIAL_TIME`, `CONDITIONAL`, `PROVED`, `REFUTED`,
  `OPEN`.

## Enforced obligations

| Result | Required form |
|---|---|
| `SAT`, `UNSAT` | instance/bounded-family scope + `semantic_verdict` |
| `UNRESOLVED` | analyzer trace + transition + residual + `analyzer_exhausted` |
| `FIXED_POINT` | declared transition + `terminal_for_transition` |
| `UNDECIDABLE` | universal scope + proof/metatheorem + `no_total_decider` |
| `NP_COMPLETE` | all encoded inputs + `membership_np,all_np_reduce` |
| `POLYNOMIAL_TIME` | all encoded inputs + resource bound + `uniform_decider,correctness,polynomial_bound` |
| `CONDITIONAL` | consequence + `antecedent,implication` |
| `PROVED` | `checked_derivation` |
| `REFUTED` | `checked_counterexample` |
| `OPEN` | named residual + `residual_named` |

The grammar keeps immediate computational contracts separate from theorem-edge
consequences. A polynomial SAT decider may name `P_eq_NP` as its consequence;
the decider record itself must still carry its uniformity, correctness, and
polynomial resource obligations.

Obligation words cannot launder an incompatible evidence type. In particular,
an `analyzer_trace` cannot establish `SAT` or `UNSAT`, even if its row claims a
`semantic_verdict`; it may establish `UNRESOLVED` only with the declared
transition and residual.

## Pinned scholarly authority

Public repository: `tmccoy678/less-than-epoch-making`

Commit: `20d05390a6560f1fa0501211951cddacc79479c9`

| Source | SHA-256 |
|---|---|
| `README.md` | `1e8e15a9c29d4bed7cdf2c42758bb5476a0ca7f6a916931314f3dad05a51cf36` |
| `claim-maps/FORMAL-CONSEQUENCE-THEOREM-MATRIX.md` | `8a2bb432530b288e9bf8b5e7d029f4dd19121d82ce3574610e9fc524d48e2fb3` |
| `reviews/LOCAL-CONSISTENCY.md` | `aed17ef8a5175dc8d4214efbe67d0af397d191e2905891f40700fd4110dbaf04` |
| `reviews/NP-COMPLETE-PROBLEMS.md` | `43b7ccef35906af1d9ce5789ec3983f44f1eb394a05df0b486ac70b994d803d3` |
| `formal/FORMAL-CONSEQUENCE-LAYERS.md` | `59825684f8c49827f4e933803bc61db4fe3bc1a8aa02ac8787cdef41afaddfe5` |

Spooky enforces the claim shape. The scholarly sources define and justify it.
The reviewed source hashes are also collected in `SOURCE-PROVENANCE.tsv`,
which distinguishes the included Lean copy from external public scholarship.

