# q173-01-named-etb-search (4 cards)

## Selection

Queue-v173 family 1, four cards. The stable typed shape is a `WhenSelfEntersBattlefield`
triggered ability whose resolution is a typed `Choose(optional: true)` branch around one
`SearchLibrary` step (`filter: exact_name: Some(<printed card name>)`, `zones: Fixed([Library])`,
`reveal: true`, `selection_bounds: min 0 max 1`). Each card also carries its printed simple
keyword/ability: Flying on Screaming Seahawk, Haste plus `{1}{R}` +1/+0 self-pump on Avarax,
First strike on Daru Cavalier, and `{T}` one damage to any target on Embermage Goblin. Shipped
analogues: Tempest Hawk's optional exact-name search program (with `may fail to find` bounds),
Pyre Charger's `{1}{R}` +1/+0 pump, Prodigal Pyromancer's `{T}` any-target ping and the shipped
keywords. No new typed contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v173/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v173/families/q173-01-named-etb-search/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 02b5ea0b-c0a3-4213-9064-e688190fca5e | Screaming Seahawk | {4}{U} | Creature — Bird | 2/2 | Flying / When this creature enters, you may search your library for a card named Screaming Seahawk, reveal it, put it into your hand, then shuffle. |
| 2e1deb7e-d40d-437e-b817-b66132d2d1d6 | Avarax | {3}{R}{R} | Creature — Beast | 3/3 | Haste / When this creature enters, you may search your library for a card named Avarax, reveal it, put it into your hand, then shuffle. / {1}{R}: This creature gets +1/+0 until end of turn. |
| ba0291ad-09ea-4fee-baa9-7778fbbb6ba7 | Daru Cavalier | {3}{W} | Creature — Human Soldier | 2/2 | First strike / When this creature enters, you may search your library for a card named Daru Cavalier, reveal it, put it into your hand, then shuffle. |
| f6e75db5-b119-4401-942c-bbaeeb694761 | Embermage Goblin | {3}{R} | Creature — Goblin Wizard | 1/1 | When this creature enters, you may search your library for a card named Embermage Goblin, reveal it, put it into your hand, then shuffle. / {T}: This creature deals 1 damage to any target. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Screaming Seahawk 1, Avarax 0, Daru Cavalier 0, Embermage Goblin 0. Screaming Seahawk's
2004-10-04 ruling states "The 'If you do' means 'If you search'." — the search choice and
failure to find remain one optional search action.

## Rulings and rules

CR 603.6a (enters trigger), CR 115.1d/608.2c-d (the named card is chosen during resolution, not
targeted), CR 701.23 (search; a filtered hidden-zone search may fail to find), CR 701.20
(reveal), CR 701.24 (shuffle), CR 702.9a-b (Flying), CR 702.7a-b (First strike), CR 702.10a-b
(Haste), CR 602.1/602.2 (activated abilities), CR 118.3 (tap cost), CR 120.3 (damage),
CR 611.2c/613.4c (until-end-of-turn pump) and CR 514.2 (cleanup expiry).

Every printed clause is **EXERCISED** by actual-card scenario evidence:

- All four cast at their exact printed costs (`{4}{U}`, `{3}{R}{R}`, `{3}{W}`, `{3}{R}`), keep
  their printed 2/2, 3/3, 2/2, 1/1 bodies, and have only their printed keywords (Flying on
  Screaming Seahawk, Haste on Avarax, First strike on Daru Cavalier, none on Embermage Goblin).
