# 03-noncreature-prowess — three "Whenever you cast a noncreature spell" self pumps

- Queue: `build/campaign/queue-v92` (ignored; this tracked record is the delivery evidence).
- Cards: 3.
- Band: multi-clause composition (3).
- Status: **verified**. Independent read-only review round 1 CHANGES REQUIRED, round 2 delta review
  accepted with evidence-only findings; batch gate `verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567` **Status Pass, ExitCode 0** covering
  all three queue-v92 families (01-two-mana-self-pump..03-noncreature-prowess (11 cards)).
- Pinned bulk: SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Pinned rulings: SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Typed shape and analogue

Each card prints one static keyword line and exactly one
`Whenever you cast a noncreature spell, this creature gets +N/+M until end of turn.` triggered
ability. The trigger is **Crackling Cyclops**'s
`WheneverPlayerCastsSpell(filter: (card_type: Some(Noncreature)))` with the shipped self
`PumpTarget(subject: Source)`; **Monastery Swiftspear** carries the same trigger with the explicit
`caster: Controller`. The effect ends at cleanup exactly like Prowess (CR 702.108a for the
once-per-spell trigger shape, CR 514.2 for the expiry).

| Card | Oracle ID | Card cost | Static line | Trigger pump | Body |
|---|---|---|---|---|---|
| Frenzied Devils | `4c912e9a-21f9-4058-b28c-43f319e35d09` | `{4}{R}` | Haste | +2/+2 | 3/3 |
| Sky Theater Strix | `99e96711-90ea-4f6b-a92d-d8ddd06e8750` | `{1}{U}` | Flying | +1/+0 | 1/2 |
| Cunning Breezedancer | `ba997e44-fc80-4463-ad3f-6497be26df0f` | `{4}{W}{U}` | Flying | +2/+2 | 4/4 |

This cohort is deliberately **not** the Prowess keyword: none of the three prints "Prowess". What
it shares with Prowess is the noncreature-cast trigger and the until-cleanup pump, so the rules
section cites 702.108a only for the *trigger timing*, not for a keyword the cards do not have.

## Exact Oracle text (pinned bulk)

- Frenzied Devils — `Haste` / `Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.`
- Sky Theater Strix — `Flying` / `Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn.`
- Cunning Breezedancer — `Flying` / `Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.`

All three are Commander-legal, normal layout, single-face, uniquely named in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry and review maps,
unchecked in `CARDS.md` at admission (the refresh then flips all three to `[x]`), and absent from
`blocked.tsv` and `queue-exclusions.txt`. See `build/campaign/queue-v92/revalidation.tsv`.

## Pinned rulings

- **Sky Theater Strix** (2019-05-03): "Sky Theater Strix's last ability resolves before the spell
  that caused it to trigger. It resolves even if that spell is countered." This is the one
  behaviourally load-bearing ruling in the family and both halves are asserted directly:
  - `q92_noncreature_prowess_canary_simplest_triggers_on_a_noncreature_spell` asserts the ordering
    directly: after both players pass, the pump is already visible (`effective_power == 2`) **while
    the Bolt is still in `Zone::Stack`**, and the Bolt only reaches the graveyard after the full
    stack resolves. A trigger placed below the spell would fail that assertion;
  - `q92_sky_theater_strix_triggers_through_a_countered_spell` has P1 counter the spell and asserts
    the bolt and the counterspell both reach their owners' graveyards while the Strix still pumps.

  Source: `build/campaign/families/03-noncreature-prowess/rulings/99e96711-90ea-4f6b-a92d-d8ddd06e8750.jsonl`.

- **Frenzied Devils** and **Cunning Breezedancer** have no pinned ruling (both `.jsonl` files are
  empty).

## Copy-from and differences

Copy `crackling_cyclops` for the noncreature-cast trigger and self pump, `monastery_swiftspear` for
the explicit `caster: Controller` field, and `fire_drake` for the presentation line shape.
Differences: two distinct static keywords across the three cards (haste on Frenzied Devils, flying on
the other two), three different bodies, two different pump values (`+2/+2` and `+1/+0`), and the
largest CMC in the cohort at `{4}{W}{U}`.

## Rules evidence

