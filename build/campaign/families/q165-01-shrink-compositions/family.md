# q165-01-shrink-compositions (3 cards)

## Selection

Queue-v165 family 1, three cards. The stable typed shape is one or more printed until-end-of-turn
P/T shrink effects on a spell face: two independent `PumpTarget` groups (Agony Warp), one
`PumpTarget` plus Cycling and Madness (Ichor Slick), or `Destroy` plus `PumpAll` (Blight Grenade).
Shipped analogues: Bewilder/Afflict's `PumpTarget`, Steal Strength/Schismotivate's two independent
target groups, Infest/Biting Rain's `PumpAll`, Doom Blade's `Destroy`, Angelsong's cycling hand
ability and Alchemist's Greeting's `Madness` static. No new typed contract. One shared test-harness
change: the generic conformance driver declines a `ChoiceKind::SpecialCast` prompt so Ichor Slick's
cycling/madness ability executes; the family scenario exercises both decline and cast-for-madness.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v165/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 377c217b-ddad-4e1a-9122-f347113d3dfa | Agony Warp | {U}{B} | Instant | | Target creature gets -3/-0 until end of turn. / Target creature gets -0/-3 until end of turn. |
| 7a36fc2e-bb02-4222-a335-4c80e380e690 | Ichor Slick | {2}{B} | Sorcery | | Target creature gets -3/-3 until end of turn. / Cycling {2} / Madness {3}{B} |
| ae24b863-974c-4efa-ab41-23cfa1906c54 | Blight Grenade | {4}{B} | Sorcery | | Destroy target creature. / All creatures get -3/-3 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v165/families/q165-01-shrink-compositions/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts: Agony Warp
1, Ichor Slick 10, Blight Grenade 1 (12 total).

## Rulings and rules

Governing CR concepts: CR 115.1/115.3 (separate target instances), CR 601.2c (targets at cast),
CR 608.2b (independent target legality), CR 613.4c (layer-7c P/T modification), CR 514.2 (cleanup
expiry), CR 701.8 (destroy), CR 702.29a-b (cycling) and CR 702.35a-d (madness).

- **Agony Warp 2017-03-14**: the two targets may be the same creature or different creatures.
  **EXERCISED** by `q165_agony_warp_allows_the_same_target_for_both_halves_and_penalizes_each_separately`
  (same 4/4 becomes 1/1; separate 3/3s become 0/3 and die at 3/0; both expire at cleanup).
- **Agony Warp independent target legality**: CR 608.2b applies to each target instance; when one
  target is illegal the spell resolves and applies only to the remaining legal target.
  **EXERCISED** by `q165_agony_warp_rejects_illegal_targets_and_resolves_the_legal_half`
  (land target rejected atomically; stale first target leaves the legal second target at 4/1).
- **Ichor Slick pinned 2022-12-08 rulings (10)**: cycling then casting for madness before the
  cycling draw, exiling the discarded card first, and the sorcery madness cast are **EXERCISED** by
  `q165_canary_hardest_ichor_slick_cycles_then_casts_for_madness_before_the_draw`; declining madness
  puts the card into the graveyard without a second chance. **EXERCISED** by
  `q165_ichor_slick_normal_cast_cycles_and_declines_madness`. The remaining pinned madness rulings
  (total cost and printed mana value, cause-independence of discard, pay-before-resolution ordering,
  sorcery cast ignoring timing) reuse the shipped `issue_197`, queue-v73 and `q98` madness tests;
  the shipped `q98_creature_damage_alchemists_greeting_casts_for_its_printed_madness_cost` test is
  the sorcery off-turn proof, and this card's own normal and madness casts exercise exact printed
  costs and target legality.
  Pinned "cards are discarded only from hand" is **N/A**: cycling discards this card only from hand.
- **Blight Grenade 2022-10-07**: if the target is illegal at resolution, the spell is removed and
  no creature gets -3/-3. **EXERCISED** by
  `q165_blight_grenade_stale_target_fizzles_before_the_sweep`; the normal destroy-then-sweep order
  and cleanup expiry are **EXERCISED** by
  `q165_canary_simplest_blight_grenade_destroys_then_shrinks_all_creatures`.

## The stable typed shape

1. Agony Warp: `spell_effect: [PumpTarget(-3/0, Chosen creature), PumpTarget(0/-3, Chosen creature)]`,
   `targeting.groups` = two min/max 1 groups with `effect_indices: [0]` and `[1]` and no
   `distinct_from` (same target legal).
2. Ichor Slick: `spell_effect: [PumpTarget(-3/-3, Chosen creature)]`, single target group; cycling
   hand-zone activated ability with `Mana("{2}") + DiscardSelf` and `Draw { count: 1 }`; static
   `Madness(cost: "{3}{B}")`. Lines 1, 2 and 3 map directly.
3. Blight Grenade: `spell_effect: [Destroy(Chosen creature), PumpAll(filter: (), -3/-3)]`, one
   target group linked to effect 0; the sweep is unfiltered across all creatures.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Agony Warp | Steal Strength/Schismotivate two-group PumpTarget shape | {U}{B}; -3/0 and 0/-3 instead of pump/shrink; same target permitted (no distinct_from) |
| Ichor Slick | Bewilder `PumpTarget` + Angelsong cycling + Alchemist's Greeting madness | {2}{B}; -3/-3; cycling {2}; madness {3}{B}; sorcery |
| Blight Grenade | Doom Blade `Destroy` + Infest `PumpAll` | {4}{B}; destroys target first, then -3/-3 to every creature |

## Canaries and tests

- Simplest canary: **Blight Grenade** — destroys the chosen creature, then -3/-3 kills other small
  creatures, leaves a 4/4 at 1/1, and expires at cleanup.
