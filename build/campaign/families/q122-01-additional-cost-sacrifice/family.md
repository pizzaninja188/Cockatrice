# q122-01-additional-cost-sacrifice

Five cards whose shared typed entry is one mandatory `additional_costs: [SacrificePermanent]`
payment plus one shipped payload or keyword pair. The printed permanent kind is the card's
parameter and stays explicit: creature, artifact, or creature-or-enchantment.

## Cards

| Card | Oracle ID | Cost | Type | Sacrifice | Payload |
|---|---|---|---|---|---|
| Infernal Plunge | `0b67dff0-5bb7-44fe-a72b-d3b1a6c0ee72` | `{R}` | Sorcery | creature | add `{R}{R}{R}` |
| Demon of Catastrophes | `2e0b838d-c858-4aa5-999e-c4ef9d29571b` | `{2}{B}{B}` | Creature — Demon 6/6 | creature | flying, trample |
| Kuldotha Rebirth | `f3e28778-0149-4dbd-badb-ba5aeacacd76` | `{R}` | Sorcery | artifact | three 1/1 red Goblin tokens |
| Incendiary Sabotage | `28da6443-4acc-4f1c-a54f-9153286f18c4` | `{2}{R}{R}` | Instant | artifact | 3 damage to each creature |
| Final Flare | `34f9a03e-ca95-4d3e-9e63-7297b5513481` | `{2}{R}` | Instant | creature or enchantment | 5 damage to target creature |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v122/families/01-additional-cost-sacrifice/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Stable typed shape and analogues

One card-level `additional_costs` vector with exactly one `SacrificePermanent` filter, plus one
shipped resolution entry.

- Infernal Plunge: Launch Party / Artillerize for the mandatory creature sacrifice and Pyretic
  Ritual / Seething Song for the printed `AddMana` shape. The cost is paid before the spell
  resolves; the added mana is retained to end of step.
- Demon of Catastrophes: Launch Party for the mandatory creature sacrifice and Serra Angel /
  Canopy Baloth for the printed flying-trample keyword pair. This is the first creature with a
  card-level additional cost; `CardFace.additional_costs` is the same field and the payment path
  is shared with the shipped instants and sorceries, so no new typed contract is introduced.
- Kuldotha Rebirth: Artillerize / Improvised Club for the artifact-sacrifice filter and Hordeling
  Outburst for the three-token `CreateTokens(token: "goblin_r_1_1")` payload.
- Incendiary Sabotage: Kuldotha Rebirth for the artifact-sacrifice filter and Spontaneous
  Combustion for the untargeted `DamageAll(amount: 3)` sweep. The sacrificed artifact is already
  gone when the sweep is dealt.
- Final Flare: Artillerize / Improvised Club for the `any_of` disjunctive sacrifice filter and
  Flame Slash for the targeted five damage. The two branches are pure leaves: `kind: Creature`
  and `kind: AnyPermanent` with `permanent_types: [Enchantment]`.

No new typed contract. The family keeps each printed filter and payload explicit rather than
normalizing the three sacrifice kinds into one parameter.

## Rulings

Infernal Plunge (two pinned 2013-04-15 rulings):

| Ruling | Disposition |
|---|---|
| "You must sacrifice exactly one creature to cast this spell; you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures." | **EXERCISED** by the canary (exactly one fodder), the wrong-kind test, and the second-selection rejection. |
| "Players can only respond once this spell has been cast and all its costs have been paid." | **EXERCISED** by the canary: the fodder is in the graveyard while the sorcery is still on the stack. |

Demon of Catastrophes (two pinned 2018-07-13 rulings):

| Ruling | Disposition |
|---|---|
| "You must sacrifice exactly one creature to cast Demon of Catastrophes; you can't cast it without sacrificing a creature, and you can't sacrifice additional creatures." | **EXERCISED** by the hardest canary, the no-fodder rejection, and the second-selection rejection. |
| "Players can respond only after Demon of Catastrophes has been cast and all its costs have been paid." | **EXERCISED** by the same canary: the fodder left before the creature spell resolved. |

Final Flare (two pinned 2020-01-24 rulings):

| Ruling | Disposition |
|---|---|
| "Final Flare has no extra effect if you sacrifice an enchantment creature." | **EXERCISED** by `q122_sac_cost_enchantment_creature_branch_deals_exactly_five_and_survives_five`, which sacrifices `clammy_prowler` and requires exactly 5 damage to a surviving 6/6. |
| "You must sacrifice exactly one creature or enchantment to cast Final Flare; you can't cast it without sacrificing a permanent, and you can't sacrifice additional permanents." | **EXERCISED** by the no-sacrifice and artifact rejections, the noncreature-enchantment and creature-enchantment acceptances, and the second-selection rejection. |