- Each enters trigger offers an optional search choice with no library cards in the prompt; the
  search branch offers only **your own** library card whose exact printed name is that card's
  name (other names and an opponent's same-name copy are excluded), reveals the chosen card
  publicly, puts it into your hand and shuffles exactly once.
- Declining moves no card and does not shuffle; choosing to search with no matching card may fail
  to find while still shuffling once.
- Avarax pays `{1}{R}` for exactly +1/+0 until cleanup (with printed Haste); Embermage Goblin
  requires a target, rejects a missing target atomically, cannot tap while summoning sick, and
  after untapping pays `{T}` to deal exactly 1 damage to a player or creature.

## The stable typed shape

Screaming Seahawk maps line 1 to `/faces/0/keywords` (`Flying`) and line 2 to
`/faces/0/triggered_abilities/0` (`presentation: OracleLines([2])`,
`trigger: WhenSelfEntersBattlefield`, `program` with one optional `Choose` branch whose body is
one `Perform(SearchLibrary(exact_name, zones: Library, reveal: true, selection_bounds: 0..1))`).
Avarax has line 1 `/faces/0/keywords` (`Haste`), line 2 the same trigger program at
`OracleLines([2])`, and line 3 `/faces/0/activated_abilities/0` (`OracleLines([3])`,
`costs: [Mana("{1}{R}")]`, `effect: [PumpTarget(power: 1, toughness: 0, subject: Source)]`).
Daru Cavalier has line 1 `/faces/0/keywords` (`First strike`) and line 2 the same trigger
program. Embermage Goblin has line 1 the same trigger program (`OracleLines([1])`) and line 2
`/faces/0/activated_abilities/0` (`OracleLines([2])`, `costs: [Tap]`,
`effect: [DamageTarget(amount: 1, target: (kind: AnyTarget))]`). The trigger does not target
(`targeting: None`, `may: false`); only the resolution choice is private until the revealed card
is selected.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Screaming Seahawk | Tempest Hawk optional exact-name search program | Printed 4U, 2/2 Bird body, Flying, ETB (not combat-damage) trigger, searches for Screaming Seahawk |
| Avarax | Screaming Seahawk trigger program + Pyre Charger self-pump + Haste | Printed 3RR, 3/3 Beast, Haste, `{1}{R}` +1/+0 activated ability, searches for Avarax |
| Daru Cavalier | Screaming Seahawk trigger program | Printed 3W, 2/2 Human Soldier, First strike, searches for Daru Cavalier |
| Embermage Goblin | Screaming Seahawk trigger program + Prodigal Pyromancer ping | Printed 3R, 1/1 Goblin Wizard, `{T}` deals 1 to any target, searches for Embermage Goblin |

## Canaries and tests

- Simplest canary: **Screaming Seahawk** — casts `{4}{U}`, is a 2/2 Flyer, searches only its
  exact-name copy, reveals it to hand and shuffles.
- Hardest canary: **Embermage Goblin** — casts `{3}{R}`, searches for its exact-name copy, then
  taps for 1 damage to any target after summoning sickness.
- Remaining cards: **Avarax** and **Daru Cavalier** (same trigger program with their printed
  keyword/pump differences).
- `scenario q173_batch_a::q173_canary_simplest_screaming_seahawk_searches_named_card`
- `scenario q173_batch_a::q173_canary_hardest_embermage_goblin_searches_and_pings`
- `scenario q173_batch_a::q173_named_etb_search_cards_match_printed_costs_bodies_and_keywords`
- `scenario q173_batch_a::q173_named_etb_search_cards_find_only_their_named_card`
- `scenario q173_batch_a::q173_named_etb_search_cards_may_decline_without_searching`
- `scenario q173_batch_a::q173_named_etb_search_may_fail_to_find_and_still_shuffles`
- `scenario q173_batch_a::q173_named_etb_search_cards_exercise_avarax_pump_and_embermage_ping`
- `mechanic_registry::q173_batch_a::q173_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q173_batch_a::q173_named_etb_search_matches_printed_programs`
- `mechanic_registry::q173_batch_a::q173_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v173/evidence/q173-red-canaries.log`, exit 101): all six
  simplest/hardest canaries failed with `MissingCard` before any q173 definition existed
  (0 passed / 6 failed).
- Focused simplest green (`q173-green-simplest-canaries.log`, exit 0): **3/3**.
  Focused hardest green (`q173-green-hardest-canaries.log`, exit 0): **3/3**.
- Focused final green after all 25 definitions: scenario **19/19**
  (`q173-green-scenario.log`, exit 0) and registry **6/6** (`q173-green-registry.log`, exit 0).
- Preparation (`../../queue-v173/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 25 exact focused tests,
  authoring lint with `-D warnings`, 25 direct-RON review maps with executable test references,
  and idempotent metadata Refresh. Earlier failed attempts are retained
  (`evidence-preparation-attempt1..4.log` / `.exit`).
- Metadata Refresh (`metadata-refresh.log`, exit 0): 25 fingerprint rows and 25 checklist flips
  across the batch; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`), `git diff --check` (`diff-check.log`), and
  map-evidence subset (`map-evidence-subset.log`) are recorded before freeze; independent review
  and the combined batch gate are pending at freeze time.
- Round 1 review required one evidence correction: the Embermage Goblin missing-target
  rejection is now attempted on the owner's next main phase after summoning sickness clears
  (snapshot/atomic rejection, then a legal creature ping), so the rejection independently proves
  target legality rather than summoning sickness; the decline test now also asserts that no
  card is revealed. The focused scenario and registry suites, preparation checks and metadata
  refresh were rerun after this test-only delta (`evidence-preparation.log`, exits 0).

## Presentation, privacy, targets and choices

All four line mappings are in their review maps; each printed keyword/ability maps to its typed
field and line. The search choice is a private resolution choice (`ResolutionBranch` /
`LibrarySearch`, with candidate IDs hidden from opponents) and the chosen card is publicly
revealed before moving to hand; the exact-name search does not target. Avarax's pump has no
target; Embermage Goblin's any-target damage chooses one public player/creature/planeswalker/
battle target and rechecks it at resolution through the shared damage path. No new interactive,
networking, privacy or physical-identity surface exists beyond these shared prompts; manual/GUI
acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.6a, 115.1d/608.2c-d, 701.23, 701.20, 701.24,
702.9a-b, 702.7a-b, 702.10a-b, 602.1/602.2, 118.3, 120.3, 611.2c/613.4c and 514.2. No
production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q173-01-named-etb-search`, SHA-256
`9da8d373a4a1484b9177d543ef2f34e9aa77c8001c8a8989690427001dd369fc`): **changes required
(evidence only)** — the Embermage Goblin missing-target check was performed while the creature was
still summoning sick, so it did not independently prove target legality. No production definition,
map or metadata change was requested. Round 2 delta review (frozen bundle
`round2-delta-review-bundle-q173-01-named-etb-search`, SHA-256
`7c0f95cf3c77399d5b18d3e6e783a548698e435c56e75484806e561c2e065f90`): **PASS — approved for
reviewed semantics**, no blocking defects after moving the missing-target rejection to the
owner's next main phase (untapped, non-sick, atomic state preservation, then a legal creature
ping) and adding the no-reveal assertion to the decline test; accepted the remaining non-blocking
observation that the reveal card name is derived from the resolved target (the registry test
independently pins every literal printed name). Card definitions, maps, registry tests and
pinned source/rulings were unchanged across the delta; focused scenario (19/19) and registry
(6/6), preparation and metadata Refresh logs were refreshed (exit 0).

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
