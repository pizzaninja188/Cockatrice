# q172-02-rg-etb-return (3 cards)

## Selection

Queue-v172 family 2, three cards. The stable typed shape is a `WhenSelfEntersBattlefield`
triggered ability authored as a two-step resolution program: `ChoosePermanents` with a pure
`any_of` filter for red or green creatures you control (`kind: Creature`, `controller: You`,
`is_color: Some(Red)` or `Some(Green)`, `min: 1`, `max: 1`) followed by
`ReturnToOwnersHand(subject: PreviousEffectObject)`. Sparkcaster has the printed second
simultaneous entry trigger `DamageTarget(amount: 1, target: any_of(AnyPlayer,
AnyPermanent[Planeswalker]))` with an explicit `"Choose target player or planeswalker"` group.
Shivan Wurm prints Trample; Horned Kavu has no keyword. Shipped analogues: Whitemane Lion /
Dream Stalker's choose-and-return entry program, Deathmark's red-or-white `any_of` / `is_color`
filter, Goretusk Firebeast / Viashino Pyromancer's any-player-or-planeswalker damage trigger, and
the shipped Trample keyword. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v172/revalidation.tsv` (all `PASS`). The staging drafts were checked and the reviewed
Sparkcaster definition keeps both printed triggers and uses the corrected any-player damage
branch rather than restricting the planeswalker branch.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 14817050-9f2d-453f-b36b-e6429fa29165 | Horned Kavu | {R}{G} | Creature — Kavu | 3/4 | When this creature enters, return a red or green creature you control to its owner's hand. |
| 84c912e8-6a92-47f7-88b6-e777bd0bb424 | Sparkcaster | {2}{R}{G} | Creature — Kavu | 5/3 | When this creature enters, return a red or green creature you control to its owner's hand. / When this creature enters, it deals 1 damage to target player or planeswalker. |
| fc988ce3-0cad-41a5-8f13-656caca732df | Shivan Wurm | {3}{R}{G} | Creature — Wurm | 7/7 | Trample / When this creature enters, return a red or green creature you control to its owner's hand. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v172/families/q172-02-rg-etb-return/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Horned Kavu 1, Sparkcaster 2, Shivan Wurm 1.

## Rulings and rules

Governing CR concepts: CR 603.6a (enters-the-battlefield triggers), CR 603.3b (the controller
orders simultaneous triggers from one event), CR 603.3d (each triggered ability's targets are
chosen as it is put on the stack), CR 115.1/601.2c (one target for Sparkcaster's damage trigger),
CR 608.2c-d (the returned creature is chosen on resolution, not targeted), CR 105.2/202.2
(red-or-green color membership), CR 110.2 (you control), CR 400.7 (the returned card is a new
object), CR 120.3 (damage) and CR 702.19 (Trample). No card-specific target or hidden-information
choice exists for the return program.

Pinned rulings exercised:

- Horned Kavu, 2004-10-04: "You choose the creature to return on resolution of the triggered
  ability. This is not targeted." **EXERCISED** by the simplest canary, the controlled
  red/green-only candidate test, the self-return case, and the source-leaves non-targeting test.
- Sparkcaster, 2004-10-04: "It probably won't matter much, but you choose the order in which the
  two triggered abilities are placed on the stack." **EXERCISED** by the hardest canary's two
  order cases (each places the chosen first trigger at the bottom and the second on top) and by
  the controller's choice resolving both triggers; its second ruling "You choose the creature to
  return on resolution of the triggered ability. This is not targeted." is exercised by the same
  canary and the filter/source-leaves tests.
- Shivan Wurm, 2004-10-04: "You choose the creature to return on resolution of the triggered
  ability. This is not targeted." **EXERCISED** by the body/cost loop, filter loop and
  source-leaves loop.

Card-specific clauses are all **EXERCISED**:

- Horned Kavu casts for `{R}{G}`, is a 3/4, offers exactly your red or green creatures (including
  itself) on resolution, excludes blue, colorless and opponent-controlled creatures, and returns
  the chosen creature to its owner's hand.
- Sparkcaster casts for `{2}{R}{G}`, is 5/3, orders both entry triggers in either controller-chosen
  order, returns the chosen red or green creature, and deals exactly 1 damage to the chosen
  player or planeswalker (opponent or controller's own player and planeswalker branches legal,
  creature rejected).
- Shivan Wurm casts for `{3}{R}{G}`, is a 7/7 with Trample, and its entry trigger returns the
  chosen red or green creature you control.
- All three return triggers resolve after their source leaves the battlefield (the ability does
  not target), and Sparkcaster's independent damage trigger still resolves when its source has
  returned itself or left; a chosen planeswalker that leaves before resolution makes the damage
  trigger fizzle with no player damage.

## The stable typed shape

Horned Kavu line 1 maps to `/faces/0/triggered_abilities/0` and its `program`. Its two program
steps are `kind: Perform(ChoosePermanents(filter: any_of([Creature/You/Red,
Creature/You/Green]), min: 1, max: 1))` and `kind: Perform(ReturnToOwnersHand(subject:
PreviousEffectObject))`. Sparkcaster line 1 maps to `triggered_abilities/0` (`program` same shape);
line 2 maps to `triggered_abilities/1` (`trigger: WhenSelfEntersBattlefield`, `effect:
[DamageTarget(amount: 1, target: any_of([AnyPlayer, AnyPermanent[Planeswalker]]))]`, and an
explicit one-target `targeting` group with prompt `"Choose target player or planeswalker"`).
Shivan Wurm line 1 maps to `/faces/0/keywords` (`[Trample]`) and line 2 to the same return program
as Horned Kavu. All three have normal `WhenSelfEntersBattlefield` triggers and no `targeting` on
the return program.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Horned Kavu | Whitemane Lion choose-and-return program + Deathmark color any_of | `{R}{G}` 3/4 Kavu; red-or-green instead of any-creature filter |
| Sparkcaster | Horned Kavu return program + Goretusk Firebeast player-or-planeswalker damage | `{2}{R}{G}` 5/3 Kavu; second simultaneous entry trigger deals 1 damage |
| Shivan Wurm | Horned Kavu return program + shipped Trample | `{3}{R}{G}` 7/7 Wurm with Trample |

## Canaries and tests

- Simplest canary: **Horned Kavu** — casts for `{R}{G}`, is 3/4, offers only your red or green
  creatures on resolution (including itself), and returns the chosen creature.
- Hardest canary: **Sparkcaster** — casts for `{2}{R}{G}`, orders both entry triggers in both
  controller-chosen orders, returns a chosen red or green creature, and deals 1 damage to the
  opponent even when the source has already returned itself.
- Remaining card: **Shivan Wurm** — `{3}{R}{G}`, 7/7 Trample, returns a chosen red or green
  creature on resolution.
- `scenario q172_batch_a::q172_canary_simplest_horned_kavu_casts_and_returns_chosen_red_or_green`
- `scenario q172_batch_a::q172_canary_hardest_sparkcaster_orders_both_entry_triggers_and_damages`
- `scenario q172_batch_a::q172_rg_etb_return_cards_match_printed_costs_bodies_and_keywords`
- `scenario q172_batch_a::q172_rg_etb_return_cards_filter_red_or_green_controlled_creatures`
- `scenario q172_batch_a::q172_rg_etb_return_resolves_without_targeting_after_source_leaves`
- `scenario q172_batch_a::q172_sparkcaster_damage_trigger_targets_player_or_planeswalker_and_rejects_creatures`
- `scenario q172_batch_a::q172_sparkcaster_damage_trigger_fizzles_on_stale_planeswalker_target`
- `mechanic_registry::q172_batch_a::q172_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q172_batch_a::q172_rg_etb_return_matches_printed_programs_and_second_trigger`
- `mechanic_registry::q172_batch_a::q172_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v172/evidence/q172-red-canaries.log`, exit 101): all six simplest/
  hardest canaries failed with `MissingCard` before any q172 definition existed. Focused simplest
  canary green (`q172-green-simplest-canaries.log`, exit 0): **3/3**. Focused hardest canary green
  (`q172-green-hardest-canaries.log`, exit 0): **3/3**.
- Focused final green after all nine definitions: scenario **18/18**
  (`q172-green-scenario.log`, exit 0) and registry **5/5** (`q172-green-registry.log`, exit 0).
- Preparation (`../../queue-v172/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 23 exact focused tests,
  authoring lint with `-D warnings`, 9 direct-RON review maps with executable test references and
  idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): nine fingerprint rows and nine checklist
  flips; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the nine maps (`map-evidence-subset.log`).
