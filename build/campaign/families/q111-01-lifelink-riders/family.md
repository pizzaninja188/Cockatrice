# queue-v111 family 01 — lifelink riders

Three creatures whose entire printed keyword is exactly `Lifelink`, each with exactly one further
shipped typed entry of a different shape.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-lifelink-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v111/` |
| Batch | queue-v111, one consolidated gate covering families 01–03 (9 cards) |
| Status | **verified** — round-1 (family 02) or round-2 delta approval, batch gate exit 0, pushed on `card-campaign` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Baleful Ammit | `1cfa9f7d-ef1f-4907-aeb1-15c0df33fccc` | `{2}{B}` | Creature — Crocodile Demon | 4/3 | ETB: one -1/-1 counter on target creature you control |
| Beloved Princess | `682cbf2a-2723-4590-ae52-7c5d8b2573cf` | `{W}` | Creature — Human Noble | 1/1 | Can't be blocked by creatures with power 3 or greater |
| Rhox Faithmender | `2abe9303-d498-4aad-b6b2-8b5064bd2ffd` | `{3}{W}` | Creature — Rhino Monk | 1/5 | If you would gain life, you gain twice that much instead |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v111/families/01-lifelink-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 1 / 3**.

Only Beloved Princess and Rhox Faithmender have card-specific rulings.

| Ruling | Disposition |
|---|---|
| Beloved Princess 2019-10-04: changing the blocking creature's power after a legal block does not unblock | **EXERCISED** by `q111_lifelink_beloved_princess_a_legal_block_survives_a_later_power_change` |
| Rhox Faithmender 2012-07-01: setting a life total higher than current causes life gain that is then doubled | **N/A** — no implemented card sets a player's life total |
| Rhox Faithmender 2012-07-01: two copies multiply gain by four, three by eight | **EXERCISED for the two-copy ×4 case** by `q111_lifelink_rhox_faithmender_two_copies_multiply_gain_by_four`. The three-copy ×8 clause is the same per-copy replacement applied once more and is **not exercised at all**: the scenario declares exactly two copies. |
| Rhox Faithmender 2012-07-01: in Two-Headed Giant only the controller is affected | **N/A** — the scenario engine models a two-player free-for-all, not shared team life |

## The stable typed shape

`CardFace.keywords: [Lifelink]` exactly, plus exactly one further typed entry. `Lifelink` alone is a
well-established shape (Child of Night and Ajani's Sunstriker are exact examples; Vampire Nighthawk
prints it alongside Flying and Deathtouch, so it is not). The three riders ship on Ornery Kudu (the
`PutCounters` payload), Amrou Kithkin (the power-threshold evasion) and Alhammarret's Archive
(`DoubleControllerLifeGain`). A definition that dropped the keyword or merged
a rider into it fails `q111_keyword_riders_map_definitions_and_one_independent_rider`, which asserts
the exact one-keyword face and the exact rider count.

The three riders are deliberately three different typed shapes, not three copies of one:

- **Baleful Ammit** — one `triggered_abilities[0]` (`WhenSelfEntersBattlefield`) with a
  `PutCounters(MinusOneMinusOne, 1)` payload and a single required target group.
- **Beloved Princess** — one `static_abilities[0]` `SelfCombatRestriction` naming a power floor.
- **Rhox Faithmender** — one `static_abilities[0]` `DoubleControllerLifeGain` replacement.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Distinguishing features | Distinguishing tests |
|---|---|---|---|
| Baleful Ammit | Ornery Kudu (`-1/-1` on a creature you control) + Child of Night (`Lifelink`) | 4/3 body; the counter is the whole rider | `…baleful_ammit_places_its_printed_counter_on_a_creature_you_control`, `…rejects_a_creature_you_do_not_control`, `…lifelink_gains_its_printed_damage` |
| Beloved Princess | Amrou Kithkin (`cant_be_blocked_by: power >= 3`) + Child of Night | 1/1 body; lifelink on an evasive one-drop | `…beloved_princess_blocks_only_below_the_printed_threshold`, `…a_legal_block_survives_a_later_power_change` |
| Rhox Faithmender | Alhammarret's Archive (`DoubleControllerLifeGain`) + Child of Night | The replacement is the only static; the keyword supplies the gain | `…rhox_faithmender_doubles_its_lifelink_gain`, `…two_copies_multiply_gain_by_four` |

Reused evidence: the shipped keyword and each rider primitive own their own coverage elsewhere. This
family adds the composition and the lifelink/replacement interaction.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Baleful Ammit** — its rider is an entry trigger and its lifelink is observable in a
  single unblocked attack.
- Hardest: **Rhox Faithmender** — the printed keyword and the printed replacement interact, and the
  two-copy case needs a simultaneous two-attacker combat.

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
byte-identically with md5 compared. The probe runs were targeted invocations, not re-runs of the
whole batch, so no separate probe log is retained; the mutation and the failing scenario are the
record.

| Probe | Observed red |
|---|---|
| Baleful Ammit `MinusOneMinusOne → PlusOnePlusOne` | `…places_its_printed_counter_on_a_creature_you_control` failed |
| Beloved Princess power floor `AtLeast(3) → AtLeast(4)` | `…blocks_only_below_the_printed_threshold` failed at the 3-power assertion |
| Rhox Faithmender `DoubleControllerLifeGain → EntersTapped` | both Rhox scenarios failed |

## Tests

- `tricerules-core/tests/scenario/q111_batch_a.rs` — 17 actual-card scenarios across the batch.
- `tricerules-cards/tests/q111_batch_a.rs` — 6 registry tests.
- Registered in `tricerules-core/tests/scenario.rs` and
  `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Baleful Ammit | 1, 2 | `/faces/0/keywords/0`, `/faces/0/triggered_abilities/0` |
| Beloved Princess | 1, 2 | `/faces/0/keywords/0`, `/faces/0/static_abilities/0` |
| Rhox Faithmender | 1, 2 | `/faces/0/keywords/0`, `/faces/0/static_abilities/0` |

No `Fallback` and no fragment selector. The fingerprint guard pins the normalized Oracle text.

## Fingerprints

All nine queue-v111 cards were added by one refresh
(`build/verification-logs/card-data-20b2ac20-1940-4a2c-972d-8230f81a283f/`): **9 new fingerprint
rows** and **9 checklist flips** in `CARDS.md`, with no unrelated drift.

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
