# q142-01-pay-life-regenerate

Three black creatures whose shared typed shape is one activated ability with a fixed
`PayLife(amount: N)` cost and `Regenerate(subject: Source)`. Cudgel Troll ships the same
regeneration effect with a mana cost; Greed and Elvish Passage ship `PayLife` as an activation
cost. No shipped card combines the two, but both nodes are existing typed support.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Deepwood Ghoul | `d99cd2d0-32b8-4edc-8089-557c48dd4be0` | `{2}{B}` | Creature — Zombie | 2/1 | Pay 2 life: Regenerate this creature. |
| Marrow Bats | `f20d96cc-3949-4888-a909-c7d67c4d31c7` | `{4}{B}` | Creature — Bat Skeleton | 4/1 | Flying / Pay 4 life: Regenerate this creature. |
| Mischievous Poltergeist | `c12b5b9a-a46e-4635-8603-62c2ca5ee58e` | `{2}{B}` | Creature — Spirit | 1/1 | Flying / Pay 1 life: Regenerate this creature. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v142/families/q142-01-pay-life-regenerate/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. All three have an
empty pinned ruling list.

## The stable typed shape

1. `activated_abilities[0].costs == [AbilityCost::PayLife { amount: N }]` with the printed 1, 2 or
   4 life (CR 118.4/119.4; a player cannot pay more life than their current total).
2. `activated_abilities[0].effect == [SpellEffectKind::Regenerate { subject: EffectSubject::Source }]`
   (CR 701.19a-b: a regeneration shield replaces lethal destruction and is consumed once).
3. Marrow Bats and Mischievous Poltergeist print `Flying` on line 1; the ability maps to line 2.
   Deepwood Ghoul has no keyword and maps its ability to line 1.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Deepwood Ghoul | Cudgel Troll's `Regenerate(subject: Source)` + Greed's `PayLife` cost shape | `{2}{B}` 2/1; cost is exactly 2 life, not mana |
| Marrow Bats | Deepwood Ghoul + the printed `Flying` keyword | `{4}{B}` 4/1; cost is exactly 4 life; line 2 ability |
| Mischievous Poltergeist | Deepwood Ghoul + the printed `Flying` keyword | `{2}{B}` 1/1; cost is exactly 1 life; line 2 ability |

## Canaries and tests

- Simplest canary: **Deepwood Ghoul** — pays exactly two life, creates one shield, then survives a
  lethal marked-damage state with the shield consumed, the creature tapped and damage cleared.
- Hardest canary: **Marrow Bats** — the four-life payment plus the printed flying keyword.
- Tests: `tricerules-core/tests/scenario/q142_batch_a.rs`:
  - `q142_pay_life_regenerate_canary_deepwood_ghoul_pays_two_and_survives_destruction`
  - `q142_pay_life_regenerate_canary_hardest_marrow_bats_pays_four_and_keeps_flying`
  - `q142_pay_life_regenerate_cards_pay_their_printed_life_and_keep_their_keywords`
  - `q142_pay_life_regenerate_cards_reject_a_payment_below_the_printed_amount` (Deepwood and
    Marrow; Mischievous Poltergeist is the documented **N/A** one-life case)
- Registry: `tricerules-cards/tests/q142_batch_a.rs` identity, fingerprint and
  `q142_pay_life_cards_match_the_printed_activation_and_keywords`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `deepwood_ghoul.ron` absent:
  `MissingCard("deepwood_ghoul")`, exit 101 — `build/campaign/queue-v142/evidence/q142-01-red.log`.
- Focused green: **14/14** batch scenarios and **5/5** registry tests
  (`q142-scenario-green.log`, `q142-registry-green.log`).
- Preflight: formatting, focused Clippy on both test packages, full direct-RON evidence check
  (4,200 maps), metadata Check, and `git diff --check` all exit 0.
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`card-data-59ad09fe-0f0d-448f-a727-78fd4f467c8b`).

## Review

Independent read-only review of frozen bundle `review-bundle-q142-01-pay-life-regenerate`
(SHA-256 `bb2a78d3fe41ccafc00f760c6aaf164ce0d48c7c0cd574a01d4e2d7441fe52c0`): **APPROVED**, no
blocking correctness defects. Accepted evidence/wording nits fixed without a delta review:
- the scenario now asserts the life payment immediately after activation and again after
  resolution, so activation-time charging is explicit;
- the per-card loop now exercises lethal destruction, shield consumption, tap and damage clearing
  for all three cards, not only Deepwood Ghoul;
- the family record qualifies the one-life N/A as normal-play/current-engine behavior (a future
  can't-lose effect would create a testable 0-life state);
- the red-log note now quotes `MissingCard("deepwood_ghoul")` and no longer implies the frozen
  test line numbers.

Deferred optional coverage recorded as accepted nits: a map-level identity citation (identity is
covered by `q142_batch_identity_matches_the_pinned_bulk`) and reproducing the empty preflight logs
(the final gate is the delivery evidence).

## Batch

Queue-v142 consolidated full gate `verify-87afd9fa-e6c4-4ce7-aec8-e90336fa7578`, exit 0:
**13,427 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v142 families
(9 cards; `q142-01-pay-life-regenerate`..`q142-03-damage-self`). Product commit `12fce0f76`;
remote `12fce0f766064bd96d54b464f801f4c5249b5682`. The gate ran on the frozen reviewed tree and
the product commit captures those exact bytes.

## Blockers and gaps

No blocked card and no partial admission. The one-life payment cannot be tested for
insufficient-life rejection in normal play while the player is still alive; that path is **N/A**
rather than a missing feature.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 602.1/602.2 (activation
and printed cost), 118.4/119.4 (paying life), 701.19a-b (regeneration shield) and 702.9a-b
(flying). Manual/GUI acceptance is **N/A**; the cards reuse the shipped activated-regeneration
prompt and shield behavior.
