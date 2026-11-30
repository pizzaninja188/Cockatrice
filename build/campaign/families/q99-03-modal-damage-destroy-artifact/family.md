# queue-v99 family 03 — Two-mode modal: damage plus destroy artifact

Four red spells whose shared typed shape is a `modal_spell` with exactly two modes and
`min_modes: max_modes: 1`. Mode 2 is always `Destroy` of a target artifact; mode 1 is a damage payload
whose amount and target filter are the family parameters.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-modal-damage-destroy-artifact |
| Cards | 4 |
| Band | multi-clause composition 3–5 |
| Queue | `build/campaign/queue-v99/` |
| Status | **delivered** — reviewed, batch gate Pass (exit 0), pushed |

## Cards

| Card | Oracle ID | Cost | Type | Mode 1 | Mode 2 |
|---|---|---|---|---:|---|
| Molten Blast | `5a680186-a84d-400f-9452-76f19bdfafa3` | `{2}{R}` | Instant | 2 damage to creature or planeswalker | destroy artifact |
| Fiery Intervention | `a8cd3a52-1056-4664-ae55-eb0ba3a43a15` | `{4}{R}` | Sorcery | 5 damage to creature | destroy artifact |
| Ready to Rumble | `04dd9395-847b-46f7-a669-9b0df89d01ff` | `{4}{R}` | Sorcery | 5 damage to creature or planeswalker | destroy artifact |
| Tangletrap | `75effdde-0427-4e5a-bd6d-c3118f301520` | `{1}{G}` | Instant | 5 damage to creature with flying | destroy artifact |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v99/families/03-modal-damage-destroy-artifact/source/`
and the pinned rulings under `.../rulings/`. Ruling counts: 0 / 0 / 0 / 0.

**Ejected member.** Crushing Vines (`aebe0ba5-70b2-406b-b53b-03b12a95c2c2`, `{2}{G}`) prints the
same mode 2 and a flying creature in mode 1, but its mode 1 is `Destroy`, not `DamageTarget`.
`Destroy` and `DamageTarget` differ on indestructible, regeneration, damage prevention and deathtouch,
so a family whose tests assert "mode 1 deals N damage" cannot honestly cover it. It was removed from
the family rather than coerced, per the "no partial card" rule and the "coherent remainder" rule.

## The stable typed shape

```
modal_spell: (
  min_modes: 1, max_modes: 1,
  modes: [
    (mode_01, damage payload with a per-card amount and target filter),
    (mode_02, Destroy(subject: Chosen(artifact))),
  ],
)
```

Both halves are shipped: Reckless Air Strike is a two-mode damage-or-destroy modal at the same
`min_modes: max_modes: 1`, Agate Assault and Abrade carry the same two-mode structure, and the
artifact destruction is Shatter's and Smash's `Destroy(subject: Chosen(AnyPermanent,
permanent_types: [Artifact]))`.

Each mode carries its own `targeting` group, which is what keeps the two modes disjoint when the
client offers targets.

## Riders, each against a shipped analogue

| Mode 1 filter | Typed destination | Shipped analogue |
|---|---|---|
| creature | `DamageTarget(target: (kind: Creature))` | Agate Assault and Abrade (mode 1 creature damage) |
| creature or planeswalker | `any_of: Some([Creature, AnyPermanent(Planeswalker)])` | Impractical Joke, Obliterating Bolt, Broadside Barrage |
| creature with flying | `(kind: Creature, required_keywords: [Flying])` | Reckless Air Strike, Aerial Predation, Broken Wings |

## Canaries

- **Simplest: Molten Blast.** Lowest cost, and both modes are exercised separately as the canary pair.
- **Hardest: Ready to Rumble.** Sorcery speed, the highest cost, and the union mode-1 filter whose
  planeswalker leg needs CR 120.3c handling (damage removes loyalty counters, not marked damage).

Red before green:

| Mutation | Observed red |
|---|---|
| Molten Blast mode 2 changed to `Destroy(Creature)` | the mode-2 canary and the shared mode-2 sweep both failed |
| Tangletrap mode 1 flying filter removed | `q99_modal_damage_tangletrap_mode_one_rejects_a_nonflyer` failed to reject a ground creature |

## Tests

`tricerules-core/tests/scenario/q99_batch_c.rs` — 11 actual-card scenarios.
`tricerules-cards/tests/q99_batch_c.rs` — 2 registry tests.

Scenario coverage: both modes of the canary, mode 2 on every member, mode 1 at every member's printed
amount, Fiery Intervention rejecting a planeswalker where Ready to Rumble accepts one (the union
difference is load-bearing, not cosmetic), Tangletrap rejecting a nonflyer, the hardest member running
both modes on one board, indestructible surviving every member's mode 2 (a loop over all four, not
just the canary), and both stale-target paths on every member: a mode 1 whose only target is gone
deals no damage and does not retarget onto another creature or flyer, and a mode 2 whose only
artifact target is gone destroys nothing else. The Tangletrap nonflyer test alone cannot distinguish `Flying` from another
required keyword; the flying filter is pinned by the sibling member loop that casts at a real flyer.

## Presentation

Each map spans the oracle lines 1–3 to `/faces/0/modal_spell`, with mode 1 at
`/faces/0/modal_spell/modes/0` and mode 2 at `/faces/0/modal_spell/modes/1`.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran **once for the whole queue-v99 batch** on the final bytes:

- Gate `verify-96829eaa-f4ba-499f-a835-cbe397dbc9c5`, **Status Pass, ExitCode 0**.
- Batch `queue-v99` consolidated: this family plus the other two queue-v99 families, 13 cards.
- Environment, `git diff --check`, CardData, the card-data dependency boundary, five package format
  checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,224 tests passed, 0 failed.**
- `scripts/check-card-evidence.ps1` also passed: 3668 direct-RON review maps and their executable
  test references.
- Product commit `be0fc60f0`; product-bytes remote `be0fc60f0d0895a11e8835f2c3042f5fe1f0a802` on
  `origin/card-campaign`, verified by `git fetch` + `git rev-parse`.

## Evidence and limitations

- Scenario file registered in `tricerules-core/tests/scenario.rs`; registry file in
  `tricerules-cards/tests/suites/mechanic_registry.rs`.
- The planeswalker text-change rule (CR 306.8, a planeswalker's printed type line omits "Legendary")
  is unrelated to these cards; the fixture sets explicit loyalty so the damage assertion reads a
  counter difference rather than a dead permanent.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy, no face-down state, no replacement effect, no combat-role dependency.
