# q163-02-exile-graveyard-three (3 cards)

## Selection

Queue-v163 family 2, three cards. The stable typed shape is face-level
`SpellEffectKind::MoveGraveyardCards { filter: GraveyardFilter { owner: AnyPlayer, card: None },
destination: Exile }` with one `min: 0, max: 3, relation: SameGraveyard` target group; Rapid
Decay and Scarab Feast add a hand-zone Cycling activated ability (`{2}` / `{B}`). Shipped
analogues: Qutrub Forayer (same `MoveGraveyardCards` to Exile with a `SameGraveyard` up-to-two
target group), Flame Jet and Secluded Steppe (hand-zone Cycling abilities). No new typed
contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v163/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 12c2b6bb-05f8-4291-b9a5-c4ddb7a69b9e | Decompose | {1}{B} | Sorcery | / | Exile up to three target cards from a single graveyard. |
| 2c769dfc-79be-4fcb-840c-b72cafdd0a23 | Rapid Decay | {1}{B} | Instant | / | Exile up to three target cards from a single graveyard. / Cycling {2} |
| 8b9043d3-a1c6-4f49-9c49-ef78bbfbd4ac | Scarab Feast | {B} | Instant | / | Exile up to three target cards from a single graveyard. / Cycling {B} |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v163/families/q163-02-exile-graveyard-three/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Decompose 0; Rapid Decay 1; Scarab Feast 0.

## Rulings and rules

Governing CR concepts: CR 115.1a/601.2c (targets chosen during announcement; up to three target
cards from a single graveyard), CR 701.14 (exile), CR 608.2b (targets illegal on resolution are
ignored while the spell still resolves for remaining legal targets; if all targets are illegal
the spell does not resolve), CR 702.29a (cycling is a hand-zone activated ability), CR 118.3
(costs) and CR 121.1 (drawing a card during cycling resolution).

- **Rapid Decay 2004-10-04 ruling**: "You pick the cards during announcement. If any are not
  there on resolution, any others that are there are still affected." **EXERCISED** by the
  hardest canary (one of two targets leaves the graveyard; the other is still exiled) and by the
  shared stale-target scenarios. Decompose and Scarab Feast print the identical Oracle text, so
  their actual-card scenarios also exercise partial-target resolution and stale sole-target
  fizzling; the ruling is attached only to Rapid Decay because the pinned corpus has no separate
  ruling rows for the other two cards.
- **Decompose/Rapid Decay/Scarab Feast scope**: "up to three target cards from a single
  graveyard" may target cards in any player's graveyard, but all chosen cards must share one
  graveyard; zero targets is legal. **EXERCISED** for all three cards (one opponent-graveyard
  target, zero targets, three targets, mixed-graveyard rejection, four-target rejection) and
  non-graveyard targets are rejected atomically.
- **Cycling**: hand-zone activated ability with printed mana cost and `DiscardSelf`, drawing one
  card; not activatable from the graveyard or while underfunded. **EXERCISED** for Rapid Decay
  and Scarab Feast for cast/cycle/underfunded paths; the graveyard-zone rejection scenario uses
  Rapid Decay while the registry test independently asserts `source_zone: Hand` for both cycling
  cards (accepted non-blocking review nit).

## The stable typed shape

1. `spell_effect: [MoveGraveyardCards(filter: (owner: AnyPlayer), destination: Exile,
   linked_exile_id: None)]`.
2. `targeting: Some((groups: [(min: 0, max: 3, effect_indices: [0], relation:
   Some(SameGraveyard))]))`.
3. Rapid Decay line 2 / Scarab Feast line 2: `activated_abilities` entry with
   `source_zone: Hand`, `costs: [Mana("{2}" or "{B}"), DiscardSelf]`, `effect: [Draw(count: 1)]`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Decompose | Qutrub Forayer's MoveGraveyardCards-to-Exile SameGraveyard mode | Sorcery, face-level spell effect, bound widened to up to three, no Cycling |
