# queue-v98 family 01 — "deals N damage to any target" riders

Three instants whose only typed spell payload is the shipped `DamageTarget` any-target effect, plus
one printed rider that is an independent typed entry.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-any-target-damage-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v98/` |
| Status | frozen for independent review, then the batch gate |

## Cards

| Card | Oracle ID | Cost | Type | Damage | Rider |
|---|---|---|---|---|---|
| Puncture Blast | `e296581d-01ac-43bf-898c-2edb4c81bcbe` | `{2}{R}` | Instant | 3 | Wither |
| Reality Hemorrhage | `21465dcd-c93a-4a2c-ae10-e22ebd5cae2f` | `{1}{R}` | Instant | 2 | Devoid |
| Stoke the Flames | `2249001c-08d5-4c0a-86f8-d97519a39f37` | `{2}{R}{R}` | Instant | 4 | Convoke |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v98/families/01-any-target-damage-riders/source/`,
joined by Oracle ID. Pinned rulings: 1 / 0 / 6 comments respectively, each cited in the RON header with
the CR clause that carries it and whether the family's tests exercise or N/A that comment.

## The payload

`SpellEffectKind::DamageTarget { amount, target: ObjectFilter { kind: TargetKind::AnyTarget } }` is the
shipped any-target damage payload. It is the shape of the whole `damage_any_target_batch` cohort
(Shock, Lightning Blast, Searing Spear and fourteen more), and this family is a *parameter* family on
it: the three cards differ only in the printed amount and in which rider they print.

## Canaries

- Simplest: **Puncture Blast**. Two coloured pips round one payload and one keyword. Its pinned
  ruling is also the family's sharpest claim: it is the only instant or sorcery spell with wither, so
  the resolving *spell* must be the wither source.
- Hardest: **Stoke the Flames**. `{2}{R}{R}` where only the two generic may be convoked, so the
  payment must tap exactly two creatures and spend exactly two red, and the printed mana value must
  stay 4.

## The one semantic question settled before selection

`keywords: [Wither]` on an instant. The engine reads a spell's keywords from the resolving stack
item's selected face: `tricerules-core/src/engine/resolution/mod.rs` `resolving_source_has_keyword`
falls through to `definition.face(top.face_index).keywords` when `source_permanent_id` is `None`, and
`damage.rs:496` sets `spec.event.source.wither` from that call before `stage_wither_counter_batch`
places the counters. Verified by mutation: removing `keywords: [Wither]` makes the canary observe 0
counters instead of 3.

`Devoid` is a face CDA, not a `Keyword`: `CardFace::colors()` returns empty for it before consulting
the mana cost, so a spell face takes the same path as the shipped From Beyond enchantment. Verified
by mutation: removing the `devoid` CDA makes the colour assertion fail.

## Tests

`tricerules-core/tests/scenario/q98_batch_a.rs` — 9 actual-card scenarios.
`tricerules-cards/tests/q98_batch_a.rs` — 3 registry tests.

Every scenario names a printed number or a CR citation. Confirmed red then green:

| Rider | Mutation | Observed red |
|---|---|---|
| Wither | removed `keywords: [Wither]` | 0 counters instead of 3 |
| Devoid | removed the `devoid` CDA | face not colorless |
| Convoke | removed `keywords: [Convoke]` | convoke payment illegal |

Scenario coverage: the printed amount per member against a creature and against a player; wither
converts to counters and no marked damage; devoid is colorless with a red identity; convoke pays
generic only and rejects a payment that cannot cover the red pips; a spell with no target is
rejected; a stale sole target removes the spell; the opponent's hand, library and graveyard are
untouched.

## Evidence

- Revalidation: `build/campaign/queue-v98/revalidation.tsv` (9 cards, all clean).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/{puncture_blast,reality_hemorrhage,stoke_the_flames}.json`.
- Fingerprints: authoritative values from `scripts/update-card-data.ps1 -Mode Refresh`.

## Independent review

Round 1 (frozen manifest `99b2f451…`, 56 entries): **CHANGES REQUIRED**, four blocking findings, all
evidence/attribution rather than card semantics.

| # | Finding | Disposition |
|---|---|---|
| 1 | `stoke_the_flames.ron` ruling 1 was marked N/A though representable | Fixed by adding `q98_any_target_damage_stoke_the_flames_convokes_a_summoning_sick_creature` and relabelling the ledger |
| 2 | `stoke_the_flames.ron` ruling 6 was marked N/A though this card is an instant | Fixed by adding `q98_any_target_damage_stoke_the_flames_convokes_a_blocker_in_combat` and relabelling |
| 3 | Ruling 3 claimed EXERCISED on a fixture fact that was false (creatures were not summoning sick) | Fixed by the new summoning-sick test, which sets the flag explicitly |
| 4 | `puncture_blast.ron` cited `q98_any_target_damage_puncture_blast_damages_a_player_normally`, which does not exist | Fixed: now names the real `..._each_member_deals_its_printed_amount_to_a_player` |

Both new convoke tests were proved load-bearing by removing `keywords: [Convoke]` and observing both
fail.

Non-blocking nits accepted and fixed: CR 120.3 → 115.4 for "any target"; dropped the non-existent
`702.114b`; removed an unused `slot` binding; bumped `zone_change_generation` when removing the stale
target so the stale-identity path is exercised, matching the shipped analogue.

Non-blocking nits accepted and fixed at the delta round: corrected the remaining CR 120.3 citations
in the test file's doc header and two comments to CR 115.4 (with 120.3a for life loss), and corrected
the held-open-cast precedent in the Stoke ledger from `issue_145_convoke.rs` to
`issue_494_damage_mana.rs`.

Non-blocking nits deferred: asserting `definition.color_identity()` directly instead of
`face.mana_cost.colors()` in the devoid test; the fizzle test infers the fizzle from consequences
rather than asserting the resolution-exit event (unchanged from the shipped convention for
single-effect cards).

Test count: the frozen q98_batch_a.rs has **11** actual-card scenarios (was 9 before the two convoke
additions); the registry tests are 3.

## Known nits

None open.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran **once for the whole queue-v98 batch** on the final bytes:

- Gate `verify-e28591d2-b2a6-4c97-85c2-09cd4d649a02`, **Status Pass, ExitCode 0**.
- Environment, `git diff --check`, CardData, the card-data dependency boundary, five package format
  checks, `cargo clippy --all-targets -- -D warnings`, and the full Rust suite.
- **12,191 tests passed, 0 failed**, including all 29 q98 scenario instances and 9 registry instances.
- Disk was short of the 10 GiB requirement (14 GiB free); pre-Nov-28 verification logs were pruned
  (the gate prunes older than 14 days by default, so nothing in the retention window was lost) and
  the run proceeded at 20 GiB free. No `cargo clean` was needed.
