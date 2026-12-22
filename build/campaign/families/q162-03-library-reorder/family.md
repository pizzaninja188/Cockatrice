# q162-03-library-reorder (8 cards)

## Selection

Queue-v162 family 3, eight cards. The stable typed shape is one private top-library look and
any-order top reorder: `SpellEffectKind::LibraryPartition { count: N, top_min: N, top_max:
Some(N), kind: Look }`, held by an enters-the-battlefield trigger, an activated ability, or a
spell, plus each card's printed companion text. Shipped analogues: Sage Aven / Sage Owl / Spire
Owl (four-card `Look` ETB trigger); Sage of Days / Gutless Plunderer (private `Look`
continuation); Dissolve (counter-then-rider ordering); Benthic Behemoth (`Evasion::Landwalk
{ Island }`); Secluded Steppe (EntersTapped plus blue land mana); Glitterfang / Clay Revenant
(`ReturnToOwnersHand(subject: Source)`); Gilt-Leaf Seer and Aven Fateshaper extend the same
`Look` primitive to activated and spell holders. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v162/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| dbdf3c82-b0fc-479c-acce-f7e60be3a2b1 | Inkfathom Divers | {3}{U}{U} | Creature — Merfolk Soldier | 3/3 | Islandwalk / When this creature enters, look at the top four cards of your library, then put them back in any order. |
| ef893585-246c-4028-bd2b-14ac51ce29be | Sage of Epityr | {U} | Creature — Human Wizard | 1/1 | When this creature enters, look at the top four cards of your library, then put them back in any order. |
| 739d93c4-8d7b-4a54-bb6e-1d283e333392 | Aven Fateshaper | {6}{U} | Creature — Bird Wizard | 4/5 | Flying / When this creature enters, look at the top four cards of your library, then put them back in any order. / {4}{U}: Look at the top four cards of your library, then put them back in any order. |
| 58838588-13d5-4948-babf-d09cc59d76a1 | Crystal Seer | {4}{U} | Creature — Vedalken Wizard | 2/2 | When this creature enters, look at the top four cards of your library, then put them back in any order. / {4}{U}: Return this creature to its owner's hand. |
| 42d121a2-5266-483a-ab16-e0a8073cd6a3 | Halimar Depths |  | Land | / | This land enters tapped. / When this land enters, look at the top three cards of your library, then put them back in any order. / {T}: Add {U}. |
| eab27405-f590-40b7-ad7c-0e6c52410c0a | Gilt-Leaf Seer | {2}{G} | Creature — Elf Shaman | 2/2 | {G}, {T}: Look at the top two cards of your library, then put them back in any order. |
| 613b824e-39d1-4c6e-a19c-c915abdc860b | Index | {U} | Sorcery | / | Look at the top five cards of your library, then put them back in any order. |
| b58d7a20-4bcd-4c33-8cda-955362525f48 | Discombobulate | {2}{U}{U} | Instant | / | Counter target spell. Look at the top four cards of your library, then put them back in any order. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v162/families/q162-03-library-reorder/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
0 / 0 / 0 / 0 / 0 / 0 / 0 / 0 (none of the eight has a card-specific ruling).

## Rulings and rules

Governing CR concepts: CR 701.20e (look privately at the top cards), CR 401.4 (library order),
CR 609.3 (short library), CR 603.6a (entry trigger), CR 702.14a-c (islandwalk), CR 702.9a-b
(flying), CR 614.1d/614.12 (enters tapped), CR 605.1a/605.3b (halimar mana ability), CR 602.1/602.2
(activated abilities and costs), CR 701.6 (counter target spell), CR 115.1a/601.2c (spell target),
CR 608.2b (stale sole target removes the spell before its rider) and CR 608.2c (printed order:
counter, then look). There are no pinned card-specific rulings; the rules are exercised as
follows:

- **Privacy**: every look/prerogative choice uses `ChoiceKind::LibraryLook` with
  `public_reveal: None`, deciding player is the controller of the spell/ability/ETB trigger, and
  candidates are exactly the top N cards; the tests assert the private look and that no card moves
  to a graveyard.
- **Exact counts**: Inkfathom Divers/Sage of Epityr/Aven Fateshaper/Crystal Seer look at four,
  Halimar Depths three, Gilt-Leaf Seer two, Index five, Discombobulate four; the submitted
  reverse order restores the original top order, and Index on a two-card library looks at only the
  two available cards (CR 609.3).