| Rapid Decay | Qutrub Forayer graveyard exile + Flame Jet's Cycling `{2}` | Instant, printed Cycling `{2}` on line 2 |
| Scarab Feast | Qutrub Forayer graveyard exile + Secluded Steppe's hand-zone Cycling shape | Instant, printed Cycling `{B}` on line 2 and `{B}` mana cost |

## Canaries and tests

- Simplest canary: **Decompose** — cast at `{1}{B}`, exile three target cards from one
  graveyard, leave untargeted cards in the graveyard.
- Hardest canary: **Rapid Decay** — partial stale-target resolution per the 2004-10-04 ruling
  and cycling `{2}` from hand for one card.
- Remaining card: **Scarab Feast** — cast at `{B}`, exile an opponent's graveyard card, accept
  zero targets, cycle for `{B}`; illegal and stale paths are looped across all three cards.
- `scenario q163_batch_a::q163_canary_simplest_decompose_exiles_up_to_three_from_one_graveyard`
- `scenario q163_batch_a::q163_canary_hardest_rapid_decay_exiles_remaining_targets_and_cycles`
- `scenario q163_batch_a::q163_exile_graveyard_three_cards_exile_up_to_three_and_cycle`
- `scenario q163_batch_a::q163_exile_graveyard_three_cards_reject_illegal_and_stale_paths`
- `mechanic_registry::q163_batch_a::q163_exile_graveyard_cards_match_printed_shape`
- `mechanic_registry::q163_batch_a::q163_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q163-red-simplest-canaries.log`) then green 3/3
  (`q163-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q163-red-hardest-canaries.log`) then green 3/3 (`q163-green-hardest-canaries.log`).
- Focused final-byte green: scenario **12/12** (`q163-green-scenario.log`), registry **4/4**
  (`q163-green-registry.log`).
- Metadata Refresh once: `build/campaign/queue-v163/evidence/metadata-refresh.log` and
  `build/verification-logs/card-data-388eb3f2-f4f1-46e4-82e6-98c2deec9986/` added three normal
  fingerprint rows and three checklist flips; no unrelated drift.
- Preflight: evidence preparation (`evidence-preparation.log`, 4,421 maps PASS); presentation
  audit (`presentation-audit.log`, problems 0); formatting PASS; Clippy with `-D warnings` PASS;
  `git diff --check` PASS.
- Batch gate ran once after independent review; see Review and gate.

## Presentation, privacy, targets and choices

Each map maps line 1 to `/faces/0/spell_effect/0` and `/faces/0/targeting`; the Cycling line maps
to `/faces/0/activated_abilities/0`. Graveyards are public; the spell target group publishes its
single-graveyard relation using the existing `SameGraveyard` presentation path. Cycling uses the
existing hand-zone activated ability presentation. No interactive, networking, hidden-information
or physical-identity surface changed. Manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 115.1a/601.2c, 701.14, 608.2b, 702.29a, 118.3,
121.1. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q163-02-exile-graveyard-three`, SHA-256
`60560c8e6d4de145c5482972c65a03c505d97ee228f4db55da4121e846bbee52`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
documentation/evidence nits (no product semantic, RON, map or test-expectation changes; no delta
review required): the family record's cycling draw citation was corrected from CR 701.24 to CR
121.1, and the cycling zone-restriction record now accurately notes the graveyard-zone rejection
scenario uses Rapid Decay while the registry test asserts `source_zone: Hand` for both cycling
cards; the optional opponent-exile zone assertion was not added.

Batch gate `verify-6497b50d-666b-45ae-9107-2b3f58411a19` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q163-01-amass-zombies`..`q163-03-discard-sorcery-speed` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,845 passed /
0 failed / 1 ignored across 21 suites** (the 13,829 baseline plus the 16 new q163 tests: 12
scenario, 4 registry). No proto, relay or client change. Product commit
`0db0fd18581ee6bb2394db1f57b96d372da91a07`; remote `origin/card-campaign` matched that SHA.
Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed.
