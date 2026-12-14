# q156-01-equipment-entry-attach (5 cards)

## Selection

Queue-v156 family 1, the remaining Equipment entry-attach cohort from the v154 ready pool. The
stable typed shape is one `WhenSelfEntersBattlefield` trigger whose only instruction is
`AttachSource` to a creature you control (with the printed subtype filter), one static
`AttachedModifier`, and one `Equip` activated ability with the printed equip cost. Shipped
analogues: Bramble Armor, Dueling Rapier, Accorder's Shield, Celestial Armor and the q151 flash
Equipment cohort.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see `../queue-v156/revalidation.tsv`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 2e7b4df3-7c36-469f-8db8-b3081a2c5691 | Scavenged Blade | {1}{R} | Artifact — Equipment | When this Equipment enters, attach it to target creature you control. / Equipped creature gets +2/+0. / Equip {2}{R} |
| ac77591c-39d7-4fd1-a6e9-805f57c6614a | Pirate's Cutlass | {3} | Artifact — Equipment | When this Equipment enters, attach it to target Pirate you control. / Equipped creature gets +2/+1. / Equip {2} |
| 94848b02-757c-456c-a12c-b0be193221d0 | Rosethorn Halberd | {G} | Artifact — Equipment | When this Equipment enters, attach it to target non-Human creature you control. / Equipped creature gets +2/+1. / Equip {5} |
| 088a1f56-198c-41a1-b244-ec1c7a771041 | Maul of the Skyclaves | {2}{W} | Artifact — Equipment | When this Equipment enters, attach it to target creature you control. / Equipped creature gets +2/+2 and has flying and first strike. / Equip {2}{W}{W} |
| 090a5f76-206e-4b3b-bc1d-9c9706d9955d | Shining Armor | {1}{W} | Artifact — Equipment | Flash / When this Equipment enters, attach it to target Knight you control. / Equipped creature gets +0/+2 and has vigilance. / Equip {3} |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v156/families/q156-01-equipment-entry-attach/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **2 / 1 / 1 / 2 / 2**.

## Rulings

- Scavenged Blade and Maul of the Skyclaves (2020-09-25): the entry trigger attaches without
  paying the equip cost, and an illegal target leaves the Equipment unattached.
- Pirate's Cutlass (2024-11-08): it can be cast with no Pirates; the entry trigger then has no
  legal target and does nothing.
- Rosethorn Halberd (2019-10-04): with no legal non-Human creature it simply remains unattached.
- Shining Armor (2019-10-04): gaining vigilance after attackers are chosen does not untap the
  creature; with no Knights it remains unattached.

## The stable typed shape

1. `triggered_abilities[0]`: `WhenSelfEntersBattlefield` + `AttachSource` with a target group of
   exactly one creature you control. The printed filters are `required_subtypes: ["Pirate"]`,
   `excluded_subtypes: ["Human"]` and `required_subtypes: ["Knight"]`; the other two use the
   unrestricted creature-you-control filter.
2. `static_abilities[0]`: `AttachedModifier` with the exact printed P/T deltas and any printed
   static keywords (`Flying`/`FirstStrike`, `Vigilance`). It follows the current attachment.
3. `activated_abilities[0]`: `AbilityCost::Mana(equip)` plus `SpellEffectKind::Equip`.
4. Shining Armor carries `Keyword::Flash` and therefore can be cast at instant timing. The entry
   attach is not the equip ability and pays no equip cost (CR 603.6a, 701.3).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Scavenged Blade | Bramble Armor | +2/+0; equip {2}{R}; red |
| Pirate's Cutlass | Bramble Armor + typed subtype filter | target Pirate; +2/+1; equip {2} |
| Rosethorn Halberd | Bramble Armor + excluded-subtype filter | target non-Human; +2/+1; equip {5} |
| Maul of the Skyclaves | Bramble Armor + attached keyword grants | +2/+2, flying and first strike; equip {2}{W}{W} |
| Shining Armor | Dueling Rapier + Knight filter | Flash; target Knight; +0/+2 and vigilance; equip {3} |

