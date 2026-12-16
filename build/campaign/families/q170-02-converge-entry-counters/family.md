# q170-02-converge-entry-counters (4 cards)

## Selection

Queue-v170 family 2, four cards. The stable typed shape is one `StaticAbilityDef::
EntersWithCounters` replacement with `counter: PlusOnePlusOne`, `amount: Count(
ManaColorsSpentToCast)` and `affected: Self_`; the printed Converge line is an ability word
covering the whole replacement. Their other printed lines are shipped keyword fields: Reach and
Trample (Rancorous Archaic), none (Tajuru Stalwart), Flying (Skyrider Elf), Vigilance and Trample
(Woodland Wanderer). Shipped analogues: Suntouched Myr, Skyreach Manta and Pentad Prism's reviewed
`EntersWithCounters` with `CountExpression::ManaColorsSpentToCast`; shipped keyword cards. No new
typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v170/revalidation.tsv` (all `PASS`). All four were near-miss rows whose missing printed
line was the Converge entry counter replacement.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 6a68fcaf-b1e8-451d-8e1c-b47db55c83cc | Rancorous Archaic | {5} | Creature — Avatar | 2/2 | Reach, trample / Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it. |
| ac87cc33-4a71-471b-917d-6a92721ea0b9 | Tajuru Stalwart | {2}{G} | Creature — Elf Scout Ally | 0/1 | Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it. |
| c71f19be-aabc-44ef-a62b-57522b3a2c98 | Skyrider Elf | {X}{G}{U} | Creature — Elf Warrior Ally | 0/0 | Flying / Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it. |
| d5f3c711-edfa-4105-9844-e3f444942a03 | Woodland Wanderer | {3}{G} | Creature — Elemental | 2/2 | Vigilance, trample / Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v170/families/q170-02-converge-entry-counters/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43cb32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Rancorous Archaic 5, Tajuru Stalwart 5, Skyrider Elf 6, Woodland Wanderer 5.

## Rulings and rules

Governing CR concepts: CR 207.2c (ability word; Converge is not a keyword with rules meaning),
CR 106.1b (colorless mana is not a color), CR 105.2/202.2 (five colors), CR 601.2f-h (total cost
calculation and payment), CR 614.1c/614.12 (entry replacement), CR 122.1 (+1/+1 counters), CR
702.9a-b (Flying), CR 702.17 (Reach), CR 702.19 (Trample) and CR 702.20 (Vigilance). Pinned
rulings checked against the actual-card scenarios:

- "The maximum number of colors of mana you can spend to cast a spell is five. Colorless is not a
  color. Note that the cost of a spell with converge may limit how many colors of mana you can
  spend." **EXERCISED** by the converge loop: Rancorous Archaic pays five colorless for 0 colors
  (0 counters), five green for 1 color and WUBRG for 5 colors; Tajuru Stalwart pays green plus two
  colorless for 1 color and green/blue/white for 3 colors; Woodland Wanderer pays four green for
  1 color and green/white/blue/black for 4 colors; Skyrider Elf pays five colors for 5 counters.
- "If you cast a spell with converge without spending any mana to cast it ..., then the number of
  colors spent to cast it will be zero." **EXERCISED** by
  `q170_converge_cast_without_paying_mana_spends_zero_colors`: Maelstrom Colossus's Cascade casts
  Tajuru Stalwart for free, and it enters as a 0/1 with zero counters.
- "If a spell with a converge ability is copied, no mana was spent to cast the copy, so the number
  of colors of mana spent to cast the spell will be zero. The number of colors spent to cast the
  original spell is not copied." **N/A** for these cards: no shipped creature-spell copy action is
  used by these cards; copies have no cast receipt, and `ManaColorsSpentToCast` is a per-cast
  receipt consumed by the shared shipped Suntouched Myr/Skyreach Manta replacement contract.
- "Unless a spell or ability allows you to, you can't choose to pay more mana ... Likewise, if a
  spell or ability reduces the amount of mana it costs you to cast a spell ..., you can't ignore
  that cost reduction in order to spend more colors of mana." **PARTIAL**: exact printed total
  costs are consumed in every scenario (pool-zero assertions), so no extra payment is accepted;
  no shipped cost-changing card is needed for these cards, and the shared cast-cost path owns
  total-cost modification.
- "If there are any alternative or additional costs to cast a spell with a converge ability, the
  colors of mana spent to pay those costs will count." **N/A**: none of these four cards prints an
  alternative or additional cost; the shared `ManaColorsSpentToCast` path is the same one used by
  shipped cards with additional-cost colors.
- Skyrider Elf's specific 2015-08-25 ruling: "You can choose any value for X. The value chosen for
  X doesn't directly affect the number of +1/+1 counters ..., but it does let you pay more mana and
  thus spend more colors of mana to cast it." **EXERCISED** by the hardest canary: `X=0` with
  `{G}{U}` gives two counters and 2/2; `X=3` with WUBRG gives five counters and 5/5, with the
  pool-zero assertion proving the `{3}{G}{U}` total was actually charged.

## The stable typed shape

Each face has one `StaticAbilityDef::EntersWithCounters` with
`affected: EntersWithCountersAffected::Self_`, `counter: CounterKind::PlusOnePlusOne`,
`amount: Amount::Count(CountExpression::ManaColorsSpentToCast)` and `cast_cost_condition: None`.
Presentation line indices: Rancorous Archaic line 1 keywords (`Reach`, `Trample`) / line 2 entry;
Tajuru Stalwart line 1 entry; Skyrider Elf line 1 keywords (`Flying`) / line 2 entry; Woodland
Wanderer line 1 keywords (`Vigilance`, `Trample`) / line 2 entry. No card has spell effects,
triggered/activated abilities, targeting, protections or evasions.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Rancorous Archaic | Suntouched Myr `Count(ManaColorsSpentToCast)` + shipped Reach/Trample | Colorless Avatar 2/2 at `{5}`; prints Reach and trample |
| Tajuru Stalwart | Suntouched Myr `Count(ManaColorsSpentToCast)` | Green Elf Scout Ally 0/1 at `{2}{G}`; no keywords |
| Skyrider Elf | Suntouched Myr replacement + Skyreach Manta Flying | 0/0 Elf Warrior Ally at `{X}{G}{U}`; X does not set counters |
| Woodland Wanderer | Suntouched Myr replacement + shipped Vigilance/Trample | Green Elemental 2/2 at `{3}{G}`; prints Vigilance and trample |

## Canaries and tests

- Simplest canary: **Tajuru Stalwart** — casts for `{2}{G}`, gets one +1/+1 counter for three green
  mana (1/2) and three counters for white/blue/green (3/4).
- Hardest canary: **Skyrider Elf** — `X=0` with `{G}{U}` enters 2/2 with two counters and Flying;
  `X=3` with WUBRG enters 5/5 with five counters and Flying; exact total costs are consumed.
- Remaining cards: **Rancorous Archaic** (0/1/5 color counts, Reach/Trample) and **Woodland
  Wanderer** (1/4 color counts, Vigilance/Trample), plus shared cast-without-paying Cascade,
  non-cast zero-counter, 0/0 death and illegal-payment state-preservation paths.
- `scenario q170_batch_a::q170_canary_simplest_tajuru_stalwart_counts_colors_spent`
- `scenario q170_batch_a::q170_canary_hardest_skyrider_elf_x_and_five_colors`
- `scenario q170_batch_a::q170_converge_cards_count_colors_and_keep_bodies`
- `scenario q170_batch_a::q170_converge_noncast_entry_has_zero_counters`
- `scenario q170_batch_a::q170_converge_rejects_illegal_payment_preserving_state`
- `scenario q170_batch_a::q170_converge_cast_without_paying_mana_spends_zero_colors`
- `mechanic_registry::q170_batch_a::q170_converge_entry_counters_match_printed_shape`
- `mechanic_registry::q170_batch_a::q170_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q170_batch_a::q170_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Focused canary red (`../../queue-v170/evidence/q170-red-canaries.log`, exit 101): all six
  simplest/hardest canary tests failed with `MissingCard` before any q170 definition existed; the
  two q170-02 canaries failed with `MissingCard("tajuru_stalwart")` /
  `MissingCard("skyrider_elf")`. Focused canary green on the six definition bytes
  (`q170-green-canaries.log`): **6/6**.
