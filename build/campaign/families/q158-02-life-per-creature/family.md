# q158-02-life-per-creature (3 cards)

## Selection

Queue-v158 family 2. The stable typed shape is one `GainLife` instruction whose amount is the live
count of creatures you control, with an optional face-level flashback alternative cost. Shipped
analogues: Aerial Assault and Angel of Renewal use the same
`GainLife(Count(BattlefieldCreatures(...)))` shape; Ancient Grudge and Moan of the Unhallowed ship
the face-level flashback field. The cohort is the exact one-missing-clause group from
`queue-v157/near-miss.tsv`.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v158/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 135eb851-3f2d-45c5-bfb9-49d1e6c98344 | Folk Medicine | {2}{G} | Instant | You gain 1 life for each creature you control. / Flashback {1}{W} |
| a5a3cd2c-20ae-49a8-88fa-e8e3e7cc50db | Festival of Trokin | {W} | Sorcery | You gain 2 life for each creature you control. |
| ad66a99b-c7e7-4b2c-8525-299d3609d1df | Peach Garden Oath | {W} | Sorcery | You gain 2 life for each creature you control. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v158/families/q158-02-life-per-creature/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **6 / 0 / 0**.

## Rulings

- Folk Medicine's six pinned 2021-03-19 flashback rulings: the flashback cost is an alternative cost;
  the mana value stays the printed cost's value; the spell follows its card type's timing; it always
  exiles afterward, whether it resolves, is countered, or leaves the stack another way.
  **Exercised** by the normal and flashback casts, the printed mana-value assertion on the flashback
  stack object, the exile assertion, and the rejected third cast.
- Festival of Trokin and Peach Garden Oath have no pinned rulings. CR 608.2h governs the
  resolution-time creature count. **Exercised** by a creature injected while the spell is on the
  stack and by a zero-creature board.

## The stable typed shape

1. A single `GainLife` instruction with `Amount::Count(CountExpression::BattlefieldCreatures)`.
2. Folk Medicine uses the coefficient-one leaf directly; Festival of Trokin and Peach Garden Oath use
   one `Affine` term with coefficient two. All three count only the resolving controller's creatures
   (`RelativePlayerSet::Controller`), never opponents'.
3. Folk Medicine carries `flashback_cost: {1}{W}`; the shared cast pipeline applies the flashback
   exile replacement.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Folk Medicine | Aerial Assault's counted `GainLife` + Moan of the Unhallowed's flashback field | coefficient one; instant; no other rider |
| Festival of Trokin | Aerial Assault's counted `GainLife` | coefficient two; no destroy/target rider |
| Peach Garden Oath | Festival of Trokin | identical printed body and cost |

## Canaries and tests

- Simplest canary: **Festival of Trokin** — exactly two life per creature you control, using the
  live count at resolution (a creature added while the spell is on the stack is included) and
  excluding an opponent's creature.
- Hardest canary: **Folk Medicine** — one life per creature on the normal cast, the same count again
  on flashback, printed mana value preserved, and exile after flashback.
- `scenario q158_batch_a::q158_life_canary_festival_of_trokin_counts_creatures_at_resolution`
- `scenario q158_batch_a::q158_life_canary_hardest_folk_medicine_flashbacks_and_exiles`
- `scenario q158_batch_a::q158_life_peach_garden_oath_zero_creatures_gains_nothing`
- `mechanic_registry::q158_batch_a::q158_life_cards_match_counted_gain_and_flashback`
- `mechanic_registry::q158_batch_a::q158_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all ten definitions absent:
  `../../queue-v158/evidence/q158-red-scenario.log` (**0/12**) and `q158-red-registry.log`
  (**1/4** passed: the three definition-reading tests fail, while the source-metadata fingerprint
  contract test passes).
- Focused green: scenario **12/12** (`q158-green-scenario.log`) and registry **4/4**
  (`q158-green-registry.log`).
- `update-card-data.ps1 -Mode Check` PASS. Formatting PASS for both packages.

## MTG applicability

CR 119.3 (life gain), 601.2b/h (alternative costs and total cost), 608.2h (the count is read as the
spell resolves), 702.34a-d (flashback) and 514.2 (cleanup). All three are Commander-legal normal
single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `review-bundle-q158-02-life-per-creature`, SHA-256
`b30e07bdc25f4b60ea3d96f89a5302acc12b89f7c10c2155586983a716c7f47f`): **CHANGES REQUIRED** for
evidence/attribution only, no card-semantic defect. The counted `GainLife` payloads, resolution
time counting, opponent exclusion, flashback cost/mana value/exile and identities were confirmed
correct. Findings and fixes: the red logs predated the final test bytes, and the Festival of Trokin
map cited the Peach Garden Oath zero-creature scenario as festival coverage. Fixes: regenerated
red/green on the final bytes and removed the false fixture; the RON comment's unrelated draw
citation was also removed.

Round 2 (delta bundle `review-bundle-q158-02-life-per-creature`, SHA-256
`0e941f6677d7538ff892f1e9fffc6c805ff2aaf3d5d0b67f466fe6ea5bc57b19`): **APPROVED**, no blocking
defects. Accepted non-blocking nits: the optional `primitive_references` navigation paths name the
`Amount` wrapper rather than the nested count node, which the validator accepts and which has no
semantic effect; the pre-refresh registry log is historical only. No product change was made after
the delta approval.

Batch gate `verify-7fb3103d-d1b4-40ce-9ce2-eac7b4204038` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined gate covering
`q158-01-adventure-vanilla-fronts`..`q158-03-eldrazi-scion-etb` (10 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,740 passed /
0 failed / 1 ignored across 21 suites** (the 13,724 baseline plus the 16 new q158 tests). No proto,
relay or client change. Product commit `47069dff302382b21144b6c3865128d02b2b8386`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
