# Handoff after queue-v159 (three families, nine cards)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q159-01-beast-token-spells` — Beast Attack, Hunting Pack, Shadowbeast Sighting (3), plus the
  new data-only registered 4/4 green Beast token definition `data/tokens/beast_g_4_4.ron`.
- `q159-02-second-from-top` — Isolation at Orthanc, Chronostutter, Bury in Books (3).
- `q159-03-artifact-enters-pump` — Glaze Fiend, Towashi Songshaper, Mandible Justiciar (3).

Product commit: `10372d088119d1df7d5d3eddcb138d0f8ef687f9`.
`origin/card-campaign` matched that SHA after the push.

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
`CreateTokens` with the existing `TokenDefinition` shape, `PutInOwnersLibrary(SecondFromTop)` with
`TargetMatchGenericReduction`, and `WheneverPermanentEntersBattlefield` with
`exclude_source` + `PumpTarget(Source)`.

## Batch gate

`verify-1a6e9e2f-f0ca-4ab6-8659-0ef388038fb6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family
batch:

**13,756 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target
Clippy and the full Rust suite. The count is exactly the prior 13,740 baseline plus the sixteen
new q159 tests (twelve scenario, four registry). No proto, relay or client change.

## Review

Round 1 used three independent read-only reviewers, one per family, dispatched together against
the frozen round-1 bundles. All three returned **APPROVED for reviewed semantics**, no blocking
defects and no missing required evidence:

- `round1-review-bundle-q159-01-beast-token-spells` — SHA-256
  `41575b6c8a967ae6caaa10f67623a8325112e0d2720129cb37091d5b597f5ac7`.
- `round1-review-bundle-q159-02-second-from-top` — SHA-256
  `e921ac9376994521bfdfd6e9efaea13243b8b7bd0eb6b0c0ec34f1fb40da155c`.
- `round1-review-bundle-q159-03-artifact-enters-pump` — SHA-256
  `cd9cfde318f3ef5214fac1b22e2a93a7677453c693f34848fd61ed4f0dae185c`.

Accepted non-blocking nits (no semantic or test-expectation changes; no delta review required):
the Shadowbeast Sighting canary pays its alternative cost through the cast path without a
separate pool-total assertion (family wording narrowed); the mana-value checks recompute from the
registered face rather than an independent stack query; the token registry assertions do not
separately inspect empty static/evasion fields; the registry Program test asserts binding count
rather than each binding field; the preflight `clippy.log` is zero-byte because Clippy ran quiet
(the batch gate reruns Clippy with full logs). Attribution-only RON comments (replacing inaccurate
Avatar Enthusiasts references with Beast-Kin Ranger + Machinesmith Automaton) and family-record
wording were corrected clerically after round 1; product semantics, tests and expected values did
not change, and the batch gate runs on the final product bytes.

## Evidence

- Canary increments: simplest canaries red 0/3 (`q159-red-simplest-canaries.log`) then green 3/3
  (`q159-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q159-red-hardest-canaries.log`) then green 3/3 (`q159-green-hardest-canaries.log`).
- Final-byte intentional red with all nine card definitions and the token definition absent:
  scenario **0/12** (`q159-red-scenario.log`) and registry **1/4** (`q159-red-registry.log`, the
  fingerprint table test passes without the registry). Focused green on restored definitions:
  scenario **12/12** (`q159-green-scenario.log`), registry **4/4** (`q159-green-registry.log`).
- Metadata Refresh `card-data-b2893716-cc2b-40c4-ba60-62ef03b58682`: nine normal-card fingerprint
  rows and nine checklist flips (6,749 → 6,758). No unrelated drift.
- `update-card-data.ps1 -Mode Check` PASS in
  `card-data-156f7b46-2c87-4029-90bc-ab2bf14b53fb`; presentation audit PASS; formatting PASS for
  both packages; Clippy with `-D warnings` PASS; `git diff --check` PASS.

## Semantic notes

- All three Beast spells create exactly one 4/4 green Beast creature token for the caster (two
  through Storm with one earlier spell; copies not cast) and Beast Attack / Shadowbeast Sighting
  flash back, preserve printed mana value, and exile after flashback.
- Isolation at Orthanc, Chronostutter and Bury in Books place a target creature into its owner's
  library exactly second from the top, clamping to top only for an empty library; Bury in Books
  costs `{2}{U}` only for an attacking creature target and `{4}{U}` otherwise; stale targets
  fizzle and noncreature targets are rejected without spending mana/card.
- Glaze Fiend, Towashi Songshaper and Mandible Justiciar trigger only for another artifact their
  controller controls, pump the source by the printed values until end of turn, stack multiple
  triggers, and expire at cleanup. Glaze Fiend has Flying and its colored-artifact trigger ruling
  is exercised with the shipped colored artifact `+2 Mace`; Mandible Justiciar has Lifelink.
- Manual/GUI rules acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed. Manual token-art display confirmation for the new data-only `Beast` 4/4 token
  is deferred to the user because the external Magic-Token database is not part of this repo.

## Blocked

No new blocker. `build/campaign/blocked.tsv` was not modified, and no listed Oracle ID was retried.
The existing `#515` through `#558` blocked rows remain unchanged.

## State to resume from

Queue-v159 is delivered (three families, nine cards; the session's three-family cap is reached).
The remaining strict normal-layout ready pool is the remaining singleton/pair remnants plus the
already-blocked protection group; candidate next-session one-missing groups should be revalidated
against the current registry and pinned bulk. The `build/campaign/queue-v159/` selection, sources,
review bundles and evidence are retained for audit.
