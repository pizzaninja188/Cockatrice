# 01-unblockable-creatures — three printed "This creature can't be blocked" bodies

- Queue: `build/campaign/queue-v94` (ignored; this tracked record is the delivery evidence).
- Cards: 3.
- Band: multi-clause composition (3).
- Status: **in progress**.

## Typed shape and analogue

Each card prints the unconditional, source-only line
`This creature can't be blocked.` plus exactly one independent keyword line. The payload is
`StaticAbilityDef::SelfCombatRestriction(restriction: (cant_be_blocked: true))`, the shape of
**Covert Operative**, **Mist-Cloaked Herald**, **Latch Seeker**, **Metathran Soldier**, **Jhessian
Infiltrator**, **Phantom Ninja**, **Phantom Warrior**, **Plasma Elemental**, **Slither Blade**,
**Talas Warrior**, **Tidal Kraken** and **Triton Shorestalker** — all twelve already executed by
`cant_be_blocked_batch.rs` in both the registry and scenario suites.

| Card | Oracle ID | Cost | Printed keyword | Body |
|---|---|---|---|---|
| Storm Fleet Sprinter | `8d244f4a-1d62-4697-81c7-fbc4de874add` | `{1}{U}{R}` | Haste | 2/2 |
| Invisible Stalker | `1a137a67-4156-45c8-aae9-838f688e12bd` | `{1}{U}` | Hexproof | 1/1 |
| Azorius Knight-Arbiter | `9adc1435-3094-427d-88f8-91d55c5a924d` | `{3}{W}{U}` | Vigilance | 2/5 |

**Azorius Knight-Arbiter is the id-shape trap.** Its printed name contains a hyphen, so
`slugify("Azorius Knight-Arbiter")` is `azorius_knight-arbiter`, and the RON `id` keeps it. Only
`face_id` is canonicalized, to `azorius_knight_arbiter`. `portable_file_stem` only drops the nine reserved filename characters, and `-` is not one, so
the file is `azorius_knight-arbiter.ron` as well. The registry resolves decks by Oracle name through
`id_for_name`, so an id mismatch would surface as a missing card rather than a name error.

## Exact Oracle text (pinned bulk)

- Storm Fleet Sprinter — `Haste` / `This creature can't be blocked.`
- Invisible Stalker — `Hexproof (This creature can't be the target of spells or abilities your opponents control.)` / `This creature can't be blocked.`
- Azorius Knight-Arbiter — `Vigilance` / `This creature can't be blocked.`

All three are Commander-legal, normal layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple (mana cost, type line, power, toughness, Oracle text) in both pins,
present in `build/campaign/source/cards-validation.xml`, absent from the live registry, review maps
and `partial-cards.tsv`, unchecked in `CARDS.md` at admission (the refresh flips all three to `[x]`),
and absent from `blocked.tsv` and `queue-exclusions.txt`. See
`build/campaign/queue-v94/revalidation.tsv`.

## Pinned rulings

**None.** All three ruling extracts under
`build/campaign/queue-v94/families/01-unblockable-creatures/rulings/` are empty.

## Copy-from and differences

Copy `covert_operative` for the restriction and `mist-cloaked_herald` for the plainest body.
Differences: three different printed costs, three different bodies, one 2/5 with vigilance, and one
hyphenated printed name whose id keeps the hyphen.

## Rules evidence

CR 509.1b (a declaration of blockers is illegal when a blocking restriction is disobeyed) makes the
restriction a declaration-time legality check, not a named evasion keyword. CR 702.10a-b (haste),
CR 702.11a-b (hexproof) and CR 702.20 (vigilance) are the three printed riders. The restriction is
source-only: it is authored on the face, never on a target or a scope.

## Semantic evidence

- `scenario q94_batch_a::q94_unblockable_canary_simplest_storm_fleet_sprinter_cannot_be_blocked`
- `scenario q94_batch_a::q94_unblockable_canary_hardest_azorius_knight_arbiter_keeps_vigilance_and_is_unblockable`
- `scenario q94_batch_a::q94_unblockable_cards_are_unblockable_and_restrict_only_themselves`
- `scenario q94_batch_a::q94_unblockable_cards_keep_their_printed_keyword_lines`
- `mechanic_registry::q94_batch_a::q94_unblockable_creatures_map_definitions`
- `mechanic_registry::q94_batch_a::q94_unblockable_creatures_keep_their_printed_keywords`

## Canaries

- Simplest: **Storm Fleet Sprinter** — one keyword line, two mana symbols, no ruling. Its canary
  asserts the printed 2/2 body, that the restriction is published as the `Can't be blocked`
  annotation, that no legal blocker is offered, and that an attempted block is rejected.
- Hardest: **Azorius Knight-Arbiter** — the largest body (2/5), vigilance, and the hyphenated id. Its
  canary asserts the 2/5 body, the published annotation, a rejected block, and that vigilance leaves
  it untapped after declaring it as an attacker.