- **Inkfathom Divers islandwalk**: actual card casts as 3/3 Merfolk Soldier and cannot be blocked
  while the defending player controls an Island (CR 702.14a-c, verified by rejected block with
  `evasion` error and `blockers_declared == false`).
- **Aven Fateshaper**: actual card is a 4/5 flying Bird Wizard; its entry trigger and its
  `{4}{U}` activated ability both park the private look at four, the activation pays the printed
  cost and leaves the source on the battlefield untapped.
- **Crystal Seer**: actual card's entry look resolves, then `{4}{U}` returns the source to its
  owner's hand and leaves the battlefield.
- **Halimar Depths**: playing it puts it onto the battlefield tapped and parks the three-card
  look; its `{T}` mana ability adds one blue mana without using the stack.
- **Gilt-Leaf Seer**: paying the printed `{G}, {T}` cost activates the two-card private look and
  leaves the creature tapped.
- **Discombobulate**: actual card counters the targeted spell before parking the private look at
  four; the countered spell is in its owner's graveyard and the controller's life total is
  unchanged. A battlefield creature is rejected atomically as a target without spending mana;
  when a Counterspell removes the targeted spell from the stack first, Discombobulate fizzles
  without parking the look and the library is unchanged.

## The stable typed shape

Every card uses `LibraryPartition { count: N, top_min: N, top_max: Some(N), kind: Look }`:

- `inkfathom_divers`: `evasions: [Landwalk(land_subtype: "Island")]` and one
  `WhenSelfEntersBattlefield` trigger (line 2) with count 4.
- `sage_of_epityr`: one `WhenSelfEntersBattlefield` trigger (line 1) with count 4.
- `aven_fateshaper`: `keywords: [Flying]`; ETB trigger (line 2) count 4; `{4}{U}` activated
  ability (line 3, costs `[Mana("{4}{U}")]`) count 4.
- `crystal_seer`: ETB trigger (line 1) count 4; `{4}{U}` activated ability (line 2) with
  `ReturnToOwnersHand(subject: Source)`.
- `halimar_depths`: `EntersTapped(affected: Self_)` (line 1); ETB trigger (line 2) count 3;
  `{T}` activated ability (line 3) `ProduceMana(options: [(u: 1)])`.
- `gilt-leaf_seer`: `{G}, {T}` activated ability (line 1, costs `[Mana("{G}"), Tap]`) count 2.
- `index`: spell effect (line 1) count 5.
- `discombobulate`: spell effect `[CounterTargetSpell(spell_filter: ()), LibraryPartition(count:
  4, ...)]` with one target group `min 1, max 1, effect_indices [0]`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Inkfathom Divers | Sage Aven's four-card Look trigger; Benthic Behemoth's Island landwalk | 3/3 `{3}{U}{U}` Merfolk Soldier; Islandwalk line 1, trigger line 2 |
| Sage of Epityr | Sage Owl's four-card Look trigger | 1/1 `{U}` Human Wizard without Flying; trigger is line 1 |
| Aven Fateshaper | Sage Aven's trigger; same `LibraryPartition` Look on an activated ability | 4/5 `{6}{U}` Bird Wizard with Flying and `{4}{U}` activated look at line 3 |
| Crystal Seer | Sage Aven's trigger; Clay Revenant/Glitterfang `ReturnToOwnersHand(subject: Source)` | 2/2 `{4}{U}` Vedalken Wizard with a `{4}{U}` self-return activation |
| Halimar Depths | Secluded Steppe's EntersTapped and blue mana ability; Sage Aven's Look at count 3 | `{T}: Add {U}` instead of cycling/colorless; added three-card ETB look |
| Gilt-Leaf Seer | Sage Aven's `LibraryPartition` Look primitive on an activated ability | 2/2 `{2}{G}` Elf Shaman; `{G}, {T}` cost and count 2 |
| Index | Sage Aven's `LibraryPartition` Look primitive on a spell | `{U}` Sorcery with count 5 |
| Discombobulate | Dissolve's counter-then-rider ordering + Sage Aven's four-card Look | `{2}{U}{U}` Instant; rider is private look at four instead of scry 1 |

## Canaries and tests

- Simplest canary: **Sage of Epityr** — cast, park the private look at four, keep all four, submit
  a new order, and assert the final top order, private look and empty graveyard.
- Hardest canary: **Aven Fateshaper** — cast, resolve the entry look at four, then pay `{4}{U}` to
  park the same private look from an activated ability without tapping or moving the source.
