# q165-02-counter-entry-creatures (3 cards)

## Selection

Queue-v165 family 2, three cards. The stable typed shape is a 0/0 creature face with one
`StaticAbilityDef::EntersWithCounters(counter: PlusOnePlusOne, ...)` replacement, plus its printed
riders: X counters with Regenerate(Source) (Krakilin), fixed two counters with Deathtouch and
`PutCounterSnapshot` on death (Spiteful Squad), or Sunburst's `Count(ManaColorsSpentToCast)`
(Suntouched Myr). Shipped analogues: Endless One's X counters, Hagra Constrictor/Star
Pupil/Dockworker Drone's fixed counters and death counter snapshot, Skyreach Manta/Pentad Prism's
sunburst counter count, and Carnassid's Regenerate(Source). No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v165/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 3eb49097-42f8-4388-907d-32a738749d8a | Krakilin | {X}{G}{G} | Creature — Beast | 0/0 | This creature enters with X +1/+1 counters on it. / {1}{G}: Regenerate this creature. |
| 41ee78ce-a5ef-4f88-b479-2eb6651123f7 | Spiteful Squad | {2}{W}{B} | Creature — Human Warlock | 0/0 | Deathtouch / This creature enters with two +1/+1 counters on it. / When this creature dies, put its counters on target creature you control. |
| 75d4f61a-8276-43ad-99e6-0d756a597e4b | Suntouched Myr | {3} | Artifact Creature — Myr | 0/0 | Sunburst |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v165/families/q165-02-counter-entry-creatures/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts: Krakilin
0, Spiteful Squad 3, Suntouched Myr 0 (3 total).

## Rulings and rules

Governing CR concepts: CR 107.3a-b (X), CR 122.1 (counters), CR 122.3 (annihilation of +1/+1 and
-1/-1 counters), CR 122.8 (same number of each pre-death counter kind), CR 603.6c/603.10a/700.4
(dies trigger with last-known information), CR 702.2b (deathtouch), CR 702.44a-b (sunburst),
CR 602.1/602.2 (activated ability), CR 701.19a-b (regeneration shield) and CR 704.5f (zero
toughness).

- **Krakilin**: no pinned ruling. **EXERCISED** by
  `q165_krakilin_enters_with_x_counters_and_regenerates_once` (X=3 enters with three +1/+1 counters
  and a 3/3 body; {1}{G} creates one shield; first Murder is replaced and taps it; second destroys
  it) and `q165_krakilin_x_zero_enters_as_a_zero_zero_and_dies` (X=0 has no counters and dies to
  state-based actions). Unfunded regeneration is rejected.
- **Spiteful Squad 2021-04-16 rulings**: the ability puts the same number of each counter kind on
  the target rather than moving them, and -1/-1 counters present at death are included and may kill
  the recipient. **EXERCISED** by
  `q165_canary_hardest_spiteful_squad_snapshots_every_counter_kind_on_death` (two +1/+1 counters
  enter; one -1/-1 from Ornery Kudu annihilates one pair; a modeled charge counter is copied to the
  target; opponent target rejected; recipient becomes 3/3) and
  `q165_spiteful_squad_includes_lethal_minus_counters_in_its_death_snapshot` (four -1/-1 from
  Blight Rot leave two after annihilation, kill the 0/0, and the trigger puts two -1/-1 on the 2/2
  recipient, killing it too). The Ozolith unusual second-recipient ruling is **N/A**: The Ozolith is
  not shipped.
- **Suntouched Myr**: no pinned ruling; Sunburst counts colors of mana spent to cast the spell.
  **EXERCISED** by `q165_suntouched_myr_counts_zero_one_and_three_colors` (0/1/3 colors produce
  0/1/3 counters; zero-color 0/0 dies) and
  `q165_canary_simplest_suntouched_myr_gets_one_counter_per_color_spent`.

## The stable typed shape

1. Krakilin: one `static_abilities[0]` (`static_01`, line 1) with `EntersWithCounters(counter:
   PlusOnePlusOne, amount: "X")`; one `activated_abilities[0]` (line 2) with `Mana("{1}{G}")` and
   `Regenerate(Source)`.
2. Spiteful Squad: `keywords: [Deathtouch]` (line 1); one static `EntersWithCounters(counter:
   PlusOnePlusOne, amount: 2)` (line 2); one `WhenSelfDies` trigger (line 3) with
   `PutCounterSnapshot(from: Source, subject: Chosen(Creature, controller You))`.
