# q143-01-unblockable-cant-block

Three creatures whose shared typed shape is one `SelfCombatRestriction` with
`cant_block: true` and `cant_be_blocked: true`. Aesthir Glider ships the `cant_block` half and
the shipped `cant_be_blocked` flag is read by the same blocking graph; no shipped card combines
the two flags, but both nodes are existing typed support in one struct.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Changeling Outcast | `a61ef0cc-1da9-49f9-b0dc-01cf9f6205be` | `{B}` | Creature — Shapeshifter | 1/1 | Changeling / This creature can't block and can't be blocked. |
| Inkfathom Infiltrator | `2b43c7de-8c21-4137-b6b8-45965e4bb558` | `{U/B}{U/B}` | Creature — Merfolk Rogue | 2/1 | This creature can't block and can't be blocked. |
| Tormented Soul | `ee334bd7-d344-4684-85c8-d0464bbaf2b4` | `{B}` | Creature — Spirit | 1/1 | This creature can't block and can't be blocked. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v143/families/q143-01-unblockable-cant-block/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. All three have an
empty pinned ruling list.

## The stable typed shape

1. `static_abilities[0].definition == SelfCombatRestriction { restriction: CombatRestriction {
   cant_block: true, cant_be_blocked: true, .. } }` (CR 509.1b: a block declaration that disobeys
   a restriction is illegal; the evasion half prevents any legal block pair).
2. Changeling Outcast also prints `Changeling` on line 1, authored as the shipped
   `CharacteristicDefiningAbility::Changeling` CDA (CR 702.73a). Its restriction maps to line 2.
3. Inkfathom Infiltrator prints two hybrid symbols (CR 107.4d); both may be paid with either
   blue or black. Tormented Soul has no other clause.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Changeling Outcast | Avian Changeling's CDA + Tormented Soul's restriction | `{B}` 1/1; restriction on line 2 |
| Inkfathom Infiltrator | Tormented Soul | `{U/B}{U/B}` 2/1 Merfolk Rogue |
| Tormented Soul | Aesthir Glider's `cant_block` with `cant_be_blocked` added | `{B}` 1/1; both flags in one restriction |

## Canaries and tests

- Simplest canary: **Tormented Soul** — both published restriction labels; an ordinary creature
  is still offered as a blocker while the source is never offered or accepted.
- Hardest canary: **Changeling Outcast** — changeling grants every creature type on top of the
  same restriction and printed cost.
- Tests: `tricerules-core/tests/scenario/q143_batch_a.rs`:
  - `q143_unblockable_canary_simplest_tormented_soul_is_unblockable_and_cannot_block`
  - `q143_unblockable_canary_hardest_changeling_outcast_keeps_every_creature_type`
  - `q143_unblockable_cards_are_never_offered_or_accepted_as_blockers`
  - `q143_unblockable_cards_are_never_offered_or_accepted_as_blocked`
  - `q143_unblockable_inkfathom_infiltrator_casts_with_either_hybrid_color`
- Registry: `tricerules-cards/tests/q143_batch_a.rs` identity, fingerprint and
  `q143_unblockable_cards_match_the_printed_restriction`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `tormented_soul.ron` absent: `MissingCard("tormented_soul")`,
  exit 101 — `build/campaign/queue-v143/evidence/q143-canary-red.log`.
- Final focused green: scenario **17/17** and registry **5/5**
  (`q143-scenario-green.log`, `q143-registry-green.log`).
- Preflight: formatting, focused Clippy on both test packages, direct-RON evidence check,
  metadata Check and `git diff --check` all exit 0.
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`card-data-19d81277-a23c-4e53-b734-a57a396c247e`).

## Review

Independent read-only review of frozen bundle `review-bundle-q143-01-unblockable-cant-block`
(SHA-256 `b765b6db5a1bbd79d379752c311924ed5a90668b7646d61adc6aeea1f60a947f`): **APPROVED**, no
blocking correctness defects. Accepted non-blocking nits fixed without another review:
- CR citations corrected to CR 107.4d (hybrid symbols) and CR 509.1b (block/evasion restriction);
- the eight-type Changeling sample and UU/BB/UB hybrid payments were accepted as sufficient because
  the shared CDA and hybrid payment consumers already cover the excluded cases.
Final inspection bundle: `review-bundle-q143-01-unblockable-cant-block-final`
(`a0c3e20b720924c8804f914b11cc67b041ffd433008c63cf52e38c6aafdb8152`). No delta review was needed
for the comment-only corrections.

## Batch

Queue-v143 consolidated full gate `verify-adb7dc96-a59b-4bc0-baaa-41d82102735e`, exit 0: **13,449 passed / 0 failed / 1 ignored
across 21 suites**, covering all three queue-v143 families (9 cards;
`q143-01-unblockable-cant-block`..`q143-03-tap-target-player-lose-life`). The gate included
CardData, the dependency boundary, every package format check, all-target Clippy and the full Rust
suite. Product commit and remote SHA are recorded in `status.tsv` after delivery.

## Blockers and gaps

No blocked card and no partial admission. The restriction's source-only scope is proved by the
ordinary-creature controls in the two shared restriction scenarios.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 702.73a (changeling),
107.4d (hybrid symbols), 509.1b (block declaration legality). Manual/GUI acceptance is **N/A**;
the cards reuse the shipped combat-restriction prompt and annotation surface.
