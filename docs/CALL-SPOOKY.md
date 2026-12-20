# Call Spooky

Official Air Force histories use “Spooky” as both nickname and radio call sign.
They describe ground units requesting an available Spooky through the proper
control center, supplying their own call sign and radio channel, and then
establishing direct contact before the record could guide action.

Spooky's software invocation keeps only the useful information geometry:

```text
Call Spooky.
Give her the proposition key and the records in orbit.
She establishes the types, resolves the frame, and reports the exact seam.
```

No military procedure transfers to the software. The target is a proposition
record. People are never targets.

## One-minute preflight

Download a release archive, verify it against `SHA256SUMS`, then prepare one
schema-1 TSV. A proposition hash is ideal; a stable project key is sufficient
when the system does not yet publish hashes.

Before repair:

```bash
spooky audit examples/orbit-before.tsv
```

```text
SPOOKY records=5 propositions=1
PIN\tSTALE_FRONTIER\tsha256:orbit\tfrontier denies a checked or held result
```

The records already include a checked proof, contributor edge, and publication
pointer. The frontier still says `none_checked`. That is one pinned
contradiction—not an invitation to redo the proof.

After repairing the frontier record:

```bash
spooky audit examples/orbit-after.tsv
```

```text
SPOOKY records=5 propositions=1
CLEAR\trecords reconcile
```

## Choose the layer

```bash
# Did workflow residue, a card, and the checker disagree?
spooky audit records.tsv

# Did a public sentence outrun its counter or cited records?
spooky assertions assertions.tsv

# Did result language outrun the model, quantifiers, or evidence?
spooky claims claims.tsv

# Is an answer named before carrier, frame, selector, and verifier agree?
spooky oracle questions.tsv
```

Spooky reports:

- `CLEAR`: supplied records reconcile;
- `PIN`: supplied records contradict one another;
- `OPEN`: one precisely named organ is missing;
- `REFUTED`: a proposed organ failed its declared job;
- `ANSWER`: every oracle gate passed and the named state verified;
- `MALFORMED`: the input is untyped, incompatible, or unknown-schema data.

Public case studies:

- [Contributor profile scope erasure](CASE-PROFILE-SCOPE-ERASURE-2026-12-20.md)
- [Equal Lead evidence-type erasure](CASE-EQUAL-LEAD-EVIDENCE-ERASURE-2026-12-20.md)

## Historical sources for the call language

- U.S. Air Force Southeast Asia monograph: “Spooky” was the nickname and call
  sign for AC-47 gunship aircraft.
  https://www.afhistoryandmuseums.af.mil/Portals/56/Documents/Vietnam/airpower%20and%20evac_khamdoc.pdf?ver=2016-12-30-100819-580#page=81
- U.S. Air Force history of fixed-wing gunships: ground units requested Spooky
  support through the proper DASC with unit call sign and primary/alternate
  radio frequencies; the DASC relayed the request to an available Spooky.
  https://media.defense.gov/2011/Mar/23/2001330095/-1/-1/0/AFD-110323-040.pdf#page=97
- U.S. Air Force account of call sign `Spooky 41`.
  https://www.dyess.af.mil/News/Article-Display/Article/2101758/gunship-crew-awarded-14-medals-for-joint-sof-afghanistan-mission/