- Hardest canary: **Ichor Slick** — cycling exiles the card for madness, casts for {3}{B} before the
  cycling draw, shrinks a 4/4 to 1/1 and resolves to the graveyard.
- Remaining card: **Agony Warp** — both halves, same/different targets, illegal target rejection,
  stale-half resolution and cleanup expiry; Blight stale-target path; Ichor normal/decline paths.
- `scenario q165_batch_a::q165_canary_simplest_blight_grenade_destroys_then_shrinks_all_creatures`
- `scenario q165_batch_a::q165_canary_hardest_ichor_slick_cycles_then_casts_for_madness_before_the_draw`
- `scenario q165_batch_a::q165_agony_warp_allows_the_same_target_for_both_halves_and_penalizes_each_separately`
- `scenario q165_batch_a::q165_agony_warp_rejects_illegal_targets_and_resolves_the_legal_half`
- `scenario q165_batch_a::q165_ichor_slick_normal_cast_cycles_and_declines_madness`
- `scenario q165_batch_a::q165_blight_grenade_stale_target_fizzles_before_the_sweep`
- `mechanic_registry::q165_batch_a::q165_shrink_compositions_match_printed_shape`
- `mechanic_registry::q165_batch_a::q165_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q165_batch_a::q165_cards_fingerprint_match_pinned_oracle_text`
- Shared test-harness change: `tricerules-core/tests/conformance.rs` generic resolution answer
  handles `ChoiceKind::SpecialCast` by declining; the full conformance baseline test passes.

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q165-red-simplest-canaries.log`) then green 3/3
  (`q165-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q165-red-hardest-canaries.log`) then green 3/3 (`q165-green-hardest-canaries.log`).
- Focused final-byte green on the formatted definitions/tests: scenario **19/19**
  (`q165-green-scenario.log`), registry **5/5** (`q165-green-registry.log`).
- Metadata Refresh (`metadata-refresh.log`, run
  `build/verification-logs/card-data-1c221559-9632-4aef-8fec-16f0f76f2567/`, then re-run after
  canonical id rename): ten nonempty-Oracle fingerprint rows plus Yargle's intentional no-row
  (empty Oracle text) and eleven checklist flips (6,816 -> 6,827); no unrelated drift.
- Evidence preparation (`evidence-preparation.log`): 4,444 direct-RON review maps and executable
  test references PASS; presentation audit `problems: 0` (`presentation-audit.log`); formatting
  PASS for both packages; Clippy with `-D warnings` PASS; `git diff --check` PASS.
- Independent round-1 review and batch gate: see Review and gate.

## Presentation, privacy, targets and choices

Agony Warp maps lines 1-2 to two `PumpTarget` effects and both target groups. Ichor Slick maps lines
1-3 to `PumpTarget`, the cycling hand ability and the madness static; its target is chosen at cast
and madness is a public exile cast offer to the card's owner. Blight Grenade maps line 1 to
`Destroy` and line 2 to `PumpAll` plus the single target group. No hidden information beyond the
shipped madness exile offer and no network or client surface changed. Manual/GUI acceptance is
**N/A**: no interactive, networking, hidden-information client or physical-identity surface changed
beyond existing shared shrink, cycling and madness prompts.

## MTG applicability

Commander-legal normal single-face cards. CR 115.1/115.3, 601.2c, 608.2b, 613.4c, 514.2, 701.8,
702.29a-b and 702.35a-d. One shared conformance-driver test branch; no production engine, protobuf,
relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q165-01-shrink-compositions`, SHA-256
`512cdcd8b56b32bbf7cd82511f3520695a64070e9090d375a63c5054be8180c6`): **CHANGES REQUIRED** for
blocking map attribution and missing execution evidence:
- Agony Warp line 1 omitted `/faces/0/targeting/groups/0`; Ichor Slick line 1 had no target-group
  path; Blight Grenade attached `/faces/0/targeting/groups/0` to line 2 instead of line 1. Fixed in
  all three maps.
- Blight Grenade's target was a 2/2 that the -3/-3 sweep would also kill, so `Destroy` was not
  independently proven. Fixed by targeting a 4/4 while a separate 4/4 survives as a 1/1.
- Ichor Slick lacked mid-state proof that the cycling draw waits while the madness offer is
  pending and after the madness cast/decline. Added `Zone::Library` assertions before resolution in
  both paths, and an exact `{2}{B}` pool assertion on the normal cast. The reviewer also noted the
  stale-half test name/message wording; renamed to
  `q165_agony_warp_rejects_illegal_targets_and_resolves_the_legal_half`.
- Citation nit fixed: the sorcery off-turn madness proof now cites the shipped
  `q98_creature_damage_alchemists_greeting_casts_for_its_printed_madness_cost` test.

The shared `conformance.rs` SpecialCast decline branch was reviewed as justified and minimal.

Round 2 delta (frozen bundle `delta-review-bundle-q165-01-shrink-compositions`, SHA-256
`5895d9dd382ec94eac0bf12a4cd926158c143c57b64e85be606e3b3763d98d4e`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits:
the presentation prose now reflects the corrected Blight map attribution; the shared batch test
file necessarily contains sibling-family tests not in this family's semantic scope; the map's
optional `TargetGroupDef` primitive reference is a navigation hint only; `focused.json` is not in
the frozen manifest, consistent with prior batches.

Batch gate `verify-131e90b8-9433-4267-9ee9-603c2ad8e16b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q165-01-shrink-compositions`..`q165-03-static-only-creatures` (11 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,889 passed /
0 failed / 1 ignored across 21 suites** (the 13,865 baseline plus 24 new q165 tests: 19 scenario,
5 registry; the test-only conformance driver branch is included). No production proto, relay or
client change. Product commit `03052fa7ddb3603bd4810eefebda28103dd84d70`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
