# queue-v111 family 03 — reach riders

Three creatures whose entire printed keyword is exactly `Reach`, each with exactly one further
shipped typed entry.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-reach-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v111/` |
| Batch | queue-v111, one consolidated gate covering families 01–03 (9 cards) |
| Status | **verified** — round-1 (family 02) or round-2 delta approval, batch gate exit 0, pushed on `card-campaign` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Gloomwidow | `e5139376-cdb1-4f1e-b417-b956d6b713b9` | `{2}{G}` | Creature — Spider | 3/3 | This creature can block only creatures with flying |
| Haradrim Spearmaster | `4da49285-e577-487f-9997-ba49f2b5753e` | `{2}{R}` | Creature — Human Warrior | 2/3 | At the beginning of combat on your turn: another target creature you control gets +1/+0 until end of turn |
| Silicate Surveyor | `1b248ef5-ec57-481d-b47a-357d3867054f` | `{4}{R}` | Creature — Tholian Scout | 4/4 | ETB: exile the top card of your library; until the end of your next turn you may play it |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v111/families/03-reach-riders/source/`, joined
by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 1**.

Silicate Surveyor's pinned 2026-10-07 ruling: *"You pay all costs and follow all timing rules for
cards played this way. For example, if the exiled card is a land card, you may play it only during
your main phase while the stack is empty and only if you have an available land play remaining."*
— **EXERCISED for the play, main-phase, land-drop, controller, per-card-timing and duration clauses** by
`q111_reach_silicate_surveyor_exiles_the_top_card_with_a_play_permission`:

| Ruling clause | Assertion |
|---|---|
| "you may play that card" really plays it | a real `Cmd::PlayLand` from `ExileObjectId` with the permission's generation is accepted and the card enters the battlefield (not merely offered) |
| the offer names the exact card and zone | `zone_land_actions[0].object_id == top` and `source_zone == Exile`; `exile_play_permission_groups[0].object_ids == [top]` |
| "only during your main phase" | at `Upkeep` the offer is absent **and** the same `PlayLand` command is rejected, leaving the card in exile |
| "only if you have an available land play remaining" | with `lands_played_this_turn = 1` the offer is absent **and** the command is rejected |
| "follow all timing rules" is per-card, not a blanket sink | an exiled **instant** is offered by `zone_cast_actions` at `Upkeep` — this is the control that distinguishes per-card timing from a main-phase-only permission |
| the permission is the controller's | the opponent's `exile_play_permission_groups` is empty and their `PlayLand` is rejected |
| it lasts "until the end of your next turn" | `expires_at_cleanup_turn_instance == turn_instance + 2`; after advancing to `expiry + 1` the permission list is empty and the card is still in exile |

The stack-empty clause is engine-owned casting-timing logic shared with every zone cast, not a
Surveyor-specific contract and **not** separately asserted; the instant leg is the assertion that
the engine's per-card timing is what constrains the play.

## The stable typed shape

`CardFace.keywords: [Reach]` exactly, plus exactly one further typed entry. `Reach` alone is a
well-established shape (Canopy Spider, Giant Spider and Alaborn Musketeer are exact examples). The three riders ship on Belbe's
Percher (the flying-only block restriction), Riling Dawnbreaker (the beginning-of-combat pump of
another creature you control) and Alania's Pathmaker / Gundabad Opportunist (the exile-and-play
permission).

The three riders are three different typed shapes:

- **Gloomwidow** — one `static_abilities[0]` `SelfCombatRestriction` naming an excluded keyword set.
- **Haradrim Spearmaster** — one `triggered_abilities[0]` (`AtBeginningOfCombat`) pumping another
  creature you control.
- **Silicate Surveyor** — one `triggered_abilities[0]` (`WhenSelfEntersBattlefield`) with an
  `ExileTopWithPlayPermission` payload.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Gloomwidow | Belbe's Percher (flying-only blocker) + Canopy Spider (`Reach`) | Adds reach, which Belbe's does not have; reach is deliberately not sufficient for its own restriction | `…gloomwidow_blocks_only_flying_attackers` (flier offered and declared; ground and reach-only rejected) |
| Haradrim Spearmaster | Riling Dawnbreaker (beginning-of-combat pump) + Canopy Spider | 2/3 reach body, two mana cheaper (`{2}{R}` vs `{4}{W}`); same +1/+0 pump | `…haradrim_spearmaster_pumps_another_creature_at_the_beginning_of_combat` |
| Silicate Surveyor | Alania's Pathmaker (`ExileTopWithPlayPermission`) + Canopy Spider | Four-power 4/4 body; reach in addition to the same exile-and-play trigger | `…silicate_surveyor_exiles_the_top_card_with_a_play_permission` |

