# q202-03-snow-activated-cohort (9 cards)

Queue-v202 family 3 (simple single-primitive cohort, 9 cards). All nine are Commander-legal normal
single-face Snow cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v202/families/q202-03-snow-activated-cohort/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v202/revalidation.tsv` (9 PASS).
Pinned ruling counts: Frost Raptor 0; Ohran Yeti 0; Icebind Pillar 5; Phyrexian Snowcrusher 0;
Goblin Rimerunner 0; Thermopod 0; Diamond Faerie 0; Icehide Troll 6; Mouth of Ronom 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Frost Raptor | 9ca01d83-7794-4952-8cd8-c2ecb32cffd5 | Flying / {S}{S}: This creature gains shroud until end of turn. | `tricerules/tricerules-cards/data/frost_raptor.ron`; `authoring/review-maps/frost_raptor.json` |
| Ohran Yeti | e606cba7-7e3c-4834-b2cd-56e51cedccb7 | {2}{S}: Target snow creature gains first strike until end of turn. | `tricerules/tricerules-cards/data/ohran_yeti.ron`; `authoring/review-maps/ohran_yeti.json` |
| Icebind Pillar | 18050051-63f6-4091-bf67-7a0701a0791d | {S}, {T}: Tap target artifact or creature. | `tricerules/tricerules-cards/data/icebind_pillar.ron`; `authoring/review-maps/icebind_pillar.json` |
| Phyrexian Snowcrusher | f20aa69a-e2eb-4103-9684-12390ef07c6c | This creature attacks each combat if able. / {1}{S}: This creature gets +1/+0 until end of turn. | `tricerules/tricerules-cards/data/phyrexian_snowcrusher.ron`; `authoring/review-maps/phyrexian_snowcrusher.json` |
| Goblin Rimerunner | 8505f9a6-a510-43f9-a96d-b840b353e144 | {T}: Target creature can't block this turn. / {S}: This creature gains haste until end of turn. | `tricerules/tricerules-cards/data/goblin_rimerunner.ron`; `authoring/review-maps/goblin_rimerunner.json` |
| Thermopod | c886fa01-bcee-4c73-9c46-2328711fc4f0 | {S}: This creature gains haste until end of turn. / Sacrifice a creature: Add {R}. | `tricerules/tricerules-cards/data/thermopod.ron`; `authoring/review-maps/thermopod.json` |
| Diamond Faerie | 7a25ccf3-0fe1-447c-bdf4-57ec31b19a0f | Flying / {1}{S}: Snow creatures you control get +1/+1 until end of turn. | `tricerules/tricerules-cards/data/diamond_faerie.ron`; `authoring/review-maps/diamond_faerie.json` |
| Icehide Troll | ce55c9a8-25ba-404c-95b4-c14ba4763081 | {S}{S}: This creature gets +2/+0 and gains indestructible until end of turn. Tap it. | `tricerules/tricerules-cards/data/icehide_troll.ron`; `authoring/review-maps/icehide_troll.json` |
| Mouth of Ronom | 7c05d239-39fc-4d34-a853-e3d591f4a235 | {T}: Add {C}. / {4}{S}, {T}, Sacrifice this land: It deals 4 damage to target creature. | `tricerules/tricerules-cards/data/mouth_of_ronom.ron`; `authoring/review-maps/mouth_of_ronom.json` |

## Typed semantics and shipped analogues

- **Frost Raptor** (`{2}{U}`, Snow Creature — Bird, 2/2, Flying): `activated_01` `{S}{S}`:
  `GrantKeywords(subject: Source, keywords: [Shroud])`.
- **Ohran Yeti** (`{3}{R}`, Snow Creature — Yeti, 3/3): `activated_01` `{2}{S}`:
  `GrantKeywords(subject: Chosen((kind: Creature, required_supertypes: ["Snow"])), keywords:
  [FirstStrike])` with one target group and prompt "Choose target snow creature".
- **Icebind Pillar** (`{2}{U}`, Snow Artifact): `activated_01` `{S}`, `{T}`:
  `Tap(subject: Chosen((kind: AnyPermanent, permanent_types: [Artifact, Creature])))` with one
  target group and prompt "Choose target artifact or creature".
- **Phyrexian Snowcrusher** (`{6}`, Snow Artifact Creature — Phyrexian Juggernaut, 6/5):
  `must_attack_if_able: true`; `activated_01` `{1}{S}`: `PumpTarget(power: 1, toughness: 0,
  subject: Source)`.
- **Goblin Rimerunner** (`{2}{R}`, Snow Creature — Goblin Warrior, 2/2): `activated_01` `{T}`:
  `ApplyCombatRestriction(scope: Chosen((kind: Creature)), restriction: (cant_block: true))`;
  `activated_02` `{S}`: `GrantKeywords(subject: Source, keywords: [Haste])`.
- **Thermopod** (`{4}{R}`, Snow Creature — Slug, 4/3): `activated_01` `{S}`:
  `GrantKeywords(subject: Source, keywords: [Haste])`; `activated_02`
  `SacrificePermanent(filter: (kind: Creature, controller: You))`:
  `ProduceMana(options: [(r: 1)])` (targetless mana ability).
- **Diamond Faerie** (`{2}{G}{W}{U}`, Snow Creature — Faerie, 3/3, Flying): `activated_01`
  `{1}{S}`: `PumpAll(filter: (controller: YouControl, matching: (kind: Creature,
  required_supertypes: ["Snow"])), power: 1, toughness: 1)`.
- **Icehide Troll** (`{2}{G}`, Snow Creature — Troll Warrior, 2/3): `activated_01` `{S}{S}`:
  `PumpTarget(+2/+0, Source)`, `GrantKeywords(Source, [Indestructible])`,
  `Tap(subject: Source)`.
- **Mouth of Ronom** (Snow Land): `activated_01` `{T}`: `ProduceMana(options: [(c: 1)])`;
  `activated_02` `{4}{S}`, `{T}`, `SacrificeSelf`: `DamageTarget(amount: 4, target: (kind:
  Creature))` with one target group and prompt "Choose target creature".

Every definition reuses reviewed typed costs/effects from the shipped analogues named in the
queue selection (Advanced Hoverguard, Shinka, Icy Manipulator, Grim Draugr, Disciple of the Old
Ways, Brambleback Brute, Krark-Clan Ironworks, Goblin General, Prosperity Tycoon, Aeolipile,
Ashen Monstrosity). CR 205.4g (Snow is a supertype), 107.4h (`{S}` paid only with mana from a snow
source), 602.1/602.2 (activated abilities and printed costs), 118.3 (paying costs), 611.2a/514.2
(until-end-of-turn expiry), 702.9a (Flying), 702.18 (shroud), 702.7a-b (First strike), 702.10a-b
(Haste), 702.12a-b (Indestructible), 701.26 (tap), 701.21a (sacrifice as a cost), 509.1b
(blocking restriction), 508.1d (attacks each combat if able), 605.1a/605.3a-b (mana abilities),
120.2b (ability source deals damage) and 608.2b (stale target). No new typed contract, primitive
or keyword was added.

## Pinned rulings disposition

- **Icebind Pillar (5, all 2021-02-05)** — general Kaldheim snow reminder rulings: (1) additional
  effects for each `{S}` spent to cast do not apply — N/A: this card has no cast-time `{S}`
  effect; (2) Snow is a supertype, not a card type — exercised by registry identity supertype
  assertions and (indirectly) Ohran Yeti's snow-land target rejection; (3) `{S}` is a generic mana symbol payable by
  any mana from a snow source — exercised by paying `{S}` with snow-covered Forest mana; (4) cost
  reduction does not apply to `{S}` — N/A: no cost-reduction interaction is part of this card's
  contract; (5) snow is not a mana type and nonsnow mana cannot pay `{S}` — exercised by
  `q202_snow_activated_costs_reject_nonsnow_and_missing_resources`.
- **Icehide Troll (6, all 2021-02-05)**: (1) cost reduction does not apply to `{S}` — N/A: no
  cost reduction in this card's contract; (2) `{S}` is a generic mana symbol payable by
  snow-source mana — exercised by paying `{S}{S}` with two snow-covered Forests; (3) additional
  `{S}`-spent cast effects do not apply — N/A: no cast-time `{S}` effect; (4) the last ability
  can be activated even if already tapped — exercised in the canary (second activation while
  tapped stacks +2/+0); (5) snow is not a type of mana and nonsnow mana cannot pay `{S}` —
  exercised by the nonsnow rejection test; (6) Snow is a supertype, not a card type — exercised
  by registry identity and actual-card supertype assertions.
- Frost Raptor, Ohran Yeti, Phyrexian Snowcrusher, Goblin Rimerunner, Thermopod, Diamond Faerie
  and Mouth of Ronom have zero pinned rulings.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q202_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module `tricerules/tricerules-cards/tests/q202_batch_a.rs`
(registered in `tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q202_canary_snow_simplest_frost_raptor_grants_shroud_with_two_snow_mana`: exact `{2}{U}`
  cast, Snow supertype/color/body/Flying, two snow-source mana pay `{S}{S}`, shroud grant rejects
  controller and opponent targeting, cleanup expiry.
- `q202_canary_snow_hardest_icehide_troll_activates_while_tapped_and_survives_destruction`:
  exact `{2}{G}` cast, `{S}{S}` +2/+0/indestructible/tap effect, second activation while tapped,
  Murder and lethal-damage survival, cleanup expiry.
- `q202_snow_cards_cast_with_exact_characteristics_and_snow_supertype`: all eight castable Snow
  cards cast at exact cost with printed colors/bodies/keywords and Snow supertype; Mouth of
  Ronom identity as Snow Land.
- `q202_snow_cards_cast_costs_and_underfunded_rejections`: all eight castable cards reject
  underfunded casts and spend exact printed costs.
- `q202_ohran_yeti_targets_only_snow_creatures_and_grants_first_strike_until_cleanup`: exact
  `{2}{S}`, nonsnow creature and snow land targets rejected without spend, own and opponent's
  snow creatures gain first strike, cleanup expiry.
- `q202_icebind_pillar_taps_target_artifact_or_creature_with_snow_and_tap_cost`: `{S}` + `{T}`
  taps artifact creature, noncreature artifact and opponent creature; land rejected; tapped
  Pillar cannot pay `{T}`; no partial cost spend.
- `q202_phyrexian_snowcrusher_must_attack_and_pumps_until_cleanup`: `must_attack_if_able`
  rejects omission when able, accepts declaration, allows omission when tapped; `{1}{S}` +1/+0
  until cleanup.
- `q202_goblin_rimerunner_restricts_blocking_and_grants_haste`: `{T}` target can't block actual
  combat rejection (another blocker can block), restriction and haste expire at cleanup; haste
  permits the `{T}` ability and attacking on the entry turn; summoning-sick `{T}` rejected.
- `q202_thermopod_grants_haste_and_sacrifices_a_creature_for_red_mana`: opponent creature
  rejected as sacrifice cost; controlled creature and self-sacrifice pay the cost and add `{R}`
  immediately without stack; `{S}` haste permits attacking on the entry turn and expires at
  cleanup.
- `q202_diamond_faerie_pumps_only_controlled_snow_creatures`: `{1}{S}` pumps Faerie itself and
  another controlled Snow creature +1/+1, leaves controlled nonsnow and opponent's Snow creature
  unchanged, stacks, expires at cleanup.
- `q202_mouth_of_ronom_produces_snow_mana_and_pings_a_creature_at_sacrifice_cost`: `{T}` Add
  `{C}` is snow-provenance mana (pays Chilling Shade's `{S}`); `{4}{S}`, `{T}`, sacrifice deals
  4 damage to target creature while land is in graveyard as cost; player/land targets rejected
  without spend; stale target fizzles; no opponent life loss.
- `q202_snow_activated_costs_reject_nonsnow_and_missing_resources`: all nine cards reject
  nonsnow or insufficient resources without changing mana, tapped/sacrifice state or effects.
- Registry `q202_batch_identity_matches_the_pinned_bulk`,
  `q202_cards_fingerprint_match_pinned_oracle_text`, and
  `q202_snow_activated_cohort_match_printed_shapes` assert exact identities, costs, types,
  supertypes, bodies, keywords, activated costs/effects/target groups/prompts and presentation
  lines.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v202/evidence/20261221-034348-q202-red-canaries.log`
  (exit 101; all six canaries failed with `MissingCard` before RON admission).
