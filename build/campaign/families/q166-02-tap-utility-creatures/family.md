# q166-02-tap-utility-creatures (5 cards)

## Selection

Queue-v166 family 2, five cards. The stable typed shape is creatures whose printed utility is one
or more `{T}` activated abilities (plus a printed creature body): target-player mill
(Cathartic Adept), a prevention/damage ability pair (Samite Archer), a non-Human tap
(Sigardian Priest), the staged opponent-choice Arena fight (Magus of the Arena), and the
Nevinyrral's Disk sweep with an enters-tapped rider (Magus of the Disk). Shipped analogues:
Codex Shredder's mill, Alabaster Wall/Prodigal Pyromancer's prevention and damage, Avacynian
Priest's non-Human tap, Arena's fight activation, and Nevinyrral's Disk's sweep. No new typed
contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v166/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 44d30168-8203-4a8e-a11f-b4a068231e55 | Cathartic Adept | {U} | Creature — Human Wizard | 1/1 | {T}: Target player mills a card. |
| 5322a218-6a0c-4d86-835a-c87eb52aaf6a | Samite Archer | {1}{W}{U} | Creature — Human Cleric Archer | 1/1 | {T}: Prevent the next 1 damage that would be dealt to any target this turn. / {T}: This creature deals 1 damage to any target. |
| f2e22c9d-b0ec-42bb-a520-3c36df546ba0 | Sigardian Priest | {1}{W} | Creature — Human Cleric | 1/2 | {1}, {T}: Tap target non-Human creature. |
| 44865261-16f8-42d2-a388-a57173142eb0 | Magus of the Arena | {4}{R}{R} | Creature — Human Wizard | 5/5 | {3}, {T}: Tap target creature you control and target creature of an opponent's choice they control. Those creatures fight each other. |
| 3996aa0c-3322-43be-bbaf-7b66836a8ff4 | Magus of the Disk | {2}{W}{W} | Creature — Human Wizard | 2/4 | This creature enters tapped. / {1}, {T}: Destroy all artifacts, creatures, and enchantments. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v166/families/q166-02-tap-utility-creatures/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Cathartic Adept 0, Samite Archer 0, Sigardian Priest 1, Magus of the Arena 5 (one duplicated
target-change text), Magus of the Disk 1 (7 total records).

## Rulings and rules

Governing CR concepts: CR 602.1/602.2 and 302.6 (activation, tap cost, summoning sickness),
CR 115.1/115.4 (targets and any target), CR 701.17a-b (mill), CR 615.1a/615.7 (prevention shield),
CR 514.2 (cleanup expiry), CR 120.2/120.3 (damage), CR 205.3 (subtypes), CR 701.26 (tap),
CR 701.14a (fight uses current power), CR 608.2b (stale/partial target legality), CR 614.1d/614.12
(enters tapped), CR 701.8 (destroy), CR 702.12b (indestructible) and CR 701.19a-b (regeneration).

- **Sigardian Priest 2016-07-13**: a creature that is Human plus another type is not a non-Human
  creature. **EXERCISED** by `q166_sigardian_priest_taps_only_non_human_creatures_for_one_mana_and_tap`
  with Human Cleric and Human Soldier targets rejected, non-Human tapped, land rejected, missing
  mana/wrong actor/stale target paths, and exact `{1}` plus tap payment.
- **Magus of the Arena 2007-02-01 (five records)**: if either target leaves before resolution the
  remaining target is tapped but no damage is dealt (both leaving leaves the ability unresolved);
  tapped creatures can be targeted and still deal damage; the controller always chooses their
  creature first. **EXERCISED** by
  `q166_canary_hardest_magus_of_the_arena_opponent_chooses_and_creatures_fight`,
  `q166_magus_of_the_arena_partial_illegality_and_tapped_targets`,
  `q166_magus_of_the_arena_fight_uses_current_power_after_announcement` and
  `q166_magus_of_the_arena_rejects_an_unaffordable_payment_without_paying_costs`. The
  target-changing ruling is **N/A**: no family card changes ability targets.
- **Magus of the Disk 2013-07-01**: if an effect gives it indestructible or regenerates it, it
  won't be destroyed by its own ability. **EXERCISED** by
  `q166_magus_of_the_disk_survives_its_own_sweep_when_indestructible_or_regenerated` with both
  Indestructibility and a Regenerate shield.
