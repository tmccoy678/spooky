# Public-assertion scope and evidence grammar

`spooky assertions` tests whether public prose outruns the records it cites.

```bash
spooky assertions examples/profile-scope.tsv
spooky assertions examples/equal-lead-evidence.tsv
```

Every file begins with `# spooky-schema: 1`, followed by:

```text
assertion_id	kind	claimed_scope	evidence_scope	claimed_status	evidence_status	certified	evidence_ids
```

`scope` compares prose breadth with evidence breadth. `support` compares a
result word with cited status and certification.

```text
record < proposition < cause_card < version < program < global
```

Questions, leases, in-progress work, and unresolved findings are not
conclusive evidence. `SCOPE_ERASURE` pins broader prose supported by a narrower
counter. `EVIDENCE_TYPE_ERASURE` pins completed-result prose citing
nonconclusive or uncertified records. Spooky reports the mismatch and cited
record IDs; she does not infer motive.

