# q161-02-creature-spell-mana (3 cards)

## Selection

Queue-v161 family 2. The stable typed shape is one `{T}` mana ability producing one mana of any
color through the five shipped `ProduceMana` color options, carrying a
`ManaSpendingRestriction` whose only permission is `cast_spell: [(card_type: Creature)]`:
`{T}: Add one mana of any color. Spend this mana only to cast a creature spell.` The family is the
exact three-card near-miss group from the pinned scan; Beastcaller Savant additionally prints
Haste, Ancient Ziggurat is a land, and Humble Naturalist is a 1/3 creature. Shipped analogues:
Alloy Myr / Birds of Paradise (five-color `ProduceMana` options), Vodalian Arcanist / Chandra's
Embercat (restricted `ProduceMana` with `cast_spell` filter), Path of Ancestry (restriction
presentation path) and Haste. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v161/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 0baabe39-72ae-47bd-a095-cbf7eb8a6361 | Ancient Ziggurat | — | Land | {T}: Add one mana of any color. Spend this mana only to cast a creature spell. |
| e28227eb-b3b5-42fa-b597-1fefd2a70186 | Beastcaller Savant | {1}{G} | Creature — Elf Shaman Ally 1/1 | Haste / {T}: Add one mana of any color. Spend this mana only to cast a creature spell. |
| ff3a69a7-a244-4958-9e8b-d153942c1ba6 | Humble Naturalist | {1}{G} | Creature — Human Druid 1/3 | {T}: Add one mana of any color. Spend this mana only to cast a creature spell. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v161/families/q161-02-creature-spell-mana/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
**2 / 2 / 1**.

## Rulings and rules

- **Ancient Ziggurat (2009-02-01):** mana may be spent on any part of a creature spell's total
  cost, including additional costs (such as kicker) and alternative costs (such as evoke).
  **Exercised** by `q161_creature_spell_mana_cards_pay_additional_creature_spell_costs` (a kicked
  Viashino Branchrider's printed additional `{2}{G}` cost and base `{R}` paid entirely with
  restricted mana from four Ziggurats) and
  `q161_creature_spell_mana_cards_pay_alternative_creature_spell_costs` (Arrogant Wurm's `{2}{G}`
  madness alternative cost paid entirely with restricted mana).
