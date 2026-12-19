# q200-01-flashback-riders (5 cards)

Queue-v200 family 1 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v200/families/q200-01-flashback-riders/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v200/revalidation.tsv`
(5 PASS). Pinned ruling counts: all five cards carry the six generic 2021-03-19 flashback rulings
(6 / 6 / 6 / 6 / 6).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Strangling Soot | 6c9d3ad0-1ede-41de-a1b4-15de9c728216 | Destroy target creature with toughness 3 or less. / Flashback {5}{R} | `tricerules/tricerules-cards/data/strangling_soot.ron`; `authoring/review-maps/strangling_soot.json` |
| Gnaw to the Bone | 7b92ac54-3883-48cf-b01e-be9797dc1649 | You gain 2 life for each creature card in your graveyard. / Flashback {2}{G} | `.../data/gnaw_to_the_bone.ron`; `.../review-maps/gnaw_to_the_bone.json` |
| Chill of Foreboding | cd1677e4-c356-43cd-9766-5fb8a1e64249 | Each player mills five cards. / Flashback {7}{U} | `.../data/chill_of_foreboding.ron`; `.../review-maps/chill_of_foreboding.json` |
| Volcanic Spray | dcf3cd72-3c3d-4847-83be-105966b0cd6a | Volcanic Spray deals 1 damage to each creature without flying and each player. / Flashback {1}{R} | `.../data/volcanic_spray.ron`; `.../review-maps/volcanic_spray.json` |
| Howling Gale | 06118cec-ae63-4720-988d-df9cc15ccfab | Howling Gale deals 1 damage to each creature with flying and each player. / Flashback {1}{G} | `.../data/howling_gale.ron`; `.../review-maps/howling_gale.json` |

## Typed semantics and shipped analogues

- **Strangling Soot**: `Instant` for `{2}{B}`, mana value 3, black with black-red color identity
  (the red flashback symbol counts under CR 903.4). Face-level `flashback_cost: Some("{5}{R}")`
  plus `Destroy(subject: Chosen((kind: Creature, toughness: Some(AtMost(3)))))` and one mandatory
  creature target group. Copy of Collar the Culprit / Complete Disregard's toughness-bounded
  Destroy filter with Dream Twist / Ancient Grudge's flashback field (CR 701.8, 115.1/601.2c,
  613.1g/608.2b, 702.34a-d).
- **Gnaw to the Bone**: `Instant` for `{2}{G}`, mana value 3, green with green color identity.
  `flashback_cost: Some("{2}{G}")` plus `GainLife(amount: Count(Affine(terms: [(coefficient: 2,
  quantity: GraveyardCards(owners: Controller, filter: Some((card_type: Some(Creature)))))])))`.
  Copy of Folk Medicine / Aerial Assault's counted GainLife and Calamitous Cave-In's Affine
  graveyard-card cohort count with Dream Twist's flashback field (CR 119.3, 608.2h, 702.34a-d).
- **Chill of Foreboding**: `Sorcery` for `{2}{U}`, mana value 3, blue with blue color identity.
  `flashback_cost: Some("{7}{U}")` plus `Mill(count: 5, who: EachPlayer)`. Copy of Koma's Faithful's
  each-player Mill and Dream Twist's flashback field (CR 701.17a-b, 121.1, 702.34a-d).
- **Volcanic Spray**: `Sorcery` for `{1}{R}`, mana value 2, red with red color identity.
  `flashback_cost: Some("{1}{R}")` plus ordered `DamageAll(amount: 1, kind: (kind: Creature,
  excluded_keywords: [Flying]))` then `DamagePlayer(amount: 1, who: EachPlayer)`. Copy of Rolling
  Temblor's flying-excluded DamageAll and Dry Spell / Fire Tempest's DamageAll + DamagePlayer
  pair with Dream Twist's flashback field (CR 120.2/120.3, 702.9a, 608.2c, 704.5g/514.2,
  702.34a-d).
- **Howling Gale**: `Instant` for `{1}{G}`, mana value 2, green with green color identity.
  `flashback_cost: Some("{1}{G}")` plus ordered `DamageAll(amount: 1, kind: (kind: Creature,
  required_keywords: [Flying]))` then `DamagePlayer(amount: 1, who: EachPlayer)`. Copy of Corrosive
  Gale / Rough Tumble's flying-required DamageAll and Dry Spell / Fire Tempest's DamageAll +
  DamagePlayer pair with Dream Twist's flashback field (CR 120.2/120.3, 702.9a, 608.2c,
  704.5g/514.2, 702.34a-d).

No new typed contract, primitive, keyword or presentation shape was added. Each map covers every
raw printed line with the effect path and `/faces/0/flashback_cost`; no tokens are referenced.
Manual/GUI acceptance is **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Pinned rulings disposition

Every card's `rulings/<oracle_id>.jsonl` holds the same six 2021-03-19 flashback rulings. For
**each** of Strangling Soot, Gnaw to the Bone, Chill of Foreboding, Volcanic Spray and Howling
Gale:

1. "A spell cast using flashback will always be exiled afterward, whether it resolves, is
   countered, or leaves the stack in some other way." — **exercised**: the card-specific scenario
   and canaries assert Zone::Exile after a resolving flashback cast; the shared
   `q200_flashback_countered_spell_is_still_exiled` counters an actual flashback Chill of
   Foreboding with Counterspell and still asserts Zone::Exile with no mill.
2. "You must still follow any timing restrictions and permissions, including those based on the
   card's type. For instance, you can cast a sorcery using flashback only when you could normally
   cast a sorcery." — **exercised** by the shared timing fixture: Chill of Foreboding (sorcery)
   rejects flashback during the opponent's turn while Howling Gale (instant) succeeds there; the
   other cards use the same face-type spell cast path.
3. "You can cast a spell using flashback even if it was somehow put into your graveyard without
   having been cast." — **exercised** by the Strangling Soot stale-target fixture, which places
   Strangling Soot directly into the graveyard with `inject_graveyard_card` and flashback-casts it
   successfully; the other cards use the same graveyard source path.
4. "To determine the total cost of a spell, start with the mana cost or alternative cost (such as
   a flashback cost) you're paying, add any cost increases, then apply any cost reductions. The
   mana value of the spell is determined only by its mana cost, no matter what the total cost to
   cast the spell was." — **exercised** by exact pool-zero normal and flashback payments in every
   card's scenario and by registry printed-cost/mana-value identity; no cost increases apply to
   these cards.
5. "If a card with flashback is put into your graveyard during your turn, you can cast it if it's
   legal to do so before any other player can take any actions." — **exercised** by every card's
   scenario casting from hand, resolving into the graveyard, and immediately flashback-casting in
   the same main phase; the shared underfunded fixture also rejects flashback while the card is
   still in the hand and normal casting from the graveyard.
6. "'Flashback [cost]' means 'You may cast this card from your graveyard by paying [cost] rather
   than paying its mana cost' and 'If the flashback cost was paid, exile this card instead of
   putting it anywhere else any time it would leave the stack.'" — **exercised** by every card's
   exact alternate cost and Zone::Exile assertions, and by the Strangling Soot / shared fixtures
   rejecting a second flashback cast from exile.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q200_batch_a.rs` (part of the 18-test q200
scenario module), registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q200_batch_a.rs`, registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q200_canary_flashback_simplest_chill_of_foreboding_mills_each_player_and_flashbacks`: exact
  `{2}{U}` and `{7}{U}` payments, both players mill exactly five with library/graveyard counts
  and zone changes, spell self in graveyard, then exile and rejected reuse.
