# queue-v103 family 01 — modal one or both

Four modal instants whose shared typed entry is the printed "Choose one or both —" modal spell, each
mode a shipped single-effect payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-modal-one-or-both |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v103/` |
| Batch gate | **`verify-ba62bee3-2ada-4b4f-a250-dfcca5323fd9` PASS (exit 0)** on the frozen r3 tree, covering 01-modal-one-or-both, 02-any-color-rocks and 03-end-step-elementals (one consolidated gate for the batch, 10 cards) |
| Status | **verified: round-1 fixes applied, round-2 delta review approved (family 01: two accepted evidence-only nits applied after the delta freeze), batch gate exit 0** |

## Cards

| Card | Oracle ID | Cost | Type | Mode 1 | Mode 2 |
|---|---|---|---|---|---|
| Subtle Strike | `08122109-6287-4d78-9242-2da8a25022b0` | `{1}{B}` | Instant | Target creature gets -1/-1 | Put a +1/+1 counter on target creature |
| Winterflame | `8d3a0b81-1895-47a8-87a3-3e4093cbd951` | `{1}{U}{R}` | Instant | Tap target creature | 2 damage to target creature |
| Artful Takedown | `edc193bf-2987-4c7b-9cf3-69089ff13764` | `{2}{U}{B}` | Instant | Tap target creature | Target creature gets -2/-4 |
| Crush Contraband | `ecbc234d-e1d3-4bcc-81d4-fffc2c7ea16a` | `{3}{W}` | Instant | Exile target artifact | Exile target enchantment |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v103/families/01-modal-one-or-both/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 1 / 3 / 1 / 1.

1. **Winterflame 2014-09-20:** *"If you choose both modes, they can each target the same creature or
   they can target different creatures."* — **EXERCISED** by
   `q103_modal_one_or_both_canary_winterflame_taps_and_damages_one_creature`, which names the same
   3/3 in both groups and requires the tap and exactly 2 damage.
2. **Winterflame 2014-09-20:** *"You choose which mode you're using—or that you're using both
   modes—as you're casting the spell. Once this choice is made, it can't be changed later while the
   spell is on the stack."* — **EXERCISED** by
   `q103_modal_one_or_both_single_mode_is_legal_and_only_that_mode_resolves`: only the chosen damage
   mode lands.
3. **Winterflame 2014-09-20:** *"Winterflame won't affect any target that's illegal as it tries to
   resolve."* — **EXERCISED** by
   `q103_modal_one_or_both_winterflame_keeps_the_damage_mode_when_the_tap_target_leaves`, which casts
   Winterflame on two creatures, removes the tap-mode target, and requires the damage mode to still
   land 2 on its own target.
4. **Subtle Strike 2020-09-25:** *"If you choose both modes and one target becomes illegal before
   Subtle Strike resolves, the other target is affected as appropriate."* — **EXERCISED** by
   `q103_modal_one_or_both_subtle_strike_keeps_the_counter_when_the_pump_target_leaves`, which casts
   Subtle Strike on two creatures, removes the pump target, and requires the counter mode to still
   put a +1/+1 counter on the other.
5. **Crush Contraband 2018-10-05:** *"If you've chosen both modes and one of Crush Contraband's
   targets becomes an illegal target, the other is still exiled."* — **EXERCISED** by
   `q103_modal_one_or_both_stale_target_in_one_mode_leaves_the_other_mode_resolving`, which removes
   the enchantment, requires the artifact to land in exile, and requires the departed enchantment to
   stay in the graveyard rather than be exiled.
6. **Artful Takedown 2018-10-05:** *"Artful Takedown's two modes may each target the same creature,
   or they may target two different creatures."* — **EXERCISED** by
   `q103_modal_one_or_both_artful_takedown_taps_and_shrinks_the_same_creature`, which names one 5/5
   in both groups and requires a tapped 3/1.
7. **All four cards' frame comments** — **N/A:** presentation notes, no rules content.

## The stable typed shape

One `modal_spell: (min_modes: 1, max_modes: 2, modes: [..])` with exactly two modes, each owning one
legacy `effects` list and one mandatory single-target group, and no `cast_cost_groups` or
`additional_costs`. That is the Perfect Intimidation shape. The payloads differ per card; the registry
test pins each.

## Why this is a composition and not a keyword list

The four cards print no keywords and no other abilities: the entire card is the modal spell. Each
mode is a distinct shipped single-effect typed payload (symmetric pump, asymmetric pump, tap,
any-target damage, two type-filtered exiles), and the registry test asserts the exact filter and
magnitude per mode, so a future collapse into one payload would fail.

## Canaries

- **Simplest: Subtle Strike.** One mode pair where both modes hit one creature; the -1/-1 and the
  +1/+1 counter are observed on the effective characteristics (2/2, not 3/3 and not 1/1).
- **Simplest with one observable magnitude: Winterflame.** The canary uses a 3/3 so the exact damage
  amount is observable.
- **Hardest: Crush Contraband.** Two different permanent-type filters on two separate groups, plus
  the 2018-10-05 ruling that a fizzled mode does not stop the other.

## Intended red, then green

The family-01 scenarios were red first (`MissingCard` for the four cards, run on the unimplemented
tree), then green after the four RON files landed. After green, these mutations were applied one at a
time, observed failing for the intended reason, and restored:

| Mutation | Observed red |
|---|---|
| Winterflame: `DamageTarget` amount `2 → 3` (first attempt, before the canary was strengthened) | **No failure** — the 2/2 canary could not see the difference, so the canary was strengthened to a 3/3 with an explicit `damage == 2` assertion |
| Winterflame: `DamageTarget` amount `2 → 3` (after strengthening) | `2 damage is not lethal to a 3/3` |
| Crush Contraband: artifact `Exile → Destroy` | `the artifact mode still resolves (pinned 2018-10-05)` (Graveyard vs Exile) |
| Subtle Strike: `PumpTarget(-1,-1) → (0,0)` | `both printed modes are visible on the effective characteristics` (3/3 vs 2/2) |
| Engine: resolution `all(...)` → `any(...)` for the per-mode stale-target check | `the damage mode resolves against its still-legal target` (0 vs 2) |

## Tests

- `tricerules-core/tests/scenario/q103_batch_a.rs` — **10 actual-card scenarios**.
- `tricerules-cards/tests/q103_batch_a.rs` — **4 registry tests**.
- Focused run: `cargo test -p tricerules-core --test scenario q103_modal_one_or_both` (10 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q103_modal_one_or_both` (4 tests), both
  green.
- Family tests: **10 scenario + 4 registry**.

Scenario coverage: the Winterflame and Subtle Strike canaries, the `min/max` mode bounds and exact
per-mode group shape on all four, the single-mode path, the Winterflame, Subtle Strike and Crush
Contraband one-mode-stale paths, the Artful Takedown same-creature body, and the artifact mode's type
rejection of a creature.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- Subtle Strike line 1 → `/faces/0/modal_spell`, line 2 → `modes/0`, line 3 → `modes/1`;
- Winterflame, Artful Takedown and Crush Contraband the same three-line shape.

All four maps resolve every `typed_paths` entry; `check-card-evidence.ps1` reports the full-corpus
PASS.

## Evidence and limitations

- Fingerprints: four family rows added to `presentation/oracle_fingerprints.tsv`; the diff contains
  only the ten new rows for this batch and the checklist flips.
- No engine file was touched by the delivered change, so no blocker applies. The engine probe above
  was reverted, and `git diff` on `tricerules-core/src/` is empty.
- N/A: no token, no copy effect, no face-down state, no mana provenance, no cost choice.
- **NOT EXERCISED:** no scenario applies a continuous effect between cast and resolution; that is
  the engine's ordinary layer handling and belongs to the shared case files.
