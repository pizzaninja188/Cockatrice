# q179-03-named-self-search (4 cards)

## Selection

Queue-v179 family 3, four cards. The stable typed shape is a one-line
`WhenSelfEntersBattlefield` trigger with a single optional flat
`SearchLibrary(filter: Some((exact_name: <printed name>)), optional: true, count: 3, reveal: true)`
effect: the controller may decline; choosing to search offers only their own library cards
whose printed name is exactly this card's name, up to three, reveals the chosen cards, moves
them to hand and shuffles once. No new typed contract, engine, protobuf, relay or client change.

Cards: Squadron Hawk; Nesting Wurm; Skyshroud Sentinel; Howling Wolf.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v179/revalidation.tsv` (all `PASS`; zero pinned rulings for each). Exact source JSON
and empty pinned-ruling snapshots live under
`build/campaign/queue-v179/families/q179-03-named-self-search/`. Pinned inputs: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 00ab9841-934f-4a66-a98d-68d01661b1c9 | Squadron Hawk | {1}{W} | Creature — Bird | 1/1 | Flying / When this creature enters, you may search your library for up to three cards named Squadron Hawk, reveal them, put them into your hand, then shuffle. | none |
| 3160dada-d59f-4f23-8420-ba14f9df7514 | Nesting Wurm | {4}{G}{G} | Creature — Wurm | 4/3 | Trample / When this creature enters, you may search your library for up to three cards named Nesting Wurm, reveal them, put them into your hand, then shuffle. | none |
| 4f437f42-1ac5-4681-9b16-4eae9f49bb22 | Skyshroud Sentinel | {2}{G} | Creature — Elf | 1/1 | When this creature enters, you may search your library for up to three cards named Skyshroud Sentinel, reveal them, put them into your hand, then shuffle. | none |
| d95d0b24-2e6f-4f61-8668-26effeaaf2fb | Howling Wolf | {2}{G}{G} | Creature — Wolf | 2/2 | When this creature enters, you may search your library for up to three cards named Howling Wolf, reveal them, put them into your hand, then shuffle. | none |

## Rules and clauses

CR 603.6a (enters trigger), 115.1d/608.2c-d (the named cards are chosen during resolution, not
targeted), 701.20 (reveal), 701.23a-b (search; a filtered hidden-zone search may fail to find),
701.24 (shuffle), 702.9a-b (flying), 702.19 (trample), and 119.3 and 121.1 (no life or draw
change). All four cards have no pinned card-specific ruling; the pinned bulk is the exact Oracle
authority.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All four cast at their exact printed costs, keep their printed bodies and keywords (Flying on
  Squadron Hawk, Trample on Nesting Wurm, none on Skyshroud Sentinel/Howling Wolf), offer the
  optional search branch, and decline with no reveal, no shuffle, no library or hand change
  (`q179_named_self_search_cards_cast_at_exact_costs_with_printed_bodies`,
  `q179_named_self_search_cards_may_decline_without_searching`).
- Choosing to search offers `LibrarySearch` with bounds 0..3 and only the controller's own
  exact-name copies (other names and an opponent's same-name card excluded); choosing three
  reveals exactly those three, moves them to hand, leaves other copies/distractors/opponent
  copies in place and shuffles exactly once
  (`q179_named_self_search_cards_find_up_to_three_named_copies`).
- All four accept choosing zero, one or two of the offered copies, proving "up to three" rather
  than exactly three, with exact reveal counts, destinations and one shuffle
  (`q179_named_self_search_cards_accept_zero_one_or_two_choices`).
- Choosing to search with no matching cards may fail to find while still shuffling once and
  revealing nothing (`q179_named_self_search_cards_may_fail_to_find_and_still_shuffle`).
- Submitting a differently named own card or the opponent's same-name copy is rejected
  atomically, leaving the search pending; a legal candidate then completes it
  (`q179_named_self_search_rejects_non_candidate_selection`).
- Canaries: Skyshroud Sentinel (simplest) and Squadron Hawk (hardest, Flying plus search)
  (`q179_canary_named_search_simplest_skyshroud_sentinel_finds_three_copies`,
  `q179_canary_named_search_hardest_squadron_hawk_finds_three_copies`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Squadron Hawk | Giant Harbinger optional flat `SearchLibrary` trigger + Tempest Hawk exact-name filter | Exact-name filter, `count: 3`, `reveal: true`, printed 1W 1/1 Bird with Flying |
| Nesting Wurm | Squadron Hawk | Printed 4GG 4/3 Wurm, Trample, exact name Nesting Wurm |
| Skyshroud Sentinel | Squadron Hawk | Printed 2G 1/1 Elf, no keyword, exact name Skyshroud Sentinel |
| Howling Wolf | Squadron Hawk | Printed 2GG 2/2 Wolf, no keyword, exact name Howling Wolf |

All review maps cover the printed keyword/trigger lines with `/faces/0/keywords`,
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0`, the
`SearchLibrary`/`TriggerCondition::WhenSelfEntersBattlefield`/keyword primitive references, and
executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Skyshroud Sentinel**
  (`q179_canary_named_search_simplest_skyshroud_sentinel_finds_three_copies`).
- Hardest canary: **Squadron Hawk**
  (`q179_canary_named_search_hardest_squadron_hawk_finds_three_copies`).
- Family tests: `q179_named_self_search_cards_cast_at_exact_costs_with_printed_bodies`,
  `q179_named_self_search_cards_find_up_to_three_named_copies`,
  `q179_named_self_search_cards_accept_zero_one_or_two_choices`,
  `q179_named_self_search_cards_may_decline_without_searching`,
  `q179_named_self_search_cards_may_fail_to_find_and_still_shuffle`,
  `q179_named_self_search_rejects_non_candidate_selection`.
- Registry: `mechanic_registry::q179_batch_a::q179_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q179_batch_a::q179_named_self_search_creatures_match_printed_shapes`,
  `mechanic_registry::q179_batch_a::q179_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v179/evidence/q179-red-canaries.log`, exit 101, all
six final canaries failed with MissingCard before definitions); simplest green
(`q179-green-simplest-3.log`, exit 0, 1/1); hardest green (`q179-green-hardest-3.log`, exit 0,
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
and line. The optional search branch and library search choice are controller-private resolution
prompts; candidates come only from the searching controller's own library and are not revealed
when the choice is offered; selected cards are publicly revealed before moving to hand, and the
library is shuffled once. No new interactive, networking, privacy or physical-identity surface
changed beyond the existing shared search prompt and reveal events. Manual/GUI acceptance is
**N/A**: existing shared search/reveal prompts are unchanged. MTG applicability: all four cards
are Commander-legal, normal single-face printed cards; current CR citations above govern their
mechanics and Oracle text is the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q179-03-named-self-search`, SHA-256
`d43559da7b206cd78fbce5c0dea01f2b26238f217a6e03af79bee94542244620`: **approved for reviewed
semantics**, no blocking defects, missing evidence or non-blocking nits. No delta review needed.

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
