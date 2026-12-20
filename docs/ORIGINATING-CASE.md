# Originating case: task sockets versus theorem status

Spooky's first specimen came from a public task client with two incompatible
roles:

1. assignment created a Lean work file ending in `by sorry` and instructed the
   worker to replace it;
2. submission expressly refused both `sorry` and `admit`.

The generated file therefore encoded only one fact:

```text
DESK SOCKET — proposition materialized; no proof verdict encoded here
```

During a later repository audit, absent durable provenance allowed six such
historical files to be mistaken briefly for present theorem-status evidence.
Reading the client and checker together exposed the category error.

Spooky makes that type boundary executable. A socket cannot be labelled
`proved` or `refuted`; it cannot override a checked result; and a frontier
denying a checked result is pinned.

The public reproducibility record and corrective request are:

- [Task-socket status boundary](https://github.com/tmccoy678/pequalnp-proofs/blob/audit/theorem-ledger-20261215-pequalnp-proofs/notes/TASK-SOCKET-STATUS-BOUNDARY-2026-12-20.md)
- [OpenGoat Discussion #222588, comment 20573539](https://github.com/open-goat/pequalnp-proofs/discussions/222588#discussioncomment-20573539)

Spooky does not assume that generated sockets caused every stale public status.
She proves the local category error and asks the platform to identify which
production selectors, reviews, counters, or explanations consumed comparable
workflow state.

