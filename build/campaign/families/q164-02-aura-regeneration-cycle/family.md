# q164-02-aura-regeneration-cycle (3 cards)

## Selection

Queue-v164 family 2, three cards. The stable typed shape is an Enchant creature Aura with
`AuraAttach()`, one `StaticAbilityDef::AttachedModifier` (P/T pump or Vigilance), and one printed
`SacrificeSelf` activated ability with `SpellEffectKind::Regenerate { subject:
EffectSubject::AttachedObject }`. Shipped analogues: the Aura attach/sacrifice patterns of Spiral
into Solitude/Fire Whip, the shipped AttachedModifier pumps and vigilance grant, and the shipped
Regenerate(AttachedObject) subject. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v164/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 81a47019-1343-4a63-893a-0d8ba5e848d5 | Thrull Retainer | {B} | Enchantment — Aura | | Enchant creature / Enchanted creature gets +1/+1. / Sacrifice this Aura: Regenerate enchanted creature. |
| b77217b8-22d1-4dec-a5b4-18fccfcb70e9 | Stamina | {2}{G} | Enchantment — Aura | | Enchant creature / Enchanted creature has vigilance. / Sacrifice this Aura: Regenerate enchanted creature. |
| b893b554-9156-4d79-aca8-6e09c523760b | Carapace | {G} | Enchantment — Aura | | Enchant creature / Enchanted creature gets +0/+2. / Sacrifice this Aura: Regenerate enchanted creature. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v164/families/q164-02-aura-regeneration-cycle/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts: Thrull
Retainer 1, Stamina 0, Carapace 1 (2 total).

## Rulings and rules

Governing CR concepts: CR 303.4a (Aura target and attach), CR 613.4c (attached P/T modifier),
CR 613.1f (attached Vigilance grant), CR 602.1/602.2 (activated ability), CR 701.21a (sacrifice
cost paid on activation), CR 701.19a-b (regeneration shield), CR 400.7/608.2h (the sacrificed Aura
supplies its last-known attachment generation), CR 608.2b (unattached/stale subject), and CR 514.2
(cleanup expiry).

- **2004-10-04 Thrull Retainer ruling**: "This leaves the battlefield when you activate its
  activated ability, but the enchanted creature won't be regenerated until the ability resolves.
  In the intervening time, the creature will no longer have the bonus that this had been giving
  it. This may cause the creature to be destroyed before the regeneration shield is created."
  **EXERCISED** by `q164_canary_hardest_thrull_retainer_leaves_before_shield_resolves`: +1/+1
  bonus ends immediately when the Aura is sacrificed, a 2/2 creature with 2 marked damage is
  destroyed before the ability resolves and no shield is created, while a surviving enchanted
  creature is shielded when the ability resolves.
- **2004-10-04 Carapace ruling**: identical printed ruling. **EXERCISED** by
  `q164_canary_simplest_carapace_pumps_and_sacrifices_for_regeneration`: +0/+2 ends on cost
  payment, a 2/2 creature with 3 marked damage is destroyed before the shield resolves, and normal
  resolution shields the surviving creature.
- **Stamina**: no pinned ruling; the shared attached-keyword grant and the same
  `Regenerate(AttachedObject)` sacrifice ability are **EXERCISED** by
  `q164_aura_regeneration_cycle_modifiers_vigilance_and_shield_expiry` (Vigilance present while
  attached, gone after sacrifice, one shield created and expired at cleanup).
- **Enchant creature targeting and stale Aura spell targets**: all three Auras reject a land target
  atomically without spending mana, and a stale creature target fizzles the Aura spell to its
  owner's graveyard without attaching or granting anything (CR 608.2b). **EXERCISED** by
  `q164_aura_regeneration_cycle_reject_land_and_stale_targets` for Thrull Retainer, Stamina and
  Carapace.
- **One destruction replaced, second destroys**: **EXERCISED** for Thrull Retainer and Carapace by
  actual `Murder` casts after the shield resolves (taps the creature, consumes the shield, keeps
  it on the battlefield; the second destruction sends it to the graveyard).

## The stable typed shape

1. `spell_effect: [AuraAttach { target: default creature filter }]`; line 1.
2. One `static_abilities[0]` (`static_01`, `OracleLines([2])`) with
   `StaticAbilityDef::AttachedModifier`: Thrull Retainer `delta_power: 1, delta_toughness: 1`,
   Stamina `keywords: [Vigilance]`, Carapace `delta_power: 0, delta_toughness: 2`.
3. One `activated_abilities[0]` (`activated_01`, `OracleLines([3])`), `costs: [SacrificeSelf]`,
   `effect: [Regenerate { subject: AttachedObject }]`, normal timing and no targeting.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Thrull Retainer | Carapace/Spiral into Solitude Aura sacrifice-regenerate shape | {B} Aura; attached +1/+1 modifier |
