# q159-02-second-from-top (3 cards)

## Selection

Queue-v159 family 2. The stable typed shape is one `PutInOwnersLibrary(subject: Chosen(Creature),
placement: SecondFromTop)` spell Program, with Bury in Books adding the shipped
`SpellCostModifier::TargetMatchGenericReduction` for an attacking creature. The family is the exact
three-card one-missing-clause group `put target creature into its owner's library second from the
top.` from the queue-v159 near-miss scan. Shipped analogues: Time Ebb, Excommunicate and Forced
Retreat share the identical Program placement shape with `LibraryPlacement::Top`; Run Behind and
Depower ship `TargetMatchGenericReduction` for an attacking target; the engine already clamps
`SecondFromTop` to the top for an empty library (a one-card library places the card below that
card, at index 1).

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v159/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 6dc6536f-455a-4d7b-beed-a78ec63c0030 | Isolation at Orthanc | {3}{U} | Instant | Put target creature into its owner's library second from the top. |
| a7c46e5f-6e3a-405b-86fa-404d3b6971db | Chronostutter | {5}{U} | Instant | Put target creature into its owner's library second from the top. |
| d5e67016-1740-42f8-8be2-9eb9d4adb142 | Bury in Books | {4}{U} | Instant | This spell costs {2} less to cast if it targets an attacking creature. / Put target creature into its owner's library second from the top. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v159/families/q159-02-second-from-top/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **1 / 0 / 1**.

## Rulings

- Isolation at Orthanc (2023-06-16): if the target creature's controller has zero cards left in their
  library when it resolves, that creature becomes the top card of their library. **Exercised** by
  `q159_second_from_top_cards_empty_library_rule` for Isolation at Orthanc.
- Bury in Books (2021-04-16): the same zero-card-library ruling. **Exercised** by
  `q159_second_from_top_cards_empty_library_rule` for Bury in Books.
- Chronostutter has no pinned ruling; the shared `SecondFromTop` engine placement clamps to top in
  the empty-library loop as well.
- Stale sole target (CR 608.2b) is exercised for all three: the target moves to the graveyard in
  response, the spell finishes in the graveyard, and nothing moves to the library.
- The target is a creature only (CR 115.1a/601.2c); a land target is rejected without spending
  mana or card, then the same card resolves on a legal creature target.

## The stable typed shape

1. `spell_program` has one instruction: `Perform(PutInOwnersLibrary(subject: Chosen((kind:
   Creature)), placement: SecondFromTop))`, with one subject binding to target group 0.
2. `targeting` has one group with min 1, max 1 and no legacy effect indices (Program-owned).
3. Bury in Books has exactly one cost modifier: `TargetMatchGenericReduction(amount: 2, filter:
   Battlefield((kind: Creature, combat_role: Some(Attacking))))`; the other two have none.
4. The resolution uses the shipped `LibraryPlacement::SecondFromTop` engine path, including the
   empty-library clamp and owner-library destination.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Isolation at Orthanc | Time Ebb Program placement | placement `SecondFromTop`; instant; `{3}{U}` |
| Chronostutter | Isolation at Orthanc | higher cost `{5}{U}`; same single effect; no pinned ruling |
| Bury in Books | Run Behind attacking-target reduction + Time Ebb placement | placement `SecondFromTop`; instant `{4}{U}` with `{2}` reduction for attacking target |

## Canaries and tests

- Simplest canary: **Isolation at Orthanc** — a target creature moves to its owner's library
  exactly second from the top with the rest of the library order preserved.
- Hardest canary: **Bury in Books** — `{1}{U}` is rejected for an attacking target, `{2}{U}` pays
  the reduced cost and places it second from the top; a nonattacking target requires the full
  `{4}{U}` and still moves second from the top.
- Remaining card: **Chronostutter** — covered by the all-three placement loop, empty-library,
  noncreature-rejection, and stale-target scenarios.
- `scenario q159_batch_a::q159_canary_simplest_isolation_at_orthanc_places_target_second_from_top`
- `scenario q159_batch_a::q159_canary_hardest_bury_in_books_reduces_for_an_attacker_and_places_second_from_top`
- `scenario q159_batch_a::q159_second_from_top_canaries_place_target_second_from_top_for_all_three`
- `scenario q159_batch_a::q159_second_from_top_cards_empty_library_rule`
- `scenario q159_batch_a::q159_second_from_top_cards_reject_noncreature_targets`
- `scenario q159_batch_a::q159_second_from_top_cards_fizzle_when_target_leaves`
- `mechanic_registry::q159_batch_a::q159_second_from_top_cards_match_placement_and_reduction`
- `mechanic_registry::q159_batch_a::q159_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q159-red-simplest-canaries.log`) then green 3/3
  (`q159-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q159-red-hardest-canaries.log`) then green 3/3 (`q159-green-hardest-canaries.log`).
- Final-byte intentional red with all nine card definitions and the token definition absent:
  `../../queue-v159/evidence/q159-red-scenario.log` (**0/12**) and `q159-red-registry.log`
  (**1/4**: the three definition-reading tests fail while the fingerprint table test passes).
- Focused green on the restored definitions: scenario **12/12**
  (`q159-green-scenario.log`) and registry **4/4** (`q159-green-registry.log`).
- Metadata Refresh `card-data-b2893716-cc2b-40c4-ba60-62ef03b58682` added the three family
  fingerprint rows and checklist flips (part of the shared nine-card batch refresh, 6,749 → 6,758);
  no unrelated drift. `update-card-data.ps1 -Mode Check` PASS in
  `card-data-156f7b46-2c87-4029-90bc-ab2bf14b53fb`.
- Presentation audit `presentation-audit --check` PASS; formatting PASS for `tricerules-core`
  (4 targets) and `tricerules-cards` (9 targets); Clippy with `-D warnings` PASS; `git diff --check`
  PASS.

## Presentation and privacy notes

Each card maps its normalized Oracle line(s) to the Program and targeting path; Bury in Books maps
line 1 to its cost modifier and line 2 to the Program/targeting. The move of a public battlefield
creature to its hidden owner's library publishes only the public move; it does not reveal other
library cards, so there is no new privacy surface. No interactive, networking, privacy or
physical-identity surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

CR 115.1a/601.2c (target creature), 400.3 (owner's library), 601.2f (target-matching cost
reduction), 608.2b (stale target) and the engine's `SecondFromTop` placement. All three are
Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q159-02-second-from-top`, SHA-256
`e921ac9376994521bfdfd6e9efaea13243b8b7bd0eb6b0c0ec34f1fb40da155c`): **APPROVED for reviewed
semantics**, no blocking correctness defects and no missing required evidence. Accepted
non-blocking nits (no semantic or test-expectation change; no delta review required): the
family-record wording about empty/one-card library clamping was clarified to distinguish the
empty-library top clamp from normal second-from-top placement, the registry Program test asserts
the binding count rather than each binding field (the frozen RON bindings and scenario paths are
correct), and the preflight Clippy log is zero-byte because Clippy ran quiet (the batch gate
reruns Clippy with full logs). The family-record wording correction is clerical; product
semantics, tests and expected values did not change.

Batch gate `verify-1a6e9e2f-f0ca-4ab6-8659-0ef388038fb6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined gate covering
`q159-01-beast-token-spells`..`q159-03-artifact-enters-pump` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,756 passed /
0 failed / 1 ignored across 21 suites** (the 13,740 baseline plus the 16 new q159 tests). No proto,
relay or client change. Product commit `10372d088119d1df7d5d3eddcb138d0f8ef687f9`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