- Green canary `build/campaign/queue-v202/evidence/20261221-034437-q202-green-canaries.log`
  (exit 0, 6/6).
- Final preparation batch summary
  `build/campaign/queue-v202/evidence/20261221-040321-q202-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 31 focused exact tests, authoring lint, 20 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation).
- Metadata Refresh during preparation added the 20 batch fingerprint rows and 20 checklist flips
  (7312 -> 7332), no unrelated drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `fb136b25d521c677a48b042d29fc484a0046625da0ec7e034d1d69fd1a95deb1`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking nit fixed
  without another review: Icebind Pillar ruling-2 attribution now points to Ohran Yeti's
  snow-land target rejection for the supertype-vs-type distinction. Optional evidence expansion
  (separate `{1}{S}` insufficient-generic rejection for Phyrexian Snowcrusher/Diamond Faerie and
  a Goblin Rimerunner invalid-target rejection) deferred as optional polish after green.
- Combined final batch gate on the unchanged committed product tree `b2659035652dd5d4f9cbd4cfb61e662b932de3c9` via
  `build/campaign/run-final-gate.sh`: passing gate
  `verify-545c733e-19c5-41cf-8915-ebed77b74906` PASS exit 0
  (`build/campaign/queue-v202/evidence/20261221-042110-q202-gate-batch-v202.log`, summary
  `build/verification-logs/verify-545c733e-19c5-41cf-8915-ebed77b74906/summary.json`). Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,792 passed / 0 failed / 1 ignored across 21 suites**. The
  combined gate covers `q202-01-subtype-anthem-lords-ii`, `q202-02-aura-modifiers-ii` and
  `q202-03-snow-activated-cohort` (20 cards). Product commit `b26590356` was pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `b2659035652dd5d4f9cbd4cfb61e662b932de3c9`. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