- **Cathartic Adept** and **Samite Archer** have no pinned rulings. Mill count/destination, self
  and opponent player scope, summoning sickness, target requirement and shared tap cost are
  **EXERCISED** by
  `q166_canary_simplest_cathartic_adept_mills_one_card_from_target_player` and
  `q166_cathartic_adept_mills_self_or_opponent_and_requires_tap_target_and_control`. Samite
  Archer's exact cast, prevention shield amount/consume/cleanup expiry, exact one damage, illegal
  and stale targets are **EXERCISED** by
  `q166_samite_archer_cast_cost_prevention_and_cleanup_expiry` and
  `q166_samite_archer_deals_one_damage_and_rejects_illegal_or_stale_targets`.

## The stable typed shape

1. **Cathartic Adept**: `MillTargetPlayer(count: 1, target: AnyPlayer)` behind `[Tap]`; no
   targeting block (the effect's player target is implicit).
2. **Samite Archer**: two `[Tap]` abilities: `PreventNextDamage(amount: 1, target: AnyTarget)`
   and `DamageTarget(amount: Fixed(1), target: AnyTarget)`.
3. **Sigardian Priest**: `[Mana("{1}"), Tap]`; `Tap` on `Chosen(Creature, excluded_subtypes:
   ["Human"])`.
4. **Magus of the Arena**: `[Mana("{3}"), Tap]`; ordered `Tap` (you), `Tap` (opponent), `Fight`
   with two target groups (controller chooses first; chosen opponent chooses their controlled
   creature for group 1).
5. **Magus of the Disk**: `EntersTapped(Self_)`; `[Mana("{1}"), Tap]`;
   `DestroyAll(AnyPermanent, permanent_types: [Artifact, Creature, Enchantment])`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Cathartic Adept | Codex Shredder mill ability | creature 1/1 at {U}; only the mill ability |
| Samite Archer | Alabaster Wall prevention + Prodigal Pyromancer damage | two separate tap abilities on one Human Cleric Archer 1/1 at {1}{W}{U} |
| Sigardian Priest | Avacynian Priest | identical non-Human tap mechanic, printed 1/2 body |
| Magus of the Arena | Arena | creature 5/5 at {4}{R}{R}, same staged opponent-choice fight |
| Magus of the Disk | Nevinyrral's Disk | creature 2/4 at {2}{W}{W} with the same enters-tapped and sweep |

## Canaries and tests

- Simplest canary: **Cathartic Adept** — taps to mill one opponent card.
- Hardest canary: **Magus of the Arena** — staged own target, opponent creature choice, exact
  `{3}` and tap payment, tap and fight.
- Remaining cards: **Samite Archer**, **Sigardian Priest**, **Magus of the Disk**.
- `scenario q166_batch_a::q166_canary_simplest_cathartic_adept_mills_one_card_from_target_player`
- `scenario q166_batch_a::q166_canary_hardest_magus_of_the_arena_opponent_chooses_and_creatures_fight`
- `scenario q166_batch_a::q166_cathartic_adept_mills_self_or_opponent_and_requires_tap_target_and_control`
- `scenario q166_batch_a::q166_samite_archer_cast_cost_prevention_and_cleanup_expiry`
- `scenario q166_batch_a::q166_samite_archer_deals_one_damage_and_rejects_illegal_or_stale_targets`
- `scenario q166_batch_a::q166_sigardian_priest_taps_only_non_human_creatures_for_one_mana_and_tap`
- `scenario q166_batch_a::q166_magus_of_the_arena_partial_illegality_and_tapped_targets`
- `scenario q166_batch_a::q166_magus_of_the_arena_fight_uses_current_power_after_announcement`
- `scenario q166_batch_a::q166_magus_of_the_arena_rejects_an_unaffordable_payment_without_paying_costs`
- `scenario q166_batch_a::q166_magus_of_the_disk_enters_tapped_and_sweeps_the_printed_permanent_types`
- `scenario q166_batch_a::q166_magus_of_the_disk_survives_its_own_sweep_when_indestructible_or_regenerated`
- `mechanic_registry::q166_batch_a::q166_tap_utility_creatures_match_printed_shape`
- `mechanic_registry::q166_batch_a::q166_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q166_batch_a::q166_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q166-red-simplest-canaries.log`) then green 3/3
  (`q166-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q166-red-hardest-canaries.log`) then green 3/3 (`q166-green-hardest-canaries.log`).
- Remaining six-card increment red log `q166-red-remaining.log`; final-byte dense scenario file
  green **23/23** (`q166-green-scenario.log`); registry **5/5**
  (`q166-green-registry.log`).
