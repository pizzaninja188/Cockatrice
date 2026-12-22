# q119-01-flash-riders

Five cards, simple keyword-plus-one-rider cohort. Shared printed entry: `Flash`. Each card adds
exactly one independent shipped non-keyword rider line.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Adaptive Shimmerer | 8003ca2d-0c1d-47c1-bcd1-4609615c7a82 | {5} | Creature — Insect | 0/0 | enters with three +1/+1 counters |
| Cloistered Telepath | 8656291d-8de7-4341-b1ee-0fcd65d629a4 | {1}{U} | Creature — Talosian Advisor | 2/1 | entry draw one, then discard one |
| Dictate of Heliod | b989279c-665d-4f15-afc1-adf3872a4851 | {3}{W}{W} | Enchantment | — | creatures you control get +2/+2 |
| Seal Away | c8909015-ea49-47cb-8d37-653904f965bb | {1}{W} | Enchantment | — | entry exile target tapped creature an opponent controls until this leaves |
| Stunt Double | a7ff1b64-8eab-4309-892c-17a619cd302e | {3}{U} | Creature — Shapeshifter | 0/0 | may enter as a copy of any creature |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v119/families/01-flash-riders/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Copy-from and differences

- Adaptive Shimmerer: Threefold Thunderhulk `static_01` (`EntersWithCounters` 3) plus `Flash`.
- Cloistered Telepath: Bellowing Crier's ordered draw-then-discard program plus `Flash`.
- Dictate of Heliod: Glorious Anthem's `AnthemPt` at the printed +2/+2 plus `Flash`.
- Seal Away: Super Villain Lockup's `ExileUntilSourceLeaves` entry trigger and target group.
- Stunt Double: Clone's `EntersAsCopy` replacement plus `Flash`.

The only differences are printed name, cost, type line, body, and the addition of the printed
keyword. No new typed contract is introduced.

## Rulings

- Stunt Double (2016-08-23, seven rulings): copies the printed copiable values; a copied token is
  not a token; X in a copied cost is 0; copied entry abilities work; tapped/counter/Aura/Equipment
  state is not copied; a simultaneous entrant cannot be chosen; declining leaves a 0/0 that is put
  into the graveyard; copying a creature that is itself copying uses that creature's copied values.
- Seal Away (2018-04-27, three rulings): the target is not exiled if Seal Away leaves before the
  trigger resolves; an exiled token ceases to exist; Auras are put into graveyards and counters
  cease to exist, and the returned card is a new object.
- Adaptive Shimmerer, Cloistered Telepath and Dictate of Heliod have no pinned rulings.

## Evidence

- Canary simplest: `scenario q119_batch_a::q119_flash_canary_dictate_of_heliod_casts_at_instant_timing_and_pumps_only_its_controller`
- Canary hardest: `scenario q119_batch_a::q119_flash_stunt_double_copies_a_chosen_creature_at_instant_timing`
- Per card:
  - `q119_flash_adaptive_shimmerer_enters_with_three_counters_at_instant_timing`
  - `q119_flash_cloistered_telepath_draws_then_discards_privately_at_instant_timing` (a
    non-controller submission is rejected while the controller's choice remains pending)
  - `q119_flash_seal_away_linked_exile_returns_the_card_when_it_leaves`
  - `q119_flash_seal_away_does_not_exile_when_it_leaves_before_its_trigger_resolves`
  - `q119_flash_stunt_double_declining_the_copy_puts_the_0_0_into_the_graveyard`
- Registry shape/identity: `mechanic_registry::q119_batch_a::q119_flash_cards_map_the_shared_keyword_and_one_rider`,
  `q119_batch_a::q119_batch_identity_and_mana_values_match_the_pinned_bulk`,
  `q119_batch_a::q119_batch_fingerprints_match_the_pinned_oracle_text`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`.
- Intended red: Dictate of Heliod canary failed with `MissingCard("dictate_of_heliod")` while the
  RON files were absent (`build/campaign/queue-v119/evidence/red-dictate-canary.log`).
- Focused green: all nineteen q119 scenarios and five registry tests pass; see
  `build/campaign/queue-v119/evidence/green-scenario.log` and `green-registry.log`.

## MTG applicability

Commander-legal. CR 702.8a (flash), 614.1c/614.12/122.1 (entry counters), 603.6a/121.1/701.9
(entry loot), 604.1/611.3/613.4c (anthem), 603.6a/115.1/611.2c/610.3 (linked exile), 406.2 (new
object on return), 706.2-706.4 (copy values) and 704.5f (0/0). No engine, schema, relay or client
surface changed.

## Review and gate

- Independent review: round 1 on bundle `481b1b01f1ce2326102afa64b7c8ee67dafe7aaea81ca2f9ac104a610ee2f681`
  found no blocking card-definition defect; the family evidence was extended for the reported gaps.
  Round 2 on bundle `dda417873fe28ac56dc8a472dbc8c5f43f62bd6a9b019fa98dffa3a67580c0bb`
  approved this family. The evidence-only corrections after round 2 (Cloistered Telepath foreign
  actor rejection, Seal Away own-tapped rejection and removal-before-trigger path, Stunt Double
  decline path) are accepted under the two-round policy with no semantic change.
- Final frozen bundle: `e5b4dd054bd70d13c02e1029992b10cf9d44098d97007f4965a0e799bd2060d3`.
- Batch gate: PASS exit 0 — `verify-97db124d-e130-43c3-8070-215146840445`, 12,962 tests passed / 0 failed across 21 suites, including CardData and presentation checks; one consolidated queue-v119 gate covering q119-01-flash-riders..q119-03-vigilance-riders.
- Manual/GUI acceptance: N/A for changed surfaces. Cloistered Telepath uses the existing
  engine/relay `HAND_CARDS` private-choice path (generic privacy coverage in
  `tests/ruled_utils_test.cpp` and the router redaction in `ruled_broadcast_router.cpp`); no client,
  relay or networking code changed.