- Remaining cards: Inkfathom Divers (islandwalk + ETB look), Crystal Seer (ETB look + self-return
  activation), Halimar Depths (enters tapped + blue mana ability + three-card look), Gilt-Leaf
  Seer (`{G}, {T}` two-card look), Index (five-card spell look and short library), Discombobulate
  (counter-then-look, illegal target and stale target fizzle).
- `scenario q162_batch_a::q162_canary_simplest_sage_of_epityr_looks_privately_and_reorders_four`
- `scenario q162_batch_a::q162_canary_hardest_aven_fateshaper_etb_and_activated_look_four`
- `scenario q162_batch_a::q162_library_reorder_etb_cards_look_privately_and_reorder_top`
- `scenario q162_batch_a::q162_crystal_seer_returns_itself_to_its_owners_hand_for_four_blue`
- `scenario q162_batch_a::q162_halimar_depths_enters_tapped_looks_three_and_taps_for_blue`
- `scenario q162_batch_a::q162_index_and_gilt_leaf_seer_use_printed_counts_and_costs`
- `scenario q162_batch_a::q162_library_reorder_short_library_looks_at_only_available_cards`
- `scenario q162_batch_a::q162_inkfathom_divers_islandwalk_rejects_blocks_while_defender_controls_island`
- `scenario q162_batch_a::q162_discombobulate_counters_a_spell_then_looks_privately_and_reorders_four`
- `scenario q162_batch_a::q162_discombobulate_rejects_a_nonstack_target_atomically`
- `scenario q162_batch_a::q162_discombobulate_fizzles_without_look_when_target_leaves_the_stack`
- `mechanic_registry::q162_batch_a::q162_library_reorder_cards_match_printed_shape`
- `mechanic_registry::q162_batch_a::q162_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q162-red-simplest-canaries.log`) then green 3/3
  (`q162-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q162-red-hardest-canaries.log`) then green 3/3 (`q162-green-hardest-canaries.log`).
- Focused final-byte green: scenario **29/29** across all three q162 families
  (`q162-green-scenario.log`), registry **4/4** (`q162-green-registry.log`).
- Metadata Refresh once: `build/campaign/queue-v162/evidence/metadata-refresh.log` and
  `build/verification-logs/card-data-bdc55e1f-2644-47e1-98eb-2a17828bae37/` added sixteen
  fingerprint rows and sixteen checklist flips (6,779 -> 6,795), plus five new quoted-fragment
  rows for the dies-return cards; no unrelated fingerprint drift.
- Preparation checks: presentation audit (`presentation-audit.log`, problems 0); direct-RON
  evidence preparation (`evidence-preparation.log`, 4,412 maps and executable test references
  PASS); formatting PASS for both packages; Clippy with `-D warnings` PASS; `git diff --check`
  PASS.
- The combined batch full gate is pending independent review of the three q162 families.

## Presentation, privacy, targets and choices

Each line maps to `/faces/0/evasions/0`, `/faces/0/keywords`, `/faces/0/triggered_abilities/0`,
`/faces/0/activated_abilities/0`, `/faces/0/static_abilities/0`, `/faces/0/spell_effect/0..1`, and
`/faces/0/targeting` as listed in each map. Library looks are private `ChoiceKind::LibraryLook`
prompts with `public_reveal: None`; no cards are revealed to opponents. Discombobulate has one
spell target group. No hidden-information movement, library search, tokens or physical-identity
surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 701.20e, 401.4, 609.3, 603.6a, 702.14a-c, 702.9a-b,
614.1d/614.12, 605.1a/605.3b, 602.1/602.2, 701.6, 115.1a/601.2c, 608.2b and 608.2c. No engine,
protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q162-03-library-reorder`, SHA-256
`1300f4c578ed577fb5d74ca167f635d28a8660b1775df40d9e8ee6f5d9b2205a`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
documentation/evidence nits (no product semantic, RON/map or test-expectation changes; no delta
review required).

Batch gate `verify-7625f9c5-1f72-4938-b9ce-6b73278800d9` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q162-01-token-doubling`..`q162-03-library-reorder` (16 cards): CardData, dependency boundary,
every package format check, all-target Clippy and the full Rust suite. **13,829 passed / 0 failed /
1 ignored across 21 suites** (the 13,796 baseline plus the 33 new q162 tests). No proto, relay or
client change. Product commit `ef3f2f753f23ea743aedc4a365ea18cbfa8df902`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
