# q143-02-target-player-discard

Three black sorceries whose shared typed shape is one
`ChooseHandCards(action: Discard, count: 1, target: AnyPlayer)`; the targeted player makes the
private hand choice. Mind Ravel adds the shipped subjectless next-upkeep delayed draw, Skull
Fracture the shipped flashback alternative cost, and Unhinge the shipped draw.

## Cards

| Card | Oracle ID | Cost | Type line | Oracle text |
|---|---|---|---|---|
| Mind Ravel | `8cd0fcac-800a-431c-aca9-804998704606` | `{2}{B}` | Sorcery | Target player discards a card. / Draw a card at the beginning of the next turn's upkeep. |
| Skull Fracture | `3384606b-7724-4584-89fa-fbe006d5de1f` | `{B}` | Sorcery | Target player discards a card. / Flashback {3}{B} |
| Unhinge | `cb1ae4f2-4fec-4cac-8992-616af82e0ade` | `{2}{B}` | Sorcery | Target player discards a card. / Draw a card. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v143/families/q143-02-target-player-discard/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**1 / 6 / 0**.

## Rulings

- **Mind Ravel** (2004-10-04): the spell's controller still draws a card if the targeted player
  had no cards in hand. The focused empty-hand scenario covers this.
- **Skull Fracture** (2021-03-19): flashback is an alternative cost; the total cost is locked
  before casting, normal timing still applies, and the spell is exiled whether it resolves, is
  countered or otherwise leaves the stack (CR 702.34a-d).

## The stable typed shape

1. `spell_effect[0] == ChooseHandCards { action: Discard, count: 1, target: (kind: AnyPlayer),
   chooser: AffectedPlayer }` (CR 115.1, 701.9). The affected player sees and chooses their own
   card; the choice is not a public reveal.
2. Mind Ravel appends `CreateDelayedTrigger { subject: None, ability: {
   trigger: AtBeginningOfNextTurnUpkeep, effect: [Draw(Controller, 1)] } }` (CR 603.7a-d, 503.1).
3. Skull Fracture sets `flashback_cost: Some("{3}{B}")` and has no other clause; the shared
   flashback consumer exiles it from the stack (CR 702.34a-d).
4. Unhinge appends `Draw(Controller, 1)` (CR 121.1).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Mind Ravel | Mind Rot's `ChooseHandCards(1, AnyPlayer)` + Blessed Wine's delayed draw | `{2}{B}`; discard one, then delayed draw |
| Skull Fracture | Mind Rot's hand choice + Bump in the Night's flashback field | `{B}`; flashback `{3}{B}` |
| Unhinge | Mind Rot + Opt's draw | `{2}{B}`; discard one, then draw one |

## Canaries and tests

- Simplest canary: **Unhinge** — exact cost, private target discard and the printed draw.
- Hardest canary: **Mind Ravel** — the discard plus the next-upkeep delayed draw.
- Tests: `tricerules-core/tests/scenario/q143_batch_a.rs`:
  - `q143_discard_canary_simplest_unhinge_discards_one_and_draws`
  - `q143_discard_canary_hardest_mind_ravel_draws_at_the_next_upkeep`
  - `q143_discard_mind_ravel_still_draws_when_the_target_has_no_cards`
  - `q143_discard_skull_fracture_flashes_back_and_exiles`
  - `q143_discard_cards_scope_the_choice_to_the_targeted_player`
  - `q143_discard_cards_reject_a_discard_without_the_printed_mana`
- Registry: `tricerules-cards/tests/q143_batch_a.rs` identity, fingerprint and
  `q143_discard_cards_match_the_printed_discard_and_riders`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `unhinge.ron` absent: `MissingCard("unhinge")`, exit 101 —
  `build/campaign/queue-v143/evidence/q143-canary-red.log`.
- Final focused green: scenario **17/17** and registry **5/5**
  (`q143-scenario-green.log`, `q143-registry-green.log`).
- Preflight: formatting, focused Clippy on both test packages, direct-RON evidence check,
  metadata Check and `git diff --check` all exit 0.
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`card-data-19d81277-a23c-4e53-b734-a57a396c247e`).

## Review

Independent read-only review of frozen bundle `review-bundle-q143-02-target-player-discard`
(SHA-256 `2a523230a90bae3758b1c2c17cd9fbcd8395813dd0340425a3912b1e69d3b025`): **APPROVED**, no
blocking correctness defects. Accepted non-blocking nits without another review:
- the canary-red log's earlier line number reflects the canary-only revision; it still records the
  intended missing-card failures;
- `revalidation.tsv` is the pre-authoring snapshot (`impl_now=FAIL;map_now=FAIL` beside `PASS`);
- the Unhinge self-target scenario does not separately distinguish discard-then-draw order; the
  registry assertion pins the printed effect order.
Final inspection bundle: `review-bundle-q143-02-target-player-discard-final`
(`c65f361d18fd5b138da311ebc2eb1e90d39a565edb0d4e8401e51f07224c920b`). No delta review was needed
for evidence-only corrections.

## Batch

Queue-v143 consolidated full gate `verify-adb7dc96-a59b-4bc0-baaa-41d82102735e`, exit 0: **13,449 passed / 0 failed / 1 ignored
across 21 suites**, covering all three queue-v143 families (9 cards;
`q143-01-unblockable-cant-block`..`q143-03-tap-target-player-lose-life`). The gate included
CardData, the dependency boundary, every package format check, all-target Clippy and the full Rust
suite. Product commit and remote SHA are recorded in `status.tsv` after delivery.

## Blockers and gaps

No blocked card and no partial admission. Mind Ravel's delayed draw is source-independent once
created; the empty-hand path proves the pinned ruling. Skull Fracture's flashback is exercised
from the graveyard with the exact printed cost and exile.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 115.1 (player target),
701.9 (discard), 603.7a-d and 503.1 (delayed next-upkeep trigger), 702.34a-d (flashback), 121.1
(draw). Manual/GUI acceptance is **N/A**; the cards reuse the shipped private hand-choice prompt.
