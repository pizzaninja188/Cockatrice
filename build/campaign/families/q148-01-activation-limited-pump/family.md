# q148-01-activation-limited-pump

Six creatures that each print one activated ability pumping only the source with a printed
per-turn activation limit. Every node is shipped typed support: `PumpTarget(subject: Source)` with
`ActivationLimit::PerTurn`, plus the printed one- or two-symbol mana cost. The family's parameters are
the pump magnitude, the single or double activation limit, the printed keyword line and the CDAs
(`Devoid`, `Changeling`). No engine change.

## Cards

| Card | Oracle ID | Cost | Type line | Oracle text (summary) |
|---|---|---|---|---|
| Boreal Centaur | `2b548f9a-c160-427d-9bb4-1fe940f8ab28` | `{1}{G}` | Snow Creature — Centaur Warrior | `{S}`: +1/+1; once each turn |
| Frostwalla | `90772e8f-9b39-4cdd-864f-5e2c917f645e` | `{2}{G}` | Snow Creature — Lizard | `{S}`: +2/+2; once each turn |
| Stalking Drone | `2659cc53-d20d-476f-bc64-4b35a4288d0e` | `{1}{G}` | Creature — Eldrazi Drone | Devoid; `{C}`: +1/+2; once each turn |
| Roterothopter | `69c69d69-3565-4d9c-82c0-a96d0fb80513` | `{1}` | Artifact Creature — Thopter | Flying; `{2}`: +1/+0; no more than twice each turn |
| Wild Aesthir | `dbdf076c-18ce-45e3-8f70-0a32391ea4b6` | `{2}{W}` | Creature — Bird | Flying, first strike; `{W}{W}`: +2/+0; once each turn |
| Fire-Belly Changeling | `65c1cac7-87d1-4687-86ba-f7c63c4f8549` | `{1}{R}` | Creature — Shapeshifter | Changeling; `{R}`: +1/+0; no more than twice each turn |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v148/families/q148-01-activation-limited-pump/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. None of the six has a
pinned ruling.

## The stable typed shape

1. `face.activated_abilities[0].costs == [AbilityCost::Mana(<printed one- or two-symbol cost>)]` (CR 602.2).
2. `effect == [SpellEffectKind::PumpTarget { power, toughness, subject: EffectSubject::Source }]`
   (CR 611.2c, 613.4c, 514.2).
3. `activation_limit == Some(ActivationLimit::PerTurn { max_activations: 1 | 2 })` (CR 602.5b).
4. `presentation == AbilityPresentation::OracleLines([line])` on the printed ability line.
5. Stalking Drone authors `Devoid` as a characteristic-defining ability (CR 702.114a); Fire-Belly
   Changeling authors `Changeling` as a CDA (CR 702.73). Wild Aesthir and Roterothopter author the
   printed `Flying` keyword; Wild Aesthir additionally authors `FirstStrike`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Boreal Centaur | Chilling Shade `{S}` pump + Azimaet Drake limit | snow supertype, +1/+1, once |
| Frostwalla | Boreal Centaur | mana cost 3, +2/+2 |
| Stalking Drone | Vestige of Emrakul Devoid + Chilling Shade pump | `{C}` cost, +1/+2 |
| Roterothopter | Phyrexian Battleflies twice-per-turn pump | artifact 0/2 body, `{2}` cost |
| Wild Aesthir | Azimaet Drake once pump | `{W}{W}` cost, +2/+0, first strike |
| Fire-Belly Changeling | Sizzling Changeling CDA + Phyrexian Battleflies limit | `{R}` cost, +1/+0 |

## Canaries and tests

- Simplest canary: **Frostwalla** — pays `{S}` with mana from a snow-covered Forest and gains the
  printed +2/+2.
- Hardest canary: **Fire-Belly Changeling** — activates twice with `{R}`, the third activation is
  rejected without spending mana, and only the source pumps.
- Shared coverage: `q148_pump_snow_cards_reject_nonsnow_mana_without_changing_state` (both snow
  cards), `q148_pump_stalking_drone_pays_colorless_and_stays_colorless`,
  `q148_pump_roterothopter_is_flying_and_activates_twice` (two paid activations, a limit rejection
  with two mana still floating, cleanup, and a fresh two activations on the next turn),
  `q148_pump_once_per_turn_cards_reject_a_second_activation_with_mana_available` (every PerTurn(1)
  card rejects the second activation with its cost still available),
  `q148_pump_wild_aesthir_prints_flying_first_strike_and_two_symbol_cost`,
  `q148_pump_changeling_and_devoid_are_characteristic_defining_abilities`.
- Scenario: `tricerules-core/tests/scenario/q148_batch_a.rs`; registry:
  `tricerules-cards/tests/q148_batch_a.rs` (identity, fingerprints, typed shape, CDA and color
  identity).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the cards absent: all 24 batch tests failed (exit 101); the engine rejects the
  missing deck card with `MissingCard("boreal_centaur")` for this family
  (`build/campaign/queue-v148/evidence/q148-red.log`).
- Focused green: scenario **24/24**, registry **11/11**
  (`q148-scenario-green.log`, `q148-registry-green.log`).
- Preflight: format check (core and cards), focused Clippy, direct-RON/map evidence, CardData
  Check and `git diff --check` all exit 0 (`q148-fmt-core.log`, `q148-fmt-cards.log`,
  `q148-clippy.log`, `q148-map-evidence.log`, `q148-metadata-check.log`, `q148-diff-check.log`).
- Metadata Refresh added exactly 13 fingerprint rows and 13 checklist flips across the three
  families (`q148-refresh.log`, `q148-refresh-2.log`).

## Review

Round 1 on frozen bundle `review-bundle-q148-01-activation-limited-pump`
(`2eccb71bd37316b3c439593285284d45441e62b6ea058d1cffbaad3580cc764a`): **changes required,
test/evidence only**. Roterothopter's third-activation rejection could pass for insufficient mana,
the printed `{2}` cost was not asserted, and the post-reset block performed one activation while
claiming two. The fixture now grants six colorless, asserts the pool 4 → 2 across the two paid
activations, rejects the third activation with two mana still floating, asserts the reset path
performs two more activations, and a new shared PerTurn(1) test exercises every once-each-turn
card with its cost available. Stalking Drone now also asserts battlefield colorlessness and both
cleanup resets. Round 2 delta review on
`review-bundle-q148-01-activation-limited-pump-final`
(`788098ff19cffb9d0c67066b6062a9a6e9424064482989203f30c6986165838c`): **APPROVED**, no blocking
defects. Accepted nits: family.md cost wording for two-symbol Wild Aesthir, a post-reset assertion
message, and exact leftover-pool assertions in the PerTurn(1) loop; all applied after approval and
message/evidence only.

## Batch

queue-v148 consolidated full gate `verify-5f6d4ff3-5cc8-4091-a8c5-75b946f2ea0d`, exit 0:
**13,541 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v148 families
(q148-01, q148-02, q148-03; 13 cards). The gate included CardData, the dependency boundary, every
package format check, all-target Clippy and the full Rust suite. Product commit `3c407b5e8`;
`origin/card-campaign` matched `3c407b5e8779e23a41d349811b150353e4138527` after the product push.
