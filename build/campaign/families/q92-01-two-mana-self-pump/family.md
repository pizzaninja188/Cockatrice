# 01-two-mana-self-pump — four "one printed mana activation: This creature gets +N/+M" bodies

- Queue: `build/campaign/queue-v92` (ignored; this tracked record is the delivery evidence).
- Cards: 4.
- Band: multi-clause composition (4).
- Status: **verified**. Independent read-only review round 1 CHANGES REQUIRED, round 2 delta review
  accepted with evidence-only findings; batch gate `verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567` **Status Pass, ExitCode 0** covering
  all three queue-v92 families (01-two-mana-self-pump..03-noncreature-prowess (11 cards)).
- Pinned bulk: SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Pinned rulings: SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Typed shape and analogue

Each card prints one static keyword or characteristic-defining line plus exactly one
"`{<printed mana>}: This creature gets +N/+M until end of turn.`" activated ability. Three of the
four activations are the generic-plus-colored `{1}<color>` shape; **Masked Blackguard** prints
`{2}{B}`, which is the card's deliberate trap. The activation is
the shipped `costs: [Mana("<printed symbol>")]` with
`effect: [PumpTarget(power: N, toughness: M, subject: Source)]` and no activation limit — the same
shape **Bellows Lizard**, **Anointed Chorister** and **Augmenting Automaton** ship. **Ghost
Warden** and **Wyluli Wolf** ship the `OracleLines([n])` presentation shape this family uses.
Kessig Wolf, Moorland Inquisitor, Titanium Golem and Unyielding Krumar are the neighbouring
*keyword-grant* analogues (`GrantKeywords(FirstStrike)`), not pump analogues, and no assertion in
this family depends on them.

| Card | Oracle ID | Card cost | Activation | Static line | Body |
|---|---|---|---|---|---|
| Ghostly Changeling | `4e779540-e667-457e-9071-4cbbd777d9a9` | `{2}{B}` | `{1}{B}` | Changeling | 2/2 |
| Masked Blackguard | `8ccd20c7-b7fc-4ab1-a98b-3bbcc2079339` | `{1}{B}` | `{2}{B}` | Flash | 2/1 |
| Minotaur Sureshot | `cbb6c481-bcf1-459d-a6fb-bb46cc521368` | `{2}{R}` | `{1}{R}` | Reach | 2/3 |
| Capashen Knight | `e295d207-128f-419a-866a-c9ac6248c199` | `{1}{W}` | `{1}{W}` | First strike | 1/1 |

The static lines cover three `Keyword` variants plus one CDA. **Changeling is a
characteristic-defining ability, not a keyword** (CR 702.73a): it is authored as
`characteristic_defining_abilities: [Changeling]`, exactly as **Skeletal Changeling** ships it, so
the registry test asserts `keywords.is_empty()` for Ghostly Changeling.

Masked Blackguard is the printed trap: its card cost is `{1}{B}` but its activation is `{2}{B}`.
Copying the card cost into `costs:` would have produced a silently cheaper ability. The registry
test therefore asserts a per-card activation string, and the scenario proves that a `{B}`-only pool
is refused while the exact one-black/two-colorless pool for `{2}{B}` is consumed to zero.

## Exact Oracle text (pinned bulk)

- Ghostly Changeling — `Changeling` / `{1}{B}: This creature gets +1/+1 until end of turn.`
- Masked Blackguard — `Flash` / `{2}{B}: This creature gets +1/+1 until end of turn.`
- Minotaur Sureshot — `Reach` / `{1}{R}: This creature gets +1/+0 until end of turn.`
- Capashen Knight — `First strike` / `{1}{W}: This creature gets +1/+0 until end of turn.`

All four are Commander-legal, normal layout, single-face, uniquely named in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry and review maps,
unchecked in `CARDS.md` at admission (the refresh then flips all four to `[x]`), and absent from
`blocked.tsv` and `queue-exclusions.txt`. See `build/campaign/queue-v92/revalidation.tsv`.

## Pinned rulings

**None of the four has a pinned ruling**, verified against
`build/campaign/families/01-two-mana-self-pump/rulings/` (all four `.jsonl` files are
empty). The behaviour is fully determined by the printed text and the Comprehensive Rules.

## Copy-from and differences

Copy `bellows_lizard` / `anointed_chorister` for the generic-plus-colored self pump, `ghost_warden`
for the presentation line shape, and `skeletal_changeling` for the Changeling CDA. Differences: four
distinct printed activation symbols (`{1}{B}`, `{2}{B}`, `{1}{R}`, `{1}{W}`) on four different
static lines, and two different pump values (`+1/+1` on the two black cards, `+1/+0` on the red and
white cards).

## Rules evidence

CR 602.1/602.2 (the activated ability, its printed cost and the payment step before the effect),
CR 611.2a and 613.4c (a layer-7c pump whose duration is "until end of turn"), CR 514.2 (the pump
ends during cleanup), CR 702.8a (flash), CR 702.7 (first strike), CR 702.17
(reach) and CR 702.73a (changeling is a characteristic-defining ability).

## Semantic evidence

