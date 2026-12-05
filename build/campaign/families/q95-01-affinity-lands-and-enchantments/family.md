# 01-affinity-lands-and-enchantments — six affinity parameter values

- Queue: `build/campaign/queue-v95` (ignored; this tracked record is the delivery evidence).
- Cards: 6.
- Band: parameter family. Only six members were selected, because the remaining authorable
  affinity creatures either duplicate a counting class already covered here or need an untyped
  rider. Six is the mechanics-fitting size and the one shape stays intact rather than fragmenting
  into two-card remnants. (Later review showed three more are in fact authorable — Spire Golem,
  Angelic Observer, Sky-Blessed Samurai — which is a valid extension of this shape, not a defect.)
- Status: **delivered** (queue-v95 batch A).

## Typed shape and analogue

One `SpellCostModifier::BattlefieldCountGenericReduction { amount_per_match: 1, filter:
(controllers: Controller, matching: ..) }` on the face, and nothing else except a printed keyword
rider where the card has one. `aggregate` is omitted in the RON and defaults to `Count`, which the
registry test asserts explicitly.

| Shipped analogue | Counting class | Source |
|---|---|---|
| Somber Hoverguard | `permanent_types: [Artifact]` | `affinity_flying_batch.rs` (registry + scenario) |
| Qumulox | `permanent_types: [Artifact]` | `affinity_flying_batch.rs` (registry + scenario) |
| Utrom Monitor | `permanent_types: [Artifact]` | `affinity_flying_batch.rs` (registry + scenario) |
| Memory Guardian | `permanent_types: [Artifact]` | `issue_277_affinity_artifacts.rs` |
| Valkyrie Aerial Unit | `permanent_types: [Artifact]` | `issue_277_affinity_artifacts.rs` |
| Sapling Nursery | `required_subtypes: ["Forest"]` | `issue_218_battlefield_exile_cost.rs` |
| Scale of Chiss-Goria / Tooth of Chiss-Goria | `permanent_types: [Artifact]` | `q92_batch_a.rs` |

`Sapling Nursery` is the direct precedent for a **subtype** affinity, which is what Tangle / Oxidda
/ Razor Golem need. Every member's predicate is a *new parameter value* on an existing modifier,
never a new primitive.

| Card | Oracle ID | Cost | Affinity for | Keyword | Body |
|---|---|---|---|---|---|
| Myr Enforcer | `2d8e1054-654f-42e8-8c29-12c3cf13a3eb` | `{7}` | artifacts | — | 4/4 |
| Frogmite | `a927fd33-f183-48d9-b582-55d379d70e13` | `{4}` | artifacts | — | 2/2 |
| Tangle Golem | `733c6e30-3c0c-41f0-b1e9-4c2eb76f7b82` | `{7}` | Forests | — | 5/4 |
| Oxidda Golem | `9c51d843-d155-44ed-ab1f-dfa2ff848f53` | `{6}` | Mountains | Haste | 3/2 |
| Razor Golem | `c7b2188a-7571-48b8-ac66-ca741bf2e779` | `{6}` | Plains | Vigilance | 3/4 |
| Brine Giant | `4ecbaf6a-aa03-45c8-a09e-6c7fc598ab9e` | `{6}{U}` | enchantments | — | 5/6 |

## Exact Oracle text (pinned bulk)

- Myr Enforcer — `Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)`
- Frogmite — `Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)`
- Tangle Golem — `Affinity for Forests (This spell costs {1} less to cast for each Forest you control.)`
- Oxidda Golem — `Affinity for Mountains (...)` / `Haste`
- Razor Golem — `Affinity for Plains (...)` / `Vigilance`
- Brine Giant — `Affinity for enchantments (This spell costs {1} less to cast for each enchantment you control.)`

