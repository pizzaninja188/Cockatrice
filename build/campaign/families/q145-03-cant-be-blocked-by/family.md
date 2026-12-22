# q145-03-cant-be-blocked-by

Nine creatures whose shared typed shape is one source-only `SelfCombatRestriction` with
`cant_be_blocked_by` filters carrying the shipped `required_keywords` / `excluded_keywords`
predicates. Giltgrove Stalker, Vine Mare and War-Name Aspirant ship the same list with power/color
filters; Battlefield Percher and Cloud Djinn ship the same keyword predicates on the blocking side.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Gnat Alley Creeper | `17f930a9-64ee-46f9-8a7c-8877e532c94f` | `{2}{R}` | Creature — Human Rogue | 3/1 | Can't be blocked by creatures with flying |
| Skyscythe Engulfer | `b7cc831c-c1a1-4ea4-ae78-5be2b6173407` | `{5}{G}` | Creature — Phyrexian Beast | 6/5 | Reach, trample / Can't be blocked by creatures with flying |
| Stone Spirit | `63bc0a02-0d6c-4a00-8b17-1b024f830219` | `{4}{R}` | Creature — Elemental Spirit | 4/3 | Can't be blocked by creatures with flying |
| Orchard Spirit | `b6eb56a7-4dfe-4d51-a1df-55f892c1b014` | `{2}{G}` | Creature — Spirit | 2/2 | Can't be blocked except by creatures with flying or reach |
| Signal Pest | `724f3d2f-0513-4efd-961f-56a7ea7b5731` | `{1}` | Artifact Creature — Pest | 0/1 | Battle cry / Can't be blocked except by creatures with flying or reach |
| Spire Tracer | `9b38ab81-7ee7-4d89-878b-3507e44836ca` | `{G}` | Creature — Elf Scout | 1/1 | Can't be blocked except by creatures with flying or reach |
| Silhana Ledgewalker | `5b15dcac-38dc-4957-bc01-40153ea07559` | `{1}{G}` | Creature — Elf Rogue | 1/1 | Hexproof / Can't be blocked except by creatures with flying |
| Treetop Rangers | `e4606bc2-faaa-4dd8-9109-55ce3440cf5b` | `{2}{G}` | Creature — Elf Ranger | 2/2 | Can't be blocked except by creatures with flying |
| Treetop Scout | `f62d4910-4547-43f6-909c-fc6a86ecc922` | `{G}` | Creature — Elf Scout | 1/1 | Can't be blocked except by creatures with flying |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v145/families/q145-03-cant-be-blocked-by/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned 2007-05-01
rulings on the flyer-prohibition cards confirm reach creatures can block because they don't have
flying; the same date's rulings on the "except by flying" cards confirm reach cannot block those.

## The stable typed shape

1. One `static_abilities[0].definition == SelfCombatRestriction { restriction:
   CombatRestriction { cant_be_blocked_by: [ObjectFilter] } }` (CR 509.1b, 613.1g). The list is
   source-only; it does not make the creature unblockable and does not affect other attackers.
2. The filter kinds are:
   - `required_keywords: [Flying]` for "can't be blocked by creatures with flying" (the filter
     matches flyers, which are then prohibited; reach creatures have no flying and can block).
   - `excluded_keywords: [Flying]` for "except by creatures with flying" (the filter matches
     nonflyers, which are then prohibited; reach creatures have no flying and cannot block).
   - `excluded_keywords: [Flying, Reach]` for "except by creatures with flying or reach" (only
     creatures with neither keyword are prohibited).
3. Skyscythe Engulfer adds reach and trample (CR 702.17, 702.19); Silhana Ledgewalker adds
   hexproof (CR 702.18); Signal Pest adds battle cry, the shipped `WheneverSelfAttacks` +
   `PumpAll(exclude_self, combat_role: Attacking, +1/+0)` trigger (CR 702.91).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Treetop Scout | Giltgrove Stalker's cant_be_blocked_by list with the printed excluded-keyword leaf | 1/1 body, nonflyer exclusion |
