# queue-v100 review rounds

Hard cap: two rounds per batch. Round 1 is independent review of the frozen bundle; round 2 is delta
review of the fixes. No third round unless a delta review finds a defect that changes card semantics
or test expectations.

## Round 1 — frozen bundle r1

Frozen at manifest `20153d16f432fb990432c7ac516f5716ce3dee15f4128355ce47f2add33c00b4`,
product digest `6292b5bfdabc0049f3f3e2c6468f8d46453ea402286d307db0d3aaf114141b0e`
(32 product files). All three reviewers recomputed the digest and reported it matched.

| Family | Reviewer verdict | Blocking findings |
|---|---|---|
| 01-convoke-spells | **Changes required** | 1 (convoke-generic test cannot distinguish its cause) |
| 02-tutor-sorceries | **Changes required** (documentation/evidence only) | 2 (CR citation for an unrestricted search; Mystical Tutor shape claim) |
| 03-destroy-creature-or-planeswalker | **Changes required** | 1 (planeswalker leg vacuous: no loyalty set, so SBA bins the walker) |

### Round 1 findings and dispositions

**Family 01**

| # | Finding | Disposition |
|---|---|---|
| 1.2.1 | `q100_convoke_spells_tap_creatures_to_pay_generic_only` convokes only `generic` creatures against a `generic + coloured` cost, so "not enough mana" and "generic cannot pay a pip" are indistinguishable | **FIXED** — convoke `generic + 1` so total units equal the printed cost and the pip is the only unsatisfied demand |
| 1.3a | Mana value asserted from the printed definition, not the stack item | **FIXED** — read the stack object's characteristics |
| 1.3b | Pause for Reflection's prevention never exercised behaviourally, yet map and record claim it | **FIXED** — added a real combat leg and a noncombat control |
| 1.3c | Ruling 2 labelled EXERCISED but the convoked creature is not summoning sick | **FIXED** — mark the convoked creature summoning sick and assert it tapped |
| 1.3d | "Both were proven red" with only one mutation recorded | **FIXED** — both canaries mutated, both reds recorded |
| 1.3e | Mob map says "rejects a planeswalker" but the test targets a player | **FIXED** — target a loyalty-bearing planeswalker |
| 1.3f | Sundering Vitae's enchantment leg uses an Aura with no attachment, so CR 704.5m could bin it | **FIXED** — use a plain enchantment (`crusade`) |
| 1.3g | Focused-run and 3679-map logs not retained | **FIXED** — logs captured under `build/verification-logs/` and cited here |
| 1.4 | Optional: `library_before >= library.len()` would pass if Pause drew | **FIXED** (cheap) — made it `==` |
| 1.4 | Optional: map `covers` text said "one creature" and stale-target claim overstated | **FIXED** — corrected wording |
| 1.4 | Optional: registry payload dedup is tautological | **ACCEPTED NIT** — the per-card arms already prove the shapes |
| 1.4 | Optional: CR 601.2f vs 702.51b for mana value | **FIXED** — cite 702.51b |
| 1.4 | Optional: `Conclave Phalanx` listed as shipping Convoke but unimplemented | **FIXED** — removed from the record |

**Family 02**

| # | Finding | Disposition |
|---|---|---|
| 2.2a | CR 701.23b "failing to find is legal" is wrong for an unrestricted quantity search; CR 701.23d governs | **FIXED** — all three RON headers and the family record re-cite 701.23a + 701.23d |
| 2.2b | Claims the shape is "exactly as Demonic Tutor and Mystical Tutor"; Mystical Tutor is filtered and top-of-library | **FIXED** — Demonic Tutor cited for the exact shape, Mystical Tutor described separately |
| 2.3a | Shuffle claimed but never asserted | **FIXED** — canary now asserts the shuffle log and `shuffle: true` structurally |
| 2.3b | Cycling's printed `{B}` not pinned; a `{1}` cost would also pass | **FIXED** — registry test asserts the printed cost string; scenario funds exactly `{B}` |
| 2.3c | 2004 ruling disposition overclaims the shuffle | **FIXED** — disposition narrowed and the shuffle now asserted separately |
| 2.3d | Execution evidence not retained | **FIXED** — logs captured and cited |
| 2.3e | "Both proven red" with one mutation | **FIXED** — Razaketh's Rite mutated and its red recorded |
| 2.4 | Optional: canary stacks the chosen card on top, so "takes the top card" would pass | **FIXED** (cheap) — inject the chosen card at the bottom with a different top card |
| 2.4 | Optional: assert `reveal == false` structurally | **FIXED** — added to the shared helper |

