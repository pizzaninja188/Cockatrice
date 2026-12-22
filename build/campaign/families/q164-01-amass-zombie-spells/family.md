# q164-01-amass-zombie-spells (4 cards)

## Selection

Queue-v164 family 1, four cards. The stable typed shape is a face-level spell with
`SpellEffectKind::Amass { subtype: ArmySubtype::Zombie, count: 1, 2 or 3 }`; Toll of the Invasion,
Crush Dissent and Callous Dismissal add one targeted spell effect on effect index 0 while Relentless
Advance is the pure single-clause Amass spell. Shipped analogues: Distress's controller-chosen
public-reveal nonland discard, Mindstatic/Runeboggle's optional soft counter, Whoosh!/Disperse's
nonland-permanent bounce, the `zombie_army_b_0_0` token, and the shipped q163 Amass typed effect. No
new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v164/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 3a7c2e32-8585-4f7f-8635-199e3c6cd8a9 | Toll of the Invasion | {2}{B} | Sorcery | | Target opponent reveals their hand. You choose a nonland card from it. That player discards that card. / Amass Zombies 1. |
| 3ece897d-5b52-4fca-9f97-d7e864134c0b | Crush Dissent | {3}{U} | Instant | | Counter target spell unless its controller pays {2}. / Amass Zombies 2. |
| 9219b7d5-642d-4470-a7c4-f3e56bfae8c7 | Callous Dismissal | {1}{U} | Sorcery | | Return target nonland permanent to its owner's hand. / Amass Zombies 1. |
| f54573d1-9950-46c3-b8f1-cd6f081d62ad | Relentless Advance | {3}{U} | Sorcery | | Amass Zombies 3. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v164/families/q164-01-amass-zombie-spells/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts: Toll
of the Invasion 8, Crush Dissent 8, Callous Dismissal 7, Relentless Advance 6 (29 total).

## Rulings and rules

Governing CR concepts: CR 601.2c/115.1 (targets at cast), CR 608.2b (stale sole target removes the
spell), CR 608.2c (printed order), CR 701.20/701.9 (public reveal and discard), CR 701.6/118.12/
118.12a (counter and optional payment), CR 400.3 (return to owner's hand), CR 701.47a-b (amass
creates the 0/0 black Zombie Army token if needed, chooses an Army, puts N +1/+1 counters on it,
and adds Zombie if absent), CR 122.1 (counters), and CR 111.1/111.4 (token control).

- **2019-05-03 Toll ruling**: "You still amass 1 even if that player has no nonland cards to
  discard." **EXERCISED** by `q164_amass_zombie_spells_toll_hand_without_nonland_still_amasses`
  with both an only-land hand and an empty hand.
- **2019-05-03 Crush ruling**: "You amass 2 even if the controller of the spell pays {2}."
  **EXERCISED** by `q164_amass_zombie_spells_crush_dissent_counters_or_takes_payment_and_amasses`
  on both the decline and paid branches.
- **2023-06-16 amass rules text/errata**: current wording is "amass Zombies N". **EXERCISED** by
  all four typed definitions and the registry shape test.
- **2023-06-16 token creation and counters**: without an Army, create a 0/0 black Zombie Army
  token then put N +1/+1 counters on it; with an Army, add counters and Zombie if absent without
  creating a token. **EXERCISED** by Relentless Advance (3 -> 3/3), Toll of the Invasion (1 ->
  1/1), Crush Dissent (2 -> 2/2 and existing Goblin Army +2 counters + Zombie), Callous Dismissal
  (1 -> 1/1), and Relentless Advance on an existing non-Zombie Army.
- **2023-06-16 multiple Armies choice**: controller chooses one of their Armies publicly; the
  chosen non-Zombie becomes a Zombie. **EXERCISED** by
  `q164_amass_zombie_spells_existing_multiple_and_opponent_armies`: two Armies produce a public
  `ChoiceKind::PermanentObjects` prompt, a stale choice is rejected, only the chosen Army changes,
  and an opponent's Army is never chosen or modified.