CR 603.2 (triggered abilities trigger when their event occurs), CR 603.3 (a triggered ability is put
on the stack above the object that caused it and resolves first), CR 701.6/701.6a (to counter a
spell is to remove it from the stack; it does not resolve and none of its effects occur, and the
countered spell goes to its owner's graveyard), CR 611.2a and 613.4c (until-end-of-turn pump),
CR 514.2 (cleanup expiry), CR 702.10a-b (haste) and CR 702.9a-b (flying). CR 702.108a is cited only
for the once-per-noncreature-spell timing shape that this cohort shares with Prowess.

## Semantic evidence

- `scenario q92_batch_a::q92_noncreature_prowess_canary_simplest_triggers_on_a_noncreature_spell`
- `scenario q92_batch_a::q92_noncreature_prowess_canary_hardest_two_colors`
- `scenario q92_batch_a::q92_noncreature_prowess_cards_ignore_creature_spells`
- `scenario q92_batch_a::q92_sky_theater_strix_triggers_through_a_countered_spell`
- `mechanic_registry::q92_batch_a::q92_noncreature_prowess_maps_definitions`
- `mechanic_registry::q92_batch_a::q92_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Sky Theater Strix** — `{1}{U}`, flying, `+1/+0`. The canary casts Lightning Bolt,
  asserts two stack objects, has both players pass, then asserts the pump is already `2/2` while
  the Bolt is still in `Zone::Stack`, and that the Bolt only reaches the graveyard after the full
  stack resolves. It is paired with the countered-spell probe above.
- Hardest: **Cunning Breezedancer** — two colors (`{4}{W}{U}`), the largest body, and a `+2/+2`
  pump. Reaching the exact two-color pool and the symmetric pump are both asserted.

## Focused evidence

- Intended red: all eleven queue-v92 RONs held out under
  `build/campaign/queue-v92/held/`, run with
  `build/campaign/queue-v92/run-q92.sh "red-q92-scenario" test -p tricerules-core --test scenario q92_`.
  Result `FAILED. 0 passed; 11 failed` with `engine: MissingCard("cunning_breezedancer")`,
  `MissingCard("frenzied_devils")` and `MissingCard("sky_theater_strix")` among them.
  Log: `build/verification-logs/20261128-091714-162-red-q92-scenario.log`.
- Focused green on the **final bytes** (all eleven cards restored): wrapper summary
  `PASS [green-q92-scenario] exit 0`; log body `test result: ok. 11 passed; 0 failed`.
  Log: `build/verification-logs/20261128-135359-325-green-q92-scenario.log`.
- Focused registry green on the final bytes: `PASS [green-q92-registry] exit 0`.
  Log: `build/verification-logs/20261128-135740-746-green-q92-registry.log`.
- Clippy on the final bytes: `PASS [clippy-q92] exit 0`.
  Log: `build/verification-logs/20261128-135741-571-clippy-q92.log`.
- Non-vacuity, and the review findings that made these tests real:
  - The ordering half of the 2019-05-03 ruling was **unasserted** in the first draft: the test only
    counted two stack objects and then resolved everything, so a trigger below the spell would have
    passed. It now reads the pump while the Bolt is still on the stack.
  - The countered-spell probe could not distinguish "countered" from "resolved": a resolved Bolt
    also lands in its owner's graveyard, and a counterspell with a gone target is swept to its
    owner's graveyard by CR 608.2b. It now first asserts `players[1].life == 20`, so a Bolt that
    actually dealt 3 fails the test.
  - The review map claimed `PermanentTypeFilter::Noncreature`; that variant does not exist. The
    filter is `SpellCastFilter.card_type: Option<CardTypeFilter>` and the map now names
    `SpellCastFilter.card_type` at `.../trigger/WheneverPlayerCastsSpell/filter/card_type`, the
    convention `kiln_fiend.json`, `fire_urchin.json`, `mercurial_geists.json`,
    `festival_crasher.json` and `wee_dragonauts.json` use. (`negate.json` carries
    `CardTypeFilter::Noncreature` but at a *spell-filter* path, so it is not the precedent.)
  - The record cited CR 701.5 for countering; 701.5 is *Cast* and the correct rule is 701.6/701.6a.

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