| Stamina | Carapace Aura sacrifice-regenerate shape + shipped Vigilance keyword | {2}{G} Aura; grants Vigilance rather than P/T |
| Carapace | Carapace typed shape at the printed +0/+2 | {G} Aura; attached +0/+2 modifier |

## Canaries and tests

- Simplest canary: **Carapace** — cast at {G} on Grizzly Bears, +0/+2 applies, sacrifice Aura as
  cost, bonus ends before resolution, shield replaces one Murder and the second destroys; also
  exercises the pinned lethal-damage-before-shield ruling.
- Hardest canary: **Thrull Retainer** — cast at {B}, +1/+1 applies, pinned 2004-10-04 ruling
  leaves creature vulnerable before resolution, normal resolution still shields it.
- Remaining card: **Stamina** — {2}{G} grants Vigilance and the same sacrifice-regeneration ability;
  covered with all three modifiers, vigilance loss and cleanup expiry in the cycle test.
- `scenario q164_batch_a::q164_canary_simplest_carapace_pumps_and_sacrifices_for_regeneration`
- `scenario q164_batch_a::q164_canary_hardest_thrull_retainer_leaves_before_shield_resolves`
- `scenario q164_batch_a::q164_aura_regeneration_cycle_modifiers_vigilance_and_shield_expiry`
- `scenario q164_batch_a::q164_aura_regeneration_cycle_reject_land_and_stale_targets`
- `mechanic_registry::q164_batch_a::q164_aura_regeneration_cycle_match_printed_shape`
- `mechanic_registry::q164_batch_a::q164_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q164-red-simplest-canaries.log`) then green 3/3
  (`q164-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q164-red-hardest-canaries.log`) then green 3/3 (`q164-green-hardest-canaries.log`).
- Focused final-byte green after formatting: scenario **16/16** (`q164-green-scenario.log`),
  registry **4/4** (`q164-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`, run
  `build/verification-logs/card-data-fc43f29c-7bf2-483e-a0f2-f5d7a6c47c27/`): twelve normal-card
  fingerprint rows and twelve checklist flips (6,804 -> 6,816); no unrelated drift.
- Preflight: evidence preparation (`evidence-preparation.log`, 4,433 maps PASS); presentation
  audit (`presentation-audit.log`, problems 0); formatting PASS for both packages; Clippy with
  `-D warnings` PASS; `git diff --check` PASS.
- Independent round-1 review and batch gate: see Review and gate.

## Presentation, privacy, targets and choices

Each map covers line 1 (`/faces/0/spell_effect/0`), line 2 (`/faces/0/static_abilities/0` with
`AttachedModifier`) and line 3 (`/faces/0/activated_abilities/0` with `SacrificeSelf` and
`Regenerate(AttachedObject)`). The Aura sacrifice ability is untargeted; the printed line is
mapped directly with `OracleLines([3])`. There is no hidden information, choice prompt, player
scope ambiguity or network surface. No interactive, networking, hidden-information or
physical-identity surface changed. Manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 303.4a, 613.4c, 613.1f, 602.1/602.2, 701.21a,
701.19a-b, 400.7/608.2h and 514.2. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q164-02-aura-regeneration-cycle`, SHA-256
`671f5279df25c428855e9b04070a0748a28ae50100e446cc1a3bb258a675c4fa`): **CHANGES REQUIRED** for
missing required evidence and inaccurate map/family claims: stale Aura-spell target path was
unexercised for all three cards, land-target rejection was exercised only for Carapace, and this
record/`carapace.json` falsely claimed the Carapace canary covered land-target rejection. Fixed by
adding `q164_aura_regeneration_cycle_reject_land_and_stale_targets` covering all three Auras
(atomic land-target rejection and stale creature-target fizzle to the owner's graveyard with no
attachment/grant/pending state), removing the old Carapace-only block, updating all three maps and
correcting this record; no RON definition changed.

Round 2 delta (frozen bundle `delta-review-bundle-q164-02-aura-regeneration-cycle`, SHA-256
`0dd67e0d5f10cf50a4b978412f74cc9309259cb2fb70c72fcee69d74d46d18cd`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nit: this
record and `preflight.md` stale "pending review" wording was refreshed when recording the final
outcome. Optional bystander-scoping and independent Stamina first/second-destruction assertions
were deferred as non-blocking (typed default-creature filter and shared Regenerate behavior are
already asserted).

Batch gate `verify-6b46c40a-545f-4bb0-9dbd-69aefea369f6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q164-01-amass-zombie-spells`..`q164-03-mercenary-search` (12 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,865 passed /
0 failed / 1 ignored across 21 suites** (the 13,845 baseline plus the 20 new q164 tests: 16
scenario, 4 registry). No proto, relay or client change. Product commit
`03dcf8f135e08e4b0f3aac2fb600b2c1ee0efee9`; remote `origin/card-campaign` matched that SHA.
Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed.