- `q200_canary_flashback_hardest_volcanic_spray_damages_nonfliers_and_each_player_and_flashbacks`:
  exact `{1}{R}` and flashback payments, nonflying-only creature damage, 1/1 death and 3/3
  survivor damage, both players lose 1 twice, fliers untouched, spell exiles.
- `q200_flashback_strangling_soot_kills_toughness_three_or_less_and_rechecks_the_filter`:
  toughness-3 kill, toughness-4/noncreature/player target rejections without mana spend,
  toughness recheck on resolution, flashback kill/ exile, and stale-target fizzle with bystander
  preservation.
- `q200_flashback_gnaw_to_the_bone_counts_only_your_creature_cards_and_flashbacks`: exact costs,
  three own creature cards counted at two life each, own noncreature cards and opponent creature
  cards ignored, opponent life unchanged, repeated flashback and exile.
- `q200_flashback_howling_gale_damages_only_fliers_and_each_player_and_flashbacks`: exact costs,
  flying-only creature damage, dying 1/1 flier, surviving flier damage accumulation, ground
  creatures untouched, both players lose 1 twice, exile.
- `q200_flashback_shared_underfunded_wrong_zone_and_timing_paths`: all five cards reject
  underfunded normal and flashback casts, flashback from hand and normal cast from graveyard,
  sorcery flashback during opponent's turn, and allow instant flashback on opponent's turn.
- `q200_flashback_countered_spell_is_still_exiled`: actual Chill of Foreboding flashback cast is
  countered by Counterspell, exiles instead of remaining on stack/graveyard, and produces no mill.
- Registry `q200_batch_identity_matches_the_pinned_bulk`,
  `q200_cards_fingerprint_match_pinned_oracle_text`, `q200_flashback_riders_match_printed_shapes`
  assert exact identities, costs, color identities including red from Strangling Soot's flashback
  symbol, fingerprints, flashback costs and the four typed effect shapes.

## Evidence and delivery

- Red canary `build/campaign/queue-v200/evidence/20261219-093850-765-q200-red-canary.log`
  (wrapper exit 1; 6/6 family canaries failed with MissingCard before RON admission).
- Green canary `build/campaign/queue-v200/evidence/20261219-095110-611-q200-green-canary.log`
  (exit 0, 6/6).
- Focused scenario tests `build/campaign/queue-v200/evidence/20261219-095920-577-q200-scenario-tests.log`
  (exit 0, 17/17; before the final added counter test) and preparation batch
  `prepare-card-batch-d77d4ad3-fc3a-4a33-aa9c-eaa0a941745c` (exit 0: formatting, canonical IDs,
  conformance, 23 focused tests, authoring lint, 14 map checks, idempotent Refresh; summary
  `build/campaign/queue-v200/evidence/20261219-104346-738-q200-prepare-post-review-fix.log`).
- Metadata Refresh `card-data-4db5af0d-c9c0-443b-817f-a77016335f30` added 14
  fingerprint rows and 14 checklist flips; the preparation refresh
  `card-data-43a67d8e-3d66-464b-9cfd-529bdd6347b3` was idempotent; no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `4f72eac9c508189574855b785b46b1ddaa166c2ebedea3eed09d86e550e70b3b`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence, optional improvements none.
- Combined final batch gate on the unchanged committed product tree
  `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` via `build/campaign/run-final-gate.sh`:
  passing gate `verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714` PASS exit 0
  (`build/campaign/queue-v200/evidence/20261219-105804-176-gate-batch-v200.log`,
  summary `build/verification-logs/verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714/summary.json`).
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,739 passed / 0 failed / 1 ignored
  across 21 suites**. The combined gate covers `q200-01-flashback-riders`,
  `q200-02-etb-destroy-cohort` and `q200-03-spell-cost-reduction` (14 cards). Product commit
  `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
