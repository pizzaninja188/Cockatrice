# q120-03-etb-discard

Four cards, multi-clause entry-discard cohort. Every member is a self enters-the-battlefield trigger
that makes the opponent(s) discard; the targeted and untargeted shapes stay distinct.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Entry discard shape |
|---|---|---|---|---|---|
| Fugitive Listener | e6939d1e-6ff8-4559-8526-0e4d0e749e20 | {2}{B} | Creature — El-Aurian Scout | 3/1 | each opponent discards one |
| Rank Rat | 64e7ef06-ba30-4b19-9d44-ca77944cc930 | {1}{B} | Creature — Zombie Rat | 1/1 | each opponent discards one |
| Ravenous Rats | 2fa1bbfd-92b5-482c-b32d-4cdc286474c4 | {1}{B} | Creature — Rat | 1/1 | target opponent discards one |
| Mardu Skullhunter | 2a87e3a9-10e3-4b00-aeb9-d3336b2fa3b3 | {1}{B} | Creature — Human Warrior | 2/1 | enters tapped; raid: target opponent discards one |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v120/families/03-etb-discard/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Copy-from and differences

- Fugitive Listener and Rank Rat: the shipped Burglar Rat `triggered_01` (`Discard(who:
  EachOpponent, quantity: Exact(1))`).
- Ravenous Rats: Corrupt Court Official `triggered_01` (`ChooseHandCards(action: Discard, count: 1,
  target: OpponentPlayer)` with the single-target group).
- Mardu Skullhunter: Deadeye Tormentor `triggered_01` (raid intervening-if plus the targeted discard)
  and Shambling Ghoul `static_01` (`EntersTapped(affected: Self_)`).

The only differences are printed name, cost, type line and body; Mardu Skullhunter combines the
two shipped shapes, one static and one triggered. No new typed contract is introduced.

## Rulings

- Mardu Skullhunter (2024-11-08): raid cares only that a creature attacked this turn; the count, the
  defending player and whether that creature or player remains are irrelevant. The no-attack path
  produces no trigger (asserted immediately after the creature resolves, before trigger resolution and by an unchanged opponent hand), the raid
  path targets and discards after combat, a third leg removes the attacker before entry and still
  triggers, and the scenario enters it tapped independently of the raid check. The defender-left
  case is not separately exercised because `AttackedThisTurn` reads only the attacking player's
  committed flag; `engine::history::tests::issue_543_for_players_quantifies_each_in_game_player`
  covers the per-player predicate evaluation.
- Fugitive Listener, Rank Rat and Ravenous Rats have no pinned rulings.

## Evidence

- Canary simplest: `scenario q120_batch_a::q120_discard_canary_simplest_fugitive_listener_makes_each_opponent_discard`
  (three-player: each opponent chooses and discards one card; the controller does not discard)
- Canary hardest: `scenario q120_batch_a::q120_discard_canary_hardest_mardu_skullhunter_raids_and_discards`
- Per card:
  - `q120_discard_rank_rat_makes_each_opponent_discard`
  - `q120_discard_ravenous_rats_targets_one_opponent` (the controller target is rejected; the chosen
    opponent discards exactly one)
  - `q120_discard_mardu_skullhunter_enters_tapped_and_requires_raid` (enters tapped; no raid trigger
    without an attack, asserted immediately after the creature resolves, before trigger resolution with an unchanged opponent hand)
  - `q120_discard_mardu_skullhunter_raids_after_the_attacker_left` (pinned attacker-left ruling)
  - `q120_discard_ravenous_rats_affects_only_the_chosen_opponent_in_multiplayer` (one chosen
    opponent among two discards; the other hand is unchanged)
  - `q120_discard_canary_simplest_fugitive_listener_makes_each_opponent_discard` also asserts each
    chooser sees only their own hand; APNAP ordering of the private choices is shared engine
    behavior covered by `engine::resolution::player_recipient_order_tests::player_sets_follow_apnap_order_instead_of_storage_order`
- Registry shape/identity: `mechanic_registry::q120_batch_a::q120_entry_discard_cards_map_their_printed_player_scope`,
  `q120_batch_a::q120_batch_identity_and_mana_values_match_the_pinned_bulk`,
  `q120_batch_a::q120_batch_fingerprints_match_the_pinned_oracle_text`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`.
- Intended red: all six canaries failed with `MissingCard` while the RON files were absent
  (`build/campaign/queue-v120/evidence/red-canaries.log`).
- Focused green: all twenty-two q120 scenarios and five registry tests pass; see
  `build/campaign/queue-v120/evidence/20261210-000511-208-q120-scenario-final.log` and
  `build/campaign/queue-v120/evidence/20261210-000858-112-q120-registry-final.log`.

## MTG applicability

Commander-legal. CR 603.6a (entry triggers), 603.4/508.1 (raid intervening-if and attack memory),
101.4 (each opponent chooses in turn order), 115.1d (one opponent target), 701.9a-b (discard),
614.1d/614.12 (enters tapped) and 800.4a (only live opponents are selected). No engine, schema,
relay or client surface changed.

## Review and gate

- Independent review: round 1 on bundle `bcf9c015318a4325be74d920621c543bcc47e5d1f211fe36e584b47d5335fd6f`
  found no card-definition semantic defect. It required evidence corrections: the attacker-left raid
  ruling was claimed but not exercised, the no-attack assertion ran only after full resolution, the
  one-target multiplayer scope and private candidate isolation were unproven, and the clippy log was
  empty. All were fixed: the attacker-left leg, a pre-resolution no-trigger/hand assertion, a
  three-player Ravenous Rats test and per-chooser candidate-isolation assertions were added, and
  clippy rerun with output. Round 2 delta review is pending on the round-2 bundle.
- Frozen bundles: round-1 `bcf9c015318a4325be74d920621c543bcc47e5d1f211fe36e584b47d5335fd6f`;
  round-2 delta `86595867a63f36babeec388bba030925369bb75058197a0276d8956df0d6568e`;
  final reviewed content is bundle `03b1b4ce1eeadf55f67d280cb2a0988e74dba79b1e4e7bb57856988213bbde9f` (`review-bundle-final`).
- Accepted round-2 nits (evidence/wording only, no semantics changed): stale scenario count
  corrected to twenty-two; the APNAP unit-test module path corrected; "before resolution" now says
  "immediately after the creature resolves, before trigger resolution"; the Ravenous multiplayer
  test now also asserts no pending resolution remains.
- Batch gate: PASS exit 0 — `verify-0fdeff1a-782d-4984-accd-f38987c1d360`, 12,989 tests passed / 0 failed across 21 suites, including CardData, the dependency boundary, all five package format checks, all-target Clippy and the full Rust suite; one consolidated queue-v120 gate covering q120-01-trample-riders..q120-03-etb-discard.
- Manual/GUI acceptance: N/A for changed surfaces. No client, relay or networking code changed.
