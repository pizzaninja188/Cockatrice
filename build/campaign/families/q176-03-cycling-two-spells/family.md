# q176-03-cycling-two-spells (4 cards)

## Selection

Queue-v176 family 3, four cards. The stable typed shape is the identical printed `Cycling {2}`
hand-zone activated ability (`source_zone: Hand`, costs `[Mana("{2}"), DiscardSelf]`, effect
`Draw(count: 1)`, presentation line 2) plus one supported direct spell effect: Without Weakness
(`GrantKeywords(Indestructible)` on a target creature you control), Stinging Shot
(`PutCounters(MinusOneMinusOne, count: 3)` on a target creature with flying), Fend Off
(`PreventAllCombatDamageByTargetTurn` on a target creature), and Rebuild (untargeted
`ReturnAllToOwnersHand` of all artifacts). Shipped analogues: Ridge Rannet/Inferno Jet/Rejuvenate
hand-zone Cycling {2}, Adamant Will/Rush of Vitality `GrantKeywords(Indestructible)`, Scar
`PutCounters(MinusOneMinusOne)`, Maze of Ith `PreventAllCombatDamageByTargetTurn`, and
Aetherize/Sunderflock `ReturnAllToOwnersHand`. No new typed contract, engine, protobuf, relay or
client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v176/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v176/families/q176-03-cycling-two-spells/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| fffa9334-3576-4f70-9605-2ad062cdbc69 | Without Weakness | {1}{B} | Instant | Target creature you control gains indestructible until end of turn. / Cycling {2} |
| 7fd7d20d-d44c-443c-a2cf-320f39a3bec4 | Stinging Shot | {G} | Instant | Put three -1/-1 counters on target creature with flying. / Cycling {2} |
| fa8f3827-8cd9-4896-ab0c-26fecacceb40 | Fend Off | {1}{W} | Instant | Prevent all combat damage that would be dealt by target creature this turn. / Cycling {2} |
| 496999a7-a82a-45ea-9c4e-1b6aabc781cd | Rebuild | {2}{U} | Instant | Return all artifacts to their owners' hands. / Cycling {2} |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Without Weakness 0, Stinging Shot 0, Fend Off 1, Rebuild 1. Fend Off's 2008-10-01 ruling confirms
Cycling is an activated ability (not a spell), and Rebuild's 2019-06-14 ruling confirms artifact
cards not on the battlefield are not returned.

## Rulings and rules

CR 702.12 (indestructible until end of turn and cleanup expiry CR 611.2a/514.2), CR 115.1/601.2c
and 608.2b (targeting and stale targets), CR 122.1/122.6 (three -1/-1 counters), CR 702.9a
(flying target filter), CR 615.1a/615.3 (prevent all combat damage dealt by the captured creature
incarnation this turn), CR 111.1/400.3/400.7 (artifact creatures are artifacts; each returned card
moves to its owner's hand), CR 702.29a-b and 605.3a (Cycling {2} is a hand-zone activated ability
that discards this card as a cost and draws one card) and CR 118.3 (mana cost payment).

Every printed clause is **EXERCISED** by actual-card scenarios:

- All four printed Cycling {2} abilities activate from hand for exactly two generic mana, discard
  the card as a cost, draw exactly one card, leave the opponent's hand/library unchanged, reject
  one-mana underfunding and reject a second activation after the card was discarded
  (`q176_cycling_two_cards_cycle_for_exact_cost_and_draw_one`,
  `q176_cycling_two_cards_reject_underfunded_cycling_and_reuse`).
- Without Weakness casts for {1}{B} to grant indestructible to a controlled creature until
  cleanup, prevents Murder's destroy effect, expires at cleanup, rejects opponent/player targets and
  fizzles on a stale target (`q176_cycling_two_without_weakness_grants_indestructible_and_rejects_opponents`,
  `q176_cycling_two_spells_reject_underfunded_casts_wrong_targets_and_stale_targets`).
- Stinging Shot casts for {G} to put three -1/-1 counters on a flying target (5/5 becomes 2/2),
  leaves nonflying creatures untouched, rejects a nonflying target and fizzles on a stale target
  (`q176_cycling_two_stinging_shot_puts_three_minus_counters_on_flying_creature`,
  `q176_cycling_two_spells_reject_underfunded_casts_wrong_targets_and_stale_targets`).
- Fend Off casts for {1}{W}, prevents the targeted attacking creature's 2 combat damage so the
  blocker survives while the blocker's 2 damage still kills the attacker, accepts an opponent's
  creature as target and does not prevent noncombat Lightning Bolt damage, rejects a player target
  and fizzles on a stale target (`q176_canary_cycling_hardest_fend_off_prevents_combat_damage_and_cycles`,
  `q176_fend_off_targets_opponent_creature_and_does_not_prevent_noncombat_damage`,
  `q176_cycling_two_spells_reject_underfunded_casts_wrong_targets_and_stale_targets`).
