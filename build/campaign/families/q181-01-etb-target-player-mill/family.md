# q181-01-etb-target-player-mill (3 cards)

## Selection

Queue-v181 family 1, three cards. The stable typed shape is one
`WhenSelfEntersBattlefield` trigger with one
`MillTargetPlayer(count: N, target: (kind: AnyPlayer))`; printed keyword and one source-only
activated blocking restriction where printed. No new typed contract, engine, protobuf, relay or
client change.

Cards: Merrow Witsniper; Desperate Bloodseeker; Drownyard Amalgam.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v181/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v181/families/q181-01-etb-target-player-mill/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 79f8378a-fb50-4178-be53-b6926bc1cba5 | Merrow Witsniper | {U} | Creature — Merfolk Rogue | 1/1 | When this creature enters, target player mills a card. | none |
| de8d7cad-02c7-43f1-896e-eaa73f016ada | Desperate Bloodseeker | {1}{B} | Creature — Vampire | 2/2 | Lifelink / When this creature enters, target player mills two cards. | none |
| 2378d6fc-b6ba-4a44-b951-5698ed507e4c | Drownyard Amalgam | {4}{U} | Creature — Zombie Horror | 3/6 | When this creature enters, target player mills three cards. / {2}{U}: This creature can't be blocked this turn. | none |

## Rules and clauses

CR 603.6a (enters-the-battlefield trigger), 115.1 (target player chosen when the trigger is put
on the stack), 701.17a-b (mill that player's library; a short library mills as many cards as
possible without losing), 608.2b (a stale/illegal target check), 702.15a-b (lifelink), 601.2f-h
(exact printed mana cost), 602.1/602.2 (activated ability and printed activated cost), 509.1b
(a declared block must obey the blocking restriction) and 611.2a/514.2 (until-end-of-turn
restriction expires at cleanup). No card has a pinned ruling.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All three cast at their exact printed costs with printed bodies, keywords and types, accept a
  legal target player (both the controller and the opponent are exercised for every card;
  nonexistent target players are rejected while the trigger remains pending), and mill exactly
  the printed count from the chosen player's top library into that player's graveyard while
  preserving the other library, both hands and both life totals
  (`q181_etb_mill_cards_cast_at_exact_costs_and_mill_both_player_scopes`).
- Merrow Witsniper mills a card (one) and leaves the next card on top
  (`q181_canary_etb_mill_simplest_merrow_witsniper_mills_one_card`);
  Desperate Bloodseeker is a Lifelink 2/2 that mills two
  (`q181_etb_mill_cards_cast_at_exact_costs_and_mill_both_player_scopes`);
  Drownyard Amalgam mills three and leaves the fourth card on top
  (`q181_canary_etb_mill_hardest_drownyard_amalgam_mills_three_and_becomes_unblockable`).
- Short libraries mill only the available cards and never change life totals: Merrow Witsniper
  against an empty library and Drownyard Amalgam against a two-card library
  (`q181_etb_mill_cards_mill_short_libraries_without_losing`).
- All three reject an underfunded cast atomically with no mana spent, the card left in hand, no
  stack/trigger entry, and unchanged libraries, hands and life totals
  (`q181_etb_mill_cards_reject_underfunded_casts_atomically`).
- Drownyard Amalgam's `{2}{U}` activated ability pays the exact cost, publishes
  `Can't be blocked` on the source only (an ordinary attacker remains blockable, a declared
  block against the source is rejected, and combat is left intact), and expires at cleanup
  (`q181_canary_etb_mill_hardest_drownyard_amalgam_mills_three_and_becomes_unblockable`,
  `q181_drownyard_amalgam_activated_ability_restricts_only_itself_and_expires`); a missing blue
  mana activation is rejected atomically without spending mana.
- Lifelink on Desperate Bloodseeker is the shipped keyword only; no combat damage is asserted
  here because the shared keyword contract is unchanged and the card tests assert the printed
  keyword in both scenario and registry tests.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Merrow Witsniper | Homarid Explorer / Watcher of the Wayside `MillTargetPlayer(count, AnyPlayer)` trigger | Printed count 1, printed {U} 1/1 Merfolk Rogue, no extra effect |
