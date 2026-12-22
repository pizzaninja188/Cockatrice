# q173-02-single-card-tutor-spells (15 cards)

## Selection

Queue-v173 family 2, fifteen cards. The stable typed shape is one direct spell
`SpellEffectKind::SearchLibrary` (`who: Controller`, `optional: false`, `count: 1`,
`zones: Fixed([Library])`, `destination: Hand`, `shuffle: true`, `reveal: true`) whose optional
`filter: ZoneCardFilter` is the printed characteristic predicate. All fifteen cards have exactly
one Oracle line and no printed keywords, targets, triggers or activated abilities. The parameter
is the filter: `card_type` (`Planeswalker`, `Creature`, `Artifact`, `Enchantment`, `Instant`,
`Sorcery`, `Land`, `BasicLand`), `required_subtypes` (`Mercenary`, `Arcane`, `Equipment`,
`Dragon`, `Gate`, `Forest`, `Plains`), `required_supertypes` (`Legendary`), `is_color: Blue`,
and pure-OR `any_of` combinations (Aura|Equipment, BasicLand|Gate, Forest|Plains,
Instant|Sorcery). Shipped analogues: Lay of the Land and Map the Frontier's direct
`SearchLibrary` hand searches and native pure-OR filters, plus the shipped hybrid mana cost
contract for Safewright Quest's `{G/W}`. No new typed contract, engine, protobuf, relay or client
change. `Trapmaker's Snare` has the same shape but is not selected because the live registry has
no Trap-subtype card to serve as a positive real-card search fixture; no engine capability is
missing and no blocker row is added.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v173/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v173/families/q173-02-single-card-tutor-spells/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Printed filter | Oracle text |
|---|---|---|---|---|---|
| 652bfa31-b2eb-4cba-850f-1db02a83bb35 | Call the Gatewatch | {2}{W} | Sorcery | planeswalker card | Search your library for a planeswalker card, reveal it, put it into your hand, then shuffle. |
| 910ff092-7c9d-49d3-a6df-497683e45bbd | Cateran Summons | {B} | Sorcery | Mercenary card | Search your library for a Mercenary card, reveal that card, put it into your hand, then shuffle. |
| 58dde1b0-bb01-4f72-9408-21c0404c1cfd | Eerie Procession | {2}{U} | Sorcery — Arcane | Arcane card | Search your library for an Arcane card, reveal that card, put it into your hand, then shuffle. |
| 4acb6612-54e8-428d-acb6-c7259a5ad6a8 | Eladamri's Call | {G}{W} | Instant | creature card | Search your library for a creature card, reveal that card, put it into your hand, then shuffle. |
| 422e1869-134f-463d-9fa1-86b66a998b3e | Fabricate | {2}{U} | Sorcery | artifact card | Search your library for an artifact card, reveal it, put it into your hand, then shuffle. |
| 57c9ff89-dd30-467b-bb3e-499eeea8cb94 | Idyllic Tutor | {2}{W} | Sorcery | enchantment card | Search your library for an enchantment card, reveal it, put it into your hand, then shuffle. |
| 86cebe2a-95e7-4f22-99cc-e805aeaf347e | Merchant Scroll | {1}{U} | Sorcery | blue instant card | Search your library for a blue instant card, reveal that card, put it into your hand, then shuffle. |
| 2ecf7771-8061-4710-ad2e-80b092ae0b4b | Open the Armory | {1}{W} | Sorcery | Aura or Equipment card | Search your library for an Aura or Equipment card, reveal it, put it into your hand, then shuffle. |
| f38e43b6-9a8c-4f6a-bd1c-d5c4913a28a1 | Open the Gates | {G} | Sorcery | basic land or Gate card | Search your library for a basic land card or Gate card, reveal it, put it into your hand, then shuffle. |
| 003c48d4-0303-4970-8637-47ae060385aa | Safewright Quest | {G/W} | Sorcery | Forest or Plains card | Search your library for a Forest or Plains card, reveal it, put it into your hand, then shuffle. |
| c4f7cdb7-aef9-4ab8-995b-4e5180d47214 | Sarkhan's Triumph | {2}{R} | Instant | Dragon creature card | Search your library for a Dragon creature card, reveal it, put it into your hand, then shuffle. |
| f02682f0-26c0-4032-9df3-273b6a45d0a8 | Solve the Equation | {2}{U} | Sorcery | instant or sorcery card | Search your library for an instant or sorcery card, reveal it, put it into your hand, then shuffle. |
| d9abda7e-6ca2-42ea-ab24-c542e57014f1 | Steelshaper's Gift | {W} | Sorcery | Equipment card | Search your library for an Equipment card, reveal that card, put it into your hand, then shuffle. |
| ee24bf27-484d-4e1c-998e-6a74e3d3f6c4 | Sylvan Scrying | {1}{G} | Sorcery | land card | Search your library for a land card, reveal it, put it into your hand, then shuffle. |
| 4f2adfd0-c8ab-4bcc-ae55-cb0e798aec7f | Time of Need | {1}{G} | Sorcery | legendary creature card | Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Cateran Summons 1, Eladamri's Call 1, Merchant Scroll 1; all other twelve 0. The three
2004-10-04 rulings state that because the search requires cards with certain characteristics, the
searcher need not find a card if they do not want to — matching the printed "may fail to find"
hidden-zone rule.

