# q149-03-protection-auras (6 cards)

## Selection

Queue-v149 cohort, 6 cards. Revalidated by Oracle ID and printed name against the pinned bulk,
live registry, maps, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see
`build/campaign/queue-v149/revalidation.tsv`.

Stable typed shape: a white Aura with `spell_effect: [AuraAttach()]` and one
`AttachedModifier(delta_power?, delta_toughness?, protections: [Color|CardType])`. Shipped analogue:
Glaring Aegis for the Aura body and Sword of War and Peace for the attached protection field.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 727ab7f2-741e-4442-b5cb-e3032549fa87 | Green Ward | {W} | Enchantment — Aura | Enchant creature; protection from green. This effect doesn't remove this Aura. |
| 73f84440-425f-4cf5-b01a-3ae89f1f6e37 | Red Ward | {W} | Enchantment — Aura | Enchant creature; protection from red. This effect doesn't remove this Aura. |
| 21474195-5d91-466d-8874-4818c900dea7 | Mask of Law and Grace | {W} | Enchantment — Aura | Enchant creature; protection from black and from red. |
| 1c64ab87-1da1-4b07-a3f2-73631ae3d501 | Shield of Duty and Reason | {W} | Enchantment — Aura | Enchant creature; protection from green and from blue. |
| 7ed8f5bc-022b-4b1b-8592-57694bf59a0b | Holy Mantle | {2}{W}{W} | Enchantment — Aura | Enchant creature; +2/+2 and protection from creatures. |
| 81a51328-b995-4f3b-90bc-a20ae21dd254 | Spirit Mantle | {1}{W} | Enchantment — Aura | Enchant creature; +1/+1 and protection from creatures. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v149/families/q149-03-protection-auras/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Mask of Law and Grace has one
2004-10-04 text-change ruling; Holy Mantle has one 2013-01-24 protection-from-creatures ruling; the
other four have none.

## The stable typed shape

1. `types == ["Enchantment", "Aura"]` and `spell_effect == [AuraAttach { .. }]` (CR 303.4).
2. One `StaticAbilityDef::AttachedModifier` with the printed pump (zero where absent) and the
   printed `ProtectionQuality` list (CR 613.4c, 702.16a-c).
3. `ProtectionQuality::Color` for the four Ward/Mask/Shield Auras and
   `ProtectionQuality::CardType(Creature)` for the two Mantles.
4. The Aura is white and its own characteristics never match the granted quality, so the shipped
   attachment-legality check keeps it attached; the printed "doesn't remove this Aura" sentence is
   satisfied by that rule for Green Ward and Red Ward. The self-protecting Wards are deliberately
   excluded because the engine does not model the printed "This effect doesn't remove this Aura"
exception.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Green Ward | Glaring Aegis Aura + Sword protection field | no pump, protection from green |
| Red Ward | Glaring Aegis Aura + Sword protection field | no pump, protection from red |
| Mask of Law and Grace | Glaring Aegis Aura + Sword protection field | no pump, black and red |
| Shield of Duty and Reason | Glaring Aegis Aura + Sword protection field | no pump, green and blue |
| Holy Mantle | Oakenform pump + Sword protection field | +2/+2, protection from creatures |
| Spirit Mantle | Oakenform pump + Sword protection field | +1/+1, protection from creatures |

## Canaries and tests

- Simplest canary: **Green Ward** — one color protection and no pump.
- Hardest canary: **Holy Mantle** — pump plus protection from creatures, checked against a creature
  ability and a noncreature source.
- `scenario q149_batch_c::q149_protection_aura_canary_simplest_green_ward_attaches_and_grants_green_protection`
- `scenario q149_batch_c::q149_protection_aura_canary_hardest_holy_mantle_pumps_and_protects_from_creatures`
- `scenario q149_batch_c::q149_protection_auras_all_attach_with_exact_printed_qualities_and_pump`
- `scenario q149_batch_c::q149_protection_auras_reject_each_protected_color_target`
- `scenario q149_batch_c::q149_protection_mantles_reject_creature_ability_targeting`
- `scenario q149_batch_c::q149_protection_auras_stay_attached_when_the_quality_does_not_match_the_aura`
- `scenario q149_batch_c::q149_protection_aura_rejects_a_noncreature_target_at_cast`
- `mechanic_registry::q149_batch_c::q149_protection_aura_identity_matches_the_pinned_bulk`
- `mechanic_registry::q149_batch_c::q149_protection_auras_match_the_printed_attached_modifier_shape`
- `mechanic_registry::q149_batch_c::q149_protection_aura_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intended red on the final tests: `build/campaign/queue-v149/evidence/q149-red-scenario.log`
  (16/17 scenario tests fail with `MissingCard`) and `q149-red-registry.log` (7/10 registry tests
  fail with missing definitions).
- Final-byte scenario green: `build/campaign/queue-v149/evidence/q149-scenario-green.log`.
- Final-byte registry green: `build/campaign/queue-v149/evidence/q149-registry-green.log`.
- Format, Clippy, map evidence, CardData Check and `git diff --check` logs under the same directory.

## Review and gate

Round 1 on frozen bundle `32501d2c…` **APPROVED** with no blocking defects and only wording/evidence
nits (the self-protection exclusion wording and stale pre-implementation revalidation columns); the
wording was corrected after approval. No semantic change followed. Final bundle is under
`build/campaign/queue-v149/review/`. Batch gate and delivery SHA are recorded in
`build/campaign/status.tsv` and the queue-v149 handoff.