- **Ancient Ziggurat (2009-02-01):** mana can't be spent on activated abilities that put a
  creature card onto the battlefield, such as unearth or ninjutsu. **Exercised** by the typed
  cast-spell-only restriction rejecting an activated ability (Fiery Hellhound's `{R}` activation)
  atomically; the restriction admits only `CastSpell` purposes, so the same rejection covers
  unearth/ninjutsu activated abilities.
- **Beastcaller Savant (2015-08-25):** mana may be spent on any part of a creature spell's total
  cost, including additional and alternative costs. **Exercised** by the same two additional- and
  alternative-cost tests (the tests loop over all three sources).
- **Beastcaller Savant (2015-08-25):** mana can't be spent to pay costs of abilities of creatures
  you control, or to activate an ability / cast an instant or sorcery that creates creature
  tokens. **Exercised** by rejecting Fiery Hellhound's activated ability and by rejecting
  Lightning Bolt (instant) and Bonesplitter (noncreature artifact spell); the typed
  `cast_spell: Creature` filter rejects every noncreature spell including token-makers.
- **Humble Naturalist (2020-04-17):** mana may be spent on any part of a creature spell's total
  cost, including additional and alternative (mutate) costs, and can't pay costs of abilities of
  creatures you control. **Exercised** by the same additional/alternative-cost and
  activated-ability rejection tests for all three cards.

## The stable typed shape

1. One `activated_abilities/0` with `presentation: OracleLines([1])` (line 2 for Beastcaller
   Savant's line), `costs: [Tap]`, and one
   `SpellEffectKind::ProduceMana { options: [(w:1),(u:1),(b:1),(r:1),(g:1)], restriction: Some(
   ManaSpendingRestriction { restriction_id: restriction_01, presentation: OracleLines([same
   line]), cast_spell: [(card_type: Some(Creature))] }) }`.
2. Beastcaller Savant additionally has `keywords: [Haste]` on line 1; Ancient Ziggurat is a
   colorless Land with empty mana cost and Humble Naturalist is a 1/3 creature.
3. Printed costs, colors, color identities, types, bodies and fingerprints match the pinned bulk.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Ancient Ziggurat | Alloy Myr's five-color `ProduceMana` options + Vodalian Arcanist's `cast_spell` restriction | Land with no mana cost or body; restriction filters `Creature` instead of `InstantOrSorcery`; no other abilities |
| Beastcaller Savant | Ancient Ziggurat's mana ability + shipped `Keyword::Haste` | `{1}{G}` Elf Shaman Ally 1/1 creature with Haste; line 2 ability |
| Humble Naturalist | Ancient Ziggurat's mana ability | `{1}{G}` Human Druid 1/3 creature with no haste; line 1 ability |

## Canaries and tests

- Simplest canary: **Ancient Ziggurat** — play the land, tap for restricted green, reject a
  noncreature instant atomically, then pay the colored pip of Grizzly Bears with the restricted
  mana and resolve the creature.
- Hardest canary: **Beastcaller Savant** — cast it, assert Haste and that it may tap on its
  summoning-sick turn; its restricted red mana casts Crazed Goblin while rejecting Lightning Bolt
  and Fiery Hellhound's activated ability atomically.
- Remaining card: **Humble Naturalist** — 1/3 body, summoning sickness prevents tapping on the
  cast turn, all five colors, additional/alternative creature-spell costs and atomic rejections.
- `scenario q161_batch_a::q161_canary_simplest_ancient_ziggurat_casts_only_a_creature_spell`
- `scenario q161_batch_a::q161_canary_hardest_beastcaller_savant_haste_and_restricted_creature_mana`
- `scenario q161_batch_a::q161_creature_spell_mana_cards_cast_and_match_printed_characteristics`
- `scenario q161_batch_a::q161_creature_spell_mana_cards_offer_all_five_printed_colors`
- `scenario q161_batch_a::q161_creature_spell_mana_cards_pay_additional_creature_spell_costs`
- `scenario q161_batch_a::q161_creature_spell_mana_cards_pay_alternative_creature_spell_costs`
- `scenario q161_batch_a::q161_creature_spell_mana_cards_reject_noncreature_spells_and_abilities_atomically`
- `mechanic_registry::q161_batch_a::q161_creature_spell_mana_cards_match_restricted_any_color_mana`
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

Ancient Ziggurat and Humble Naturalist map line 1 to `/faces/0/activated_abilities/0`;
Beastcaller Savant maps line 1 to `/faces/0/keywords/0` and line 2 to
`/faces/0/activated_abilities/0`. The restricted-mana rule is a presentation-bearing node with
`ChoicePresentation::OracleLines` and path `ability:activated_01/mana_restriction:restriction_01`;
its type-specific cost filter is in `ManaSpendingRestriction.cast_spell`. Mana color options are
the shipped generated mana-option labels. There are no targets, hidden-information moves, library
searches, tokens or manual prompts. No interactive, networking, privacy or physical-identity
surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

CR 605.1a/605.3b (targetless mana abilities), 106.1a (five colors), 106.6 (mana spending
restriction), 601.2f/601.2h (total-cost payment including additional and alternative costs),
302.6/602.5a (tap costs and summoning sickness) and 702.10a-b (haste). All three are
Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q161-02-creature-spell-mana`, SHA-256
`00411d1051bb48a9f74ed627eecbd64899348f8de885884d3ff03861973efc81`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence. Accepted non-blocking evidence
nits (no semantic or test-expectation changes; no delta review required): the preflight/family
record wording that all 18 red scenario tests fail `MissingCard` was corrected to the exact 14
`MissingCard` + 4 `Illegal("no such activated ability")` split in `q161-red-scenario.log`; the
additional/alternative-cost tests' assertion of the shared non-source-bound `restriction_group_id`
invariant was noted as coupled to shipped engine grouping but accepted as-is.

Batch gate `verify-00bc4b7e-716b-4369-bc6b-17e180f60f8d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q161-01-dies-another-counter`..`q161-03-cast-creature-sacrifice` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,796 passed /
0 failed / 1 ignored across 21 suites** (the 13,774 baseline plus the 22 new q161 tests). No proto,
relay or client change. Product commit `f4956fbfb9a01dba8b3c36560c8412c32aa0870d`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
