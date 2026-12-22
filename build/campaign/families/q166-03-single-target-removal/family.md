# q166-03-single-target-removal (4 cards)

## Selection

Queue-v166 family 3, four cards. The stable typed shape is one-target instant removal or shrink
spells, each with one typed effect: mana-value-gated exile (Despark), creature-or-planeswalker
mana-value-gated destruction (Eliminate), a base-P/T setter (Multiply by Zero), and a -1/-1
counter (Scar). Shipped analogues: Kin-Tree Severance's `Exile` filter, Long Goodbye's
`Destroy` filter, Diminish's `SetBasePowerToughness` plus its 2026-08-21 ruling, and Blight Rot's
`PutCounters(MinusOneMinusOne)`. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v166/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| bd16434d-55ea-4c5a-a9ef-752971a4af16 | Despark | {W}{B} | Instant | | Exile target permanent with mana value 4 or greater. |
| cf307f81-488c-4df5-8b08-ba46e3e7f3d9 | Eliminate | {1}{B} | Instant | | Destroy target creature or planeswalker with mana value 3 or less. |
| d940611f-f84d-43fa-82d6-eecb4fb54164 | Multiply by Zero | {1}{B} | Instant | | Target creature has base power and toughness 0/0 until end of turn. |
| 4eafe158-abff-43e9-aeae-596430c5ce21 | Scar | {B/R} | Instant | | Put a -1/-1 counter on target creature. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v166/families/q166-03-single-target-removal/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Despark 1, Eliminate 2, Multiply by Zero 1, Scar 0 (4 total).

## Rulings and rules

Governing CR concepts: CR 115.1/601.2c (single target chosen at cast), CR 202.3 (mana value),
CR 701.13 (exile), CR 701.8 (destroy), CR 608.2b (stale target fizzles), CR 702.12b
(indestructible), CR 611.2a/514.2 (until end of turn) and 613.4b (base power/toughness), CR 613.4c (counters in
layer 7d), CR 704.5f (zero-toughness SBA), CR 107.4e (hybrid payment) and CR 122.1/122.3
(counters and annihilation).

- **Despark 2019-05-03**: a permanent with `{X}` in its mana cost treats X as 0.
  **EXERCISED** by
  `q166_despark_rejects_an_x_cost_permanent_and_fizzles_a_stale_target` with Endless One cast at
  X=4 rejected as a mana-value-0 target, plus a Shatter response leaving the target gone before
  Despark resolves. The printed mana-value-4 boundary and lower-value rejections are
  **EXERCISED** by `q166_despark_exiles_permanents_with_mana_value_four_or_greater`.
- **Eliminate 2020-06-23 (two records)**: a non-copy token has mana value 0; a creature or
  planeswalker with `{X}` in its mana cost treats X as 0. **EXERCISED** by
  `q166_eliminate_handles_tokens_x_costs_indestructible_and_illegal_targets` with a Dragon Fodder
  Goblin token destroyed, Endless One cast at X=4 destroyed, indestructible Darksteel Myr
  surviving, and an artifact/land/mana-value-4 creature rejected. Creature/planeswalker targets,
  destination, stale target and higher-mana-value rejection are **EXERCISED** by
  `q166_canary_hardest_eliminate_destroys_low_mana_creature_and_planeswalker` and
  `q166_eliminate_fizzles_a_stale_target`.
- **Multiply by Zero 2026-08-21**: it overrides other base-P/T setters and characteristic-defining
  P/T abilities, while +1/+1 counters and other effects still apply and can prevent death.
  **EXERCISED** by
  `q166_multiply_by_zero_sets_base_zero_zero_with_counters_and_expires` (Battlegrowth counter
  leaves 1/1, cleanup restores 3/3) and
  `q166_multiply_by_zero_kills_at_zero_overrides_cda_and_fizzles_stale_target` (plain 2/2 dies,
  Diminish overwritten, Psychosis Crawler CDA overwritten, land rejected, stale target no-op).
- **Scar**: no pinned ruling. Either hybrid color, counter annihilation, accumulation, lethal
  0/0, land rejection and stale target are **EXERCISED** by
  `q166_canary_simplest_scar_puts_minus_one_minus_one_counter_with_hybrid_mana` and
  `q166_scar_uses_either_hybrid_color_and_annihilates_counters`.

## The stable typed shape

1. **Despark**: `spell_effect: [Exile(Chosen(AnyPermanent, min_mana_value: Some(4)))]`, one
   min/max 1 target group, `effect_indices: [0]`.
2. **Eliminate**: `spell_effect: [Destroy(Chosen(AnyPermanent, permanent_types: [Creature,
   Planeswalker], max_mana_value: Some(3)))]`, one min/max 1 target group.
3. **Multiply by Zero**: `spell_effect: [SetBasePowerToughness(target: Creature, power: Fixed(0),
   toughness: Fixed(0))]`, one min/max 1 target group.
4. **Scar**: `spell_effect: [PutCounters(counter: MinusOneMinusOne, count: Fixed(1),
   subject: Chosen(Creature))]`, one min/max 1 target group.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Despark | Kin-Tree Severance | `{W}{B}`, minimum mana value 4 |