- The shared loop proves the restriction is source-only: a second ordinary attacker on the same side
  is still blockable in the same combat, and the ordinary block is accepted.

## Round-1 review findings (fixed)

Round 1 returned **CHANGES REQUIRED** with two blocking findings, both citation/evidence accuracy,
plus two accepted nits. No card semantics changed.

1. **Wrong CR number for hexproof.** `invisible_stalker.ron` and this record cited `702.18a`, which
   is Shroud (`MagicCompRules-20261106.txt` line 4118). Hexproof is **702.11a-b** (line 4018). Fixed
   in both files. The engine data was correct; only the citation was wrong.
2. **Presentation assertion did not pin the line index.** The registry test asserted only
   `OracleLines` had one line, while its comment wrongly claimed Invisible Stalker's restriction was
   on line 1. All three cards print the restriction on **line 2**; line 1 is the keyword line. The
   test now pins `AbilityPresentation::OracleLines(vec![2])` exactly, and additionally asserts empty
   `protections`, `evasions`, `spell_effect` and `targeting`.

Accepted nits recorded, not re-reviewed: the `azorius_knight-arbiter.ron` header wrongly said the
file stem drops the hyphen, and `selection.md` said the same thing self-contradictorily. Both now
state that only `face_id` is canonicalized.

## Accepted nits (round 2)

Round 2 returned **APPROVED** for this family with no blocking defects. Two deltas were confirmed
resolved (B1 hexproof citation, B2 pinned line-2 presentation) and the remaining findings were
evidence/wording class, recorded here rather than opening a third round:

- The round-1-era `review-brief.md` still said the scenario green was 12 tests; the r2 log is 13.
  Corrected.
- The family record's registry count said "3 of them family-01"; only two are family-01-exclusive
  and the fingerprint test is shared by all 11 cards. Corrected.
- The `q94_batch_a.rs` fingerprint comment was garbled about which field drops hyphens. Corrected.
- The family record's id paragraph said both `id` and `face_id` keep the hyphen; only `id` does.
  Corrected.
- `clippy-q94.log` is compiler output with no argv line, so its exact `--all-targets` scope is
  consistent-but-unproven from the log alone. The pending batch gate reruns lint.
- `red-q94-f1.log` predates the final scenario test bytes; `MissingCard("storm_fleet_sprinter")`
  remains causally valid because the held-out file is byte-identical to the shipped one.

**Round 2 verdict: APPROVED.** `manifest-r2.json` SHA-256
`7c999ab398356d49498f614292f55ded0fbba231d87d0767de038d8918c376f6` (67 entries, all verified).

## Focused evidence

- Intended red: `storm_fleet_sprinter.ron` held out under `build/campaign/queue-v94/held/`, run as
  `cargo test -p tricerules-core --test scenario q94_unblockable_canary_simplest`. Result
  `FAILED. 0 passed; 1 failed` with `engine: MissingCard("storm_fleet_sprinter")`. Log:
  `build/verification-logs/red-q94-f1.log`.
- Focused green (all three cards): the family-01 tests inside the green batch.
  Log: `build/verification-logs/green-q94-scenario.log`.
- Registry green on the final bytes (all 7 q94 registry tests; 2 are family-01-exclusive and the
  fingerprint test is shared by all 11 cards):
  `test result: ok. 7 passed; 0 failed`. Log: `build/verification-logs/green-q94-registry.log`.
- Clippy green (`--all-targets -- -D warnings`): exit 0. Log:
  `build/verification-logs/clippy-q94.log`.
- `update-card-data.ps1 -Mode Check` exit 0 (Direct-RON evidence, source metadata and presentation,
  checklist names). Log: `build/verification-logs/carddata-check-q94.log`.

## Metadata refresh

One batch-wide `scripts/update-card-data.ps1 -Mode Refresh`.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData`) ran once for the whole
batch on the final reviewed bytes: gate `verify-d2c1888c-d987-4dbc-bdff-7f3fa872a187`, **Status Pass,
ExitCode 0** (`build/verification-logs/verify-d2c1888c-d987-4dbc-bdff-7f3fa872a187/summary.json`).
It covers the verification environment, `git diff --check`, the CardData check against
`build/campaign/source/cards-validation.xml`, the card-data dependency boundary, Rust formatting for
all five packages, `cargo clippy --all-targets -- -D warnings`, and the full Rust test suite. All 20
queue-v94 test instances are observed passing with zero failures in
`20261129-021634-728-Rust-tests.log`.

This is batch queue-v94 batch A, covering 01-unblockable-creatures, 02-must-attack-creatures and
03-uncounterable-creatures (11 cards).

Delivered as commit `c025c8d66` and pushed to `origin/card-campaign`; the remote SHA was verified by
`git fetch` and `git rev-parse` as `c025c8d66cf723f9dfca402fe27e25d0d900c2fa`.
