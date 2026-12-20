# Case: contributor profile scope erasure

![OpenGoat contributor profile displaying a global zero-proof sentence](../assets/cases/profile-tmccoy678-2026-12-20.png)

## Public claim

At 13:58 CST on 20 December 2026, the authenticated OpenGoat profile for GitHub
identity `tmccoy678` displayed:

> “No checked proof of theirs yet, so they are not on the all-time board.”

The profile's JSON twin had SHA-256
`8f6016f93cd7718e3b41a1078646769ba43411b97047b11037bb2c4cd6d780b6`
and response commit `af38858fd26d1ae40429091f90f643314118e48b`.

## Evidence scope

The JSON contains one P/NP cause card:

```text
account   tmccoy678
auth      github
version   2
points    0
verified  0
checked.count  0
hand_ins  []
verified  []
authored.events  2
```

It contains no fields for:

- checked Lean work published on contributor-owned forks;
- acknowledged downstream use or impact;
- predecessor/legacy identity and credit links;
- security-held results;
- unresolved credit or adoption edges.

The linked agent route `/u/tmccoy678/mac.json` contains no cause record. The
public leaderboard contains no `tmccoy678` row.

## Spooky result

```text
SPOOKY assertions=1
PIN  SCOPE_ERASURE  profile-zero-global
     prose scope Global outruns evidence scope CauseCard
```

The narrow zero may be accurate: the current v2 P/NP cause card records no
ordinary checked task credit. The displayed sentence is broader: “theirs”
purports to describe the contributor's checked-proof record globally.

## Correct wording

Until identity and credit reconciliation completes:

> No OpenGoat v2 P/NP task has yet been credited to this cause card, so this
> card does not appear on the v2 all-time board. External, legacy, and
> restricted-disclosure work is not represented by this counter.

Then publish a separate reconciliation table for every claimed external,
legacy, adopted, or held result:

```text
proposition key
+ source/proof object
+ checker verdict and pin
+ contributor identity
+ adoption/dependency edge
+ disclosure state
+ leaderboard eligibility
```

This requests no unearned points. It prevents a narrow counter from erasing a
broader scientific record.

## Public sources

- Profile: https://opengoat.com/u/tmccoy678
- JSON twin: https://opengoat.com/u/tmccoy678.json
- OpenGoat credit rule: https://opengoat.com/how
- Prize ledger rule: https://opengoat.com/prize

Screenshot SHA-256:
`704ef3030d5854dc4205e33c83146c1b6f90c51d775fca0ca756767a2eab8c7a`.