- Independent review and combined batch gate are pending at freeze time; see handoff.

## Presentation, privacy, targets and choices

Horned Kavu and Shivan Wurm line 1/2 (and Sparkcaster line 1) map to their return trigger and
program; Shivan Wurm line 1 maps to `/faces/0/keywords`. Sparkcaster line 2 maps to
`/faces/0/triggered_abilities/1`, its DamageTarget effect and explicit target group. The return
choice is the shared public battlefield `PermanentObjects` resolution choice (`min: 1`, `max: 1`)
and is not a target; with one legal candidate the engine auto-selects it. Sparkcaster's damage
trigger has one public target (player or planeswalker), chosen as the trigger is placed on the
stack; a stale planeswalker fizzles. No hidden hand/library information, privacy surface, engine,
protobuf, relay or client surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.6a, 603.3b, 603.3d, 115.1/601.2c, 608.2c-d,
105.2/202.2, 110.2, 400.7, 120.3 and 702.19. No production engine, protobuf, relay or client
change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q172-02-rg-etb-return`, SHA-256
`ec3778372d30aa61e3ba2c3081d8fed33743a51fd65078240eb927ad69f66191`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. The reviewer verified the
manifest, pinned bulk/rulings (counts 1/2/1), recomputed fingerprints and traced return-program
filtering, singleton selection, simultaneous trigger ordering, damage targeting and
stale-target behavior. Accepted non-blocking observations (no product bytes changed): singleton
return assertions accept either engine auto-selection or a prompt (engine confirms auto-selection
and the return outcome is asserted); the owner-hand versus controller-hand distinction is not
separately scenario-tested with a cross-owner controlled creature, while the existing typed
primitive and consumer resolve by object owner. No semantic rework and no delta review were
required.

Batch gate `verify-c2c533ca-ed55-4fa3-ad0c-f771d60ba0f9` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q172-01-activated-sacrifice-damage`..`q172-03-opponent-or-planeswalker-damage` (9 cards):
CardData, the dependency boundary, every package format check, all-target Clippy and the full
Rust suite. **14,043 passed / 0 failed / 1 ignored across 21 suites** (the 14,020 baseline plus
23 new q172 tests: 18 scenario, 5 registry). Logs:
`build/campaign/queue-v172/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-c2c533ca-ed55-4fa3-ad0c-f771d60ba0f9/summary.json`. Product commit
`eac723ac1957b8b6682d627c047781db3fff44ae`; remote `origin/card-campaign` matched that SHA after
the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or
physical-identity surface changed.