- **2023-06-16 illegal spell targets**: if each chosen target is illegal as the spell tries to
  resolve, the spell does not resolve and does not amass Zombies. **EXERCISED** for Crush Dissent
  and Callous Dismissal by stale sole-target fizzle tests (no Army token created); Relentless
  Advance has no targets (N/A), and Toll of the Invasion's only target is a player (targeting the
  controller is rejected at cast).
- **2023-06-16 0/0 enters-before-counters**: **N/A** as an observed entry trigger in this batch;
  no card here observes a 0/0 creature entering, and the shared token entry lifecycle is already
  covered by the shipped issue_186 Amass scenarios.
- **Amass Orcs / combined Orc Zombie Army**: **N/A**; no card in this family instructs amass Orcs
  and the closed `ArmySubtype` vocabulary supports only Goblin and Zombie.
- **"Amassed Army" terminology**: **N/A**; no card in this batch refers to "the amassed Army".
- **Crush Dissent target spell becomes illegal**: the spell fizzles before its Amass instruction,
  so no counters are created. **EXERCISED** by the stale-target branch. The optional payment is
  still offered only for a legal target and its controller decides (CR 118.12a).

## The stable typed shape

1. Toll of the Invasion: `spell_effect[0] = ChooseHandCards { action: Discard, count: 1, target:
   OpponentPlayer, chooser: Controller, card_filter: Some(Nonland), optional: false, visibility:
   PublicReveal }`, targeting group 0 (min 1, max 1); `spell_effect[1] = Amass { subtype: Zombie,
   count: Fixed(1) }`.
2. Crush Dissent: `spell_effect[0] = CounterTargetSpell { spell_filter: default,
   unless_controller_pays: Some(Fixed(2)), unless_controller_pays_by_cast_cost: None }`, targeting
   group 0; `spell_effect[1] = Amass { subtype: Zombie, count: Fixed(2) }`.
3. Callous Dismissal: `spell_effect[0] = ReturnToOwnersHand { subject: Chosen(AnyPermanent,
   excluded_permanent_types: [Land]) }`, targeting group 0; `spell_effect[1] = Amass { subtype:
   Zombie, count: Fixed(1) }`.
4. Relentless Advance: `spell_effect[0] = Amass { subtype: Zombie, count: Fixed(3) }`; no
   targeting.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Toll of the Invasion | Distress's `ChooseHandCards` + shipped Amass spell effect | {2}{B} Sorcery; opponent target instead of any player, controller chooser, nonland public-reveal discard, then Amass Zombies 1 |
| Crush Dissent | Mindstatic/Runeboggle's `CounterTargetSpell` + shipped Amass spell effect | {3}{U} Instant; printed {2} optional payment and Amass Zombies 2 |
| Callous Dismissal | Whoosh!/Disperse's nonland bounce + shipped Amass spell effect | {1}{U} Sorcery; returned permanent is not restricted to creatures, then Amass Zombies 1 |
| Relentless Advance | Shipped face-level Amass typed effect | Pure one-line Amass Zombies 3 at {3}{U} |

## Canaries and tests

- Simplest canary: **Relentless Advance** — cast at {3}{U}, creates one black 3/3 Zombie Army
  token with three +1/+1 counters; underfunded cast rejects atomically.
- Hardest canary: **Toll of the Invasion** — cast at {2}{B}, publicly reveals the opponent's
  hand, controller chooses one nonland card (wrong chooser and land choice rejected), opponent
  discards it, then amass Zombies 1; self-target rejected; only-land/empty hand still amasses 1.
- Remaining cards: **Crush Dissent** (decline/pay {2}, stale target fizzle, existing Army,
  permanent-target rejection) and **Callous Dismissal** (bounce nonland, land rejection, stale
  target fizzle); Relentless Advance also exercises multiple-Army public choice, stale choice and
  opponent-army scope.
