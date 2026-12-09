# queue-v111 family 02 — deathtouch riders

Three creatures whose entire printed keyword is exactly `Deathtouch`, each with exactly one further
shipped typed entry.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-deathtouch-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v111/` |
| Batch | queue-v111, one consolidated gate covering families 01–03 (9 cards) |
| Status | **verified** — round-1 (family 02) or round-2 delta approval, batch gate exit 0, pushed on `card-campaign` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Rider |
|---|---|---|---|---|---|
| Moopsy | `89b9efc8-d1cd-4b2a-acf3-4f0dd1629167` | `{G}` | Creature — Beast | 1/1 | `{2}`: This creature gains reach until end of turn |
| Toxic Scorpion | `612ea70d-f4f2-4909-a025-218161ae1059` | `{1}{G}` | Creature — Scorpion | 1/1 | ETB: another target creature you control gains deathtouch until end of turn |
| Venomous Hierophant | `e235d1ca-3099-46c1-8f33-798286292d71` | `{3}{B}` | Creature — Gorgon Cleric | 3/3 | ETB: mill three cards |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v111/families/02-deathtouch-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 0** — all
three were read from the pinned rulings file rather than assumed.

## The stable typed shape

`CardFace.keywords: [Deathtouch]` exactly, plus exactly one further typed entry. `Deathtouch` alone
is a well-established shape (Ankle Biter and Wasteland Scorpion are exact examples; Ambush Viper
prints it alongside Flash, so it is the keyword source in the Copy-from table, not an exact-shape
example). The three riders ship on Frog
Butler (the `{2}` source reach grant), Blooming Stinger (the ETB deathtouch grant to another creature
you control) and Necromancer's Assistant (the fixed `Mill(count: 3)` entry trigger).

The three riders are three different typed shapes:

- **Moopsy** — one `activated_abilities[0]` costing `Mana("{2}")` with a source-subject
  `GrantKeywords([Reach])`. Tap-free, so it works the turn it enters.
- **Toxic Scorpion** — one `triggered_abilities[0]` (`WhenSelfEntersBattlefield`) granting
  `Deathtouch` to `Chosen(creature, You, excluded: Source)`.
- **Venomous Hierophant** — one `triggered_abilities[0]` with a `Mill` payload, a different effect
  kind from both others.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Moopsy | Frog Butler (the `{2}` self reach activation) + Ambush Viper (`Deathtouch`) | Serves both keywords on one body; no tap cost | `…moopsy_activation_grants_reach_until_cleanup`, `…moopsy_rejects_the_activation_without_mana` |
| Toxic Scorpion | Blooming Stinger (ETB deathtouch grant to another creature) + Ambush Viper | The same `{1}{G}` cost as Blooming Stinger; a 1/1 body and the Scorpion type (Blooming Stinger is 2/2) | `…toxic_scorpion_grants_deathtouch_to_another_creature_until_cleanup` |
| Venomous Hierophant | Necromancer's Assistant (ETB mill three) + Ambush Viper | Three-power body, black cost | `…venomous_hierophant_mills_the_printed_three` |

Reused evidence: `issue_337_blooming_stinger_grants_deathtouch_to_another_creature_and_expires`
already covers the grant primitive, and `issue_351_frog_butler_gains_reach_and_expires` the
activation primitive; this family composes them with `Deathtouch` and adds the deathtouch-on-reach
coexistence assertion.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Moopsy** — one keyword plus one mana-only activation; its reach grant and its cleanup
  expiry are visible without combat.
- Hardest: **Venomous Hierophant** — the entry trigger resolves a library-moving effect whose count
  must be read from library positions rather than from the engine's own report, and the fourth card
  must stay.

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
byte-identically with md5 compared. Rows name the scenario that failed; the keyword/count mutations
also fail `q111_deathtouch_riders_carry_their_printed_rider_shapes`, which asserts the same shapes.

| Probe | Observed red |
|---|---|
| Moopsy grant keyword `Reach → Flying` | `…moopsy_activation_grants_reach_until_cleanup` and `…deathtouch_riders_carry_their_printed_rider_shapes` failed |
| Toxic Scorpion grant keyword `Deathtouch → Lifelink` | `…toxic_scorpion_grants_deathtouch_to_another_creature_until_cleanup` and `…deathtouch_riders_carry_their_printed_rider_shapes` failed |
| Venomous Hierophant `Mill(count: 3) → Mill(count: 2)` | `…venomous_hierophant_mills_the_printed_three` and `…deathtouch_riders_carry_their_printed_rider_shapes` failed |

## Tests

- `tricerules-core/tests/scenario/q111_batch_a.rs` — 17 actual-card scenarios across the batch.
- `tricerules-cards/tests/q111_batch_a.rs` — 6 registry tests.
- Registered in `tricerules-core/tests/scenario.rs` and
  `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Moopsy | 1, 2 | `/faces/0/keywords/0`, `/faces/0/activated_abilities/0` |
| Toxic Scorpion | 1, 2 | `/faces/0/keywords/0`, `/faces/0/triggered_abilities/0` |
| Venomous Hierophant | 1, 2 | `/faces/0/keywords/0`, `/faces/0/triggered_abilities/0` |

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
