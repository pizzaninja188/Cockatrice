# q141-02-graveyard-soft-counter

Three blue instants whose shared typed shape is one
`CounterTargetSpell(unless_controller_pays: Some(Count(GraveyardCards(owners: Controller))))`
with a one-spell target group, plus a shipped rider. Swallowed by Leviathan ships the exact
graveyard-count soft counter; Censor and Miscalculation ship the resolution-time payment choice.

## Cards

| Card | Oracle ID | Cost | Rider |
|---|---|---|---|
| Circular Logic | `b071bbaf-79fa-413b-807b-2cc86c8a8125` | `{2}{U}` | Madness `{U}` |
| Countervailing Winds | `2c51e20b-07b2-4c96-8d73-87379aafbc7c` | `{2}{U}` | Cycling `{2}` |
| Rakshasa's Disdain | `a8fe6204-9f55-45e5-99b3-43f2761ce8a3` | `{2}{U}` | none |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v141/families/q141-02-graveyard-soft-counter/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**10 / 1 / 1**.

## Rulings

- **Circular Logic** (2022-12-08): count the controller's graveyard as the spell resolves; the
  resolving spell is still on the stack and is not counted. Madness discards into exile, casts
  from exile for the alternative cost, and otherwise follows normal spell timing and destination.
- **Countervailing Winds** (2017-07-14): count the graveyard at resolution; the resolving spell is
  not counted.
- **Rakshasa's Disdain** (2014-11-24): count the graveyard at resolution; the resolving spell is
  not counted.

## The stable typed shape

1. Index 0: `CounterTargetSpell` with `unless_controller_pays: Some(Amount::Count(...))` reading
   the controller's live graveyard count through `GraveyardCards(owners: Controller)`.
2. Target group: `min: 1`, `max: 1`, `effect_indices: [0]`; a spell is the only legal target.
3. Riders: Circular Logic's `Madness(cost: "{U}")` static and Countervailing Winds' hand-zone
   `{2}, DiscardSelf: Draw 1` cycling ability; Rakshasa's Disdain is bare.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Circular Logic | Swallowed by Leviathan's soft counter + Fiery Temper's madness | `{2}{U}`, madness `{U}` |
| Countervailing Winds | Swallowed by Leviathan's soft counter + Primoc Escapee's cycling | `{2}{U}`, cycling `{2}` |
| Rakshasa's Disdain | Swallowed by Leviathan's soft counter | `{2}{U}`, no rider |

## Canaries and tests

- Simplest canary: **Rakshasa's Disdain** — three cards in the caster's graveyard produce a
  three-mana payment choice; declining counters the targeted Bolt.
- Hardest canary: **Circular Logic** — Thrill of Possibility discards it while a Bolt is on the
  stack, the madness offer casts it for `{U}`, and the graveyard-count payment then decides the
  Bolt.
- Tests: `tricerules-core/tests/scenario/q141_batch_a.rs` (five soft-counter scenarios) and
  `tricerules-cards/tests/q141_batch_a.rs` (identity, fingerprint and typed-shape checks).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`; preparation check
  `card-evidence-71cf4647-2add-46ad-8b0f-836e846e04e3`.

## Evidence

- Red with the RONs absent: the batch canary failed at `missing card data` before implementation
  (`build/campaign/queue-v141/evidence/q141-red.log`).
- Green: **15/15** batch scenarios (`q141-scenario-green.log`) and **5/5** registry tests
  (`q141-registry-green.log`).
- Preparation: formatting (`q141-fmt.log`), focused Clippy (`q141-clippy.log`), review-map/test
  reference check (`q141-evidence-check.log`).
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch
  (`build/verification-logs/card-data-e41c0309-a705-41f3-aa2f-a6c663c97e25/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q141-02-graveyard-soft-counter`
(SHA-256 `8c5f41c04b5fcd66aca82118a893e9e09cf602f2cff91493e9312acfa02b18a1`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Accepted
non-blocking nits fixed without another review: revalidation was rerun after the maps and
checklist existed; review-map fixtures were narrowed to the tests that actually execute each
card; the preparation citation was refreshed. Deferred optional coverage: a live graveyard-count
mutation after cast, an all-graveyards counterexample, and a non-spell-target rejection test.

## Batch

Queue-v141 consolidated full gate `verify-6a34d883-3df2-487f-aeea-7644d61de7d0`, exit 0:
**13,408 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v141
families (9 cards; `q141-01-divided-damage`..`q141-03-cant-block-cantrip`). Product commit
`e089c16b7`; remote `e089c16b739cdbbe5917010406325fd959a20762`. The gate ran on the frozen
reviewed tree and the product commit captures those exact bytes.

## MTG applicability

All three cards are Commander-legal. CR 701.6a (counter), 118.12/118.12a (optional
resolution-time payment), 115.1/601.2c (a spell is the target), 608.2b (stale stack target),
702.29a-b (cycling) and 702.35a-d (madness). Manual/GUI acceptance is **N/A**; the cards reuse the
shipped soft-counter payment, cycling and madness prompts.