- `scenario q164_batch_a::q164_canary_simplest_relentless_advance_amasses_zombies_three`
- `scenario q164_batch_a::q164_canary_hardest_toll_of_the_invasion_reveals_and_discards_and_amasses`
- `scenario q164_batch_a::q164_amass_zombie_spells_toll_hand_without_nonland_still_amasses`
- `scenario q164_batch_a::q164_amass_zombie_spells_crush_dissent_counters_or_takes_payment_and_amasses`
- `scenario q164_batch_a::q164_amass_zombie_spells_callous_dismissal_bounces_nonland_and_amasses`
- `scenario q164_batch_a::q164_amass_zombie_spells_existing_multiple_and_opponent_armies`
- `mechanic_registry::q164_batch_a::q164_amass_zombie_spells_match_printed_shape`
- `mechanic_registry::q164_batch_a::q164_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q164-red-simplest-canaries.log`) then green 3/3
  (`q164-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q164-red-hardest-canaries.log`) then green 3/3 (`q164-green-hardest-canaries.log`).
- Focused final-byte green after formatting: scenario **16/16** across all twelve q164 cards
  (`q164-green-scenario.log`), registry **4/4** (`q164-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`, run
  `build/verification-logs/card-data-fc43f29c-7bf2-483e-a0f2-f5d7a6c47c27/`): twelve normal-card
  fingerprint rows and twelve checklist flips (6,804 -> 6,816); no unrelated fingerprint or
  checklist drift and no fragment rows.
- Preflight: evidence preparation (`evidence-preparation.log`, 4,433 maps and executable test
  references PASS); presentation audit (`presentation-audit.log`, problems 0); formatting PASS
  for both packages (`format-core.log`, `format-cards.log`); Clippy with `-D warnings` PASS
  (`clippy.log`); `git diff --check` PASS (`diff-check.log`).
- Independent round-1 review and batch gate: see Review and gate.

## Presentation, privacy, targets and choices

Each printed line maps to its typed node: Toll lines 1/2 -> `/faces/0/spell_effect/0` plus
`/faces/0/targeting` and `/faces/0/spell_effect/1`; Crush lines 1/2 -> `/faces/0/spell_effect/0`
plus `/faces/0/targeting` and `/faces/0/spell_effect/1`; Callous lines 1/2 -> same split; Relentless
line 1 -> `/faces/0/spell_effect/0`. Toll's hand window is a public reveal (`PublicReveal`), with
the controller as chooser and only nonland cards selectable; the affected opponent may not submit
the controller's choice. Crush's `{2}` payment is a resolution choice for the targeted spell's
controller, waived on decline. Amass's Army choice is the existing public
`ChoiceKind::PermanentObjects` prompt when multiple Armies exist, with stale-choice rejection. No
interactive, networking, hidden-information client or physical-identity surface changed. Manual/GUI
acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 601.2c, 115.1, 608.2b, 608.2c, 701.20, 701.9, 701.6,
118.12, 118.12a, 400.3, 701.47a-b, 122.1 and 111.1/111.4. No engine, protobuf, relay or client
change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q164-01-amass-zombie-spells`, SHA-256
`844e2c880b311e0327bc9355270d8ebf3c4198c007dbf9aac4ce7c99f96493b4`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
attribution/wording nits (no semantics or test expectations changed; no delta review required):
the `crush_dissent.ron` and `callous_dismissal.ron` provenance comments now attribute the Amass
typed effect and printed counts correctly rather than implying Relentless Advance (Amass 3)
supplied counts 2/1; the Relentless Advance copy-from row in this record was reworded to cite the
shipped face-level Amass typed effect. Optional test strengthening (asserting retained subtypes on
the chosen Army, an order-sensitive runtime case for bounce-before-Amass, and an exact counter-count
assertion on the Toll empty-hand branch) was accepted as non-blocking; the only-land branch,
registry shape test and existing shared q163 Amass scenarios already cover those contracts.

Batch gate `verify-6b46c40a-545f-4bb0-9dbd-69aefea369f6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q164-01-amass-zombie-spells`..`q164-03-mercenary-search` (12 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,865 passed /
0 failed / 1 ignored across 21 suites** (the 13,845 baseline plus the 20 new q164 tests: 16
scenario, 4 registry). No proto, relay or client change. Product commit
`03dcf8f135e08e4b0f3aac2fb600b2c1ee0efee9`; remote `origin/card-campaign` matched that SHA.
Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed.