- `scenario q92_batch_a::q92_two_mana_self_pump_canary_simplest_pumps_and_expires`
- `scenario q92_batch_a::q92_two_mana_self_pump_canary_hardest_changeling_cda_and_cost`
- `scenario q92_batch_a::q92_two_mana_self_pump_cards_pump_only_themselves_and_accumulate`
- `scenario q92_batch_a::q92_two_mana_self_pump_requires_the_printed_symbol`
- `mechanic_registry::q92_batch_a::q92_two_mana_self_pump_maps_definitions`
- `mechanic_registry::q92_batch_a::q92_ghostly_changeling_authors_changeling_as_a_cda`
- `mechanic_registry::q92_batch_a::q92_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Capashen Knight** — a first-strike body whose card cost and activation cost are the
  same printed string `{1}{W}` and whose pump is `+1/+0`. Reaching the exact pool, the asymmetric
  pump, the keyword surviving resolution and the cleanup expiry are all asserted.
- Hardest: **Ghostly Changeling** — changeling is a CDA rather than a keyword, and the `{1}{B}`
  activation is **not** the `{2}{B}` card cost. The canary asserts the printed `+1/+1` **and**
  that the battlefield permanent's derived `all_creature_types` flag is set (CR 702.73a at
  runtime, which the authored-definition check cannot cover); the registry test separates the CDA
  from `keywords`.

## Focused evidence

- Intended red: all eleven queue-v92 RONs held out under
  `build/campaign/queue-v92/held/`, run with
  `build/campaign/queue-v92/run-q92.sh "red-q92-scenario" test -p tricerules-core --test scenario q92_`.
  Result `FAILED. 0 passed; 11 failed` with `engine: MissingCard("ghostly_changeling")` and the
  matching `MissingCard` for each sibling — the test genuinely depends on the card data.
  Log: `build/verification-logs/20261128-091714-162-red-q92-scenario.log`.
- Focused green on the **final bytes** (all eleven cards restored): wrapper summary
  `PASS [green-q92-scenario] exit 0`; the log body contains `test result: ok. 11 passed; 0 failed`.
  Log: `build/verification-logs/20261128-135359-325-green-q92-scenario.log`.
- Focused registry green on the final bytes: `PASS [green-q92-registry] exit 0`.
  Log: `build/verification-logs/20261128-135740-746-green-q92-registry.log`.
- Clippy on the final bytes: `PASS [clippy-q92] exit 0` with the gate's own
  `--all-targets -- -D warnings` invocation, which is recorded in the runner's command line.
  Log: `build/verification-logs/20261128-135741-571-clippy-q92.log`.
- Non-vacuity: the fingerprint test was red before the metadata refresh
  (`missing fingerprint row for ghostly_changeling`), and the structural registry assertions were
  red on their own compile/assert failures before the RON shape settled. After review the
  activation-cost refusal path is probed on its own engine, so the `{2}{B}` vs `{1}{B}` confusion
  cannot pass silently.

## Batch gate

`build/verification-logs/verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567/summary.json` — **Status Pass, ExitCode 0**, Side Rust with
`-CardData`, one gate over the unchanged reviewed tree covering all three queue-v92 families
(11 cards). All 16 q92 test instances are observed passing in
`build/verification-logs/verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567/20261128-141318-843-Rust-tests.log`:

- `q92_two_mana_self_pump_maps_definitions`, `q92_ghostly_changeling_authors_changeling_as_a_cda`,
  `q92_two_mana_self_pump_canary_simplest_pumps_and_expires`,
  `q92_two_mana_self_pump_canary_hardest_changeling_cda_and_cost`,
  `q92_two_mana_self_pump_cards_pump_only_themselves_and_accumulate`,
  `q92_two_mana_self_pump_requires_the_printed_symbol`;
- `q92_tap_target_pump_maps_definitions`,
  `q92_tap_target_pump_canary_simplest_pumps_a_chosen_creature`,
  `q92_tap_target_pump_canary_hardest_affinity_and_off_axis_pump`,
  `q92_tap_target_pump_cards_need_an_untapped_source`;
- `q92_noncreature_prowess_maps_definitions`,
  `q92_noncreature_prowess_canary_simplest_triggers_on_a_noncreature_spell`,
  `q92_noncreature_prowess_canary_hardest_two_colors`,
  `q92_noncreature_prowess_cards_ignore_creature_spells`,
  `q92_sky_theater_strix_triggers_through_a_countered_spell`;
- `q92_batch_fingerprints_match_the_pinned_oracle_text`.

The gate also ran environment, diff check, CardData, the dependency boundary, five package format
checks and Clippy with `--all-targets -- -D warnings`, all exit 0.

## Review

Round 1 dispatched all three families concurrently against frozen manifest
`34cf3a885049d2f6e26d6dcf6f7905e8b64e1eff36af2696ac4e9bd374f1c010`; all three returned CHANGES
REQUIRED. Round 2 dispatched the same three against frozen manifest
`69d49c3d59fa5b8d5886605433bcbb7e04129c406372165a73d37620274a412c`; all three returned CHANGES
REQUIRED again, but **every round-2 finding was an evidence, wording or attribution defect — none
changed card semantics or test expectations**. Per the review policy those are accepted nits, fixed
directly with no third round. The corrected evidence pins the final bytes (scenario, registry and
Clippy logs at 13:53–13:57, all after the last source edit), and the review maps now carry the
`SpellCastFilter.card_type` symbol the shipped cast-trigger maps use.
