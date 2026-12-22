# q181-02-up-to-n-cant-block (3 cards)

## Selection

Queue-v181 family 2, three cards. The stable typed shape is one
`ApplyCombatRestriction(scope: Chosen((kind: Creature)), restriction: (cant_block: true))`
effect with optional `min: 0` targeting up to the printed maximum (three on the sorceries, two
on Markov Warlord's entry trigger); printed Haste where applicable. No new typed contract,
engine, protobuf, relay or client change.

Cards: Panic Attack; Unearthly Blizzard; Markov Warlord.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v181/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v181/families/q181-02-up-to-n-cant-block/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| c1346677-d89e-49d0-9819-08805f00bb64 | Panic Attack | {2}{R} | Sorcery | / | Up to three target creatures can't block this turn. | none |
| 3066802a-35d0-4e07-99e2-b495398d88b6 | Unearthly Blizzard | {2}{R} | Sorcery — Arcane | / | Up to three target creatures can't block this turn. | none |
| 2279005d-5434-49ce-b16a-212759c5775a | Markov Warlord | {5}{R} | Creature — Vampire Warrior | 4/4 | Haste / When this creature enters, up to two target creatures can't block this turn. | 2011-01-22: may target zero, one, or two creatures. 2011-01-22: the creatures can't block any creatures that turn, not just Markov Warlord. |

## Rules and clauses

CR 509.1b (a declaration of blockers is illegal when a restriction is disobeyed), 611.2a and
514.2 (until end of turn, expiring at cleanup), 115.1 (each chosen creature is a target),
603.6a (Markov Warlord's entry trigger), 702.10a-b (Haste) and 601.2f-h / 202.1 (exact printed
costs). Unearthly Blizzard's printed Arcane subtype does not change its spell effect
(CR 205.3).

Pinned rulings are dispositioned as follows:

- Markov Warlord 2011-01-22 ("You may target zero, one, or two creatures"): **EXERCISED** by
  `q181_up_to_n_cant_block_cards_allow_zero_one_and_legal_target_counts` (zero-target and
  one-target entry-trigger choices are accepted with the corresponding restrictions) and
  `q181_canary_cant_block_hardest_markov_warlord_restricts_up_to_two_on_entry` (two targets
  accepted; three targets rejected while the trigger stays pending).
- Markov Warlord 2011-01-22 ("The creatures can't block any creatures that turn, not just
  Markov Warlord"): **EXERCISED** by the same canary and by
  `q181_up_to_n_cant_block_cards_restriction_blocks_any_attacker_and_expires`, where a chosen
  creature is not offered as a blocker for a different attacker while an unchosen creature
  remains a legal blocker.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All three cast at their exact printed costs (Panic Attack and Unearthly Blizzard as
  Sorceries, Unearthly Blizzard preserving its Arcane subtype; Markov Warlord as a 4/4 Haste
  Vampire Warrior with the ability to attack the turn it enters), accept up to their printed
  maximum number of chosen target creatures, remove every chosen creature from legal block
  offers and reject forbidden block declarations while unchosen creatures remain legal
  (`q181_up_to_n_cant_block_cards_cast_at_exact_costs_and_restrict_chosen_creatures`,
  `q181_canary_cant_block_simplest_panic_attack_restricts_up_to_three_creatures`,
  `q181_canary_cant_block_hardest_markov_warlord_restricts_up_to_two_on_entry`).
- Zero-target and one-target uses are legal for all three (zero installs no restriction).
  Panic Attack and Unearthly Blizzard reject a cast with more than three targets atomically
  without spending mana; Markov Warlord rejects a three-target entry-trigger choice while the
  trigger remains pending, with no additional mana spent, the card on the battlefield and the
  opponent's life total unchanged
  (`q181_up_to_n_cant_block_cards_allow_zero_one_and_legal_target_counts`).
- The restriction applies to blocking any creature, is published as `Can't block`, and expires
  at cleanup (`q181_up_to_n_cant_block_cards_restriction_blocks_any_attacker_and_expires`).
- When two targets are chosen and one leaves before resolution, the surviving target remains
  restricted while an unmodified creature remains legal
  (`q181_up_to_n_cant_block_cards_keep_surviving_target_when_one_leaves`).
- All three reject underfunded casts atomically and reject a noncreature permanent as a target
  while preserving the artifact, hand/stack state, mana and both life totals
  (`q181_up_to_n_cant_block_cards_reject_underfunded_casts_and_noncreature_targets`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Panic Attack | Abandon the Post / Nightbird's Clutches `ApplyCombatRestriction(scope: Chosen(Creature), cant_block: true)` | Optional `min: 0, max: 3` targeting instead of max 2; printed {2}{R} Sorcery without flashback |
| Unearthly Blizzard | Panic Attack | Printed Sorcery — Arcane type line (types `["Sorcery", "Arcane"]`) and no other difference |
| Markov Warlord | Crossway Vampire entry trigger + Abandon the Post optional targeting, plus Haste | Printed max 2 optional targets, Haste keyword, printed {5}{R} 4/4 Vampire Warrior, trigger on line 2 |

All review maps cover the printed lines with `/faces/0/spell_effect/0`,
`/faces/0/targeting/groups/0`, `/faces/0/keywords` and, for Markov Warlord,
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0` and
`/faces/0/triggered_abilities/0/targeting/groups/0`, plus the
`ApplyCombatRestriction`/target-group/keyword primitive references and executable
scenario/registry test references.

## Canaries and tests

- Simplest canary: **Panic Attack**
  (`q181_canary_cant_block_simplest_panic_attack_restricts_up_to_three_creatures`).
- Hardest canary: **Markov Warlord**
  (`q181_canary_cant_block_hardest_markov_warlord_restricts_up_to_two_on_entry`).
- Family tests: `q181_up_to_n_cant_block_cards_cast_at_exact_costs_and_restrict_chosen_creatures`,
  `q181_up_to_n_cant_block_cards_allow_zero_one_and_legal_target_counts`,
  `q181_up_to_n_cant_block_cards_restriction_blocks_any_attacker_and_expires`,
  `q181_up_to_n_cant_block_cards_keep_surviving_target_when_one_leaves`,
  `q181_up_to_n_cant_block_cards_reject_underfunded_casts_and_noncreature_targets`.
- Registry: `mechanic_registry::q181_batch_a::q181_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q181_batch_a::q181_cant_block_cards_match_printed_shapes`,
  `mechanic_registry::q181_batch_a::q181_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v181/evidence/q181-red-canaries.log`, exit 101,
historical pre-definition run: all six canary identities failed with MissingCard before
definitions; the log predates final test-file cleanup and retains a removed-helper warning); simplest green
(`q181-green-simplest-2.log`, exit 0, 1/1); hardest green (`q181-green-hardest-2.log`, exit 0,
1/1); all six canaries green (`q181-green-canaries.log`, exit 0, 6/6); focused scenario green
(`scenario-tests.log`, exit 0, 22/22 across the three families); focused registry green
(`registry-tests.log`, exit 0, 5/5); preparation (`evidence-preparation.log`, exit 0) with
workspace formatting, canonical card IDs, conformance, all 27 exact focused tests, authoring
lint with `-D warnings`, 11 direct-RON review maps, and idempotent metadata Refresh; metadata
Refresh (`metadata-refresh.log`, exit 0) added 11 fingerprint rows and 11 checklist flips with no
unrelated fingerprint, fragment, exception or checklist drift.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. The restriction is public combat state; no hidden hand is looked at or revealed and
the chosen targets are announced at cast/trigger time. No new interactive, networking, privacy
or physical-identity surface changed beyond existing shared target/blocking prompts. Manual/GUI
acceptance is **N/A** beyond existing shared target and combat-restriction display. MTG
applicability: all three cards are Commander-legal, normal single-face printed cards; current CR
citations above govern their mechanics and Oracle text is the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q181-02-up-to-n-cant-block`, SHA-256
`92fafea48a17eac0a1677113e1dbd16f502165cf5fd056e45887fc98a7b2c7e3`: **changes required** —
(1) the six individual focused simplest/hardest green logs ran zero tests with a stale
removed-helper warning while preflight/family record claimed 1/1 or 3/3; (2) Markov Warlord's
over-max target rejection was misattributed to the allow-zero/one test and family wording while
that test's over-max branch was spell-only (non-blocking map cover claim for declared blocks).
Fixed: added an explicit Markov three-target entry-trigger rejection branch with pending-trigger,
card-on-battlefield, pool, life and stack assertions; added declared forbidden block rejection
assertions for every chosen creature in the shared cast test; reran the six exact fully-qualified
canary logs; corrected family/map/preflight wording. Round 2 delta review of frozen bundle
`round2-delta-review-bundle-q181-02-up-to-n-cant-block`, SHA-256
`2af247b58d6059b62c8e70522459be1e5812f13f710565cfc1e3f8cf371c611a`: **approved for reviewed
semantics**, no blocking defects or missing required evidence. Accepted non-blocking nit:
evidence-only post-delta wording narrowed the Markov over-max cover/family record to the opponent
life total unchanged (the controller life total is asserted in the canary and noncreature/
underfunded test) and narrowed the underfunded-cast cover life clause; no card definition, map
path or test semantics changed, so no further review was requested.

## Batch gate

`verify-9d0c6f2e-b378-4e10-81ea-0bc9e153e08a` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q181-01-etb-target-player-mill`..`q181-03-heroic-simple-effects` (11 cards): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy
and the full Rust suite. **14,280 passed / 0 failed / 1 ignored across 21 suites** (the 14,253
q180 baseline plus 27 new q181 tests: 22 scenario, 5 registry). Logs:
`build/campaign/queue-v181/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-9d0c6f2e-b378-4e10-81ea-0bc9e153e08a/summary.json`. Product
commit `ae7be8828af72f2a58f20facfbfb0d2730070dbb`; remote `origin/card-campaign` matched that
SHA after the push.
