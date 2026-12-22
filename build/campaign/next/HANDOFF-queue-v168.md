# Handoff after queue-v168 (three families, ten cards)

## Result

Three ready families, ten cards, delivered on `card-campaign`:

- `q168-01-graveyard-creature-reduction` — Ghoultree; Writhing Necromass; Overwhelming Remorse (3).
- `q168-02-threshold-mystics` — Mystic Zealot; Mystic Crusader; Mystic Enforcer; Mystic Penitent (4).
- `q168-03-team-pump-trample` — Overcome; Spectral Hunt-Caller; Earthshaker Giant (3).

Product commit `d1f71281e` (card definitions, maps, tests, metadata, blocked rows) was pushed to
`origin/card-campaign`; remote matched `d1f71281e9a42897cb9f8678f9723980024bbfa9` after the push.
This delivery-record commit follows on the same branch. The session's three-family budget is
reached, so this run stops here.

No production engine, protobuf, relay or client file changed. Only handwritten RON definitions,
review maps, two new test modules and their existing harness registrations, presentation
metadata/checklist refresh, and blocked rows for the ejected provisional Aura cohort were added.
All mechanics reuse existing typed contracts:
- `GenericReduction(amount: Count(GraveyardCards(owners: Controller, filter: Creature)))` on
  Ghoultree/Writhing Necromass bodies (Writhing also Deathtouch) and on Overwhelming Remorse with
  `Exile(Chosen(AnyPermanent(permanent_types: [Creature, Planeswalker])))`;
- `ConditionalSelfModifier(condition: Quantity(GraveyardCards(owners: Controller), min: 7),
  delta_power/toughness, keywords: [Flying])` on the four threshold Human Nomad Mystics, with
  printed protections (Crusader black+red, Enforcer black) and Vigilance (Penitent);
- paired `PumpAll` + `GrantKeywordsAll(Trample)` over `Control(YouControl)` for Overcome (spell),
  Spectral Hunt-Caller (`{5}{G}` activated ability) and Earthshaker Giant (entry trigger with
  `exclude_self: true`).

## Queue expansion and revalidation

`build/campaign/queue-v168/` re-scans the remaining pinned Commander-legal normal-layout pool
after the v167 delivery: `scan_ready.py` reports 30 strict-ready rows, 16,050 near-miss cards
across 14,669 shapes, and 6 layout-ready rows in the current post-delivery state. Selected:
three strict-ready rows (Ghoultree, Overcome, Spectral Hunt-Caller) and seven near-miss
single-line/cohort candidates (Writhing Necromass, Overwhelming Remorse, the four threshold
mystics, Earthshaker Giant). `revalidation.tsv` records 10 cards, all `PASS`; source and
pinned-ruling snapshots live under `queue-v168/families/<family>/`. Pinned inputs unchanged:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

A provisional fourth cohort (`q168-02-land-aura-mana`: Sheltered Aerie, Weirding Wood, Grafted
Growth) was ejected during authoring: their green Auras use the shipped two-mana any-one-color
`ProduceMana` shape, whose five options make `CardFace::color_identity` compute WUBRG because
`single_color_mana_output` recognizes only one-mana outputs. The three Oracle IDs are recorded in
`build/campaign/blocked.tsv` under capability issue #560; no engine change was attempted. The
threshold-mystic cohort replaced it before freeze. Existing blocked rows (#515 through #559)
remain unchanged; no previously blocked Oracle ID was retried.

## Batch gate

`verify-aa101c04-324b-41d2-833b-aab56af23364` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q168-01-graveyard-creature-reduction`..`q168-03-team-pump-trample` (10 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,958 passed / 0 failed / 1 ignored across 21 suites** (the 13,938 baseline plus 20 new q168
tests: 15 scenario, 5 registry). Logs: `build/campaign/queue-v168/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-aa101c04-324b-41d2-833b-aab56af23364/summary.json`.

## Review

Round 1 used independent read-only reviewers against frozen bundles, all approved:

- `round1-review-bundle-q168-01-graveyard-creature-reduction` — SHA-256
  `6f8f9521440526d5bbcfb15615c8fc2fd2090a036a5b9dc10cda00e52b0634a4` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
  provenance note (deferred): historical red canary logs predate the provisional Aura cohort
  ejection and include removed Sheltered Aerie/Grafted Growth tests; the family-relevant
  `MissingCard` failures and final 15 scenario / 5 registry green logs plus 20 exact focused
  tests in `evidence-preparation.log` match the frozen content. No semantic rework.
- `round1-review-bundle-q168-02-threshold-mystics` — SHA-256
  `9e0fb6613169c52d6554ce51c2ea71ff660425a0eb1726660ea155d0f0591e2c` — **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence, no non-blocking nits. No
  semantic rework.
- `round1-review-bundle-q168-03-team-pump-trample` — SHA-256
  `8ebf2652cf0dbcd8f30710bf9339fa6409948410ee5cc9ef9220024876a760e6` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
  evidence nit (deferred): `q168-green-scenario.log` and `q168-green-registry.log` timestamps
  predate final rustfmt-only test-file edits; final-byte execution is evidenced by the 20 exact
  focused tests in `evidence-preparation.log`. No semantic rework. Two rounds total; no delta
  round was needed.

## Evidence

- Simplest canaries red 0/3 (`q168-red-simplest-canaries.log`) then green 3/3
  (`q168-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q168-red-hardest-canaries.log`) then green 3/3 (`q168-green-hardest-canaries.log`).
- Replacement threshold cohort canaries red 4/6 (`q168-red-threshold-canaries.log`;
  `MissingCard` for Mystic Zealot and Mystic Crusader) then green 6/6
  (`q168-green-threshold-canaries.log`).
- Remaining increment red (`q168-red-remaining.log`: 8 passed / 7 failed on still-missing
  definitions), final scenario file green **15/15** (`q168-green-scenario.log`), registry **5/5**
  (`q168-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace format checks, canonical card
  IDs, card conformance baseline, all 20 exact focused tests, authoring lint with `-D warnings`,
  and 4,477 direct-RON review maps and executable test references.
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside `evidence-preparation.log`):
  10 fingerprint rows and 10 checklist flips (6,850 -> 6,860); no unrelated fingerprint,
  fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): exit 0, `problems: 0`;
  `git diff --check` PASS; map-evidence subset PASS (10 maps).