- Metadata Refresh (`metadata-refresh.log`; repeat inside `evidence-preparation.log`): 12
  fingerprint rows, one fragment row (Joiner Adept), 12 checklist flips (6,827 -> 6,839); no
  unrelated drift.
- Preparation (`evidence-preparation.log`): formatting, canonical IDs, conformance baseline,
  28 exact focused tests, authoring lint with `-D warnings`, and 4,456 review maps/references PASS.

## Presentation, privacy, targets and choices

Cathartic Adept maps line 1 to the tap mill ability; the target player is public. Samite Archer
maps lines 1-2 to its two separate tap abilities. Sigardian Priest maps line 1 to the non-Human
tap ability. Magus of the Arena maps line 1 to the ordered activation; its own target is chosen
first, the chosen opponent's second target choice is a public staged activation choice, and both
creatures are tapped and fought. Magus of the Disk maps lines 1-2 to the enters-tapped static and
the artifact/creature/enchantment sweep. No hidden-information, network or client surface changed;
manual/GUI acceptance is **N/A**: only existing shared mill, prevention/damage, tap, fight and
destroy-all prompts are reused.

## MTG applicability

Commander-legal normal single-face cards. CR 602.1/602.2, 302.6, 115.1/115.4, 701.17a-b, 615.1a/
615.7, 514.2, 120.2/120.3, 205.3, 701.26, 701.14a, 608.2b, 614.1d/614.12, 701.8, 702.12b and
701.19a-b. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q166-02-tap-utility-creatures`, SHA-256
`3234d8b23c1403518fd9a44aeac9a4a4bc89cc23758e0de249b72fd8848139bd`): **CHANGES REQUIRED** for two
required-evidence gaps:
- Magus of the Arena's current-power fight was not exercised by actual-card q166 evidence; fixed
  by adding `q166_magus_of_the_arena_fight_uses_current_power_after_announcement`, which resolves
  Battlegrowth on the announced own Grizzly Bears (3/3) before the fight and asserts both the
  3/3 creature and the 3/3 Hill Giant die.
- Sigardian Priest's wrong-actor assertion used an illegal land target/no mana; fixed initially by
  providing a legal non-Human target and 1, then in round 2 by passing priority to player 1 and
  asserting priority_player_id == 1, the exact controller/zone rejection
  (`EngineError::Illegal("ability source is not in its authored zone")`, not the priority gate),
  untapped Priest, unchanged pools and empty stack.
Non-blocking nits fixed: ruling record total corrected to 7; Fight CR citation corrected from
701.12 to 701.14a in the RON comment and record. The Magus of the Arena RON change was comment-only
(no mechanics changed).

Round 2 delta (frozen bundle `delta-review-bundle-q166-02-tap-utility-creatures`, SHA-256
`8911433620dc8085c93b64230b3ab057c19ab44f2ee4f4e22a66cc422a522415`): **CHANGES REQUIRED** only
for the Sigardian Priest priority-gate issue; Magus current-power evidence accepted. Round 3
justification: the round-2 delta identified a defect that changes test expectations/evidence (the
wrong-actor rejection occurred at the priority gate rather than the controller check), which is
the campaign's permitted reason for a third round. Round 3 delta (frozen bundle
`round3-delta-review-bundle-q166-02-tap-utility-creatures`, SHA-256
`1d977168bb6ba064e92696ac8744dc3250630eaf240cfffbb8362091515442c5`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
existing Arena registry test's stale "reuse witness is private" negative admission guard was
removed in the separate test-only commit `f61ebf02b` as an integration fix required to admit the
reviewed Magus of the Arena; no card semantics or q166 scenario expectations changed.

Batch gate `verify-055af513-f263-4dcf-bc47-2e7093dc90ce` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q166-01-land-mana-permanents`..`q166-03-single-target-removal` (12 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,917 passed / 0 failed / 1 ignored across 21 suites** (the 13,889 baseline plus 28 new q166
tests: 23 scenario, 5 registry). No production engine, protobuf, relay or client change.
Product commits `fa5f61328` (card definitions/tests/metadata) and `f61ebf02b` (test-only removal
of the obsolete negative assertion in the existing Arena registry test, which had asserted that
the now-reviewed Magus of the Arena reuse witness was not admitted); remote `origin/card-campaign`
matched `f61ebf02b4a32f8d5cee4d06b952f0f29e65c753` after the push (the delivery-record commit
follows on the same branch). Manual/GUI acceptance is **N/A**: no interactive, networking,
privacy or physical-identity surface changed.