- Rebuild casts for {2}{U} to return every battlefield artifact to its owner's hand (including a
  player-1-owned Ornithopter controlled by player 0), leaves nonartifact creatures and artifacts
  outside the battlefield untouched, and rejects a supplied target
  (`q176_canary_cycling_simplest_rebuild_returns_all_artifacts`,
  `q176_cycling_two_spells_reject_underfunded_casts_wrong_targets_and_stale_targets`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Without Weakness | Adamant Will `GrantKeywords(Indestructible)` + Inferno Jet hand-zone Cycling {2} | Instant {1}{B}; target must be a creature you control; cycling adds Draw 1 |
| Stinging Shot | Scar `PutCounters(MinusOneMinusOne)` + Curate/Plummet-style Flying target filter + Cycling {2} | Instant {G}; three counters on a single flying target |
| Fend Off | Maze of Ith `PreventAllCombatDamageByTargetTurn` + Cycling {2} | Instant {1}{W}; any creature target, not only an attacker; cycling adds Draw 1 |
| Rebuild | Aetherize/Sunderflock `ReturnAllToOwnersHand` + Cycling {2} | Instant {2}{U}; untargeted all-artifact filter; cycling adds Draw 1 |

All 12 batch review maps cover every printed Oracle line and declare the typed effects, targeting
definitions, cycling activation paths/costs and executable test references.

## Canaries and tests

- Simplest canary: **Rebuild** (`q176_canary_cycling_simplest_rebuild_returns_all_artifacts`).
- Hardest canary: **Fend Off** (`q176_canary_cycling_hardest_fend_off_prevents_combat_damage_and_cycles`).
- Family tests: `q176_cycling_two_cards_cycle_for_exact_cost_and_draw_one`,
  `q176_cycling_two_cards_reject_underfunded_cycling_and_reuse`,
  `q176_cycling_two_without_weakness_grants_indestructible_and_rejects_opponents`,
  `q176_cycling_two_stinging_shot_puts_three_minus_counters_on_flying_creature`,
  `q176_fend_off_targets_opponent_creature_and_does_not_prevent_noncombat_damage`,
  `q176_cycling_two_spells_reject_underfunded_casts_wrong_targets_and_stale_targets`.
- Registry: `mechanic_registry::q176_batch_a::q176_batch_identity_matches_the_pinned_bulk`,
  `q176_cycling_two_spells_match_printed_shapes`,
  `q176_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v176/evidence/q176-red-canaries.log`, exit 101, all 6
batch canaries missing card); simplest green 3/3 (`q176-green-simplest-canaries.log`, exit 0);
hardest green 3/3 (`q176-green-hardest-canaries.log`, exit 0); scenario green 20/20
(`scenario-tests.log`, exit 0); registry green 5/5 (`registry-tests.log`, exit 0); preparation
(`evidence-preparation.log`, exit 0) with all 25 exact tests, formatting, authoring lint and 12
map checks; metadata Refresh 12 rows/flips (`metadata-refresh.log`, exit 0).

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q176-03-cycling-two-spells`, SHA-256
`2e5da6a46f158de69b9b67c22cb206225fdf36df1d19599f97a43c36fb176aa1`: **changes required
(evidence only)**. No semantic or typed-shape correctness defect was found; definitions,
identities, maps, fingerprints, checklist flips and pinned source/rulings matched. Required
evidence gaps: (1) the Cycling reuse-rejection scenario retried with zero mana left after paying
`{2}`, so the rejection was confounded by insufficient mana; fixed by restoring two generic mana
before retrying and asserting rejection, pool retention, graveyard zone and empty stack; (2) the
Fend Off cleanup-expiry assertion was vacuous because Lightning Bolt killed the 2/2 target before
cleanup; fixed with a surviving 5/5 target, verifying noncombat damage of 3, the prevention still
present while the target remains on the battlefield, and the effect gone after cleanup. Accepted
non-blocking comment/attribution corrections (no product semantics changed): Rebuild's RON
comment now cites its pinned 2019-06-14 ruling rather than the 2008 Cycling ruling, and the
selection record's ruling SHA typo was corrected. Focused scenario 20/20, registry 5/5 and
preparation (25 exact tests, formatting, lint, 12 maps, refresh) reran green. Round 2 delta review
of `round2-delta-review-bundle-q176-03-cycling-two-spells`, SHA-256
`ac31348c1d4641148bf3571634b25b6e2c2e659b87f619278240603920bf61e4`: **approved for reviewed
semantics**, no blocking defects and no missing evidence; accepted non-blocking: none.

## Batch gate

`verify-5d4c0f3f-be25-416d-b351-80bc9975326a` PASS exit 0 via `build/campaign/run-final-gate.sh` on the reviewed committed tree,
one combined full gate covering `q176-01-protection-choice-spells`..`q176-03-cycling-two-spells`
(12 cards): Git diff check, CardData Check and dependency boundary, every package format check,
all-target Clippy and the full Rust suite. **14,158 passed / 0 failed / 1 ignored across 21
suites** (the 14,133 q175 baseline plus 25 new q176 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v176/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-5d4c0f3f-be25-416d-b351-80bc9975326a/summary.json`. Product commit
`029be729ebe76893b91fee555c0c814cbc53ee11`; remote `origin/card-campaign` matched that SHA after
the push.

## Acceptance

Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed beyond existing shared prompts/events. The combined batch gate passed as
recorded above.
