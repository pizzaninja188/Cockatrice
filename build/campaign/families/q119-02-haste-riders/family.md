# q119-02-haste-riders

Six cards, simple keyword-plus-one-rider cohort. Shared printed entry: `Haste`. Each card adds
exactly one independent shipped non-keyword rider line.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Chandra's Emberling | d3576617-7867-4c3d-aa31-d6742483465b | {2}{R} | Creature — Gremlin Elemental | 2/2 | noncreature spell cast: +1/+1 counter on itself |
| Crocodile of the Crossing | e5e31d27-3907-4c65-a988-a754f217e061 | {3}{G} | Creature — Crocodile | 5/4 | entry -1/-1 counter on target creature you control |
| Fervent Cathar | 94bcae2f-86a6-4d38-b8e1-5ebf69dc7cbc | {2}{R} | Creature — Human Knight | 2/1 | entry: target creature can't block this turn |
| Iron-Barb Hellion | 6ec9f9a9-9e66-4d81-ae22-dc0de596acd5 | {5}{R} | Creature — Hellion Beast | 5/4 | this creature can't block |
| Mad Prophet | 91081181-aec6-47de-b8ef-241a2f4fe880 | {3}{R} | Creature — Human Shaman | 2/2 | {T}, discard a card: draw a card |
| Voldaren Duelist | a96d0496-babc-4774-9b72-bea9d2b22743 | {3}{R} | Creature — Vampire Warrior | 3/2 | entry: target creature can't block this turn |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v119/families/02-haste-riders/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Copy-from and differences

- Chandra's Emberling: Boar-q-pine's noncreature-cast counter trigger plus `Haste`.
- Crocodile of the Crossing: Baleful Ammit's entry `PutCounters(MinusOneMinusOne)` chosen
  controller creature, with `Haste` in place of lifelink.
- Fervent Cathar and Voldaren Duelist: Crossway Vampire's entry `ApplyCombatRestriction(cant_block)`
  plus `Haste`; their bodies and costs remain the printed ones.
- Iron-Barb Hellion: Aesthir Glider's `SelfCombatRestriction(cant_block)` plus `Haste`.
- Mad Prophet: Charging Strifeknight's `[Tap, Discard]` draw ability plus `Haste`.

The two entry can't-block cards share one typed shape but keep distinct printed bodies; no
activation costs are merged. Chandra's Emberling is pinned to the controller's spells by both the
scenario (an opponent's noncreature instant adds no trigger) and the registry caster assertion.

## Rulings

- Fervent Cathar (2016-06-08): the target can't block any creature this turn, not merely Fervent
  Cathar.
- Mad Prophet (2012-05-01): discarding is an activation cost, so the ability can't be activated
  with an empty hand. The scenario asserts the published discard offer has no candidates and the
  activation is rejected without tapping.
- Chandra's Emberling, Crocodile of the Crossing, Iron-Barb Hellion and Voldaren Duelist have no
  pinned rulings.

## Evidence

- Canary simplest: `scenario q119_batch_a::q119_haste_canary_iron_barb_hellion_cannot_block`
- Canary hardest: `scenario q119_batch_a::q119_haste_chandras_emberling_grows_only_from_noncreature_spells`
- Per card:
  - `q119_haste_crocodile_puts_a_minus_counter_on_target_creature_you_control`
  - `q119_haste_fervent_cathar_entry_prevents_the_target_from_blocking`
  - `q119_haste_mad_prophet_taps_and_discards_to_draw`
  - `q119_haste_mad_prophet_cannot_activate_with_an_empty_hand`
  - `q119_haste_voldaren_duelist_entry_prevents_the_target_from_blocking`
- Registry shape/identity: `mechanic_registry::q119_batch_a::q119_haste_cards_map_the_shared_keyword_and_one_rider`,
  `q119_batch_a::q119_batch_identity_and_mana_values_match_the_pinned_bulk`,
  `q119_batch_a::q119_batch_fingerprints_match_the_pinned_oracle_text`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`.
- Intended red: the shared q119 red run failed with `MissingCard` while the RON files were absent
  (`build/campaign/queue-v119/evidence/red-dictate-canary.log` covers the batch red canary).
- Focused green: all nineteen q119 scenarios and five registry tests pass; see
  `build/campaign/queue-v119/evidence/green-scenario.log` and `green-registry.log`.

## MTG applicability

Commander-legal. CR 702.10a-b (haste), 601.2a/603.2/122.1 (noncreature cast counter), 603.6a/115.1
(entry targets), 122.1/704.5f (-1/-1 counter), 509.1a-b/611.2a/514.2 (block restrictions),
602.1-602.2/118.3/121.1 (tap-discard draw) and 701.9 (discard). No engine, schema, relay or client
surface changed.

## Review and gate

- Independent review: round 1 on bundle `481b1b01f1ce2326102afa64b7c8ee67dafe7aaea81ca2f9ac104a610ee2f681`
  found no blocking card-definition defect; the family evidence was extended for the reported gaps.
  Round 2 on bundle `dda417873fe28ac56dc8a472dbc8c5f43f62bd6a9b019fa98dffa3a67580c0bb`
  required additional evidence only: Chandra's Emberling player scope and Mad Prophet's empty-hand
  offer. Both were fixed and the resulting test-evidence corrections are accepted under the
  two-round policy with no semantic change; the final Mad Prophet assertion checks the published
  discard offer has no candidates instead of claiming a tap rollback.
- Final frozen bundle: `e5b4dd054bd70d13c02e1029992b10cf9d44098d97007f4965a0e799bd2060d3`.
- Batch gate: PASS exit 0 — `verify-97db124d-e130-43c3-8070-215146840445`, 12,962 tests passed / 0 failed across 21 suites, including CardData and presentation checks; one consolidated queue-v119 gate covering q119-01-flash-riders..q119-03-vigilance-riders.
- Manual/GUI acceptance: N/A — no client, networking, privacy or physical-identity surface changed.
