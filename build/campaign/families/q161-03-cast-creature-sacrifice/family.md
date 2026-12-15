# q161-03-cast-creature-sacrifice (3 cards)

## Selection

Queue-v161 family 3. The stable typed shape is one
`WheneverPlayerCastsSpell(caster: Controller, filter: (card_type: Creature))` triggered ability
whose effect is `Sacrifice(subject: Source)`: "When you cast a creature spell, sacrifice this
creature." The family is the exact three-card near-miss group from the pinned scan; Skittering
Skirge additionally prints Flying. Shipped analogues: Arc Runner / Phantasmal Bear (triggered
`Sacrifice(subject: Source)`), Standstill / Forum Necroscribe / Jace, Unraveler of Secrets
(`WheneverPlayerCastsSpell` and cast-trigger contracts) and Flying. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v161/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 4344abeb-47ab-4638-b50f-dd502f14c1af | Skittering Horror | {2}{B} | Creature — Phyrexian Horror 4/3 | When you cast a creature spell, sacrifice this creature. |
| c6cd6934-b661-455a-8de5-ceb920664bbe | Skittering Monstrosity | {3}{B}{B} | Creature — Horror 5/5 | When you cast a creature spell, sacrifice this creature. |
| fae1d5d9-a50e-423e-8692-3e41f39df081 | Skittering Skirge | {B}{B} | Creature — Phyrexian Imp 3/2 | Flying / When you cast a creature spell, sacrifice this creature. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v161/families/q161-03-cast-creature-sacrifice/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
**1 / 1 / 2**.

## Rulings and rules

- **Skittering Horror (2004-10-04):** triggers when you announce a creature spell and resolves
  before that creature is put onto the battlefield. **Exercised** by the simplest canary (the
  creature spell is sacrificed first, then resolves) and the shared before-entry test for all
  three cards.
- **Skittering Monstrosity (2021-03-19):** a cast trigger resolves before the spell that caused it
  and resolves even if that spell is countered. **Exercised** by the shared counterspell test for
  all three cards.
- **Skittering Skirge (2004-10-04):** triggers when the creature spell is cast, is put on the stack
  before responses, and resolves before that creature enters. **Exercised** by the Skirge hardest
  canary and shared before-entry/counterspell tests.
- **Skittering Skirge (2008-04-01):** a "creature spell" is any spell with the Creature card type,
  even if it has other types such as Artifact or Enchantment. **Exercised** for all three cards by
  the shared test casting the artifact creature spell Alloy Myr; the typed `CardTypeFilter::Creature`
  matches any spell whose type line contains Creature.
- Casting the source card itself does not trigger its battlefield ability (abilities of a creature
  spell do not function on the stack); **exercised** by the shared cast/characteristics test for
  all three cards. Noncreature spells and an opponent's creature spell do not trigger;
  **exercised** by the shared ignore test.

## The stable typed shape

1. One `triggered_abilities/0` with `presentation: OracleLines([1])` (line 2 for Skittering
   Skirge), `trigger: WheneverPlayerCastsSpell(caster: Controller, filter: (card_type: Creature))`,
   `may: false`, and `effect: [Sacrifice(subject: Source)]`.
2. Skittering Skirge additionally has `keywords: [Flying]` on line 1; Skittering Horror and
   Skittering Monstrosity have no keywords.
3. Printed costs, colors, color identities, types, bodies and fingerprints match the pinned bulk.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Skittering Horror | Arc Runner / Phantasmal Bear's `Sacrifice(subject: Source)` + shipped `WheneverPlayerCastsSpell` trigger | `{2}{B}` Phyrexian Horror 4/3; casts filtered to creature spells; no haste/flying |
| Skittering Monstrosity | Skittering Horror | `{3}{B}{B}` Horror 5/5 |
| Skittering Skirge | Skittering Horror + shipped Flying keyword | `{B}{B}` Phyrexian Imp 3/2 with Flying and trigger on line 2 |

## Canaries and tests

- Simplest canary: **Skittering Horror** — cast itself (it survives because it was not on the
  battlefield when cast), then cast Grizzly Bears; the trigger resolves first, sacrifices Horror,
  and Grizzly Bears resolves afterwards.
- Hardest canary: **Skittering Skirge** — 3/2 Flying; its cast trigger still resolves and
  sacrifices the Skirge when the triggering Grizzly Bears spell is countered by Counterspell.
- Remaining card: **Skittering Monstrosity** — 5/5 body, self-cast survival, ordinary and artifact
  creature spells, noncreature/opponent spells and counterspell coverage in the shared tests.
- `scenario q161_batch_a::q161_canary_simplest_skittering_horror_sacrifices_for_a_creature_spell`
- `scenario q161_batch_a::q161_canary_hardest_skittering_skirge_sacrifices_even_when_spell_is_countered`
- `scenario q161_batch_a::q161_cast_creature_sacrifice_cards_cast_and_match_printed_characteristics`
- `scenario q161_batch_a::q161_cast_creature_sacrifice_cards_trigger_for_any_creature_spell_before_entry`
- `scenario q161_batch_a::q161_cast_creature_sacrifice_cards_ignore_noncreature_and_opponent_spells`
- `scenario q161_batch_a::q161_cast_creature_sacrifice_cards_trigger_survives_counterspell`
- `mechanic_registry::q161_batch_a::q161_cast_creature_sacrifice_cards_match_trigger_and_payload`
- `mechanic_registry::q161_batch_a::q161_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q161-red-simplest-canaries.log`) then green 3/3
  (`q161-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q161-red-hardest-canaries.log`) then green 3/3 (`q161-green-hardest-canaries.log`).
- Final-byte intentional red with all nine batch definitions absent:
  `q161-red-scenario.log` (**0/18**) and `q161-red-registry.log` (**1/4**, fingerprint table
  passes while definition-reading tests fail).
- Focused green on the restored definitions: scenario **18/18**
  (`q161-green-scenario.log`) and registry **4/4** (`q161-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`) added nine fingerprint rows and flipped nine
  `CARDS.md` rows (6,770 -> 6,779); no unrelated drift. CardData Check PASS
  (`card-data-check.log`), presentation audit PASS (`presentation-audit.log`), formatting PASS
  for both packages, Clippy with `-D warnings` PASS, `git diff --check` PASS.
- The batch full gate is pending review and runs once for the three q161 families.

## Presentation, privacy, targets and choices

Line 1 (or line 2 for Skittering Skirge) maps to `/faces/0/triggered_abilities/0` and
`/faces/0/triggered_abilities/0/effect/0`; Skittering Skirge's line 1 maps to
`/faces/0/keywords/0`. There are no targets, choices, hidden-information moves, library searches
or tokens. No interactive, networking, privacy or physical-identity surface changed; manual/GUI
acceptance is **N/A**.

## MTG applicability

CR 603.2/603.3 (cast trigger and stack ordering), 601.2 (announcing a creature spell), 701.21a
(sacrifice) and 702.9a-b (flying). All three are Commander-legal normal single-face cards. No
engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q161-03-cast-creature-sacrifice`, SHA-256
`9f9e9c94defb70486a009f1f2c8cd3e054a4e034974feb7e2d7e117196f77060`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence and no optional nits.

Batch gate `verify-00bc4b7e-716b-4369-bc6b-17e180f60f8d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q161-01-dies-another-counter`..`q161-03-cast-creature-sacrifice` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,796 passed /
0 failed / 1 ignored across 21 suites** (the 13,774 baseline plus the 22 new q161 tests). No proto,
relay or client change. Product commit `f4956fbfb9a01dba8b3c36560c8412c32aa0870d`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
