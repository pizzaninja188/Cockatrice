# Handoff after queue-v185 (three families, 17 cards)

## Result

Three ready families, 17 cards, delivered on `card-campaign`:

- `q185-01-mass-sweeps` (7) — Blazing Volley; Creeping Corrosion; Damnation; Final Judgment;
  Guan Yu's 1,000-Li March; Morningtide; Ritual of Soot.
- `q185-02-etb-modal-creatures` (5) — Aven Surveyor; Federation Probe; Inquisitor Exarch;
  Pollenbright Druid; Trusty Retriever.
- `q185-03-modal-one-or-both` (5) — Applied Biomancy; Fortuitous Find; Remember the Fallen;
  Soul Manipulation; Vandalize.

Product commit `c2d9e377ae8e1cd9b57970dd10e1d3f042645dd7` (17 card definitions, 17 direct-RON
review maps, two new test modules and their existing harness registrations, 17 presentation
fingerprint rows and 17 checklist flips) was pushed to `origin/card-campaign`; `git ls-remote`
verified the remote at that SHA. This delivery-record commit follows on the same branch. The
session's three-family budget is reached, so this run stops here; no fourth family was started.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- Mass sweeps (7): one untargeted spell instruction each — `DamageAll` 1 to opponent-controlled
  creatures (Blazing Volley; three-player scope tested); `DestroyAll` artifacts (Creeping
  Corrosion), creatures with `prevent_regeneration: true` (Damnation), tapped creatures (Guan
  Yu's 1,000-Li March) or mana value <= 3 (Ritual of Soot, with 2018-10-05 X=0/no-mana-cost
  ruling disposition and mana-value 0/2/3/4 boundary); `ExileAll` creatures to owner exile
  (Final Judgment); `ExileGraveyards(players: All)` (Morningtide; three players, only the
  resolving spell remains in its graveyard, other zones preserved). Indestructible/regeneration
  behavior, exact costs, underfunded atomic rejection and controller-relative player scope are
  tested.
- ETB choose-one modal creatures (5): one `WhenSelfEntersBattlefield` trigger with
  `modal: Some((min_modes: 1, max_modes: 1))` and two printed bullet modes — Aven Surveyor
  (Flying; self +1/+1 counter or return target creature, including itself; fixed-mode/source-
  leaves 2014-11-24 ruling); Federation Probe (Flying; target creature +1/+1 with cleanup
  expiry, or private Surveil 1 top-card graveyard/keep choice); Inquisitor Exarch (controller
  gains 2 life or target opponent loses 2); Pollenbright Druid (target creature +1/+1 counter,
  including self per 2019-05-03, or Proliferate with multi-kind/opponent/player/zero recipients,
  nonbattlefield counter-bearing card excluded from candidates and rejected as recipient per
  2023-02-04); Trusty Retriever (self +1/+1 counter or own-graveyard artifact/enchantment card
  to hand, with target-mode unavailability when no legal card exists).
- Choose-one-or-both modal spells (5): one `modal_spell: (min_modes: 1, max_modes: 2)` with two
  explicit single-target modes each — Applied Biomancy (+1/+1 with cleanup expiry or bounce;
  both modes on different or same creature), Fortuitous Find and Remember the Fallen (own-
  graveyard artifact/creature card return, each mode alone and both, wrong types/owners
  rejected; Remember the Fallen pinned 2011-06-01 one-legal-target ruling and committed single
  `chosen_modes` stack receipt), Soul Manipulation (counter target creature spell / return own
  creature card; noncreature-spell rejection, mode requirements and pinned 2009-05-01
  simultaneous-target ruling), Vandalize (destroy artifact / land; single modes, both modes,
  same artifact-land target and type rejection). Stale-target partial resolution keeps legal
  sibling modes for all four applicable compositions.

## Queue expansion and revalidation