| Treetop Rangers | Treetop Scout | 2/2 body |
| Silhana Ledgewalker | Treetop Scout + hexproof | 1/1, hexproof |
| Gnat Alley Creeper | Treetop Scout inverted to `required_keywords` | 3/1 body, flyer prohibition |
| Stone Spirit | Gnat Alley Creeper | 4/3 Elemental Spirit |
| Skyscythe Engulfer | Gnat Alley Creeper + reach/trample | 6/5 Phyrexian Beast |
| Orchard Spirit | Signal Pest exclusion | 2/2 Spirit |
| Spire Tracer | Signal Pest exclusion | 1/1 Elf Scout |
| Signal Pest | Goblin Wardriver battle cry + Orchard Spirit exclusion | 0/1 artifact creature |

## Canaries and tests

- Simplest canary: **Treetop Scout** — a flyer is offered; an ordinary creature and a reach
  creature are not, and the engine rejects the reach block (pinned 2007-05-01).
- Hardest canary: **Signal Pest** — battle cry pumps each other attacking creature and not itself;
  a flyer and a reach creature are both legal blockers; an ordinary creature is not.
- Shared coverage: `q145_cant_be_blocked_cards_share_the_printed_keyword_restrictions` (all nine
  cards, all three filter modes, source-only control, printed keywords).
- Scenario: `tricerules-core/tests/scenario/q145_batch_a.rs`; registry:
  `tricerules-cards/tests/q145_batch_a.rs`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the simplest canary absent: `MissingCard("treetop_scout")`, exit 101 —
  `build/campaign/queue-v145/evidence/q145-canary-red.log`.
- Accepted round-1 nits after the frozen review: the Giltgrove Stalker attribution now identifies
  it as the list analogue rather than an excluded-keyword card, and the map keyword references were
  completed.
- Focused green: scenario **10/10**, registry **6/6**
  (`q145-scenario-green.log`, `q145-registry-green.log`).
- Preflight: formatting, focused Clippy on both packages, direct-RON evidence check, map evidence
  validation, metadata Check and `git diff --check` all exit 0
  (`q145-fmt-core.log`, `q145-fmt-cards.log`, `q145-clippy-core.log`, `q145-clippy-cards.log`,
  `q145-map-evidence.log`, `metadata-check.log`, `q145-diff-check.log`).
- Metadata Refresh added 23 fingerprint rows and 23 checklist flips for the batch; no unrelated
  drift (`build/verification-logs/card-data-2d422a8e-69e2-4761-8133-7f51570459e7/`).

## Review

Round 1 on frozen bundle `review-bundle-q145-03-cant-be-blocked-by`
(`b9fb9e90a9eee15843478a2080ed95e2a92261d01871dc5f07aa39b31d31b9c3`): **no blocking defects**.
Accepted non-blocking nits were all evidence/wording: the Giltgrove Stalker attribution now names
it as the list analogue rather than an excluded-keyword card, the map keyword references were
completed, and the battle-cry/canary assertions were strengthened. Because no finding changed card
semantics or a required expectation, no delta review was requested. Final inspection bundle after
those evidence-only edits: `review-bundle-q145-03-cant-be-blocked-by-final`(the hash is recorded in `build/campaign/next/HANDOFF-queue-v145.md`).

## Batch

Queue-v145 consolidated full gate `verify-a31d49da-e273-4684-993f-43c293f5075d`, exit 0:
**13,485 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v145 families
(23 cards; `q145-01-count-creature`..`q145-03-cant-be-blocked-by`). The gate included CardData,
the dependency boundary, every package format check, all-target Clippy and the full Rust suite.
Product commit `a7af02c94`; `origin/card-campaign` matched
`a7af02c94d64f0798527ee378ebe4fc3ae1ef423`. The gate ran on the frozen reviewed tree; only
`build/` records changed afterwards.

## Blockers and gaps

No blocked card and no partial admission. The filter predicates, battle cry, reach, trample and
hexproof are shipped typed surfaces; the family changes no engine contract.

## MTG applicability

All nine cards are Commander-legal, normal-layout and single-face. CR 509.1b (block declaration
restrictions), 613.1g (current characteristics), 702.17 (reach), 702.19 (trample), 702.18
(hexproof) and 702.91 (battle cry). Manual/GUI acceptance is **N/A**; every card reuses a shipped
prompt and effect surface.