| Desperate Bloodseeker | Merrow Witsniper + Lifelink keyword | Printed count 2, Lifelink, printed {1}{B} 2/2 Vampire, trigger on line 2 |
| Drownyard Amalgam | Homarid Explorer mill trigger + Blockade Runner `ApplyCombatRestriction(scope: Source, cant_be_blocked: true)` | Printed count 3, printed {4}{U} 3/6 Zombie Horror, activated cost {2}{U} without tap on printed line 2 |

All review maps cover the exact printed lines with `/faces/0/triggered_abilities/0`,
`/faces/0/triggered_abilities/0/effect/0`, `/faces/0/keywords` and, for Drownyard Amalgam,
`/faces/0/activated_abilities/0`, `/faces/0/activated_abilities/0/effect/0` and the
`MillTargetPlayer`/`ApplyCombatRestriction`/keyword primitive references plus executable
scenario/registry test references.

## Canaries and tests

- Simplest canary: **Merrow Witsniper**
  (`q181_canary_etb_mill_simplest_merrow_witsniper_mills_one_card`).
- Hardest canary: **Drownyard Amalgam**
  (`q181_canary_etb_mill_hardest_drownyard_amalgam_mills_three_and_becomes_unblockable`).
- Family tests: `q181_etb_mill_cards_cast_at_exact_costs_and_mill_both_player_scopes`,
  `q181_etb_mill_cards_mill_short_libraries_without_losing`,
  `q181_etb_mill_cards_reject_underfunded_casts_atomically`,
  `q181_drownyard_amalgam_activated_ability_restricts_only_itself_and_expires`.
- Registry: `mechanic_registry::q181_batch_a::q181_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q181_batch_a::q181_etb_mill_creatures_match_printed_shapes`,
  `mechanic_registry::q181_batch_a::q181_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v181/evidence/q181-red-canaries.log`, exit 101,
historical pre-definition run: all six canary identities failed with MissingCard before
definitions; the log predates final test-file cleanup and retains a removed-helper warning); simplest green
(`q181-green-simplest-1.log`, exit 0, 1/1); hardest green (`q181-green-hardest-1.log`, exit 0,
1/1); all six canaries green (`q181-green-canaries.log`, exit 0, 6/6); focused scenario green
(`scenario-tests.log`, exit 0, 22/22 across the three families); focused registry green
(`registry-tests.log`, exit 0, 5/5); preparation (`evidence-preparation.log`, exit 0) with
workspace formatting, canonical card IDs, conformance, all 27 exact focused tests, authoring
lint with `-D warnings`, 11 direct-RON review maps, and idempotent metadata Refresh; metadata
Refresh (`metadata-refresh.log`, exit 0) added 11 fingerprint rows and 11 checklist flips with no
unrelated fingerprint, fragment, exception or checklist drift.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. Milling moves public top-library cards to public graveyards; no hidden hand is
revealed and the activation only publishes a public combat restriction. No new interactive,
networking, privacy or physical-identity surface changed beyond existing shared target/mill/
block-restriction prompts. Manual/GUI acceptance is **N/A** beyond existing shared prompts and
public zone/combat display. MTG applicability: all three cards are Commander-legal, normal
single-face printed cards; current CR citations above govern their mechanics and Oracle text is
the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q181-01-etb-target-player-mill`, SHA-256
`11fccba84ca7f0313339250b999dcf50dcab0cdb5c2b1280ef4370f3223c4e9b`: **changes required** —
(1) the six individual focused simplest/hardest green logs ran zero tests (`running 0 tests`,
stale removed-helper warning) while preflight/family record claimed 1/1 or 3/3; (2) Drownyard
Amalgam's two-card short-library map cover claimed "without zone changes" and the family record
overclaimed graveyard preservation in the both-player-scope test (non-blocking provenance note
for the historical red log). Fixed: reran all six exact fully-qualified canary tests (each log now
1 passed with no stale warning), corrected the map covers and family wording, and updated
preflight counts/provenance wording. Round 2 delta review of frozen bundle
`round2-delta-review-bundle-q181-01-etb-target-player-mill`, SHA-256
`34f7a214c0434cd5dc1de9b7cedd1f180c79aec9bf037772e44da1569b7220ee`: **approved for reviewed
semantics**, no blocking defects or missing required evidence. Accepted non-blocking nit:
individual quiet canary logs do not print the test name itself; exact full names are recorded in
preflight, the 6/6 aggregate canary log and `evidence-preparation.log`.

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
