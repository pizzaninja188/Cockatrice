# 03-etb-tapped-keyword — "This creature enters tapped." plus one printed keyword

- Queue: `build/campaign/queue-v95` (ignored; this tracked record is the delivery evidence).
- Cards: 3.
- Band: multi-clause composition (3–5).
- Status: **delivered** (queue-v95 batch A).

## Typed shape and analogue

One `StaticAbilityDef::EntersTapped { affected: Self_, condition: None, unless_cost: None }` plus one
`Keyword` rider.

`enters_tapped_creatures_batch.rs` already executes eight cards with exactly this replacement:
**Shambling Ghoul**, **Wolf Cove Villager**, **Rotting Legion**, **Scarwood Treefolk**,
**Unhallowed Phalanx**, **Forgotten Sentinel**, **Crooked Custodian** and **Rusted Sentinel**. That
batch asserts the shape by value (`affected: Self_`, `condition: None`, `unless_cost: None`), so this
family reuses its exact assertion rather than a weaker "an EntersTapped exists" check.

| Card | Oracle ID | Cost | Keyword | Body |
|---|---|---|---|---|
| Carrion Crow | `2f9de785-a80a-4356-a4b4-0e0243e8ea2d` | `{2}{B}` | Flying | 2/2 |
| Custodian of the Trove | `0d060d19-9c8b-4831-a9be-aa2c98b6858a` | `{3}` | Defender | 2/5 |
| Undersea Invader | `ff12dfee-7140-44bd-a62e-5f8ab98e93c6` | `{4}{U}{U}` | Flash | 5/6 |

## Exact Oracle text (pinned bulk)

- Carrion Crow — `Flying (This creature can't be blocked except by creatures with flying or reach.)` /
  `This creature enters tapped.`
- Custodian of the Trove — `Defender` / `This creature enters tapped.`
- Undersea Invader — `Flash (You may cast this spell any time you could cast an instant.)` /
  `This creature enters tapped.`

All three are Commander-legal, normal layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv`, unchecked in `CARDS.md` at admission (the refresh flips all three to `[x]`), and
absent from `blocked.tsv` and `queue-exclusions.txt`. See
`build/campaign/queue-v95/revalidation.tsv`.

Note the Oracle line order: the clause is **line 2** on all three, because each prints its keyword on
line 1. `undersea_invader` puts `Flash` there, not a static combat keyword.

## Pinned rulings

**None.** All three `rulings/*.jsonl` extracts are empty. The mechanics are fully covered by the CR
citations below.

## Rules evidence

CR 614.1d and 614.12 (an "enters tapped" ability is a replacement effect that modifies the proposed
battlefield-entry event; it is not a triggered ability and does not use the stack), CR 110.5 (tapped
status), CR 702.9a-b (flying), CR 702.3 (defender: this creature can't attack) and CR 702.8a-b
(flash: the spell may be cast any time an instant could be).

**`Undersea Invader` is the interesting one and the reason this family is worth taking.** Under CR
702.8a Flash is a static ability functioning from the zone you cast from that changes only *when*
the spell may be cast; CR 614.1d/614.12 make "This creature enters tapped" a replacement that
modifies the proposed battlefield-entry event of the permanent. The two are independent rule
domains, so neither implies nor cancels the other — and an implementation that dropped one while
keeping the other would pass a single-clause test and be wrong. The canary proves both: it ends the
controller's turn and casts the card **on the opponent's turn**, which a sorcery-speed-only card
could not do, and then asserts the permanent still entered tapped.

## Copy-from and differences

Copy `shambling_ghoul` for the replacement and `enters_tapped_creatures_batch.rs` for the assertions.
Differences: three different costs and bodies, one 2/5 with defender, one 5/6 with flash. The
presentation index is line 2 for all three, and `undersea_invader` must not present line 1 as a
combat keyword.

`Custodian of the Trove` is also the family's colorless member and the only artifact creature, which
makes it the control for "the replacement is source-only" — nothing about being an artifact changes
the entry event.

## Semantic evidence

- `scenario q95_batch_a::q95_enters_tapped_canary_simplest_carrion_crow_enters_tapped_with_flying`
- `scenario q95_batch_a::q95_enters_tapped_canary_hardest_undersea_invader_is_flash_castable_and_still_enters_tapped`
- `scenario q95_batch_a::q95_enters_tapped_cards_enter_tapped_and_keep_their_printed_characteristics`
- `scenario q95_batch_a::q95_enters_tapped_cards_untap_during_their_controllers_next_untap_step`
- `scenario q95_batch_a::q95_enters_tapped_cards_do_not_tap_other_permanents_or_the_opponent`
- `mechanic_registry::q95_batch_a::q95_enters_tapped_cards_map_the_unconditional_replacement_and_their_keyword`
- `mechanic_registry::q95_batch_a::q95_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Carrion Crow** — two mana symbols, one keyword, no ruling. Asserts it enters tapped,
  keeps flying, and keeps the printed 2/2.
- Hardest: **Undersea Invader** — flash plus the entry replacement. The canary ends the controller's
  turn, passes to the opponent, and casts the card there; it then asserts the permanent is on the
  battlefield, entered tapped, has flash, and keeps the printed 5/6.

## Stale-target and scope paths

The replacement is source-only, so the family's scope test
(`q95_enters_tapped_cards_do_not_tap_other_permanents_or_the_opponent`) plants an untapped
opponent-controlled creature, casts a second ordinary creature on the controller's own side, and
asserts both stay untapped. That is the real failure mode for an over-broad `affected:` —
`EntersTappedAffected` has a `Permanents` variant, and choosing it here would make every permanent
that enters afterwards arrive tapped, on both sides.

There is no target and no player choice in this family, so stale-target and private-information
paths are **N/A**: the replacement reads nothing and reveals nothing.

## Red/green

- Red: one retained red — with `brine_giant.ron` removed, two tests failed on `missing brine_giant`,
  proving the shared loop executes every card (`build/verification-logs/red-q95-registry.log`). A
  second red (the pre-refresh `missing fingerprint row for myr_enforcer`) was observed and fixed
  during authoring but not separately logged. Two further focused reds came from the tests
  themselves and were real defects, now fixed: the first flash canary granted mana before ending the
  turn (a pool empties at end of turn, CR 500.5) and so failed with `not enough mana in pool`; the
  first untap test broke out of its loop on the wrong condition.
- Green: `mechanic_registry` 6/6 and `scenario` 16/16, `cargo clippy --all-targets -- -D warnings`
  and `cargo fmt --all -- --check` both clean. Logs:
  `build/verification-logs/{red,green}-q95-*.log`.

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