Kuldotha Rebirth and Incendiary Sabotage have no pinned rulings.

## Canaries and tests

- Simplest canary: **Infernal Plunge** — one creature sacrificed as the cast cost, then exactly
  `{R}{R}{R}` added on resolution.
- Hardest canary: **Demon of Catastrophes** — the first creature with a card-level additional cost;
  the no-fodder cast is rejected and the resolved body is a 6/6 flying trample.
- Kuldotha Rebirth: artifact branch accepted, creature branch rejected, exactly three Goblin tokens.
- Incendiary Sabotage: artifact branch accepted, creature branch rejected, both players' surviving
  creatures marked for exactly 3.
- Final Flare: creature, enchantment-creature and noncreature-enchantment branches; no-sacrifice and
  artifact casts rejected; a second selection rejected; a stale sole target keeps the paid cost,
  leaves the stack and deals no damage (CR 608.2b).
- Infernal Plunge: the three red mana is retained through the current step and empties when the
  step ends (CR 500.5).

Tests: `tricerules-core/tests/scenario/q122_batch_a.rs` (family 01) and
`tricerules-cards/tests/q122_batch_a.rs` (identity, fingerprints, typed shape).

## Evidence

- Review maps: all five maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-923aadbd-379b-4721-a2c1-1b4cd2aea22e/`).
- Metadata: one refresh added exactly 12 fingerprint rows and 12 checklist flips across the batch;
  `update-card-data.ps1 -Mode Check` passed. The batch's shared refresh log is
  `build/verification-logs/card-data-1b47578c-7713-45b8-a024-b51297768719/`; the full Check log is
  `build/verification-logs/card-data-67e7e5d9-761d-4bc7-a1c3-3b9a85cd679e/`.
- Red/green logs and the batch gate are recorded after the family freeze under
  `build/campaign/queue-v122/evidence/`.

## MTG applicability

Commander-legal. CR 106.1a/106.4 (mana), 111.1/111.4 (tokens), 118.8 and 601.2f-h (additional
sacrifice costs), 120.2b/120.3e (damage), 500.5 (unused mana empties), 608.2b (illegal sole target
stops resolution), 701.21 (sacrifice), 702.9/702.19 (flying, trample) and 704.5g (lethal damage) are
exercised. No
engine, schema, relay or client surface changed.

## Review and gate

- Round 1 on bundle `836ec90fccf552033d2cf58de5b4e48a0e754e59a58053afdb5a85202f8cc031`:
  changes required. Blocking findings were evidence defects, not card-data semantics: the
  Final Flare map claimed the wrong-kind test covered Final Flare, the noncreature-enchantment
  branch and the reject/no-sacrifice paths were not exercised, duplicate-sacrifice rejection and
  EndOfStep mana expiry were unasserted, the stale-target test did not prove no damage, and
  several CR citations were wrong (500.5 for unused mana, 120.3e for creature damage, 111.1/111.4
  for tokens).
- Round 2 delta review on bundle `e9cea458cca9092b7afe1ad7f3b65883cbdede9509351a89725d64bdbfe7be8d`:
  changes required for two evidence-only defects found in the fixes. The Demon second-selection
  test passed for an illegal target rather than a second sacrifice, and the Final Flare map kept
  the round-1 stale fixture. Both were fixed; the map fixture was removed and the Demon cast now
  carries no target. The remaining findings were wording/citation nits. Under the two-round
  policy these evidence-only corrections were accepted without a third round; no card semantics
  or test expectation changed after the round-2 approval.
- Batch gate: **PASS exit 0** — `verify-0f665743-e4c5-47e8-9915-2a128072dfbb`, 13,031 tests
  passed / 0 failed / 1 ignored across 21 suites, including CardData, the dependency boundary,
  all package format checks, all-target Clippy and the full Rust suite. One consolidated queue-v122
  gate covers q122-01-additional-cost-sacrifice..q122-03-combat-self-pump.
- Product commit `aebb51c0a43b25a72dd6264d900411f538331907`; `origin/card-campaign` matched that
  SHA at push time.
- Manual/GUI acceptance: **N/A** for changed surfaces. No client, relay, networking or privacy
  code changed.
