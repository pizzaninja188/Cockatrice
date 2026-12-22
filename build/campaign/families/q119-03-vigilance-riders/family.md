# q119-03-vigilance-riders

Five cards, simple keyword-plus-one-rider cohort. Shared printed entry: `Vigilance`. Each card adds
exactly one independent shipped non-keyword rider line.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Akroan Phalanx | 0edd4894-0df0-4a4e-8a96-d20360ea81c7 | {3}{W} | Creature — Human Soldier | 3/3 | {2}{R}: creatures you control get +1/+0 until end of turn |
| Faithful Watchdog | 139fb542-89fd-4b9e-87e6-ec925bcca93a | {G}{W} | Creature — Dog | 0/0 | enters with three +1/+1 counters |
| Furtive Analyst | e5c6bbee-5e6c-4a59-bc5d-285c5f5cf228 | {2}{U} | Creature — Human Wizard | 1/4 | {2}, {T}: draw a card, then discard a card |
| Gumato | 67114cbb-cbf4-4250-a5e9-e1c4bc5841f6 | {4}{G} | Creature — Ape Beast | 4/5 | {T}: add {G}{G}{G} |
| Spock, Logical Choice | a877820f-8999-4dfe-a50d-09f63c885ce3 | {3}{U}{U} | Legendary Creature — Vulcan Human Scientist | 3/5 | {T}: draw a card |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v119/families/03-vigilance-riders/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Copy-from and differences

- Akroan Phalanx: Screeching Phoenix's controller team pump at the printed {2}{R} and +1/+0, plus
  `Vigilance`.
- Faithful Watchdog: Threefold Thunderhulk's three-counter entry replacement plus `Vigilance`.
- Furtive Analyst: Jalum Tome's `[Mana("{2}"), Tap]` draw-then-discard program plus `Vigilance`.
- Gumato: Llanowar Tribe's `[Tap]` mana ability producing {G}{G}{G} plus `Vigilance`.
- Spock, Logical Choice: Archivist's `[Tap]` draw ability plus `Vigilance`; the id keeps the
  printed comma (`spock,_logical_choice`), while the face id is `spock_logical_choice`.

## Rulings

All five cards have no pinned rulings. Their behavior follows the printed text and the CR
citations below. The Akroan Phalanx scenario pins the controller scope (source, a second own
creature and an opponent), the exact {2}{R} pool and cleanup expiry; Furtive Analyst pins the
mandatory exact discard and controller-only choice; Gumato pins the full six-component pool.

## Evidence

- Canary simplest: `scenario q119_batch_a::q119_vigilance_canary_spock_taps_to_draw`
- Canary hardest: `scenario q119_batch_a::q119_vigilance_gumato_taps_for_three_green_and_respects_summoning_sickness`
- Per card:
  - `q119_vigilance_faithful_watchdog_enters_with_three_counters`
  - `q119_vigilance_akroan_phalanx_pumps_the_team_for_its_printed_cost`
  - `q119_vigilance_furtive_analyst_taps_two_to_loot`
- Registry shape/identity: `mechanic_registry::q119_batch_a::q119_vigilance_cards_map_the_shared_keyword_and_one_rider`,
  `q119_batch_a::q119_batch_identity_and_mana_values_match_the_pinned_bulk`,
  `q119_batch_a::q119_batch_fingerprints_match_the_pinned_oracle_text`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`.
- Intended red: the shared q119 red run failed with `MissingCard` while the RON files were absent
  (`build/campaign/queue-v119/evidence/red-dictate-canary.log` covers the batch red canary).
- Focused green: all nineteen q119 scenarios and five registry tests pass; see
  `build/campaign/queue-v119/evidence/green-scenario.log` and `green-registry.log`.

## MTG applicability

Commander-legal. CR 702.20a-b (vigilance), 602.1-602.2/611.2c/613.4c/514.2 (team pump and expiry),
614.1c/614.12/122.1 (entry counters), 602.1-602.2/121.1/701.9/608.2c (loot), 302.6/602.5a/605.1a/
605.3a-b/106.1a-b (mana ability and summoning sickness) and 121.1 (tap draw). No engine, schema,
relay or client surface changed.

## Review and gate

- Independent review: round 1 on bundle `481b1b01f1ce2326102afa64b7c8ee67dafe7aaea81ca2f9ac104a610ee2f681`
  found no blocking card-definition defect; the family evidence was extended for the reported gaps.
  Round 2 on bundle `dda417873fe28ac56dc8a472dbc8c5f43f62bd6a9b019fa98dffa3a67580c0bb`
  required additional evidence only: Furtive Analyst mandatory/exact discard and controller-only
  choice. That was fixed (the first round-2 delta did not actually contain it) and the resulting
  test-evidence correction is accepted under the two-round policy with no semantic change.
- Final frozen bundle: `e5b4dd054bd70d13c02e1029992b10cf9d44098d97007f4965a0e799bd2060d3`.
- Batch gate: PASS exit 0 — `verify-97db124d-e130-43c3-8070-215146840445`, 12,962 tests passed / 0 failed across 21 suites, including CardData and presentation checks; one consolidated queue-v119 gate covering q119-01-flash-riders..q119-03-vigilance-riders.
- Manual/GUI acceptance: N/A — no client, networking, privacy or physical-identity surface changed.
