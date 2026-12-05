# queue-v99 family 01 — Threshold creatures

Four green creatures whose shared typed entry is the Threshold ability word — a live layer-7
`ConditionalSelfModifier` gated on the controller's graveyard reaching seven cards — each with one
independent typed rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-threshold-creatures |
| Cards | 4 |
| Band | multi-clause composition 3–5 |
| Queue | `build/campaign/queue-v99/` |
| Status | **delivered** — reviewed, batch gate Pass (exit 0), pushed |

## Cards

| Card | Oracle ID | Cost | Body | Rider |
|---|---|---|---|---|
| Nimble Mongoose | `1059f089-2693-4c89-92c5-39fe49beebb3` | `{G}` | 1/1 Mongoose | Shroud |
| Seton's Scout | `7b2a32ca-ef5b-40a5-acf7-aefac1d09e5b` | `{1}{G}` | 2/1 Centaur | Reach |
| Werebear | `96cf3320-c730-4618-8768-28a179f4d9c0` | `{1}{G}` | 1/1 Human Bear Druid | `{T}: Add {G}` |
| Nantuko Calmer | `d4409b15-b9f8-4bdb-9857-5cd70a0d3193` | `{2}{G}{G}` | 2/3 Insect Druid | `{G}, {T}, Sacrifice this creature: Destroy target enchantment` |

Threshold bonuses: +2/+2, +2/+2, +3/+3, +1/+1 respectively.

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v99/families/01-threshold-creatures/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 0 / 0 / 1 / 0.

The one pinned ruling, Werebear 2022-12-08: *"Because damage remains marked on a creature until the
damage is removed as the turn ends, nonlethal damage dealt to Werebear may become lethal if the
number of cards in your graveyard falls below seven."* **NOT EXERCISED.** The ruling is about damage
persistence under CR 704.5g; this family has no scenario that marks damage and then drops the
graveyard below seven. The threshold on/off transition itself is asserted by eight scenario tests (three in the q41
cohort, five here), but damage persistence is a separate engine behaviour this card does not introduce.

## The stable typed shape

`StaticAbilityDef::ConditionalSelfModifier` with
`GraveyardAggregate(owners: Controller, aggregate: CardCount, min: Some(7))` — the shipped threshold
primitive. Four cards already carry it (Anurid Barkripper, Krosan Beast, Springing Tiger, Metamorphic
Wurm) and the q41 scenario cohort asserts its on/off behaviour. Threshold itself is an ability word
with no rules meaning (CR 207.2c), so the ability word is presentation only and the typed entry is the
layer-7 modifier (CR 611.3a/613.4c).

## Riders, each against a shipped analogue

| Rider | Typed destination | Shipped analogue |
|---|---|---|
| Shroud | `Keyword::Shroud` | Troll Ascetic, Argothian Enchantress, Blurred Mongoose |
| Reach | `Keyword::Reach` | Giant Spider (keyword only) |
| `{T}: Add {G}` | `SpellEffectKind::ProduceMana` | Llanowar Visionary, Fyndhorn Elder, Fanatic of Rhonas |
| `{G}, {T}, Sac`, destroy enchantment | `AbilityCost::Mana + Tap + SacrificeSelf` with `SpellEffectKind::Destroy` | Druid Lyrist (identical three costs and effect) |

## Canaries

- **Simplest: Nimble Mongoose.** One keyword plus one static, and the single cheapest creature. It
  IS the canary for the threshold on/off transition.
- **Hardest: Werebear.** Three typed entries at the same time — a mana ability, the threshold static,
  and the interaction between tapping and the live bonus — and the card with the one pinned ruling.

Both were proven red before green:

| Mutation | Observed red |
|---|---|
| Mongoose `delta_power/delta_toughness: 2 → 5` | `q99_threshold_canary_nimble_mongoose_turns_on_at_seven_cards` observed 6/6 instead of 3/3 |
| Mongoose `min: Some(7) → Some(5)` | the same test observed 3/3 at six cards where 1/1 is printed |
| Collateral Damage (family 02 control) `additional_costs` removed | five family-02 scenarios failed, proving the cost is load-bearing |

## Tests

`tricerules-core/tests/scenario/q99_batch_a.rs` — 8 actual-card scenarios.
`tricerules-cards/tests/q99_batch_a.rs` — 2 registry tests (mapping and fingerprint); each loops
over all four cards, so coverage is per-family rather than per-card.

Scenario coverage: threshold on/off at exactly six and seven cards, controller-only counting,
shroud rejects a targeted Shock, reach is retained with the bonus applied, the mana ability produces
exactly one green and taps, the sacrifice-then-destroy order, a non-enchantment target rejection, and
the stale-target path (the sacrifice cost is not refunded when its only target is gone at
resolution, and the fizzled ability does not partially resolve onto a second enchantment).

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- the keyword line to `/faces/0/keywords/0` (or the activated ability line for Werebear),
- the Threshold line to `/faces/0/static_abilities/0`.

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
- Product commit `257b5754d`; product-bytes remote `257b5754d5e69f50a6b36ecb4f6e08f6fc465a51` on
  `origin/card-campaign`, verified by `git fetch` + `git rev-parse`.

## Evidence and limitations

- The family's scenario file is registered in `tricerules-core/tests/scenario.rs`; the registry file
  in `tricerules-cards/tests/suites/mechanic_registry.rs`.
- Fingerprints are pinned from the refresh at `card-data-a3134b84-1e50-4d01-b066-cd783f50ff2f`.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no face-down state, no replacement effect. The threshold is a
  characteristic modifier, so no mana-provenance or combat-role concern applies.
