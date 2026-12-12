# q143-03-tap-target-player-lose-life

Three permanents whose shared typed shape is one `{T}` activated ability with
`TargetPlayerLosesLife(amount: 1, target: AnyPlayer)`. Acolyte of Xathrid ships the same effect
with an added mana cost; these are the no-mana variants. Blightspeaker adds the shipped Defiant
Falcon Rebel tutor, Cackling Imp the printed flying keyword, and Onyx Goblet the artifact type.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Blightspeaker | `0d16e52a-a7d0-4850-b49d-99f7978133e4` | `{1}{B}` | Creature — Human Rebel Cleric | 1/1 | {T}: Target player loses 1 life. / {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle. |
| Cackling Imp | `adc8c55c-8fbe-4e07-b1be-8cb796db3d8a` | `{2}{B}{B}` | Creature — Imp | 2/2 | Flying / {T}: Target player loses 1 life. |
| Onyx Goblet | `3e070d7a-6a1e-4cce-b196-73f4052c049c` | `{2}{B}` | Artifact | — | {T}: Target player loses 1 life. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v143/families/q143-03-tap-target-player-lose-life/`, copied from the pinned
bulk SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**0 / 0 / 1**.

## Rulings

- **Onyx Goblet** (2008-10-01): a colored artifact is otherwise an ordinary artifact; its color
  matters only to effects that care about color. The implementation keeps `types: ["Artifact"]`
  and the black mana cost; no artifact-specific special case is needed.

## The stable typed shape

1. `activated_abilities[0] == { costs: [Tap], effect: [TargetPlayerLosesLife { amount: 1,
   target: (kind: AnyPlayer) }] }` (CR 602.1/602.2, 107.5, 118.3, 119.3). The tap cost is paid on
   activation; the target loses life and the source taps.
2. Cackling Imp prints `Flying` on line 1 and maps the ability to line 2.
3. Blightspeaker's second ability is `{4}, {T}: SearchLibrary(filter: NonlandPermanent, Rebel,
   max_mana_value: 3, destination: Battlefield { tapped: false })` (CR 701.23a-b, 701.24). A
   filtered search may fail to find and still shuffles.
4. Onyx Goblet is an artifact, so it has no summoning-sickness restriction on its `{T}` ability;
   the two creatures use the normal creature rule.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Blightspeaker | Acolyte of Xathrid's life loss + Defiant Falcon's Rebel tutor | `{1}{B}` 1/1; first ability has no mana cost; tutor costs `{4}` and caps at 3 |
| Cackling Imp | Acolyte of Xathrid's life loss | `{2}{B}{B}` 2/2; no mana in the ability; printed flying |
| Onyx Goblet | Acolyte of Xathrid's life loss | `{2}{B}` artifact; no mana in the ability |

## Canaries and tests

- Simplest canary: **Onyx Goblet** — the same ability can target either player and the artifact
  pays only its tap cost.
- Hardest canary: **Blightspeaker** — two activated abilities, the `{T}` life loss and the `{4}`
  Rebel tutor with subtype and mana-value bounds.
- Tests: `tricerules-core/tests/scenario/q143_batch_a.rs`:
  - `q143_life_canary_simplest_onyx_goblet_targets_either_player`
  - `q143_life_canary_hardest_blightspeaker_tutors_a_capped_rebel`
  - `q143_life_blightspeaker_fails_to_find_and_still_shuffles`
  - `q143_life_cards_tap_for_the_printed_life_loss_and_keywords`
  - `q143_life_cards_reject_activation_while_tapped`
  - `q143_life_blightspeaker_rejects_activation_without_the_printed_mana`
- Registry: `tricerules-cards/tests/q143_batch_a.rs` identity, fingerprint and
  `q143_life_cards_match_the_printed_tap_ability_and_tutor`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `onyx_goblet.ron` absent: `MissingCard("onyx_goblet")`, exit 101 —
  `build/campaign/queue-v143/evidence/q143-canary-red.log`.
- Final focused green: scenario **17/17** and registry **5/5**
  (`q143-scenario-green.log`, `q143-registry-green.log`).
- Preflight: formatting, focused Clippy on both test packages, direct-RON evidence check,
  metadata Check and `git diff --check` all exit 0.
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`card-data-19d81277-a23c-4e53-b734-a57a396c247e`).

## Review

Independent read-only review of frozen bundle `review-bundle-q143-03-tap-target-player-lose-life`
(SHA-256 `ea89b843994723a30140e28833f6ab90414de993c6bf0523bd18acb5e8617200`): **APPROVED**, no
blocking correctness defects. Round 1 identified two required-evidence gaps, closed before the
gate: immediate activation-time tap assertions (including a second activation while the first is
on the stack), a Blightspeaker fail-to-find-and-still-shuffle scenario, and a mana-value-4 Rebel
boundary. The review also requested the Onyx Goblet color assertion, now present.

Delta review of the final bundle (`review-bundle-q143-03-tap-target-player-lose-life-final`,
SHA-256 `fdb2bc43b9017518d51a791573bc8c200e2dc92324df0ea2c2e0cd016aebfebe`): **APPROVED**, both
named evidence gaps closed with no semantic drift. Remaining nits were accepted as non-blocking:
the shuffle is proved through the engine log rather than a library-order comparison; the
second-activation rejection asserts only `is_err()`; "life loss is not damage" and noncreature
Rebel handling rely on the typed node and the shipped Defiant Falcon analogue.

## Batch

Queue-v143 consolidated full gate `verify-adb7dc96-a59b-4bc0-baaa-41d82102735e`, exit 0: **13,449 passed / 0 failed / 1 ignored
across 21 suites**, covering all three queue-v143 families (9 cards;
`q143-01-unblockable-cant-block`..`q143-03-tap-target-player-lose-life`). The gate included
CardData, the dependency boundary, every package format check, all-target Clippy and the full Rust
suite. Product commit and remote SHA are recorded in `status.tsv` after delivery.

## Blockers and gaps

No blocked card and no partial admission. The tutor's above-cap and non-Rebel exclusions are
proved with registered library cards; the failed `{4}` activation proves the cost is paid
atomically. Onyx Goblet has no summoning-sickness path (artifact), so that case is **N/A**.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 602.1/602.2 and 107.5
(activation and tap cost), 118.3 (cost paid on activation), 119.3 (life loss is not damage),
701.23/701.24 (filtered search and shuffle), 702.9a-b (flying). Manual/GUI acceptance is **N/A**;
the cards reuse the shipped activated-ability and library-search prompts.
