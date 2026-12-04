# queue-v101 family 02 — affinity payloads

Four cards whose shared typed entry is one `SpellCostModifier::BattlefieldCountGenericReduction`
counting artifacts the caster controls, each with one independent payload that is **not** a keyword.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-affinity-payloads |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v101/` |
| Status | **verified and ready to push** |
| Batch gate | **`verify-7eb10110-31fe-4438-977a-aa648d6cbf27` PASS (exit 0)** on the r3 reviewed bytes |

## Cards

| Card | Oracle ID | Cost | Type | Payload |
|---|---|---|---|---|
| Furnace Hellkite | `647980b2-088c-43a4-bdc4-5865f03a4fc4` | `{5}{R}{R}` | Artifact Creature Dragon 5/5 | Flying + `{R}` self pump |
| Panther Robot | `89115ed5-95bf-4b81-b352-5481c3addbed` | `{10}` | Artifact Creature Cat Robot 8/8 | Reach, trample |
| Lens Flare | `e39bcfb8-cc45-42ab-a4b6-003f44d6b578` | `{4}{W}` | Instant | 5 to attacking or blocking creature |
| Thoughtcast | `cce9bbff-82dc-4b2f-addd-d6715588de20` | `{4}{U}` | Sorcery | Draw two |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v101/families/02-affinity-payloads/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. **Every member's pinned ruling list
is empty.** There is therefore no card-specific ruling to disposition; the governing rules are the
Comprehensive Rules citations in each RON header (CR 702.41a, 601.2f, 202.3, 702.9, 702.17, 702.19,
115.1a, 120.3, 121.1).

## The stable typed shape

One `BattlefieldCountGenericReduction { amount_per_match: 1, filter: (controllers: Controller,
matching: (kind: AnyPermanent, permanent_types: [Artifact])) }` on the face, with `aggregate` omitted
so the default `Count` applies. Frogmite, Somber Hoverguard, Qumulox, Myr Enforcer and the queue-v95
family ship exactly this modifier.

## Why this is not a fragment of queue-v95 / queue-v96

Both delivered affinity families carried **only keyword riders**: their members were affinity plus
flying, affinity plus trample, affinity plus cascade. Their typed shape was "the modifier plus a
keyword set", which is why they read as a parameter extension. This cohort is the complement — every
member adds a payload the keyword field cannot express:

- Furnace Hellkite prints a keyword **and** an activated ability, so it is more than the keyword form
  and it is the only member whose rider has a coloured cost;
- Panther Robot prints keywords only, and is included because it is the zero-pip extreme that proves
  the reduction can remove the entire printed cost down to nothing while CR 202.3 keeps its mana
  value at ten;
- Lens Flare and Thoughtcast print no keyword at all.

Because at least one member prints no keyword, the shared entry demonstrably cannot be a keyword, and
the registry test asserts that fact explicitly.

## Canaries

- **Simplest: Thoughtcast.** Shared entry plus one untargeted payload with one number.
- **Hardest: Furnace Hellkite.** A printed keyword plus an activated ability with a coloured cost,
  so a face shape that assumed "creature plus keywords" would fail.

## Intended red, then green

All twelve family-02 scenarios were run with the four RON files removed and failed with
`MissingCard`. Green followed on restore. Five mutations were then applied, each observed failing for
the intended reason, then restored:

| Mutation | Observed red |
|---|---|
| Thoughtcast: affinity counts `[Creature]` instead of `[Artifact]` | `two artifacts reduce the generic component by exactly two (CR 702.41a)` |
| Thoughtcast: `controllers: Controller → All` | `thoughtcast: only the controller's one artifact reduces the generic cost` |
| Lens Flare: delete `combat_role: AttackingOrBlocking` | `Lens Flare rejects a creature that is neither attacking nor blocking` |
| Thoughtcast: `Draw(2) → Draw(3)` | `Thoughtcast draws its printed two (CR 121.1)` |
| Furnace Hellkite: delete the activated pump | `activate the printed pump: Illegal("no such activated ability")` |

## Tests

- `tricerules-core/tests/scenario/q101_batch_b.rs` — 12 actual-card scenarios.
- `tricerules-cards/tests/q101_batch_b.rs` — 3 registry tests.

Scenario coverage: the Thoughtcast canary (two artifacts → two generic off, exact pool debit, draw
two), the Furnace Hellkite canary (reduced cast, printed body, flying, printed pump), every member's
full-cost cast and printed characteristics, per-artifact reduction counting only your own artifacts,
the two-artifact printed reduced total, printed mana value under CR 202.3, Lens Flare's combat-role
rejection and its acceptance of a declared attacker, the exact "opponent artifacts never reduce your
spell" negative, the non-active-player case, the rejected-cast-leaves-everything-alone case, and the
battlefield-stays/graveyard-stays-clean destination assertions.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- line 1 → `/faces/0/cost_modifiers/0` (the affinity modifier),
- the payload line → `/faces/0/keywords`, `/faces/0/spell_effect/0`, or
  `/faces/0/activated_abilities/0` as printed.

## Evidence and limitations

- Fingerprints: four rows added to `presentation/oracle_fingerprints.tsv`.
- `scripts/check-card-evidence.ps1` PASS with the family's four maps executable.
- `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no replacement effect, no mana provenance beyond the affinity count.
- **Known limit carried from the delivered affinity families:** the scenarios assert the counting
  class and the controller scope from the typed definition and from a cast, but they do not re-assert
  every other permanent type against the count. The delivered q95/q96 evidence already covers the
  modifier's general behaviour; this family's own contribution is the controller scope and the
  non-keyword payloads.
