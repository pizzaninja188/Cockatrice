# queue-v100 family 01 — Convoke spells

Five instant-speed Convoke spells whose shared typed entry is the printed `Convoke` keyword on the
card face, each with exactly one independent typed payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-convoke-spells |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v100/` |
| Status | **delivered** — reviewed, batch gate Pass (exit 0), committed |

## Cards

| Card | Oracle ID | Cost | Payload |
|---|---|---|---|
| Meeting of Minds | `3b91dc3e-46ef-4a68-829f-ef7d79598cf7` | `{3}{U}` | Draw two |
| Mob | `5307a61f-2142-4e12-8329-ceb729f6eb79` | `{4}{B}` | Destroy target creature |
| Meditation Puzzle | `724c29a2-1783-401e-887c-2189afd5a944` | `{3}{W}{W}` | Gain 8 life |
| Pause for Reflection | `a7f266b5-7258-4eaa-b447-66460ec38505` | `{2}{G}` | Prevent all combat damage this turn |
| Sundering Vitae | `132c8a62-00bc-4b89-b775-099d8909f200` | `{2}{G}` | Destroy target artifact or enchantment |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v100/families/01-convoke-spells/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 6 / 6 / 6 / 6 / 6.

Every member carries the **same** six 2024-01-12 convoke rulings, so they are dispositioned once
here rather than per file:

1. *"If a creature you control has a mana ability with {T} in the cost, activating that ability
   while casting a spell with convoke will result in the creature being tapped before you pay the
   spell's costs."* — **NOT EXERCISED by this family.** The engine already enforces the rule
   (`payment/convoke.rs` requires an untapped creature at commit), and `issue_494_damage_mana.rs`
   holds a cast open across a mana-ability activation. None of these five cards adds a mana ability
   that interacts differently.
2. *"You can tap any untapped creature you control to convoke a spell, even one you haven't
   controlled continuously since the beginning of your most recent turn."* — **EXERCISED** by the
   representable proxy: `q100_convoke_canary_convokes_summoning_sick_creatures` marks every outlet
   `summoning_sick = true` and requires the cast to succeed and the creatures to tap. This registry
   has no control-since field, so the "haven't controlled continuously" wording itself is not
   directly assertable.
3. *"When calculating a spell's total cost … Convoke applies after the total cost is calculated.
   Convoke doesn't change a spell's mana cost or mana value."* — **EXERCISED** in part:
   `q100_convoke_spells_keep_mana_value_after_convoking` reads the object **on the stack** and
   asserts its mana value is the printed five (CR 702.51c), and the shared cast path asserts the
   exact coloured pool debit. The ordering half has nothing to observe on cards with no cost
   modifier.
4. *"Because convoke isn't an alternative cost, it can be used in conjunction with alternative
   costs."* — **N/A:** no family member prints an alternative cost.
5. *"Tapping an untapped creature that's attacking or blocking to convoke a spell won't cause that
   creature to stop attacking or blocking."* — **NOT EXERCISED by this family.** The shipped
   `stoke_the_flames` RON asserts it for the same engine path (`q98_any_target_damage_stoke_the_flames_convokes_a_blocker_in_combat`),
   and no member here introduces a new combat interaction.
6. *"Tapping a multicolored creature using convoke will pay for {1} or one mana of your choice of any
   of that creature's colors."* — **NOT EXERCISED:** the scenarios convoke monocoloured creatures.

## The stable typed shape

`CardFace::keywords: [Convoke]` plus exactly one payload entry. Convoke is a real `Keyword` variant
and the payment engine reads it from the face at `casting.rs`, so a creature face and a spell face
take the same path. It ships on Overwhelm, Appeal to Eirdu, Gather Courage, Pack's Favor, Stoke the
Flames, Collective Nightmare and Arboretum Elemental.

The family is **not** split by payload colour, because the shared entry is the keyword and the
payloads are independent typed entries — which is exactly what the band's "multi-clause composition"
describes.

## Payloads, each against a shipped analogue

| Payload | Typed destination | Shipped analogue |
|---|---|---|
| Draw two | `SpellEffectKind::Draw(2)` | Divination, Blood Divination, Meeting of Minds' own shape |
| Destroy target creature | `SpellEffectKind::Destroy(Chosen(Creature))` | Murder, Dreadbore's creature leg |
| Gain 8 life | `SpellEffectKind::GainLife(8)` | Spring of Eternal Peace, Sunspring Expedition (same amount) |
| Prevent all combat damage | `SpellEffectKind::PreventAllCombatDamageTurn` | Fog, Angelsong |
| Destroy artifact or enchantment | `SpellEffectKind::Destroy(Chosen(Artifact \| Enchantment))` | Naturalize (branch for branch) |

## Canaries

- **Simplest: Meeting of Minds.** One keyword plus the one-amount payload with no target, so the
  canary isolates "convoke pays generic, the payload resolves" with no targeting noise.
- **Hardest: Sundering Vitae.** A disjunctive target filter where neither branch is a creature, so a
  filter that silently collapsed to one branch would still pass a single-branch test.

Both were proven red before green by mutating the RON, observing the intended failure, and restoring:

| Mutation | Observed red |
|---|---|
| Meeting of Minds `Draw(count: 2) → 3` | `q100_convoke_canary_meeting_of_minds_convokes_and_draws_two` observed 10 cards where 9 were printed |
| Sundering Vitae disjunction `[Artifact, Enchantment] → [Artifact, Creature]` | `q100_convoke_hardest_sundering_vitae_accepts_either_disjunct` failed with "target must be a player, creature, planeswalker, or battle", so the enchantment leg is load-bearing |
| Sundering Vitae disjunction collapsed to one branch | the registry refused to load: "target filter any_of requires at least two alternatives" |

## Tests

`tricerules-core/tests/scenario/q100_batch_a.rs` — 11 actual-card scenarios.
`tricerules-cards/tests/q100_batch_a.rs` — 2 registry tests.

Scenario coverage: the canary's convoke-then-payload order, a summoning-sick outlet paying convoke,
every member's printed payload asserted from printed data, convoke cannot pay a coloured pip even
when the total unit count is sufficient (and a rejected cast consumes no outlet), the stack object's
mana value survives convoking, Mob rejects both a player target and a loyalty-bearing planeswalker,
Meditation Puzzle gains exactly eight, Pause for Reflection prevents an undefended 3-damage attack
while leaving a noncombat Shock alone, both Sundering Vitae branches destroy (artifact and a plain
enchantment), Sundering Vitae rejects a creature, and a targeted member rejects an already-gone
target without charging the convoke cost.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- line 1 (the Convoke keyword) to `/faces/0/keywords`,
- line 2 (the payload) to `/faces/0/spell_effect/0`.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran **once for the whole queue-v100 batch** on the final bytes:

- Gate `verify-67ad8cf3-4d39-444a-aeca-78286cb0ca17`, **Status Pass, ExitCode 0**.
- Batch `queue-v100` consolidated: this family plus the other two queue-v100 families, 11 cards.
- Verification environment, `git diff --check`, CardData, the card-data dependency boundary, five
  package format checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,252 tests passed, 0 failed**, including all 28 `q100_*` tests by name.
- `scripts/check-card-evidence.ps1` also passed: 3679 direct-RON review maps and their executable
  test references.
- Review: round 1 returned changes required for all three families; round 2 (delta) returned
  **approved for reviewed semantics** for all three. Round 2's nits were evidence and wording only,
  so no third round was opened.

## Evidence and limitations

- Fingerprints come from the refresh at `card-data-b3ea4d41-7c06-4975-be77-8873089d1eab`.
- Focused logs retained under `build/verification-logs/campaign-q100-focused/`:
  `q100-scenario.log` (22 scenario tests, EXIT=0), `q100-registry.log` (6 registry tests, EXIT=0),
  `q100-clippy.log` (`cargo clippy --all-targets -- -D warnings`, EXIT=0) and
  `q100-card-evidence.log` (`check-card-evidence.ps1`, PASS 3679 direct-RON maps, EXIT=0).
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no face-down state, no replacement effect, no mana provenance
  concern beyond the convoke payment the engine already owns.
- **NOT EXERCISED by this family, but asserted elsewhere:** the blocker-tapped-in-combat and
  mana-ability-order rulings (items 1 and 5 above).
- The convoke-generic test deliberately supplies **four** units against Meeting of Minds' four
  symbols, so its rejection can only be the colour rule rather than insufficient mana. This was a
  round-1 review finding and is the defence against the recurring vacuous-test defect.
