# q120-01-trample-riders

Six cards, simple keyword-plus-one-rider cohort. Shared printed entry: `Trample`. Each card adds
exactly one independent shipped non-keyword rider line.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Excavation Mole | 68e0b691-f332-4b0a-8173-bb8a48b463a1 | {2}{G} | Creature — Mole | 3/3 | entry mill three |
| Grizzly Ghoul | 86783f8d-26c9-4b8c-a697-ab6facafeb67 | {2}{B}{G} | Creature — Zombie Bear | 4/3 | entry +1/+1 counter per creature that died this turn |
| Mounted Dreadknight | b5e42be3-6bfc-4905-9237-cb8d53e2349e | {4}{R} | Creature — Vampire Knight | 5/4 | entry +1/+1 counter if an opponent lost life this turn |
| Munitions Enthusiast | 0013f005-2b49-48a4-8a74-9bbdadc88c9f | {1}{R} | Creature — Klingon Warrior | 3/2 | dies: 1 damage to any target |
| Siege Rhino | e1087ce2-e3c2-4ab1-bd08-1dc9ab70f12f | {1}{W}{B}{G} | Creature — Rhino | 4/5 | entry: each opponent loses 3, controller gains 3 |
| Siegebreaker Giant | fcd281e3-f336-449f-a887-4b98dc14dfe7 | {3}{R}{R} | Creature — Giant Warrior | 6/3 | {3}{R}: target creature can't block this turn |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v120/families/01-trample-riders/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Copy-from and differences

- Excavation Mole: Necromancer's Assistant `triggered_01` (`Mill` 3) plus `Trample`.
- Grizzly Ghoul: Bloodcrazed Paladin `static_01` (`EntersWithCounters` / `CreatureDeathsThisTurn`)
  with `Trample` instead of `Flash`.
- Mounted Dreadknight: Frilled Sparkshooter `static_01` (conditional entry counter keyed to
  `ForPlayers(Opponents, Any, LifeChangedThisTurn(Loss))`) plus `Trample`.
- Munitions Enthusiast: Footlight Fiend `triggered_01` (`WhenSelfDies` / 1 damage to any target)
  plus `Trample`.
- Siege Rhino: Skirmish Rhino `triggered_01` with the printed three-life amounts; Skirmish Rhino already prints Trample, so this card retains the same printed keyword.
- Siegebreaker Giant: Chainwhip Cyclops `activated_01` (`{3}{R}` block restriction) plus `Trample`.

The only differences are printed name, cost, type line, body and, for the five cards that add
one, the printed Trample keyword; Siege Rhino already prints it. No new typed contract is
introduced.

## Rulings

- Mounted Dreadknight (2021-09-24): the ability checks whether an opponent lost life this turn, not
  the net life change; gaining and then losing still qualifies. The scenario asserts both a pure
  Lightning Bolt loss before entry and a Heroes' Reunion gain followed by a Lightning Bolt loss
  (net +4) before entry.
- Siegebreaker Giant (2018-07-13): activating the ability after a creature has blocked does not
  remove that blocker from combat. The family scenario declares a block, activates the ability
  targeting the blocker, and asserts the recorded block persists; a second scenario covers the
  restriction and cleanup expiry.
- Excavation Mole, Grizzly Ghoul, Munitions Enthusiast and Siege Rhino have no pinned rulings.

## Evidence

- Canary simplest: `scenario q120_batch_a::q120_trample_canary_simplest_excavation_mole_mills_three`
- Canary hardest: `scenario q120_batch_a::q120_trample_canary_hardest_siegebreaker_giant_restricts_a_blocker`
- Per card:
  - `q120_trample_siege_rhino_drains_each_opponent_and_gains_three` (three-player: both opponents
    lose exactly 3 and only the controller gains 3)
  - `q120_trample_munitions_enthusiast_deals_one_on_death_to_a_creature`
  - `q120_trample_munitions_enthusiast_ignores_a_target_that_left` (CR 608.2b)
  - `q120_trample_siegebreaker_giant_does_not_remove_an_already_declared_block` (pinned ruling)
  - `q120_trample_grizzly_ghoul_counts_this_turns_deaths` (two deaths and the zero-death path)
  - `q120_trample_mounted_dreadknight_gets_a_counter_after_opponent_life_loss` (pure-loss path,
    gain-then-loss path and the no-loss path)
- Registry shape/identity: `mechanic_registry::q120_batch_a::q120_trample_cards_map_the_shared_keyword_and_one_rider`,
  `q120_batch_a::q120_batch_identity_and_mana_values_match_the_pinned_bulk`,
  `q120_batch_a::q120_batch_fingerprints_match_the_pinned_oracle_text`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`.
- Intended red: all six canaries failed with `MissingCard` while the RON files were absent
  (`build/campaign/queue-v120/evidence/red-canaries.log`).
- Focused green: all twenty-two q120 scenarios and five registry tests pass; see
  `build/campaign/queue-v120/evidence/20261210-000511-208-q120-scenario-final.log` and
  `build/campaign/queue-v120/evidence/20261210-000858-112-q120-registry-final.log`.

## MTG applicability

Commander-legal. CR 702.19 (trample), 603.6a/603.6c/700.4 (entry and dies triggers),
614.1c/614.12/122.1 (entry counters), 119.3/119.4 (life loss and gain, including paid life),
115.1/120.1/120.3 (damage targets), 608.2b (departed target), 701.17a-b (mill) and
602.1/602.2/506.4/509.1g-h/611.2a/514.2 (activation, already-declared blocks and cleanup expiry). No engine, schema, relay or
client surface changed.

## Review and gate

- Independent review: round 1 on bundle `bcf9c015318a4325be74d920621c543bcc47e5d1f211fe36e584b47d5335fd6f`
  found no card-definition semantic defect. It required record/evidence corrections: the pinned
  gain-then-loss ruling leg and the already-declared-block ruling were claimed but not exercised,
  two CR citations were wrong (118.9 for life gain, 509.1b for block persistence), the registry
  mapping did not pin exact ability counts or the target group, and the clippy log was empty. All
  were fixed: the Mounted Dreadknight gain-then-loss leg and the Siegebreaker declared-block test
  were added, citations corrected to 119.3/119.4 and 506.4/509.1g-h, ability counts and targeting
  pinned, and clippy rerun with output. Round 2 delta review is pending on the round-2 bundle.
- Frozen bundles: round-1 `bcf9c015318a4325be74d920621c543bcc47e5d1f211fe36e584b47d5335fd6f`;
  round-2 delta `86595867a63f36babeec388bba030925369bb75058197a0276d8956df0d6568e`;
  final reviewed content is bundle `03b1b4ce1eeadf55f67d280cb2a0988e74dba79b1e4e7bb57856988213bbde9f` (`review-bundle-final`).
- Accepted round-2 nits (evidence/wording only, no semantics changed): stale scenario count
  corrected to twenty-two; the batch header CR citation corrected from 118.9 to 119.3/119.4; the
  duplicated Siege Rhino citation combined.
- Batch gate: PASS exit 0 — `verify-0fdeff1a-782d-4984-accd-f38987c1d360`, 12,989 tests passed / 0 failed across 21 suites, including CardData, the dependency boundary, all five package format checks, all-target Clippy and the full Rust suite; one consolidated queue-v120 gate covering q120-01-trample-riders..q120-03-etb-discard.
- Manual/GUI acceptance: N/A for changed surfaces. No client, relay or networking code changed.
