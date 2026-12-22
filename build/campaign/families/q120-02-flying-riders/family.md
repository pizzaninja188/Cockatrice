# q120-02-flying-riders

Six cards, simple keyword-plus-one-rider cohort. Shared printed entry: `Flying`. Each card adds
exactly one independent shipped non-keyword rider line.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Advanced Hoverguard | 65dc61a4-9052-49d4-bce8-9c16f0339382 | {3}{U} | Creature — Drone | 2/2 | {U}: gains shroud until end of turn |
| Bloodied Ghost | 1195de01-f0ee-42c1-8e9e-a4bb90dd4932 | {1}{W/B}{W/B} | Creature — Spirit | 3/3 | enters with a -1/-1 counter |
| Foundry Screecher | 0e0bef57-d977-48d1-be78-9a4f0aacd9c0 | {2}{B} | Creature — Bat | 2/1 | +1/+0 as long as you control an artifact |
| Helionaut | 8d4de785-20e9-430e-8df1-f39dac0ef07d | {2}{W} | Creature — Human Soldier | 1/2 | {1}, {T}: add one mana of any color |
| Oneirophage | 48c97aeb-6591-4175-a24b-d3488bf3ab0b | {3}{U} | Creature — Squid Illusion | 1/2 | whenever you draw a card, put a +1/+1 counter |
| Windborn Muse | 75e09ac6-d789-4c4d-9aca-845d68f3899f | {3}{W} | Creature — Spirit | 2/3 | creatures can't attack you unless their controller pays {2} each |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v120/families/02-flying-riders/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Copy-from and differences

- Advanced Hoverguard: Giant Crab `activated_01` (`GrantKeywords` / `Shroud`) plus `Flying`.
- Bloodied Ghost: Moonlit Lamenter `static_01` (`EntersWithCounters` / one -1/-1 counter) plus
  `Flying`.
- Foundry Screecher: Cloudsculpt Technician `static_01` (`ConditionalSelfModifier` delta power 1
  gated on an artifact controlled by the source's controller) plus `Flying`.
- Helionaut: Ornithopter of Paradise `activated_01` with the printed {1} added to the tap mana
  ability, plus `Flying`.
- Oneirophage: Clinquant Skymage `triggered_01` (`WheneverPlayerDrawsCard` / one self +1/+1
  counter) plus `Flying`.
- Windborn Muse: Propaganda `static_01` (`AttackTax` 2 per attacker) plus `Flying`.

The only differences are printed name, cost, type line, body and the addition of the printed
keyword. No new typed contract is introduced.

## Rulings

- Oneirophage (2019-06-14): the ability triggers only on an actual draw; putting cards into hand
  without the word "draw" does not trigger it. The typed `WheneverPlayerDrawsCard` trigger is the
  shipped draw-event contract; the scenario asserts one counter per drawn card and none for the
  opponent's draw.
- Windborn Muse (2022-12-08): creatures may still attack planeswalkers you control without paying
  the tax. The family scenario asserts the {2}-per-attacker tax, pays the locked four mana for two
  attackers and commits the declaration; the shared Propaganda combat suite covers the
  planeswalker and multiplayer paths.
- Advanced Hoverguard, Bloodied Ghost, Foundry Screecher and Helionaut have no pinned rulings.

## Evidence

- Canary simplest: `scenario q120_batch_a::q120_flying_canary_simplest_advanced_hoverguard_grants_shroud`
- Canary hardest: `scenario q120_batch_a::q120_flying_canary_hardest_windborn_muse_taxes_each_attacker`
- Per card:
  - `q120_flying_bloodied_ghost_enters_with_a_minus_counter`
  - `q120_flying_bloodied_ghost_is_castable_with_either_hybrid_half` (all three legal payments;
    an all-green payment is rejected)
  - `q120_flying_foundry_screecher_pumps_while_controlling_an_artifact` (an opponent's artifact
    does not count; the pump is live only with the controller's artifact and turns off)
  - `q120_flying_oneirophage_counts_the_controllers_draws` (two counters for a two-card draw; none
    for an opponent's draw)
  - `q120_flying_helionaut_taps_for_one_mana_of_any_color` (all five colors, the exact {1} plus
    tap cost, summoning sickness and foreign activation rejected)
- Registry shape/identity: `mechanic_registry::q120_batch_a::q120_flying_cards_map_the_shared_keyword_and_one_rider`,
  `q120_batch_a::q120_batch_identity_and_mana_values_match_the_pinned_bulk`,
  `q120_batch_a::q120_batch_fingerprints_match_the_pinned_oracle_text`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`.
- Intended red: all six canaries failed with `MissingCard` while the RON files were absent
  (`build/campaign/queue-v120/evidence/red-canaries.log`).
- Focused green: all twenty-two q120 scenarios and five registry tests pass; see
  `build/campaign/queue-v120/evidence/20261210-000511-208-q120-scenario-final.log` and
  `build/campaign/queue-v120/evidence/20261210-000858-112-q120-registry-final.log`.

## MTG applicability

Commander-legal. CR 702.9a-b (flying), 602.1/602.2/702.18/611.2a/514.2 (shroud activation and
cleanup), 614.1c/614.12/122.6 (entry -1/-1 counter), 613.4c/611.3 (live layer-7c pump),
121.1/603.2 (draw triggers), 605.1a/605.3a-b/106.1a (tap mana ability), 508.1d/h/508.5a (attack
cost) and 115.1 (targets). No engine, schema, relay or client surface changed.

## Review and gate

- Independent review: round 1 on bundle `bcf9c015318a4325be74d920621c543bcc47e5d1f211fe36e584b47d5335fd6f`
  approved the card semantics. Evidence gaps were closed before round 2: an opponent-controlled
  artifact is now asserted not to satisfy Foundry Screecher, Bloodied Ghost is cast with every legal
  hybrid payment (and an all-green payment is rejected), Helionaut exercises all five colors plus
  summoning sickness and foreign activation, and Windborn Muse pays and commits the locked tax. The
  empty clippy log was replaced with a real output log. Round 2 delta review is pending on the
  round-2 bundle.
- Frozen bundles: round-1 `bcf9c015318a4325be74d920621c543bcc47e5d1f211fe36e584b47d5335fd6f`;
  round-2 delta `86595867a63f36babeec388bba030925369bb75058197a0276d8956df0d6568e`;
  final reviewed content is bundle `03b1b4ce1eeadf55f67d280cb2a0988e74dba79b1e4e7bb57856988213bbde9f` (`review-bundle-final`).
- Accepted round-2 nits (evidence/wording only, no semantics changed): stale scenario count
  corrected to twenty-two; the Windborn Muse scenario now also asserts the paid pool is empty.
- Batch gate: PASS exit 0 — `verify-0fdeff1a-782d-4984-accd-f38987c1d360`, 12,989 tests passed / 0 failed across 21 suites, including CardData, the dependency boundary, all five package format checks, all-target Clippy and the full Rust suite; one consolidated queue-v120 gate covering q120-01-trample-riders..q120-03-etb-discard.
- Manual/GUI acceptance: N/A for changed surfaces. No client, relay or networking code changed.
