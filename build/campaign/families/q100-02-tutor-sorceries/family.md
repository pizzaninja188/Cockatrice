# queue-v100 family 02 — Tutor sorceries

Three black sorceries whose shared typed entry is one unrestricted `SearchLibrary` into the
caster's hand, each with exactly one printed rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-tutor-sorceries |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v100/` |
| Status | **delivered** — reviewed, batch gate Pass (exit 0), committed |

## Cards

| Card | Oracle ID | Cost | Rider |
|---|---|---|---|
| Diabolic Tutor | `14589b6b-1814-46f9-a364-83cc15dacac2` | `{2}{B}{B}` | none |
| Razaketh's Rite | `0ab0be8e-d6be-411b-827f-584bb5d03766` | `{3}{B}{B}` | Cycling `{B}` |
| Diabolic Intent | `038519b9-bca8-4b27-b5ac-2409595469d0` | `{1}{B}` | Additional cost: sacrifice a creature |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v100/families/02-tutor-sorceries/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 0 / 0 / 5.

The five pinned rulings are all Diabolic Intent's (three distinct texts across five dated rows), and
every one is dispositioned in its RON header:

- 2004-10-04 *"You must choose a card if there are any in your library."* — **EXERCISED**: the
  `(min: 1, max: 1)` bounds require a selection whenever a card exists (CR 701.23d), the registry
  test pins those bounds, and the scenario asserts the chosen card lands in hand and the library
  shuffles (CR 701.24a).
- 2013-04-15 and 2022-10-14 *"You must sacrifice exactly one creature … cannot sacrifice additional
  creatures."* — **EXERCISED** by `q100_tutor_diabolic_intent_requires_exactly_one_sacrifice`, which
  rejects both a zero-selection and a two-selection payment and asserts the board is untouched.
- 2013-04-15 and 2022-10-14 *"Players can only respond once this spell has been cast and all its
  costs have been paid."* — **EXERCISED** by
  `q100_tutor_diabolic_intent_sacrifice_is_paid_before_the_spell_resolves`.

## The stable typed shape

`SearchLibrary(filter: None, destination: Hand, shuffle: true)` authored as a one-step spell
program, exactly as the shipped **Demonic Tutor** authors it. Mystical Tutor is the same one-step
program form with a *filtered top-of-library* destination and is a different card. The unrestricted
filter is this card's identity: any card in the library qualifies, including the top card.

CR 701.23d governs here rather than 701.23b: a search for a quantity must find that many, so it may
fail to find only when the library holds none — which is why the canary also asserts the shuffle and
the hand result rather than a "may decline" path.

The band is multi-clause 3–5: three cards, one shared search, three distinct riders (nothing,
cycling, a mandatory sacrifice).

## Riders, each against a shipped analogue

| Rider | Typed destination | Shipped analogue |
|---|---|---|
| none | — | Demonic Tutor |
| Cycling `{B}` | hand-zone `activated_abilities` with `Mana` + `DiscardSelf`, effect `Draw(1)` | Lurching Rotbeast, Jungle Weaver, Savai Triome |
| Sacrifice a creature | `additional_costs: [SacrificePermanent(Creature, You)]` | Blood Divination, Village Rites, Altar's Reap |

## Canaries

- **Simplest: Diabolic Tutor.** The shared search with no rider at all, so the canary isolates the
  search semantics with no interference.
- **Hardest: Razaketh's Rite.** The most expensive member plus a hand-zone activated ability at its
  own printed cost, so one card exercises two independent zones and two independent typed entries.

Both were proven red before green:

| Mutation | Observed red |
|---|---|
| Diabolic Tutor `SearchLibrary` destination `Hand → TopOfLibrary` | `q100_tutor_canary_diabolic_tutor_finds_any_card_and_shuffles` observed `Library` where `Hand` is printed |
| Razaketh's Rite cycling `Mana("{B}") → Mana("{1}")` | the registry test failed with `left: ["{1}"] right: ["{B}"]`, so the printed cycling cost is pinned exactly |

## Tests

`tricerules-core/tests/scenario/q100_batch_b.rs` — 5 actual-card scenarios.
`tricerules-cards/tests/q100_batch_b.rs` — 2 registry tests.

Scenario coverage: the canary's found-card-destination, no-reveal and single-shuffle claims (with
the chosen card seeded at the library **bottom** behind a different top card, so "took the top card"
cannot pass), every member finding the chosen card with its printed mana value, Diabolic Intent's
zero-and-two sacrifice rejections, the sacrifice landing before resolution, and Razaketh's Rite
cycling for its printed `{B}` and drawing exactly one.

The registry test additionally pins the structural hidden-information fields: `shuffle == true`,
`reveal == false`, `filter.is_none()`, the `(1, 1)` bounds, and the exact printed cycling cost
string.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- Diabolic Tutor: line 1 to `/faces/0/spell_program/body/steps/0`.
- Razaketh's Rite: line 1 to the search, line 2 to `/faces/0/activated_abilities/0`.
- Diabolic Intent: line 1 to `/faces/0/additional_costs/0`, line 2 to the search.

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
- N/A: no token, no copy effect, no face-down state, no replacement effect, no mana-provenance or
  combat-role concern.
- The search's private choice is answered through the shipped `SubmitResolutionChoice` surface; the
  scenarios assert the found card's zone and that no reveal event fires, which is the CR 701.23e
  claim.