- Final test-byte focused red (`../../queue-v170/evidence/q170-red-final-scenario.log`, exit 101):
  all twelve q170 definitions temporarily absent and restored byte-identically (SHA-256 checked);
  15 of 17 scenario tests failed with `MissingCard` or the dev-move registry lookup. The two
  passing tests are the illegal-payment/kicker rejection tests whose `is_err()` also accepts
  `MissingCard`. Final green: scenario **17/17** (`q170-green-scenario.log`) and registry **5/5**
  (`q170-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 22 exact focused tests, authoring lint with
  `-D warnings`, 12 direct-RON review maps with executable test references, and idempotent
  metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0; idempotent repeat inside
  `evidence-preparation.log`): 12 fingerprint rows and 12 checklist flips; no unrelated
  fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 12 maps (`map-evidence-subset.log`).

## Presentation, privacy, targets and choices

Rancorous Archaic maps line 1 to `keywords` (`Reach`, `Trample`) and line 2 to the entry
replacement; Tajuru Stalwart maps line 1 to the entry replacement; Skyrider Elf maps line 1 to
`keywords` (`Flying`) and line 2 to the entry replacement; Woodland Wanderer maps line 1 to
`keywords` (`Vigilance`, `Trample`) and line 2 to the entry replacement. The replacement has no
targets or choices and reads only the public cast mana-color receipt. No hidden information,
network or client surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 207.2c, 106.1b, 105.2/202.2, 601.2f-h, 614.1c/614.12,
122.1, 702.9a-b, 702.17, 702.19 and 702.20. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q170-02-converge-entry-counters`, SHA-256
`8cc3cb006c48502e78f4beb3e0dd2e4c889ca2a644ba66d50493f0ad80d42dc6`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
(deferred): the four family review maps omit the outer `Amount::Count` primitive reference that
the Suntouched Myr map includes, while their span coverage and typed paths remain valid (Skyreach
Manta likewise omits it), and the illegal-payment scenario covers Rancorous Archaic, Tajuru
Stalwart and Woodland Wanderer without a separate Skyrider Elf case because shared cast validation
and Skyrider's exact-pool X/colored-cast scenarios already cover the semantics. No semantic,
test-expectation or map-coverage rework; no delta review required.

Batch gate `verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q170-01-kicked-entry-counters`..`q170-03-cycle-discard-pump` (12 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **14,002 passed /
0 failed / 1 ignored across 21 suites** (13,980 baseline plus 22 new q170 tests: 17 scenario, 5
registry). Logs: `build/campaign/queue-v170/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c/summary.json`. Product
commit `45c5c4d1877f98cddebbab040d2d7d0c080e1960`; remote `origin/card-campaign` matched
`45c5c4d1877f98cddebbab040d2d7d0c080e1960` after the push. Manual/GUI acceptance is **N/A**: no
interactive, networking, privacy or physical-identity surface changed.
