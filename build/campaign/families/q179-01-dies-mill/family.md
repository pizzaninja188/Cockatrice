# q179-01-dies-mill (6 cards)

## Selection

Queue-v179 family 1, six cards. The stable typed shape is a one-line `WhenSelfDies` trigger with
a single mill instruction: an untargeted `Mill { count, who }` (controller or each player) or a
single-target `MillTargetPlayer { count, target: (kind: AnyPlayer) }`. No new typed contract,
engine, protobuf, relay or client change.

Cards: Koma's Faithful; Returned Reveler; Forsaken Drifters; Burrowing Razormaw; Mindeye Drake;
Rotcrown Ghoul.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v179/revalidation.tsv` (all `PASS`; zero pinned rulings for each). Exact source JSON
and empty pinned-ruling snapshots live under
`build/campaign/queue-v179/families/q179-01-dies-mill/`. Pinned inputs: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 1d705d77-4b1a-4a17-b3b7-e502f2f6f6e6 | Koma's Faithful | {2}{B} | Creature — Elf Cleric | 3/1 | Lifelink / When this creature dies, each player mills three cards. | none |
| f90df69a-d53f-44b1-833a-5223d2e6c296 | Returned Reveler | {1}{B} | Creature — Zombie Satyr | 1/3 | When this creature dies, each player mills three cards. | none |
| 4e94f685-f392-40a8-8ad4-683351877fd9 | Forsaken Drifters | {3}{B} | Creature — Zombie | 4/2 | When this creature dies, mill four cards. | none |
| 8551e1df-47eb-419e-8dd2-e96b9a450912 | Burrowing Razormaw | {2}{G} | Creature — Beast | 4/2 | When this creature dies, mill four cards. | none |
| 6e33ec9a-e148-4aa6-bff8-b356c45fb369 | Mindeye Drake | {4}{U} | Creature — Drake | 2/5 | Flying / When this creature dies, target player mills five cards. | none |
| e9a420d4-a834-4a14-b874-1db96624d8ef | Rotcrown Ghoul | {4}{U} | Creature — Zombie | 3/3 | When this creature dies, target player mills five cards. | none |

## Rules and clauses

CR 603.6c/603.10a (a dies trigger looks back in time when the creature leaves the battlefield),
700.4 (dies means put into a graveyard from the battlefield), 701.17a-b (mill the top N cards;
a short library mills every remaining card), 115.1/601.2c (target player is announced when the
targeted trigger is put on the stack), 608.2b (stale target), 702.9a-b (flying), 702.15a-b
(lifelink), 119.3 and 121.1 (mill is not draw; no life change) and 111.10 (none of these
creatures create tokens). All six cards have no pinned card-specific ruling; the pinned bulk is
the exact Oracle authority.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All six cast at their exact printed costs and keep their printed bodies and keywords
  (Koma's Faithful 3/1 Lifelink, Mindeye Drake 2/5 Flying, the others keywordless), preserving
  the caster's hand, opponent hand, both libraries and life totals
  (`q179_dies_mill_cards_cast_at_exact_costs_and_have_printed_bodies`).
- All six reject an underfunded cast atomically without spending mana or moving the card, and
  exiling the creature does not trigger its dies ability or mill any library
  (`q179_dies_mill_cards_reject_underfunded_casts_and_do_not_trigger_on_exile`).
- Forsaken Drifters and Burrowing Razormaw mill exactly the top four cards of their controller's
  library; Koma's Faithful and Returned Reveler mill exactly three cards from each player's
  library; Mindeye Drake and Rotcrown Ghoul target either player and mill that player's top five
  cards. Each case checks the exact card destinations and graveyard membership, the next library
  card staying in place, the dying card in its owner's graveyard, empty stack and pending
  triggers, both life totals at 20, and that the out-of-scope player's hand, graveyard,
  battlefield and library are unchanged (for each-player mill, both hands, opponent battlefield
  and both life totals are checked) (`q179_dies_mill_cards_mill_exactly_their_printed_cards`).
- Mindeye Drake and Rotcrown Ghoul reject a non-player creature object and an out-of-game player
  as trigger targets atomically while the pending trigger remains, stack stays empty and
  libraries are untouched; a subsequent legal player target mills exactly five cards
  (`q179_dies_mill_targeted_cards_reject_illegal_targets`).
- Every card exercised with a two-card library mills as many cards as possible (two), leaving
  empty libraries without over-milling, preserving out-of-scope zones and both life totals,
  with stack and pending triggers empty
  (`q179_dies_mill_cards_mill_as_much_as_possible_when_library_is_short`).
- Koma's Faithful's lifelink is exercised by an unblocked attack: it deals 3 to the defender
  and gains its controller 3 life (`q179_komas_faithful_lifelink_gains_life_when_dealing_damage`).
- Canaries: Forsaken Drifters (simplest) and Mindeye Drake (hardest, targeted player + Flying)
  (`q179_canary_dies_mill_simplest_forsaken_drifters_mills_four`,
  `q179_canary_dies_mill_hardest_mindeye_drake_mills_target_player_five`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Koma's Faithful | Forsaken Drifters `WhenSelfDies -> Mill`; Kwende / lifelink keyword cards | `Mill(count: 3, who: EachPlayer)`, Lifelink, printed 2B 3/1 |
| Returned Reveler | Koma's Faithful trigger | No keyword, printed 1B 1/3 Zombie Satyr |
| Forsaken Drifters | Laboratory Brute `Mill(count: 4)` effect with `WhenSelfDies` trigger | `Mill(count: 4)`, printed 3B 4/2 |
| Burrowing Razormaw | Forsaken Drifters | Printed 2G 4/2 Beast |
| Mindeye Drake | Returned Centaur / Watcher of the Wayside `MillTargetPlayer` | `WhenSelfDies` trigger, count 5, any player, Flying, printed 4U 2/5 |
| Rotcrown Ghoul | Mindeye Drake | No keyword, printed 4U 3/3 Zombie |

All review maps cover the printed lines with `/faces/0/keywords`,
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0`, and the effect/filter
primitive references (`Mill`, `MillTargetPlayer`, `PlayerRecipient::EachPlayer`,
`TargetKind::AnyPlayer`) plus executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Forsaken Drifters**
  (`q179_canary_dies_mill_simplest_forsaken_drifters_mills_four`).