## Canaries and tests

- Simplest canary: **Scavenged Blade** — cast, choose a creature, attach, apply +2/+0, resolve the
  entry trigger with no stack remaining.
- Hardest canary: **Shining Armor** — reject a non-Knight entry target, attach to a Knight, apply
  +0/+2 and vigilance, and spend exactly {1}{W}.
- `scenario q156_batch_a::q156_equipment_canary_simplest_scavenged_blade_attaches_and_pumps`
- `scenario q156_batch_a::q156_equipment_canary_hardest_shining_armor_requires_a_knight_and_grants_vigilance`
- `scenario q156_batch_a::q156_equipment_cards_apply_the_exact_printed_modifier_then_move_on_equip`
- `scenario q156_batch_a::q156_equipment_pirates_cutlass_enters_unattached_without_a_pirate`
- `scenario q156_batch_a::q156_equipment_cards_fizzle_the_entry_attach_when_the_target_leaves`
- `scenario q156_batch_a::q156_equipment_shining_armor_flashes_on_the_opponents_turn`
- `mechanic_registry::q156_batch_a::q156_reuse_cohort_identity_matches_the_pinned_bulk`
- `mechanic_registry::q156_batch_a::q156_equipment_cards_match_the_printed_entry_attach_modifier_and_equip`
- `mechanic_registry::q156_batch_a::q156_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all fourteen definitions absent:
  `build/campaign/queue-v156/evidence/q156-red-scenario.log` (0/15 passed, `MissingCard` for every
  canary) and `q156-red-registry.log` (identity test fails).
- Final-byte green: scenario **15/15** q156 tests, registry **5/5** q156 tests.
- Preparation batch `prepare-card-batch-e38ebd6d-287e-4309-bdb5-d9f5e269ba46` and the follow-up
  preparation after the two added stale/flash tests: formatting, canonical IDs, conformance,
  20 exact tests, authoring lint and all 4,345 preparation maps PASS.
- Metadata Refresh `card-data-1bc9efd5-c4b3-4338-9804-e46a00da972b` first added exactly fourteen
  fingerprint rows and fourteen checklist flips (6,714 → 6,728); the later prepare runs
  (`card-data-d98af18a-f3d8-4c15-8100-5c1bd497ecca` last) were idempotent. No unrelated drift.
- `git diff --check` PASS.

## MTG applicability

CR 301.5 (Equipment), 702.6 (equip), 702.8a (flash), 603.6a (entry trigger), 701.3 (attach),
613.1f/613.4c (keyword and P/T layers), 702.7 (first strike), 702.9 (flying), 702.20 (vigilance)
and 704.5 (state-based actions). All five are Commander-legal normal single-face Equipment.

## Review and gate

Round 1 independent review of frozen bundle `review-bundle-q156-01-equipment-entry-attach`
(SHA-256 `45a61c61201779d2f0c2e9c509f98db7b42893d4b586439d7da8bf21876a7aca`): **APPROVED**, no
blocking defects. Accepted non-blocking nits and fixes: empty required/excluded subtype assertions
were added; the move-on-equip test now asserts the new creature gains the modifier and keywords; the
Pirate's Cutlass review map now cites its no-Pirate scenario; the reviewed canary wording relies on
the registry test for the exact {1}{W} cost. The `Debug`-string shape check was accepted because the
same fields are additionally covered by the review map and scenario. No card definition changed
after review.

Final post-nit bundle: `review-bundle-q156-01-equipment-entry-attach-final`, SHA-256 `1698b37bb2f86d8a659e309664d958caebe4affe3cae1f6d14301da8873abf17`.

Batch final gate `verify-d10ce712-4cc9-4c2c-ab83-2d93e12ebc35` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,701 passed / 0 failed / 1
ignored across 21 suites**. The gate included CardData, the dependency boundary, every package
format check, all-target Clippy and the full Rust suite. Product commit `573c7c099`;
`origin/card-campaign` matched `573c7c09945dd5aa5447b4f62443523b2fda0e53` after the push.