## Rulings and rules

CR 701.23 (search and failing to find in a hidden zone), CR 701.20 (reveal), CR 701.24 (shuffle),
CR 601.2 (casting and cost payment), CR 105.2/202.2 (color and card type predicates), CR 205.3i
and 305.6 (basic land and Gate subtypes), CR 205.4a/205.4b (legendary supertype), and CR 107.4e
(hybrid `{G/W}` can be paid with either half).

Every printed clause is **EXERCISED** by actual-card scenario evidence for all fifteen cards:

- Each casts for its exact printed cost and mana value (including either `{G}` or `{W}` half for
  Safewright Quest's `{G/W}`), moves to the graveyard, leaves no mana in the pool and accepts
  no colorless-only payment (atomic rejection, card stays in hand, stack empty).
- Each resolution offers a private `LibrarySearch` choice (min 0, max 1 for the direct filtered
  search), with only matching card IDs from the caster's own library; every positive fixture
  for its printed type/subtype/supertype/color/OR-branch is offered and every distractor
  (including a same-name card in the opponent's library) is excluded.
- The chosen card is publicly revealed, moves to hand, leaves the library, and the library
  shuffles exactly once; all unchosen candidates and distractors remain in the library.
- With no matching card present, the resolution still finishes after the player may fail to
  find, shuffles once and moves no card to hand.
- Safewright Quest accepts either hybrid half; Merchant Scroll excludes a blue sorcery and a red
  instant; Open the Armory accepts both Aura and Equipment branches; Open the Gates accepts both
  basic land and Gate; Solve the Equation accepts both instant and sorcery; Time of Need requires
  both legendary and creature; Sarkhan's Triumph requires both Dragon and creature.

## The stable typed shape

Each card has no keywords, static, triggered or activated abilities, no `spell_program`, no
targeting and exactly one `spell_effect[0] = SearchLibrary` with:
`who: Controller`, `optional: false`, `count: 1`, `filter: Some(<printed ZoneCardFilter>)`,
`zones: Fixed([Library])`, `destination: Hand`, `shuffle: true`, `reveal: true`, and
`selection_bounds: None` (direct legacy search). All fifteen review maps map line 1 to
`/faces/0/spell_effect/0`, declare `SpellEffectKind::SearchLibrary`, and list the executable
fixtures for the parameter test, colored-cost rejection, fail-to-find/shuffle, identity,
typed search shape and fingerprint. The filter leaves are flat (pure OR) and the single-branch
predicates map one-to-one to the printed Oracle phrase.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Sylvan Scrying | Lay of the Land direct hand search | Printed `{1}{G}` Sorcery, wider `card_type: Land` filter (not BasicLand), 1-card mandatory filtered search |
| Open the Armory | Lay of the Land + native pure-OR filter | `{1}{W}`, any_of Aura|Equipment subtypes |
| Open the Gates | Lay of the Land + native pure-OR filter | `{G}`, any_of BasicLand|Gate |
| Safewright Quest | Lay of the Land + native pure-OR filter | `{G/W}` hybrid cost, any_of Forest|Plains |
| Solve the Equation | Lay of the Land + native pure-OR filter | `{2}{U}`, any_of Instant|Sorcery |
| Merchant Scroll | Lay of the Land + multi-leaf filter | `{1}{U}`, `card_type: Instant` AND `is_color: Blue` |
| Sarkhan's Triumph | Lay of the Land + multi-leaf filter | `{2}{R}` Instant, `card_type: Creature` AND required_subtypes Dragon |
| Time of Need | Lay of the Land + multi-leaf filter | `{1}{G}`, `card_type: Creature` AND required_supertypes Legendary |
| Call the Gatewatch / Fabricate / Idyllic Tutor / Steelshaper's Gift / Cateran Summons / Eerie Procession / Eladamri's Call | Lay of the Land direct hand search | Printed cost/type and single printed type/subtype filter |

## Canaries and tests

- Simplest canary: **Sylvan Scrying** — casts `{1}{G}`, filters land cards, reveals the chosen
  land to hand and shuffles.
- Hardest canary: **Open the Armory** — casts `{1}{W}`, accepts both `any_of` Aura and Equipment
  branches while excluding a plain artifact, reveals the Equipment and shuffles.
- Remaining thirteen cards: the full parameter test covers every printed filter, cast cost,
  colored-cost rejection, fail-to-find/shuffle path and identity/fingerprint assertion.
- `scenario q173_batch_a::q173_canary_simplest_sylvan_scrying_searches_a_land`
- `scenario q173_batch_a::q173_canary_hardest_open_the_armory_searches_aura_or_equipment`
- `scenario q173_batch_a::q173_single_card_tutor_spells_cast_and_filter_each_printed_clause`
- `scenario q173_batch_a::q173_single_card_tutor_spells_require_printed_colored_costs`
- `scenario q173_batch_a::q173_single_card_tutor_spells_may_fail_to_find_and_still_shuffle`
- `scenario q173_batch_a::q173_safewright_quest_accepts_either_hybrid_half`
- `mechanic_registry::q173_batch_a::q173_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q173_batch_a::q173_single_card_tutor_spells_match_printed_search`
- `mechanic_registry::q173_batch_a::q173_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v173/evidence/q173-red-canaries.log`, exit 101): all six
  simplest/hardest canaries failed with `MissingCard` before any q173 definition existed.
- Focused simplest green (`q173-green-simplest-canaries.log`, exit 0): **3/3**.
  Focused hardest green (`q173-green-hardest-canaries.log`, exit 0): **3/3**.
- Focused final green after all 25 definitions: scenario **19/19** and registry **6/6**
  (`q173-green-scenario.log`, `q173-green-registry.log`, both exit 0).
- Preparation (`../../queue-v173/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 25 exact focused tests,
  authoring lint with `-D warnings`, 25 direct-RON review maps with executable test references,
  and idempotent metadata Refresh. Earlier failed attempts are retained.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 25 fingerprint rows and 25 checklist flips
  across the batch; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit, `git diff --check`, and map-evidence subset are recorded before freeze;
  independent review and the combined batch gate are pending at freeze time.

## Presentation, privacy, targets and choices

All fifteen are single-line direct SearchLibrary spells with no targets. Candidate library card
IDs are private to the searching controller (`LibrarySearch`), and the chosen card is publicly
revealed before it moves to hand; the opponent's library is never searched. No new interactive,
networking, privacy or physical-identity surface exists beyond the shared search prompt;
manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 701.23, 701.20, 701.24, 601.2, 105.2/202.2,
205.3i/305.6, 205.4a-b and 107.4e. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q173-02-single-card-tutor-spells`, SHA-256
`9e6958b0e6905aac9eb632dc396b6049472d972fa93e60a3dfb31b8631e2e082`):
**APPROVED for reviewed semantics**, no blocking defects, no missing required evidence and no
non-blocking nits. The reviewer verified all 110 manifest hashes, recomputed all 15 fingerprints,
checked exact printed costs/types/filters (including Safewright Quest's hybrid halves and every
pure-OR branch), player scope, privacy, fail-to-find/shuffle, colored-cost rejection, map
coverage and test/registry expectations. No semantic rework and no delta round were required.

Batch gate `verify-db85c613-88f6-410c-919e-4f528bcf4444` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q173-01-named-etb-search`..`q173-03-embalm-graveyard-copies` (25 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,068 passed / 0 failed / 1 ignored across 21 suites** (the 14,043 q172 baseline plus 25 new
q173 tests: 19 scenario, 6 registry). Logs:
`build/campaign/queue-v173/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-db85c613-88f6-410c-919e-4f528bcf4444/summary.json`. Product commit
`ce6d915aa99ab775053c5f14c91dc0d113623681`; remote `origin/card-campaign` matched that SHA after
the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or
physical-identity surface changed.