- Hardest canary: **Mindeye Drake**
  (`q179_canary_dies_mill_hardest_mindeye_drake_mills_target_player_five`).
- Family tests: `q179_dies_mill_cards_cast_at_exact_costs_and_have_printed_bodies`,
  `q179_dies_mill_cards_reject_underfunded_casts_and_do_not_trigger_on_exile`,
  `q179_dies_mill_cards_mill_exactly_their_printed_cards`,
  `q179_dies_mill_targeted_cards_reject_illegal_targets`,
  `q179_dies_mill_cards_mill_as_much_as_possible_when_library_is_short`,
  `q179_komas_faithful_lifelink_gains_life_when_dealing_damage`.
- Registry: `mechanic_registry::q179_batch_a::q179_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q179_batch_a::q179_dies_mill_creatures_match_printed_shapes`,
  `mechanic_registry::q179_batch_a::q179_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v179/evidence/q179-red-canaries.log`, exit 101, all
six final canaries failed with MissingCard before definitions); simplest green
(`q179-green-simplest-1.log`, exit 0, 1/1); hardest green (`q179-green-hardest-1.log`, exit 0,
1/1); all six canaries green (`q179-green-canaries.log`, exit 0, 6/6); focused scenario green
(`scenario-tests.log`, exit 0, 20/20 across the three families); focused registry green
(`registry-tests.log`, exit 0, 5/5); preparation (`evidence-preparation.log`, exit 0) with
workspace formatting, canonical card IDs, conformance, all 25 exact focused tests, authoring
lint with `-D warnings`, 14 direct-RON review maps, and idempotent metadata Refresh; metadata
Refresh (`metadata-refresh.log`, exit 0) added 14 fingerprint rows and 14 checklist flips with
no unrelated fingerprint, fragment, exception or checklist drift. `git diff --check` PASS at
freeze; independent review and the combined batch gate are pending at freeze time.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. Mill reveals no cards; target-player mill chooses one public player target at trigger
placement and moves public graveyard cards; no hidden-information or privacy surface changed
beyond the existing shared player-target and zone-event paths. Manual/GUI acceptance is **N/A**:
no interactive, networking, privacy or physical-identity surface changed beyond existing shared
target prompts and zone events. MTG applicability: all six cards are Commander-legal, normal
single-face printed cards; current CR citations above govern their mechanics and Oracle text is
the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q179-01-dies-mill`, SHA-256
`bfdc43f9ae12bf3f54baed057f4a04f650c5552de2efdafc85ca198a14f42739`: **changes required (missing
evidence only)**, no blocking definition/map/identity defect. Fixes: added
`q179_dies_mill_targeted_cards_reject_illegal_targets` proving both targeted cards reject a
non-player object and an out-of-game player atomically while the pending trigger remains, stack
is empty and libraries are untouched before a legal target mills five; added the opponent-hand
preservation assertion to the cast/body test; added graveyard-list membership, empty
stack/pending-trigger, both-life-total and out-of-scope hand/graveyard/battlefield/library
assertions to the exact-mill and short-library tests. Accepted non-blocking nit fixed: corrected
Forsaken Drifters' copy-from comment. Reran focused scenario 20/20 (exit 0), focused registry
5/5 (exit 0) and preparation (exit 0; 25 exact tests, lint, maps, refresh). Round 2 delta review
of bundle `round2-delta-review-bundle-q179-01-dies-mill`, SHA-256
`f3ac18bbe027efadfab87873c9464653ae5018f1d112a84c4997144e4f6ef325`: **approved for reviewed
semantics**, no blocking defects or missing evidence. Accepted non-blocking nits fixed: aligned
the Forsaken Drifters copy-from table row to Laboratory Brute and refreshed `preflight.md`
counts to 20/20 scenario and 25 focused tests. No third review round opened.

## Batch gate

`verify-58d6f524-7877-4221-a5c8-7bb08a6dbb10` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q179-01-dies-mill`..`q179-03-named-self-search` (14 cards): Git diff check, CardData
Check and dependency boundary, every package format check, all-target Clippy and the full Rust
suite. **14,228 passed / 0 failed / 1 ignored across 21 suites** (the 14,203 q178 baseline plus
25 new q179 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v179/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-58d6f524-7877-4221-a5c8-7bb08a6dbb10/summary.json`. Product
commit `9d55a9db51214002c89b63b60bce8f7500aa2cd8`; remote `origin/card-campaign` matched that
SHA after the push.