## Semantic notes

- Graveyard reduction: Ghoultree `{7}{G}` 10/10 Zombie Treefolk, Writhing Necromass `{6}{B}`
  5/5 Deathtouch Zombie Giant, Overwhelming Remorse `{4}{B}` exile target creature or
  planeswalker; only caster-owned graveyard creature cards reduce generic cost, floors at `{G}` /
  `{B}` / `{B}`, mana values stay 8/7/5; noncreature and opponent cards never reduce; Remorse
  rejects nonmatching targets without spending mana and fizzles stale targets while keeping the
  paid cost.
- Threshold mystics: all four Human Nomad Mystic bodies cast at printed costs and colors;
  Mystic Zealot 2/4, Mystic Crusader 2/1 with protection black+red, Mystic Enforcer 3/3 green-white
  with protection black, Mystic Penitent 1/1 Vigilance; threshold counts only controller graveyard,
  off at six, on at seven with printed P/T bonus and flying, off below seven; Crusader rejects
  black/red spells and prevents red Pyroclasm damage; Enforcer rejects black but takes red damage;
  2022-12-08 marked-damage ruling exercised on Zealot and Enforcer.
- Team pump/trample: Overcome `{3}{G}{G}` +2/+2 and trample on resolved controlled set, later
  controlled creatures unaffected, trample excess combat damage, cleanup expiry; Spectral
  Hunt-Caller `{4}{G}` 4/4 with repeatable `{5}{G}` no-tap pump+trample including itself;
  Earthshaker Giant `{4}{G}{G}` 6/6 Trample Giant Druid whose entry trigger pumps only other
  controlled creatures +3/+3 and grants trample, expiring at cleanup.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information
  client or physical-identity surface changed beyond existing shared cost-reduction, exile,
  threshold static and team-pump/activation entry points.

## Blocked

New capability blocker filed as issue #560 (deduped against open/closed issues): Commander color
identity for the shipped two-mana any-one-color `ProduceMana` option shape. `single_color_mana_output`
recognizes only one-mana options, so producing two mana of any one color currently contributes
all five colors to `CardFace::color_identity` (affects shipped Gift of Paradise/New Horizons/
Transdimensional Bovine as well as the three ejected cards). `blocked.tsv` now records:
Sheltered Aerie `f2c408f6-3994-4a90-a9f5-f248eb976017`, Weirding Wood
`9ce5cc2f-e223-4c3b-adc1-c0109fd31762`, Grafted Growth `c4525b1c-5c3d-494e-b660-ba5a5a28f621`
under `#560`. No per-card issues or engine changes were made.

## State to resume from

Queue-v168 is delivered (three families/ten cards; three-family cap reached). Worktree is clean
and on `card-campaign` at this delivery record. Read-only next-queue preparation from the current
registry is under `build/campaign/next/queue-v169-prep/` (30 strict-ready rows, 16,050 near-miss
cards across 14,669 shapes, 6 layout-ready rows; see its `all-ready.tsv`, `near-miss.tsv`,
`layout-ready.tsv`). Re-scan/revalidate against the live registry, `CARDS.md`,
`queue-exclusions.txt` and updated `blocked.tsv` before selecting; expand under a fresh
`build/campaign/queue-v169/` directory. The `build/campaign/queue-v168/` selection, sources,
frozen round-1 bundles and evidence are retained for audit.
