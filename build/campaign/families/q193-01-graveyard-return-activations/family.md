# q193-01-graveyard-return-activations (3 cards)

Queue-v193 family 1 (multi-clause composition, 3 cards). All cards are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source snapshots:
`build/campaign/queue-v193/families/q193-01-graveyard-return-activations/source/<oracle_id>.json`
and rulings snapshots under `.../rulings/<oracle_id>.jsonl` (all empty: no pinned card rulings).
Revalidation record: `build/campaign/queue-v193/revalidation.tsv` (3 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Blessed Ghoul | fe99d90e-4809-4310-a3f7-ceb540511d55 | Lifelink / {2}{W/B}: Return this card from your graveyard to your hand. | `tricerules/tricerules-cards/data/blessed_ghoul.ron`; `authoring/review-maps/blessed_ghoul.json` |
| Clattering Augur | d88f249f-5bf1-448a-91d1-f81538dfd475 | This creature can't block. / When this creature enters, you draw a card and you lose 1 life. / {2}{B}{B}: Return this card from your graveyard to your hand. | `.../data/clattering_augur.ron`; `.../review-maps/clattering_augur.json` |
| Talons of Wildwood | 2ff309e3-90e0-40e7-a277-3df057f8f198 | Enchant creature / Enchanted creature gets +1/+1 and has trample. / {2}{G}: Return this card from your graveyard to your hand. | `.../data/talons_of_wildwood.ron`; `.../review-maps/talons_of_wildwood.json` |

## Typed semantics and shipped analogues

- Blessed Ghoul maps the printed `{W/B}` hybrid mana cost to `ManaCost::parse("{W/B}")`, the
  printed `Lifelink` keyword, and one `source_zone: Graveyard` activated ability with
  `costs: [Mana("{2}{W/B}")]` and `effect: [ReturnToOwnersHand(subject: Source)]`. Shipped
  analogue: Sanitarium Skeleton / Durable Coilbug / Clay Revenant / Merchant of Many Hats exact
  graveyard self-return; hybrid cost parser and Lifelink already ship. CR 702.15a-b, 602.1/602.2,
  602.5a-d, 118.3, 400.7, 608.2b.
- Clattering Augur maps `SelfCombatRestriction(restriction: (cant_block: true))` (Aesthir Glider
  analogue), `WhenSelfEntersBattlefield` with `[Draw(count: 1), LoseLife(amount: Fixed(1))]`
  (Dusk Legion Zealot / Phyrexian Rager analogue, printed order draw then loss), and the
  `{2}{B}{B}` `source_zone: Graveyard` `ReturnToOwnersHand(subject: Source)` ability (Jungle
  Creeper analogue). CR 509.1b, 603.6a, 121.1, 119.3, 608.2c, 602.5a-d, 118.3, 400.7.
- Talons of Wildwood maps `AuraAttach()`, `AttachedModifier(delta_power: 1, delta_toughness: 1,
  keywords: [Trample])` (Rancor analogue) and `{2}{G}` `source_zone: Graveyard`
  `ReturnToOwnersHand(subject: Source)` (Vineweft analogue). CR 303.4a, 613.4c, 702.19a-b,
  602.5a-d, 118.3, 400.7, 608.2b, 704.5m.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q193_batch_a.rs`, harness registration
`tricerules/tricerules-core/tests/scenario.rs`:

- `scenario q193_batch_a::q193_canary_graveyard_simplest_blessed_ghoul`: casts `{W/B}` with the
  white half, checks 1/1 white-black Zombie Cleric + Lifelink, moves to graveyard, rejects a
  missing-colored activation, then pays `{2}{W}` to return only itself to hand on resolution.
- `scenario q193_batch_a::q193_canary_graveyard_hardest_clattering_augur`: casts `{1}{B}`, draws
  the known top card then loses exactly 1 life (controller only), publishes Can't block, then
  returns itself with `{2}{B}{B}`.
- `scenario q193_batch_a::q193_graveyard_cards_cast_with_exact_characteristics`: Blessed Ghoul
  casts with both hybrid halves and prints the 1/1 body/colors/Lifelink; Clattering Augur prints
  its exact types/colors/body; Talons attaches to a chosen creature and modifies only that
  creature by +1/+1 and Trample.
- `scenario q193_batch_a::q193_graveyard_cards_activate_printed_graveyard_returns`: all three
  cards pay their exact graveyard costs (both hybrid halves for Blessed Ghoul), use the stack,
  return only the source to owner's hand as a new generation, and leave a graveyard bystander.
- `scenario q193_batch_a::q193_graveyard_cards_enforce_keywords_and_entry_order`: Blessed Ghoul
  lifelink gains exactly the 1 damage dealt in combat (21/19); Clattering Augur's forbidden
  block is neither offered nor accepted; its ETB at 1 life draws first then loses the game after
  the draw; Talons fizzles to the graveyard when its Aura target left before resolution.
- `scenario q193_batch_a::q193_graveyard_cards_reject_underfunded_wrong_zone_foreign_and_stale`:
  every card rejects underfunded and missing-colored graveyard activations atomically, rejects
  activation from the battlefield, rejects a foreign controller with exact mana, and a source
  exiled before resolution stays in exile rather than returning; Talons rejects a targetless cast.
- `scenario q193_batch_a::q193_supply_drop_cost_rejections_and_underfunded_casts` (shared
  underfunded-cast matrix) proves each of the 9 queue-v193 cards rejects an underfunded cast
  atomically with mana, hand, zones, life and stack preserved.

Registry module `tricerules/tricerules-cards/tests/q193_batch_a.rs` registered in
`tests/suites/mechanic_registry.rs`: `q193_batch_identity_matches_the_pinned_bulk`,
`q193_graveyard_return_shapes`, `q193_cards_fingerprint_match_pinned_oracle_text`.

## Rulings / acceptance

No pinned card rulings exist for these three Oracle IDs. All rules surface is existing shared
engine/targeting/cost/graveyard/stack/Lifelink/blocking/Aura behavior; no new interactive,
networking, privacy or physical-identity path was added. Manual/GUI acceptance: **N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`a9a4d9226aea236f5d6db46ce82313613640c299bf436e5c45862caf6edfd36f`:
**APPROVED for reviewed semantics**, no blocking defects, no missing required evidence.
Non-blocking optional nits (legal-blocker control in the Augur block test; optional Aura
filter/default and event-order observability) accepted/deferred with no product change; no delta
review opened for this family.

## Final gate and delivery

Combined full batch gate on unchanged committed tree
`9f04c0ce43cd4d7a764e3a9296bc380f625def9f` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-10e9b7c0-25fe-43b0-9dc8-ad5d0d09400b` PASS exit 0:
  `build/campaign/queue-v193/evidence/gate-batch-v193.log` / `.exit`, summary
  `build/verification-logs/verify-10e9b7c0-25fe-43b0-9dc8-ad5d0d09400b/summary.json`.
  Verification environment, Git diff check, Card Data Check and dependency boundary, every
  package format check, all-target Clippy and full Rust suite passed: **14,564 passed / 0 failed
  / 1 ignored across 21 suites** (14,540 q192 baseline plus 24 new q193 tests: 19 scenario, 5
  registry). Batch covers q193-01-graveyard-return-activations,
  q193-02-artifact-etb-utility and q193-03-flash-artifact-utility (9 cards). Pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `9f04c0ce43cd4d7a764e3a9296bc380f625def9f`.
