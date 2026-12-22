# q201-03-toughness-anthems (5 cards)

Queue-v201 family 3 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face Enchantments verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v201/families/q201-03-toughness-anthems/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v201/revalidation.tsv`
(5 PASS). Pinned ruling counts: Fortifying Provisions 3, Angelic Shield 1, Spidersilk Armor 0,
Builder's Blessing 0, Castle 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Fortifying Provisions | f00dc657-4695-497d-aad3-af7b6a3ccf94 | Creatures you control get +0/+1. / When this enchantment enters, create a Food token. | `tricerules/tricerules-cards/data/fortifying_provisions.ron`; `authoring/review-maps/fortifying_provisions.json` |
| Angelic Shield | 05b020fd-21be-495d-ae45-7de3b1224e6d | Creatures you control get +0/+1. / Sacrifice this enchantment: Return target creature to its owner's hand. | `tricerules/tricerules-cards/data/angelic_shield.ron`; `authoring/review-maps/angelic_shield.json` |
| Spidersilk Armor | ad73e5eb-197c-45a3-9d20-a406ba126c79 | Creatures you control get +0/+1 and have reach. | `tricerules/tricerules-cards/data/spidersilk_armor.ron`; `authoring/review-maps/spidersilk_armor.json` |
| Builder's Blessing | 33a64de1-dc78-43d3-b89e-b4b13049e174 | Untapped creatures you control get +0/+2. | `tricerules/tricerules-cards/data/builders_blessing.ron`; `authoring/review-maps/builders_blessing.json` |
| Castle | f3179c3c-7e53-44d2-b579-b9e677efe9d9 | Untapped creatures you control get +0/+2. | `tricerules/tricerules-cards/data/castle.ron`; `authoring/review-maps/castle.json` |

## Typed semantics and shipped analogues

- **Fortifying Provisions** (`{2}{W}`): line 1 `AnthemPt(filter: (controller: YouControl),
  delta_power: 0, delta_toughness: 1)`; line 2 mandatory
  `WhenSelfEntersBattlefield` trigger with `CreateTokens(token: "food", count: 1)`.
- **Angelic Shield** (`{W}{U}`): line 1 identical controller-wide `AnthemPt` +0/+1; line 2
  activated ability `ability_id: activated_01`, costs `[SacrificeSelf]`, effect
  `ReturnToOwnersHand(subject: Chosen((kind: Creature)))`, one mandatory `min 1/max 1` creature
  target group with effect index `[0]` and prompt `Choose target creature`.
- **Spidersilk Armor** (`{2}{G}`): line 1 two static abilities — `AnthemPt` controller-wide
  +0/+1 and `AnthemKeyword` controller-wide `Reach`, both mapped to Oracle line 1.
- **Builder's Blessing** (`{3}{W}`): line 1 `AnthemPt` with controller `YouControl`, matching
  `Creature` with `tapped: Some(false)`, `delta_power: 0`, `delta_toughness: 2`.
- **Castle** (`{3}{W}`): same printed untapped-only `AnthemPt` shape as Builder's Blessing.

Analogue reuse: Gaea's Anthem / Collective Blessing/controller-wide AnthemPt; Captain of the
Watch's shared-line AnthemPt + AnthemKeyword; Vinereap Mentor's entry Food token
`CreateTokens`; Heap Doll's `SacrificeSelf` activation cost and Aether Adept's
`Chosen(Creature)` `ReturnToOwnersHand` targeting. CR 604.2/611.3b (continuous static effects while the source remains), 611.3a
(continuous reevaluation of the untapped set), 613.1f (layer 6 reach grant), 613.4c (layer 7c
P/T modification), 109.5 ("you" = controller), 603.6a (entry trigger), 111.1/111.10b and 701.7
(predefined Food token), 602.2 / 118.3 / 701.21a (targeted activation with sacrifice cost), 115.1
/ 115.3 (one creature target), 400.7/608.2b (stale target fizzles) and 704.5f (0-toughness
destruction).

Pinned rulings disposition:
- Fortifying Provisions 2024-11-08 (1) "Whatever you do, don't eat the delicious cards." —
  **N/A** (non-rules flavor remark; no rules behavior). (2) Food is an artifact type and never a
  creature type — **exercised** by asserting the registered `food` definition's types are
  `["Artifact", "Food"]` and not a creature type. (3) A Food cannot pay multiple costs —
  **exercised** by consuming the single Food token through its own sacrifice ability and
  asserting the token leaves play and a second activation is rejected, with life gained once.
- Angelic Shield 2009-10-01: the Shield goes to the graveyard when the ability is activated,
  all creatures lose the +0/+1 while the ability is on the stack, and a creature that then dies
  before resolution is not returned — **exercised** by the canary with immediate source sacrifice,
  bonus loss on the stack, a damaged 1/1 destroyed by state-based actions before resolution, and
  a separate successful own/opponent creature return.

No new typed contract, primitive or keyword was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q201_batch_a.rs`; registry module
`tricerules/tricerules-cards/tests/q201_batch_a.rs`, both registered in the existing harnesses.