| Eliminate | Long Goodbye | no `SpellCannotBeCountered` static; same `{1}{B}` creature/planeswalker max-3 destroy |
| Multiply by Zero | Diminish | `{1}{B}`, base 0/0 instead of 1/1 |
| Scar | Blight Rot | `{B/R}`, one -1/-1 counter on one creature instead of four |

## Canaries and tests

- Simplest canary: **Scar** — black half pays for one -1/-1 counter on a 2/2, producing a 1/1.
- Hardest canary: **Eliminate** — destroys a mana-value-2 creature and mana-value-3
  planeswalker, rejects a mana-value-4 creature.
- Remaining cards: **Despark**, **Multiply by Zero**, plus full illegal/stale/ruling coverage.
- `scenario q166_batch_a::q166_canary_simplest_scar_puts_minus_one_minus_one_counter_with_hybrid_mana`
- `scenario q166_batch_a::q166_canary_hardest_eliminate_destroys_low_mana_creature_and_planeswalker`
- `scenario q166_batch_a::q166_despark_exiles_permanents_with_mana_value_four_or_greater`
- `scenario q166_batch_a::q166_despark_rejects_an_x_cost_permanent_and_fizzles_a_stale_target`
- `scenario q166_batch_a::q166_eliminate_handles_tokens_x_costs_indestructible_and_illegal_targets`
- `scenario q166_batch_a::q166_eliminate_fizzles_a_stale_target`
- `scenario q166_batch_a::q166_multiply_by_zero_sets_base_zero_zero_with_counters_and_expires`
- `scenario q166_batch_a::q166_multiply_by_zero_kills_at_zero_overrides_cda_and_fizzles_stale_target`
- `scenario q166_batch_a::q166_scar_uses_either_hybrid_color_and_annihilates_counters`
- `mechanic_registry::q166_batch_a::q166_single_target_removal_match_printed_shape`
- `mechanic_registry::q166_batch_a::q166_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q166_batch_a::q166_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q166-red-simplest-canaries.log`) then green 3/3
  (`q166-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q166-red-hardest-canaries.log`) then green 3/3 (`q166-green-hardest-canaries.log`).
- Remaining six-card increment red log `q166-red-remaining.log`; final-byte dense scenario file
  green **23/23** (`q166-green-scenario.log`); registry **5/5**
  (`q166-green-registry.log`).
- Metadata Refresh (`metadata-refresh.log`; repeat inside `evidence-preparation.log`): 12
  fingerprint rows, one fragment row (Joiner Adept), 12 checklist flips (6,827 -> 6,839); no
  unrelated drift.
- Preparation (`evidence-preparation.log`): formatting, canonical IDs, conformance baseline,
  28 exact focused tests, authoring lint with `-D warnings`, and 4,456 review maps/references PASS.

## Presentation, privacy, targets and choices

Each card maps its one Oracle line to one `spell_effect` plus the explicit single-target group;
Despark and Eliminate encode their type/mana-value filters, Multiply by Zero maps to
`SetBasePowerToughness`, and Scar to `PutCounters`. All targets are public at cast; stale targets
fizzle on resolution. No hidden-information, network or client surface changed; manual/GUI
acceptance is **N/A**: only existing shared targeted-removal, base-P/T and counter prompts are
reused.

## MTG applicability

Commander-legal normal single-face cards. CR 115.1/601.2c, 202.3, 701.13, 701.8, 608.2b, 702.12b,
611.2d/613.4b, 613.4c, 704.5f, 107.4f and 122.1/122.3. No production engine, protobuf, relay or
client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q166-03-single-target-removal`, SHA-256
`984628c0d32daa98b24e83050493a52a3c163368e3c6daae1d1a02d2bc6478a3`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
fixed without an additional review round (citation/wording only, no card mechanics or tests
changed): Scar cites hybrid CR 107.4e and layer-7c CR 613.4c; Multiply by Zero cites until-end-of-turn
CR 611.2a/514.2 and CR 613.4b; Despark/Eliminate copy-difference wording corrected (Kin-Tree
Severance already targets any permanent; Long Goodbye already costs {1}{B}). Optional
non-blocking coverage suggestions (explicit mana-pool drain on Eliminate's success cast and an
underfunded/wrong-color rejection case) were accepted as non-blocking and not added.

Batch gate `verify-055af513-f263-4dcf-bc47-2e7093dc90ce` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q166-01-land-mana-permanents`..`q166-03-single-target-removal` (12 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,917 passed / 0 failed / 1 ignored across 21 suites** (the 13,889 baseline plus 28 new q166
tests: 23 scenario, 5 registry). No production engine, protobuf, relay or client change.
Product commits `fa5f61328` (card definitions/tests/metadata) and `f61ebf02b` (test-only removal
of the obsolete negative assertion in the existing Arena registry test, which had asserted that
the now-reviewed Magus of the Arena reuse witness was not admitted); remote `origin/card-campaign`
matched `f61ebf02b4a32f8d5cee4d06b952f0f29e65c753` after the push (the delivery-record commit
follows on the same branch). Manual/GUI acceptance is **N/A**: no interactive, networking,
privacy or physical-identity surface changed.
