# queue-v110 family 03 — defender activations

Three creatures whose shared typed entry is the printed Defender keyword, each with exactly one shipped
activated ability.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-defender-activations |
| Cards | 3 |
| Band | simple cohort (3–10) |
| Queue | `build/campaign/queue-v110/` |
| Batch | queue-v110, one consolidated gate covering families 01–03 (11 cards) |
| Status | **verified** — delta review (round 2) approved, batch gate exit 0, pushed on `card-campaign` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Activation |
|---|---|---|---|---|---|
| Shire Scarecrow | `4b9f6a6e-c168-4732-b454-2272d56636da` | `{2}` | Artifact Creature — Scarecrow | 0/3 | `{1}`: Add one mana of any color. Activate only once each turn |
| Suspicious Bookcase | `ca611c90-7753-43dd-af91-81694d004eeb` | `{2}` | Artifact Creature — Wall | 0/4 | `{3}, {T}`: Target creature can't be blocked this turn |
| Battle Rampart | `ec187304-4c05-44da-8ad5-7c56f6b05212` | `{2}{R}` | Creature — Wall | 1/3 | `{T}`: Target creature gains haste until end of turn |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v110/families/03-defender-activations/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 1 / 0**.

Suspicious Bookcase's single pinned 2018-07-13 ruling — "Activating Suspicious Bookcase's ability after a
creature has become blocked won't cause that creature to become unblocked" — is exercised by
`q110_defender_activations_suspicious_bookcase_does_not_unblock_a_declared_blocker`, which records a
legal block first and then activates the ability.

## The stable typed shape

`keywords: [Defender]` plus exactly one battlefield `activated_abilities` entry. The three activation
shapes are deliberately different:

- Shire Scarecrow: `costs: [Mana("{1}")]`, `effect: [ProduceMana(options: five colors)]`,
  `activation_limit: Some(PerTurn(max_activations: 1))` — Scarecrow Guide's shape.
- Suspicious Bookcase: `costs: [Mana("{3}"), Tap]`,
  `effect: [ApplyCombatRestriction(scope: Chosen((kind: Creature)), restriction: (cant_be_blocked: true))]`
  with a `min: 1, max: 1` target group — Manifold Key's second ability.
- Battle Rampart: `costs: [Tap]`,
  `effect: [GrantKeywords(subject: Chosen((kind: Creature)), keywords: [Haste])]` with a
  `min: 1, max: 1` target group — Akki Drillmaster's shape.

Defender stays a printed keyword (it is not authored as a static ability), and the tests assert that
separation.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Shire Scarecrow | Scarecrow Guide (once-per-turn any-color mana) + Alabaster Wall (Defender) | Artifact Creature body, 0/3 | `…print_defender_and_one_activation`, `…cannot_attack`, `…shire_scarecrow_produces_one_any_color_mana_once_per_turn`, `…shire_scarecrow_limit_resets_on_the_next_turn`, `…shapes_are_three_distinct_printed_abilities` |
| Suspicious Bookcase | Manifold Key (unblockable activation) + Defender walls | Artifact Creature body, 0/4 | `…print_defender_and_one_activation`, `…cannot_attack`, `…suspicious_bookcase_makes_a_target_unblockable` (positive control), `…suspicious_bookcase_does_not_unblock_a_declared_blocker`, `…targeted_abilities_reject_a_noncreature`, `…shapes_are_three_distinct_printed_abilities` |
| Battle Rampart | Akki Drillmaster (tap-only haste grant) + Defender walls | Red one/three Wall | `…print_defender_and_one_activation`, `…cannot_attack`, `…battle_rampart_grants_haste_until_end_of_turn`, `…targeted_abilities_reject_a_noncreature`, `…shapes_are_three_distinct_printed_abilities` |

Reused evidence: `q85`/`q95` own Defender-wall cohorts, and the three activation primitives are shipped.
This family adds the exact printed costs, the once-per-turn variant and its next-turn reset, and the
block-offer/ruling evidence.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. The Scarecrow's offered
color is exercised through the default option; selecting a specific non-default color is covered by the
shipped any-color-mana cohort rather than repeated here.

## Canaries and ordering

- Simplest: **Battle Rampart** — a tap-only targeted keyword grant.
- Hardest: **Suspicious Bookcase** — a mana-plus-tap restriction with the pinned post-block ruling.

## Intended red, then green

- **Red on the final frozen bytes** with all eleven RONs absent: see the family-01 evidence directory —
  **34 of 34** queue-v110 tests failed, **0 vacuous passes**.
- **Green on the same bytes:** `.../evidence/green-core-final2-bytes.log` (24 scenarios) and
  `.../green-registry-final2-bytes.log` (10 registry tests).

## Probes run

| Probe | Observed red |
|---|---|
| Suspicious Bookcase `keywords: [Defender] → []` | `…cannot_attack` and `…print_defender_and_one_activation` fail |

## Review

- Round 1 returned four changes required, all evidence defects: the Bookcase's block-offer assertion had
  no positive control; the Bookcase and Rampart registry tests did not assert the one-creature target
  group; and the Scarecrow's exact `PerTurn` limit variant was not asserted.
- All four were fixed: the block test now asserts a control pair is offered; both registry tests assert
  `(min, max) == (1, 1)` and a creature scope; and the Scarecrow asserts
  `Some(ActivationLimit::PerTurn { max_activations: 1 })` plus a next-turn reset.
- Round 2 (delta) **approved**. Remaining items were accepted evidence-only nits and were applied
  without another round: explicit mana-pool assertions on the rejected activation, funding two
  activations so the limit rejection is unambiguous, and removal of leftover dummy bindings.

## Tests

- `tricerules-core/tests/scenario/q110_batch_c.rs` — nine scenarios covering all three members.
- `tricerules-cards/tests/q110_batch_c.rs` — three registry tests, including the pinned fingerprint
  guard. Registered in `tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Shire Scarecrow | 1, 2 | `/faces/0/keywords`, `/faces/0/activated_abilities/0` |
| Suspicious Bookcase | 1, 2 | `/faces/0/keywords`, `/faces/0/activated_abilities/0` |
| Battle Rampart | 1, 2 | `/faces/0/keywords`, `/faces/0/activated_abilities/0` |

No `Fallback` and no fragment selector.

## Fingerprints

Added by the single queue-v110 refresh: 11 fingerprint rows and 11 checklist flips, no unrelated drift.

## Batch gate

Shared with families 01 and 02 in the one consolidated queue-v110 gate.