All six are Commander-legal, normal layout, single-face, uniquely named in both pins, identical on the
`prepare.py` identity tuple in both pins, present in `build/campaign/source/cards-validation.xml`,
absent from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md` at
admission (the refresh flips all six to `[x]`), and absent from `blocked.tsv` and
`queue-exclusions.txt`. See `build/campaign/queue-v95/revalidation.tsv`.

## Pinned rulings

Only **Brine Giant** has rulings (three, all 2020-01-24), and they are the family's rules spine:

1. *"The cost reduction ability reduces only the generic mana in Brine Giant's cost. The colored
   mana must still be paid."*
2. *"Once you announce that you're casting a spell, no player may take actions until the spell has
   been paid for. Notably, opponents can't try to change by how much Brine Giant's cost is
   reduced."*
3. *"To determine the total cost of a spell, start with the mana cost or alternative cost you're
   paying, add any cost increases, then apply any cost reductions ... The mana value of the spell
   remains unchanged, no matter what the total cost to cast it was."*

Ruling 1 is a scenario expectation: the blue pip survives
(`q95_affinity_canary_hardest_brine_giant_*`). The mana-value half of ruling 3 is also an
expectation — that canary reads the **stack spell's derived characteristics** after only 5 mana was
paid and asserts mana value **7**, so an implementation that folded the reduction into the spell's
mana value would report 5 and fail. Ruling 2 and the cost-increase-ordering half of ruling 3 are
**N/A**: this engine commits announcement and payment atomically so no player can act in between,
and no family member has a cost-increasing effect. The other five cards have no ruling extracts;
their `rulings/*.jsonl` files are empty.

## Rules evidence

CR 702.41a (affinity: a static cost-reduction ability that counts a permanent class its controller
controls), CR 601.2f (the reduction is applied while determining the spell's total cost on the
stack), CR 118.7 (a cost is never negative, so excess matches are wasted) and CR 202.3 (the
reduction never changes mana value). CR 702.10a-b (haste), CR 702.20 (vigilance) and CR 702.9a-b
(flying, for the analogue) are the printed riders.

## Copy-from and differences

Copy `somber_hoverguard` for the artifact pair and `sapling_nursery` for the subtype form.
Differences: six different printed costs and bodies, two keyword riders, three basic-land subtypes
and one enchantment type. Nothing else moves.

## Semantic evidence

- `scenario q95_batch_a::q95_affinity_canary_simplest_myr_enforcer_casts_for_printed_cost_with_no_artifacts`
- `scenario q95_batch_a::q95_affinity_canary_hardest_brine_giant_counts_only_its_own_enchantments_and_keeps_the_pip`
- `scenario q95_batch_a::q95_affinity_cards_count_only_their_own_class_you_control`
- `scenario q95_batch_a::q95_affinity_cards_ignore_opponents_permanents`
- `scenario q95_batch_a::q95_affinity_cards_floor_at_zero_and_never_require_negative_generic`
- `scenario q95_batch_a::q95_affinity_cards_leave_opponent_hidden_zones_and_life_untouched`
- `mechanic_registry::q95_batch_a::q95_affinity_cards_map_definitions_and_their_one_cost_modifier`
- `mechanic_registry::q95_batch_a::q95_affinity_cards_keep_every_colored_pip_above_the_reducible_generic`
- `mechanic_registry::q95_batch_a::q95_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Myr Enforcer** — one clause, no keyword, no ruling, and a colorless cost, so the whole
  reduction is observable in the generic pool alone. Asserts zero reduction with an empty
  battlefield, an exact 7-mana payment, and the printed 4/4.
- Hardest: **Brine Giant** — the only colored member, the only enchantment counter, and the only one
  with pinned rulings. Asserts that two controlled enchantments reduce by exactly 2, that three
  *opponent* enchantments reduce by nothing, that the `{U}` pip is still owed, and the printed 5/6.

## Red/green

- Red: one retained red — with `brine_giant.ron` temporarily removed, two tests failed on
  `missing brine_giant`, proving the shared loop really executes every card rather than passing
  vacuously (`build/verification-logs/red-q95-registry.log`). A second red (the pre-refresh
  `missing fingerprint row for myr_enforcer`, which is expected because fingerprints are generated
  from the pinned bulk rather than hand-written) was observed and fixed during authoring but not
  separately logged.
- Green: `mechanic_registry` 6/6 and `scenario` 16/16 (shared with the other two families), plus
  `cargo clippy --all-targets -- -D warnings` and `cargo fmt --all -- --check` both clean. Logs:
  `build/verification-logs/red-q95-registry.log`, `green-q95-registry.log`,
  `green-q95-scenario.log`, `clippy-q95.log`, `fmt-q95.log`.

## Notes

`Myr Enforcer` and `Frogmite` share one Oracle-text fingerprint
(`c04f9ed7…`) because their Oracle text is byte-identical; that is expected and the registry
resolves each by name.

## Review

Three independent read-only rounds for the batch (see
`build/campaign/queue-v95/review-rounds.md`). This family's verdicts: round 1 **CHANGES REQUIRED**
(2 blocking, both evidence defects on Brine Giant), round 2 **CHANGES REQUIRED**, round 3 not requested because
the remaining findings were evidence/CR/wording only.

Accepted corrections from review (no further round, per policy):

- Brine Giant's mana-value expectation was tautological (it read the printed cost back out of the
  RON). It now reads the **stack spell's** derived characteristics and asserts 7 while only 5 mana
  was paid; mutating the expectation to 5 fails, so it discriminates.
- `CR 500.4` → `CR 500.5` for the mana-pool rule; `CR 502.2` → `CR 502.3` for the untap action.
- The untap test now loops all three cards instead of only Undersea Invader, so every map's fixture
  reference is genuinely exercised.
- Family records reworded from "two retained reds" to one retained red plus one observed-but-unlogged
  red, which is what the evidence shows.
- `review-brief.md` now names both rounds' manifests; `selection.md`'s Spire Golem comparison and the
  "four Golems" claim were corrected.

Accepted nits left as-is: the `fmt-q95.log` is empty (clean `--check` output) and `clippy-q95.log`
records no command line; the final gate re-covers both. `fields[3]` in the fingerprint row is
unchecked because it duplicates the name already asserted at `fields[1]`. The r1 and r2 pre-fix bytes
are not snapshotted, so their manifests cannot be re-verified against disk; both digests are
preserved in `review-rounds.md`.