**Family 03**

| # | Finding | Disposition |
|---|---|---|
| 3.3 | Planeswalker leg vacuous: `inject_permanent_on_battlefield` sets no loyalty, so CR 704.5i bins the walker before the assertion | **FIXED** — set printed loyalty, assert the walker is on the battlefield before the cast, and assert the spell's destroy moved it |
| 3.4 | Record misattributes which assertion caught the `{2}{B}` mutation | **FIXED** — record now names the pool assertion |
| 3.4 | `unwrap_or(0)` option fallback is opaque | **ACCEPTED NIT** — coverage is complete (the mana leg is exercised by the hardest test) |

## Round 2 — delta review (approved)

Frozen at manifest `4264b0b506a07d4545c80f2723f9a0ce468098241d217f4d4197e638ee0f712c`,
product digest `1f8680cd1b9d74a6d3458a344f5b6ddcc9ec8100caeb48d1d948313abc9e4d1d`.
All three reviewers recomputed the digest and reported it matched; all three returned
**approved for reviewed semantics**.

| Family | Verdict | Blocking | Remaining |
|---|---|---|---|
| 01-convoke-spells | **APPROVE** | none | 6 accepted nits (wording, one `>=`→`==`, a CR number) |
| 02-tutor-sorceries | **APPROVE** | none | 5 accepted nits (citation precision, attribution, a stale brief count) |
| 03-destroy-creature-or-planeswalker | **APPROVE** | none | 4 accepted nits (loyalty literal not asserted, wording, log pinning) |

No third round: every remaining item is evidence, wording, attribution or
manifest-description. Per the campaign review contract those are accepted nits, fixed without
another review.

### Round 2 accepted nits, all fixed

**Family 01**

| Nit | Fix |
|---|---|
| `library_before >= …` would pass if Pause drew | changed to an equality against the post-cast library length, which isolates the payload |
| `702.51c` cited for the mana-value claim; the rule is `702.51b` | citation corrected |
| Record said "10 actual-card scenarios"; the file has 11 | record corrected |
| `pause_for_reflection.json` attributed a combat claim to the shared member test | fixture removed from that map entry; the dedicated test carries it |
| "printed 3 combat damage" on a 3/3 fixture override | wording changed to the fixture's 3 damage |
| Mob's player-target leg is weakly typed | accepted; the loyalty-bearing planeswalker leg carries the "only a creature" claim |

**Family 02**

| Nit | Fix |
|---|---|
| `razakeths_rite.ron` still cited `701.23a-b` | re-cited to `701.23a` + `701.23d` |
| `q100_batch_b.rs` file header retained the old `701.23a-b` wording | re-cited |
| Diabolic Intent's ruling disposition attributed the shuffle to its own scenario | narrowed to name the canary and the registry structural assertion |
| `review-rounds.md` overclaimed which headers were re-cited | corrected there and here |
| Review brief says 36 product files; the manifest has 32 | accepted nit; the brief's digest check uses the manifest's own list |

**Family 03**

| Nit | Fix |
|---|---|
| The pre-cast presence check would pass even if the loyalty line were deleted | now asserts the loyalty counter is exactly 3, so removing the fix fails |
| Record wording implied the assertion, not the counter, bars CR 704.5i | reworded |
| The quoted mutation diagnostic is form-specific | accepted; the leg is load-bearing under either mutation form |
| Focused logs are not hash-pinned in the manifest | accepted; they are evidence about the product, not product bytes |
