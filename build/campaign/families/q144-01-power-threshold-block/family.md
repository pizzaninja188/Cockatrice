# q144-01-power-threshold-block

Three red creatures whose shared typed shape is one source-only
`SelfCombatRestriction` whose `cant_block_creatures_matching` filter reads current derived power:
`(kind: Creature, power: Some(AtLeast(2)))`. Wanderlight Spirit ships the same
`cant_block_creatures_matching` list with a keyword filter; Fleet-Footed Monk and Amrou Kithkin
ship the same `ObjectFilter.power` comparison on the evasion side. No shipped card combines the
two leaves, but both are existing typed support in one struct.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Brassclaw Orcs | `c8ce324f-aa58-48f9-9f56-435e49dfff0a` | `{2}{R}` | Creature — Orc | 3/2 | This creature can't block creatures with power 2 or greater. |
| Ironclaw Buzzardiers | `9d546a53-5beb-40f5-b358-377810c8a75d` | `{2}{R}` | Creature — Orc Scout | 2/2 | This creature can't block creatures with power 2 or greater. / `{R}`: This creature gains flying until end of turn. |
| Ironclaw Orcs | `c645a616-0d7d-416c-b5f3-057b3a1666a0` | `{1}{R}` | Creature — Orc | 2/2 | This creature can't block creatures with power 2 or greater. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v144/families/q144-01-power-threshold-block/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.
Only Ironclaw Buzzardiers has a pinned ruling (2006-09-25): the check applies as blockers are
declared, so raising the blocked creature's power later does not unblock it.

## The stable typed shape

1. `static_abilities[0].definition == SelfCombatRestriction { restriction: CombatRestriction {
   cant_block_creatures_matching: [(kind: Creature, power: Some(AtLeast(2)))], .. } }`
   (CR 509.1b: a block declaration that disobeys a restriction is illegal; CR 613.1g/613.4: the
   comparison reads current derived power).
2. Ironclaw Buzzardiers also prints `{R}: This creature gains flying until end of turn.`, authored
   as the shipped activated `GrantKeywords(subject: Source, keywords: [Flying])` with the printed
   mana cost (CR 602.2, 611.2a, 702.9a-b). It has no tap cost.
3. The restriction is source-only: other creatures block and are blocked normally. The printed
   restriction is published as a rules annotation; the ability presentation is the exact Oracle
   line.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Brassclaw Orcs | Ironclaw Orcs | `{2}{R}` 3/2 body |
| Ironclaw Orcs | Fleet-Footed Monk's power filter with `cant_block_creatures_matching` | `{1}{R}` 2/2 body; prohibition instead of evasion |
| Ironclaw Buzzardiers | Ironclaw Orcs + Volcano Imp's self keyword grant | `{2}{R}` 2/2 Orc Scout; `{R}` flying grant |

## Canaries and tests

- Simplest canary: **Ironclaw Orcs** — a 2/2 attacker is not offered and is rejected as a block;
  a power-1 attacker remains blockable; an ordinary 2/2 blocker is still offered against the 2/2;
  after the power-1 block is declared, Giant Growth raises that attacker to 4/4 and the declared
  block remains (pinned 2006-09-25).
- Hardest canary: **Ironclaw Buzzardiers** — the `{R}` grant spends exactly one red mana, grants
  flying without tapping, and the source still refuses the power-2 attacker while accepting the
  power-1 attacker; a second engine proves the grant expires in cleanup.
- Tests: `tricerules-core/tests/scenario/q144_batch_a.rs`:
  - `q144_power_canary_simplest_ironclaw_orcs_blocks_only_below_two`
  - `q144_power_canary_hardest_ironclaw_buzzardiers_grants_flying_for_red`
  - `q144_power_cards_share_the_printed_restriction_and_bodies`
- Registry: `tricerules-cards/tests/q144_batch_a.rs` identity, fingerprint and
  `q144_power_cards_match_the_printed_restriction`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `ironclaw_orcs.ron` absent: `MissingCard("ironclaw_orcs")`, exit 101 —
  `build/campaign/queue-v144/evidence/q144-canary-red.log`.
- Final focused green: scenario **15/15** across the batch and registry **5/5**
  (`q144-scenario-green.log`, `q144-registry-green.log`; `q144-preflight-summary.log` records the
  exact PASS labels and exit codes). The red log's historical line numbers predate added canary
  assertions; its test names and `MissingCard` messages are the evidence.
- Preflight: formatting, focused Clippy on both test packages, direct-RON evidence check,
  metadata Check and `git diff --check` all exit 0
  (`q144-fmt.log`, `q144-clippy-core.log`, `q144-clippy-cards.log`, `metadata-check.log`,
  `q144-diff-check.log`).
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`build/verification-logs/card-data-3bd3bf5c-48ab-4e5d-aa45-66e48f856080/`).

## Review

Round 1 on frozen bundle `review-bundle-q144-01-power-threshold-block`
(`0985300b7212d90cd3a5b6f584f672cc0a706e7eb936c1c3af082a6cbbb648b7`): **CHANGES REQUIRED**.
Blocking findings, both evidence gaps rather than RON defects:
- the hardest canary did not re-check the restriction after the flying grant;
- the 2006-09-25 post-declaration half (pump after the block) was untested.

Both were closed before the delta freeze: the hardest canary now grants flying on the opponent's
turn and asserts the power-1 block is offered while the power-2 block is refused and rejected; the
simplest canary now pumps the already-blocked attacker with Giant Growth and asserts the stored
block remains. Accepted non-blocking nits fixed: source-only control blocker added, selection
ruling count corrected, evidence summary supplied.

Round 2 delta review of frozen bundle `review-bundle-q144-01-power-threshold-block-final`
(`497bb75aa408dc4a7f61fd6f242d776664d4b2ef672db15a8cd644b6bddf32a2`): **APPROVED**, both gaps
closed with independent expectations and no semantic drift. Accepted evidence-only nits: the
preflight summary is now in the final inspection bundle and the post-block pump assertion cites CR
509.1b rather than attributing the Buzzardiers ruling to Ironclaw Orcs. No further review round.

## Batch

Queue-v144 consolidated full gate `verify-d02e7591-778c-4d25-b1a2-ef71a854c31f`, exit 0: **13,469
passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v144 families (9 cards;
`q144-01-power-threshold-block`..`q144-03-aura-shrink-strip`). The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite. Product
commit `d6d1d5c64`; `origin/card-campaign` matched
`d6d1d5c6487ac2b37d0a70a40c1005d5f0e11dfa`. The gate ran on the frozen reviewed tree; only
`build/` records changed afterwards.

## Blockers and gaps

No blocked card and no partial admission. The source-only scope is proved by the ordinary creature
controls in the shared tests. Pinned ruling coverage is the 2006-09-25 declaration-time check.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 509.1b (block declaration
legality), 613.1g/613.4 (current derived power), 602.2 (activation), 611.2a (until-end-of-turn
grant) and 702.9a-b (flying). Manual/GUI acceptance is **N/A**; the cards reuse the shipped
combat-restriction and keyword-grant surfaces.