- `q201_canary_anthems_simplest_builders_blessing_pumps_untapped_controlled`: actual Builder's
  Blessing exact `{3}{W}` cast; untapped controlled creature +0/+2, tapped controlled and
  opponent creatures unchanged, later entry affected, tapping/untapping toggles the bonus, source
  leaving removes it.
- `q201_canary_anthems_hardest_angelic_shield_sacrifices_and_bounces_with_ruling`: actual exact
  `{W}{U}` cast; +0/+1 static scope; land target rejection without paying sacrifice; own creature
  returned after source sacrifice with bonus lost on the stack; 2009-10-01 damaged 1/1 destroyed
  before resolution so return fizzles; opponent creature also legal and returns to its owner's
  hand.
- `q201_toughness_anthems_each_card_applies_printed_static_bonus`: all five actual Enchantments
  cast at exact cost; untapped/tapped controlled and opponent scope per printed filter; reach on
  Spidersilk Armor; exactly one Food token on Fortifying Provisions' controller's battlefield and
  none for the opponent.
- `q201_toughness_anthems_cast_costs_and_underfunded_rejections`: all five exact casts and
  underfunded rejections with no mana spent and card retained.
- `q201_toughness_anthems_apply_dynamically_and_end_when_source_leaves`: all five affect later
  entries and stop when the source leaves, including granted reach.
- `q201_toughness_anthems_fortifying_provisions_creates_food_and_honors_rulings`: actual Food
  token count/controller/type identity, Food sacrifice activation cost and 3-life gain, single-use
  ruling, and opponent life unchanged.
- Registry `q201_batch_identity_matches_the_pinned_bulk`,
  `q201_cards_fingerprint_match_pinned_oracle_text`, and
  `q201_toughness_anthems_match_printed_shapes` assert exact identities, costs, Enchantment
  types, AnthemPt filter/tapped scope/deltas, entry Food trigger, sacrifice-bounce activated
  ability shape, and shared-line AnthemPt + AnthemKeyword pair.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v201/evidence/20261219-120025-106-q201-red-canary.log`
  (wrapper exit 1; six canaries failed with `MissingCard` before RON admission).
- Green canary logs: `build/campaign/queue-v201/evidence/20261219-121353-868-q201-green-canaries-simplest.log`,
  `20261219-122338-917-q201-green-canaries-simplest-auras.log`,
  `20261219-122339-758-q201-green-canaries-simplest-anthems.log` and
  `20261219-122357-043-q201-green-canaries.log` (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v201/evidence/20261219-124440-973-q201-scenario-tests.log`
  (exit 0, 17/17) and focused registry
  `build/campaign/queue-v201/evidence/20261219-125819-867-q201-registry-tests.log`
  (exit 0, 5/5). Final preparation batch summary
  `build/campaign/queue-v201/evidence/20261219-132438-089-q201-prepare.log` (exit 0:
  formatting, canonical IDs, conformance, 22 focused tests, authoring lint, 20 direct-RON maps
  with executable references, refresh and refreshed checklist validation). Metadata refresh
  `card-data-8f9fb30f-e890-4d7e-bcec-9395d1ecfa3a` (idempotent during preparation;
  `20261219-125441-270-q201-refresh-metadata.log` is the initial refresh) added the 20 batch
  fingerprint rows and 20 checklist flips; no unrelated drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `9ba1755caa00f3fedb2d9e4225a73b283bbc7454acbf013719fd5e0b8b3ab2ec`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking nit
  fixed without another review: the `fortifying_provisions.ron` comment and family record
  attribution now name Vinereap Mentor's entry trigger only (Mintstrosity has a dies trigger),
  a comment/documentation wording correction only; no semantics, map, test, fingerprint or
  checklist changed, so no delta review was required. The indirect Food single-use disposition
  of ruling (3) was accepted as adequate.
- Combined final batch gate on the unchanged committed product tree
  `9f8a8311a15468062d5fefad18a8dbaf52b72ee7` via `build/campaign/run-final-gate.sh`:
  passing gate `verify-0ac9776e-9130-4ee0-b168-619f6ff02b48` PASS exit 0
  (`build/campaign/queue-v201/evidence/20261220-202037-511-gate-batch-v201.log`, summary
  `build/verification-logs/verify-0ac9776e-9130-4ee0-b168-619f6ff02b48/summary.json`). Git diff check, Card Data Check and dependency boundary, every package format
  check, all-target Clippy and the full Rust suite passed: **14,761 passed / 0 failed / 1 ignored
  across 21 suites**. The combined gate covers `q201-01-subtype-anthem-lords`,
  `q201-02-aura-modifiers` and `q201-03-toughness-anthems` (20 cards). Product commit
  `9f8a8311a` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `9f8a8311a15468062d5fefad18a8dbaf52b72ee7`. Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive,
  networking, privacy or physical-identity path).