Queue-v184 was already delivered at the starting head. A fresh read-only scan
(`build/campaign/next/queue-v185-prep/`) showed that modal bullet-prefixed mode lines unlock
additional ready cards when compared without the bullet prefix against shipped payload shapes.
This session created `build/campaign/queue-v185/` and revalidated 17 selected cards against the
live pinned state and registry/map/CARDS/exclusions/blocked snapshots. All 17 revalidation
checks `PASS` (`revalidation.tsv`); exact source JSON and pinned-ruling snapshots live under
`build/campaign/queue-v185/families/<family>/`; `cards.tsv` and `selection.md` retain exact
pinned print lines. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and
rulings `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Canonical ID
`guan_yus_1,000-li_march` (slash/comma/hyphen preserved by `slugify`; portable RON/map file stem
`guan_yus_1,000-li_march`; snake_case face id `guan_yus_1_000_li_march`) passed the canonical
card ID check and CardData gate. No previously blocked Oracle ID was retried; `blocked.tsv` is
unchanged and no new blocker or issue was created.

## Batch gate

`verify-4dbf0489-2c62-41b0-aaa1-cc17a0cf2f4f` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree
`c2d9e377ae8e1cd9b57970dd10e1d3f042645dd7`, one combined full gate covering
`q185-01-mass-sweeps`..`q185-03-modal-one-or-both` (17 cards): Git diff check, CardData Check
and dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,398 passed / 0 failed / 1 ignored across 21 suites** (the 14,372 q184 baseline plus 26 new
q185 tests: 21 scenario, 5 registry). Logs:
`build/campaign/queue-v185/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-4dbf0489-2c62-41b0-aaa1-cc17a0cf2f4f/summary.json`. Customer-facing
manual/GUI acceptance is **N/A** for all three families (no new interactive, networking,
privacy or physical-identity surface beyond existing shared casting/trigger/mode/target/life/
zone/board/library-choice display).

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a
single message (whole batch frozen first; each bundle contains all 17 RON/maps, shared tests/
docs/evidence and the family's source/rulings/family record):

- `q185-01-mass-sweeps` — round 1 bundle `round1-review-bundle-q185-01-mass-sweeps`, SHA-256
  `4fe19b6f46f9e1237d1d1c2e316ccdeae15ca1c29685e534866bc8fff655ea3f`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Non-blocking nits accepted and
  recorded: Damnation map wording called `darksteel_myr` an "indestructible noncreature"
  (corrected to "indestructible artifact creature" in map/gen_maps/review-brief); the frozen
  morningtide map timestamp post-dated its earlier map-check/preparation logs because a typo
  wording fix landed after freeze (both checks rerun green on final content); no direct
  `{X}`/token fixture was added for Ritual of Soot because Ornithopter proves the mana-value-0
  boundary and shared engine tests cover `{X}`/tokens. No round 2 review was needed for this
  family (wording-only changes).
- `q185-02-etb-modal-creatures` — round 1 bundle
  `round1-review-bundle-q185-02-etb-modal-creatures`, SHA-256
  `5f0794d3e32ffebc43cf64caab494c47551f1aad0c71faf08c3261d0d7e342d9`: **changes required** —
  definitions/maps/registry shapes correct; missing evidence for Pollenbright Druid's pinned
  2023-02-04 ruling that cards outside the battlefield cannot be chosen for Proliferate even
  if they have counters. Fixed: seeded a counter-bearing graveyard card, asserted absence from
  `candidate_object_ids`, submitted it as a recipient and required atomic rejection with the
  Proliferate prompt pending and counter unchanged, then completed the valid choice; updated
  map covers/family record. Round 2 delta bundle
  `round2-delta-review-bundle-q185-02-etb-modal-creatures`, SHA-256
  `8de9fc8cd83d865b9c4b15d5c6603df4952b6814193e96289be2cf396ff5b497`: **approved for reviewed
  semantics**, no blocking defects or missing evidence, no optional improvements.
- `q185-03-modal-one-or-both` — round 1 bundle
  `round1-review-bundle-q185-03-modal-one-or-both`, SHA-256
  `f55cc05ef4e77a8180abda613738f6698d076db698748d46ab52151cea2f7d0a`: **changes required** —
  definitions/maps/registry shapes correct; missing positive single-mode Remember the Fallen
  casts and missing direct fixed-mode assertion. Fixed: added positive `{2}{W}` casts for
  mode 0 alone (creature card only) and mode 1 alone (artifact card only) preserving other
  cards/zones, plus a direct stack `chosen_modes` assertion for the single committed
  `return_creature` mode and target; updated map covers/family record. Round 2 delta bundle
  `round2-delta-review-bundle-q185-03-modal-one-or-both`, SHA-256
  `99c87c5cb53c0faad6664f5ee80dba74d2afefefc002d84270f5fedc7f0291f7`: **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking optional nits
  (deferred): optionally mirror the `chosen_modes` assertion on the mode-1 cast; review-brief
  wording tightened in the build document after review without semantic impact.

Only two review rounds were used for the batch; no third round was needed. Shared delta files
also carried sibling-family wording/map updates noted above; no cross-family semantics changed.

## Evidence

- Canary red (`queue-v185/evidence/q185-red-canaries.log`, exit 101): historical pre-definition
  run; all six simplest/hardest canaries failed with `MissingCard` (0 passed / 6 failed).
- Simplest green (`q185-green-simplest-1.log`..`-3.log`, exit 0): each exact fully-qualified
  canary run `1 passed; 0 failed` (3/3 aggregate). Hardest green
  (`q185-green-hardest-1.log`..`-3.log`, exit 0): each `1 passed; 0 failed` (3/3 aggregate). All
  six canaries green (`q185-green-canaries.log`, exit 0): 6/6.
- Focused final scenario green (`scenario-tests.log`, exit 0): **21/21** actual-card scenarios
  covering all 17 cards (expanded assertions after round-1 review); focused registry green
  (`registry-tests.log`, exit 0): **5/5** identity/shape/fingerprint tests.
- Preparation (`evidence-preparation.log`, exit 0 after review fixes): workspace formatting
  checks, canonical card IDs, card conformance, all 26 exact focused tests, authoring lint
  `-D warnings`, 17 direct-RON review maps with executable test references, and idempotent
  metadata Refresh. Metadata Refresh (`metadata-refresh.log`, exit 0): 17 fingerprint rows, 17
  checklist flips and generated implemented-count update (7093 -> 7110 full; 8 partial
  unchanged); no unrelated fingerprint, fragment, exception or checklist drift. Map check
  (`map-check.log`, exit 0): 17 maps and executable references. `git diff --check` PASS at
  freeze and gate.
- `blocked.tsv` unchanged; no new blocker or issue created. Queue-v185 local review/evidence
  directories retained under `build/campaign/queue-v185/` (round 1 bundles and both round 2
  delta bundles preserved).

## Next-session prep

The three-family budget is reached; no fourth family was started. While round-1 reviewers ran,
read-only prep for the next queue was written under `build/campaign/next/queue-v186-prep/`
(`scan_ready.py`, `scan.log`, `all-ready.tsv` 31 strict-ready rows, `bullet-ready.tsv` 69
bullet-canonical modal-ready rows, `layout-ready.tsv` 8 rows, `near-miss.tsv`, `notes.md`,
`candidate-groups.md`, `shallow-triage.tsv`). This is unverified prep only — not selected or
revalidated. Next session should read live state from disk, revalidate remaining candidates
against pinned bulk and live registry/CARDS/blocked/exclusions, and expand under a new
`build/campaign/queue-v186/` directory if fewer than 3 ready families remain in the latest queue
selection.