Reused evidence: `flying_blocks_only_flying_batch_cards_reject_ground_and_reach_only_attackers`
already proves that reach alone does not satisfy "creatures with flying";
`issue_128_phase_triggers` covers the beginning-of-combat pump primitive;
`issue_259_generated_creature_etbs` covers the play-permission publication, opponent scope and
expiry, and `issue_123_exile_play` covers the real play-from-exile command shape this family's
Silicate scenario now also drives. This family composes them
with `Reach` and asserts the coexistence.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

The Gloomwidow scenario covers three attacker shapes in one loop: a flier (blockable), a ground
creature (rejected) and a **reach-only** creature (also rejected). The last leg is load-bearing:
Gloomwidow itself has reach, so a definition that confused "can block creatures with flying" with
"is a creature with reach" would pass a naive two-leg test.

## Canaries and ordering

- Simplest: **Gloomwidow** — a static restriction plus a keyword; no trigger, no choice.
- Hardest: **Silicate Surveyor** — the only pinned ruling in this family, and the only member whose
  rider publishes a cross-turn permission that must be read from engine state, exercised by a real
  play, and then revalidated under a different step.

## Intended red, then green

- **Red on the final frozen bytes** with all nine queue-v111 RONs absent. The logs are batch-shared
  and live under `build/campaign/queue-v111/families/01-lifelink-riders/evidence/`:
  `red-core-all-nine-ron-absent.log` — **17 of 17** scenarios failed, exit **101**;
  `red-registry-all-nine-ron-absent.log` — **6 of 6** registry tests failed, exit **101**.
- **Green on the same bytes, regenerated after the final round-2 edits:**
  `green-core.log` (17 scenarios, exit **0**) and `green-registry.log` (6 registry tests, exit
  **0**) in the same directory. The nine RONs were restored byte-identically between the two runs
  (md5 compared) and the test sources were unchanged.

## Probes run

Each probe was applied, observed with a targeted Cargo run for the intended failure, then restored
byte-identically with md5 compared. Targeted invocations, not whole-batch re-runs, so the mutation
and the failing scenario are the retained record:

| Probe | Observed red |
|---|---|
| Gloomwidow `excluded_keywords: [Flying] → required_keywords: [Flying]` | `…gloomwidow_blocks_only_flying_attackers` failed |
| Haradrim Spearmaster pump `+1/+0 → +2/+0` | `…haradrim_spearmaster_pumps_another_creature_at_the_beginning_of_combat` failed |
| Silicate Surveyor rider `ExileTopWithPlayPermission → GainLife(3)` | `…silicate_surveyor_exiles_the_top_card_with_a_play_permission` failed |

## Tests

- `tricerules-core/tests/scenario/q111_batch_a.rs` — 17 actual-card scenarios across the batch.
- `tricerules-cards/tests/q111_batch_a.rs` — 6 registry tests.
- Registered in `tricerules-core/tests/scenario.rs` and
  `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Gloomwidow | 1, 2 | `/faces/0/keywords/0`, `/faces/0/static_abilities/0` |
| Haradrim Spearmaster | 1, 2 | `/faces/0/keywords/0`, `/faces/0/triggered_abilities/0` |
| Silicate Surveyor | 1, 2 | `/faces/0/keywords/0`, `/faces/0/triggered_abilities/0` |

No `Fallback` and no fragment selector. The fingerprint guard pins the normalized Oracle text.

## Fingerprints

Added by the same single refresh as the rest of the batch: **9 new fingerprint rows**, **9 checklist
flips**, no unrelated drift.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData -CardsXml
build/campaign/source/cards-validation.xml`) ran **once for the whole queue-v111 batch** on the
final reviewed bytes:

- Gate `verify-a32ff1d8-4816-489a-93de-f63b03b81895`, **Status Pass, ExitCode 0**.
- Batch `queue-v111` consolidated: this family plus the other two queue-v111 families, 9 cards.
- Verification environment, `git diff --check`, CardData, the card-data dependency boundary, five
  package format checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,759 tests passed, 0 failed**, including all 23 `q111_batch_a` test instances (17 scenario
  tests and 6 registry tests).
- `scripts/check-card-evidence.ps1` also passed: 3,827 direct-RON review maps and their executable
  test references.
- No engine, protobuf, relay or client file changed.