3. Suntouched Myr: one static `EntersWithCounters(counter: PlusOnePlusOne, amount:
   Count(ManaColorsSpentToCast))` mapped to the printed Sunburst line; the reminder text is not an
   ability.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Krakilin | Endless One X entry counters + Carnassid Regenerate(Source) | {X}{G}{G}; 0/0 Beast; {1}{G} regenerate |
| Spiteful Squad | Star Pupil/Dockworker Drone `PutCounterSnapshot` + Hagra Constrictor fixed entry counters | {2}{W}{B}; 0/0 Human Warlock; two entry counters; Deathtouch; target must be a creature you control |
| Suntouched Myr | Skyreach Manta/Pentad Prism sunburst count | {3}; 0/0 Artifact Creature Myr; no flying or charge counters |

## Canaries and tests

- Simplest canary: **Suntouched Myr** — cast at {3} with two colors, enters as a 2/2 with two
  +1/+1 counters.
- Hardest canary: **Spiteful Squad** — enters with two counters and deathtouch; a -1/-1 Kudu counter
  annihilates a pair; a charge counter is also copied on death; opponent target is rejected.
- Remaining card: **Krakilin** — X=3 and X=0 entries and the regenerate activation/replacement path.
- `scenario q165_batch_a::q165_canary_simplest_suntouched_myr_gets_one_counter_per_color_spent`
- `scenario q165_batch_a::q165_canary_hardest_spiteful_squad_snapshots_every_counter_kind_on_death`
- `scenario q165_batch_a::q165_spiteful_squad_includes_lethal_minus_counters_in_its_death_snapshot`
- `scenario q165_batch_a::q165_krakilin_enters_with_x_counters_and_regenerates_once`
- `scenario q165_batch_a::q165_krakilin_x_zero_enters_as_a_zero_zero_and_dies`
- `scenario q165_batch_a::q165_suntouched_myr_counts_zero_one_and_three_colors`
- `mechanic_registry::q165_batch_a::q165_counter_entry_creatures_match_printed_shape`
- `mechanic_registry::q165_batch_a::q165_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q165_batch_a::q165_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q165-red-simplest-canaries.log`) then green 3/3
  (`q165-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q165-red-hardest-canaries.log`) then green 3/3 (`q165-green-hardest-canaries.log`).
- Focused final-byte green: scenario **19/19** (`q165-green-scenario.log`), registry **5/5**
  (`q165-green-registry.log`).
- Metadata Refresh: ten nonempty-Oracle fingerprints plus Yargle's intentional no-row; eleven
  checklist flips (6,816 -> 6,827); no unrelated drift.
- Evidence preparation: 4,444 maps PASS; presentation audit `problems: 0`; formatting PASS for
  both packages; Clippy `-D warnings` PASS; `git diff --check` PASS.
- Independent round-1 review and batch gate: see Review and gate.

## Presentation, privacy, targets and choices

Krakilin maps line 1 to `EntersWithCounters` and line 2 to the regenerate ability. Spiteful Squad
maps lines 1-3 to Deathtouch, the entry-counter static and the dies trigger; the death trigger's
controller chooses a target creature they control and the opponent-target path is rejected.
Suntouched Myr maps its only printed line to the sunburst static. No hidden information, player
scope ambiguity or network surface changed beyond existing shared entry-counter and dies prompts.
Manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 107.3a-b, 122.1, 122.3, 122.8, 603.6c/603.10a, 700.4,
702.2b, 702.44a-b, 602.1/602.2, 701.19a-b and 704.5f. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q165-02-counter-entry-creatures`, SHA-256
`0eeb0ccef5630f04c63b9d7c3d2e6e89dacb5fe13e88c7f0414cd27026582ec5`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
(deferred): the Spiteful Squad map's `TargetController::You` reference could point to the leaf
`/subject/Chosen/controller`, the lethal -1/-1 test could also assert the exact two-counter
snapshot arithmetic, and the maps could mention the family shape registry test. No product
semantics, RON mechanics, maps or test expectations changed for this family after review.

Batch gate `verify-131e90b8-9433-4267-9ee9-603c2ad8e16b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q165-01-shrink-compositions`..`q165-03-static-only-creatures` (11 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,889 passed /
0 failed / 1 ignored across 21 suites** (the 13,865 baseline plus 24 new q165 tests: 19 scenario,
5 registry; the test-only conformance driver branch is included). No production proto, relay or
client change. Product commit `03052fa7ddb3603bd4810eefebda28103dd84d70`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
