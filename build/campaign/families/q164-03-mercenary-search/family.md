# q164-03-mercenary-search (5 cards)

## Selection

Queue-v164 family 3, five cards. The stable typed shape is one printed Mercenary tutor ability:
`{mana cost}, {T}: Search your library for a Mercenary permanent card with mana value N or less, put
it onto the battlefield, then shuffle.` implemented with one `SpellEffectKind::SearchLibrary` filtered
to `CardTypeFilter::NonlandPermanent`, `required_subtypes: ["Mercenary"]` and
`max_mana_value: Some(N)`, destination `SearchDestination::Battlefield { tapped: false }`, together
with each card's other printed riders. Shipped analogues: Cateran Kidnappers/Cateran Brute/Cateran
Persuader for the Mercenary search, Moor Fiend/Bog Smugglers for Landwalk(Swamp), Blood-Toll Harpy
for EachPlayer life loss, Fallen Angel for the `SacrificePermanent` creature cost, Cudgel Troll for
`Regenerate(Source)`, Assassinate + Doom Blade for the tapped nonblack `Destroy`, and Zuran Orb for
the land-sacrifice filter. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v164/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| b336d819-f299-4de3-9b23-51f83da59efb | Rathi Fiend | {3}{B} | Creature — Phyrexian Horror Mercenary | 2/2 | When this creature enters, each player loses 3 life. / {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle. |
| e7989ef3-d2a5-41c6-944c-f969d850f557 | Cateran Slaver | {4}{B}{B} | Creature — Horror Mercenary | 5/5 | Swampwalk / {5}, {T}: Search your library for a Mercenary permanent card with mana value 5 or less, put it onto the battlefield, then shuffle. |
| c2223cdf-419d-4153-9551-705557461664 | Cateran Overlord | {4}{B}{B}{B} | Creature — Horror Mercenary | 7/5 | Sacrifice a creature: Regenerate this creature. / {6}, {T}: Search your library for a Mercenary permanent card with mana value 6 or less, put it onto the battlefield, then shuffle. |
| 1ea0c775-fde0-4a21-b4c2-8bcec0e4f4f8 | Rathi Assassin | {2}{B}{B} | Creature — Phyrexian Zombie Mercenary Assassin | 2/2 | {1}{B}{B}, {T}: Destroy target tapped nonblack creature. / {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle. |
| 6bff9d3a-a98d-4060-8409-4b81ce5aab15 | Bog Glider | {2}{B} | Creature — Human Mercenary | 1/1 | Flying / {T}, Sacrifice a land: Search your library for a Mercenary permanent card with mana value 2 or less, put it onto the battlefield, then shuffle. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v164/families/q164-03-mercenary-search/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling count: one
2004-10-04 ruling per card (5 total), identical wording.

## Rulings and rules

Governing CR concepts: CR 603.6a (ETB trigger), CR 119.3 (each player loses 3 life), CR 702.14a-c
(swampwalk evasion), CR 702.9a-b (Flying), CR 602.1/602.2 (activation), CR 107.5/118.3 ({T} cost),
CR 701.21a (sacrifice a creature/land as a cost), CR 701.19a-b (regeneration shield),
CR 701.23a-b (a filtered library search may fail to find), CR 701.24 (shuffle), CR 115.1a/601.2c
(target at activation), CR 608.2b (illegal/stale target), CR 701.8 (destroy), and CR 105/202.2
(nonblack color predicate).

- **2004-10-04 ruling on all five cards**: "Because the 'search' requires you to find a card with
  certain characteristics, you don't have to find the card if you don't want to." **EXERCISED** by
  `q164_mercenary_search_rathi_fiend_loses_life_and_searches` with an empty offered candidate list:
  the non-Mercenary card stays in the library, the source remains tapped, and the batch emits one
  "P0 finds no card." and one "P0 shuffles their library." log. The other four cards share the
  identical listed `SearchLibrary` shape, asserted in the registry shape test and exercised for
  successful capped finds in their actual-card scenarios.
- **Rathi Fiend ETB**: both players lose exactly 3 life on entry (20 -> 17 each) with a 2/2 body
  and exact {3}{B} cost. **EXERCISED** by its actual-card test.
- **Cateran Slaver swampwalk**: cannot be blocked while the defending player controls a Swamp;
  can be blocked while the defending player controls only a Forest. **EXERCISED** by
  `q164_mercenary_search_cateran_slaver_swampwalk_blocking_restriction`.
- **Cateran Overlord**: "Sacrifice a creature:" includes the source itself (not "another");
  sacrificing another controlled creature pays the cost immediately and the resolved ability puts
  one regeneration shield on the source, which replaces the next destruction (taps it) and not the
  second destruction. An opponent's creature is rejected atomically. **EXERCISED** by its
  actual-card test.
- **Rathi Assassin**: only a tapped nonblack creature is legal; untapped nonblack, tapped black and
  tapped noncreature permanents are rejected without paying mana or tapping; the source is tapped
  as cost and a tapped source cannot activate either ability; a legal activation whose sole target
  becomes untapped before resolution (or leaves the battlefield) fizzles while the paid mana/tap
  remain paid and the creature survives/does not change generation (CR 608.2b); the second ability
  searches exactly the MV3 Mercenary (MV4 Cateran Kidnappers excluded). **EXERCISED** by its
  actual-card test.
- **Bog Glider**: Flying; `{T}, Sacrifice a land` pays the cost immediately; nonland, opponent's
  land, missing selection even with a controlled land available, and tapped source are rejected
  atomically; the library search is private, the searcher chooses, and it searches exactly the MV2
  Mercenary. **EXERCISED** by its actual-card test.
- **Exact caps and subtypes**: each search offers all and only `Mercenary` cards with
  `mana_value <= N` (at-cap accepted, above-cap and non-Mercenary excluded) and puts the found card
  onto the battlefield untapped under the activating player's control. **EXERCISED** for all five
  cards by their actual-card tests (`primeval_shambler` MV5 at cap for Slaver with MV6
  `cateran_slaver` excluded, `cateran_slaver` MV6 at cap for Overlord with MV7 `cateran_overlord`
  excluded, `bog_smugglers` MV3 at cap for Fiend/Assassin with MV4 `cateran_kidnappers`/MV4
  `highway_robber` excluded, and `cateran_persuader` MV2 at cap for Glider with MV3 `bog_smugglers`
  excluded). Each actual-card test asserts the complete candidate set.

## The stable typed shape

1. Rathi Fiend: `triggered_abilities[0]` (`OracleLines([1])`, `WhenSelfEntersBattlefield`,
   `LoseLife { amount: Fixed(3), who: EachPlayer }`); `activated_abilities[0]` (`activated_01`,
   `OracleLines([2])`, costs `[Mana("{3}"), Tap]`, `SearchLibrary` cap 3).
2. Cateran Slaver: `evasions: [Landwalk(land_subtype: "Swamp")]`: line 1; activated ability
   (`OracleLines([2])`, costs `[Mana("{5}"), Tap]`, search cap 5).
3. Cateran Overlord: `activated_abilities[0]` (`OracleLines([1])`, `costs:
   [SacrificePermanent { filter: Creature controlled by You }]`, `Regenerate(Source)`);
   `activated_abilities[1]` (`OracleLines([2])`, costs `[Mana("{6}"), Tap]`, search cap 6).
4. Rathi Assassin: `activated_abilities[0]` (`OracleLines([1])`, costs `[Mana("{1}{B}{B}"), Tap]`,
   `Destroy(Chosen(Creature, tapped: true, not_color: Black))` with one explicit target group
   `[0]`); `activated_abilities[1]` (`OracleLines([2])`, costs `[Mana("{3}"), Tap]`, search cap 3).
5. Bog Glider: `keywords: [Flying]` line 1; `activated_abilities[0]` (`OracleLines([2])`, costs
   `[Tap, SacrificePermanent { filter: AnyPermanent controlled by You, permanent_types: [Land] }]`,
   search cap 2).

All search abilities use `who: Controller`, `optional: false`, `count: 1`, `filter: Some({
card_type: NonlandPermanent, required_subtypes: ["Mercenary"], max_mana_value: Some(cap) })`,
`destination: Battlefield(tapped: false)`, `shuffle: true`, `reveal: false`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Rathi Fiend | Blood-Toll Harpy ETB life loss + Cateran Kidnappers Mercenary search | {3}{B} 2/2; each player loses 3, {3}/{T} cap 3 |
| Cateran Slaver | Moor Fiend's Swampwalk + Cateran Kidnappers Mercenary search | {4}{B}{B} 5/5; {5}/{T} cap 5 |
| Cateran Overlord | Fallen Angel's creature-sacrifice cost + Cudgel Troll's Regenerate(Source) + Mercenary search | {4}{B}{B}{B} 7/5; {6}/{T} cap 6 |
| Rathi Assassin | Assassinate/Doom Blade's tapped nonblack Destroy + Mercenary search | {2}{B}{B} 2/2; {1}{B}{B}/{T} destroy and {3}/{T} cap 3 |
| Bog Glider | Zuran Orb's land-sacrifice filter + Flying + Mercenary search | {2}{B} 1/1; {T} + land sacrifice, cap 2 |

## Canaries and tests

- Simplest canary: **Cateran Slaver** — cast at {4}{B}{B}, 5/5 Swampwalk, tap for {5} to search a
  Mercenary permanent with mana value 5 or less; exact cap/subtype filtering.
- Hardest canary: **Rathi Assassin** — cast at {2}{B}{B}, 2/2, tap for {1}{B}{B} to destroy a
  tapped nonblack creature (reject untapped/black/noncreature/underfunded paths atomically), tap
  for {3} to search MV<=3.
- Remaining cards: **Rathi Fiend** (each player loses 3, search MV<=3, failed search + shuffle),
  **Cateran Overlord** (sacrifice creature incl. self, reject opponent, Regenerate source, search
  MV<=6), **Bog Glider** (Flying, land sacrifice cost rejections, search MV<=2), plus Cateran
  Slaver actual swampwalk blocking restriction.
- `scenario q164_batch_a::q164_canary_simplest_cateran_slaver_swampwalks_and_searches`
- `scenario q164_batch_a::q164_canary_hardest_rathi_assassin_destroys_filtered_creature_and_searches`
- `scenario q164_batch_a::q164_mercenary_search_rathi_fiend_loses_life_and_searches`
- `scenario q164_batch_a::q164_mercenary_search_cateran_overlord_sacrifices_regenerates_and_searches`
- `scenario q164_batch_a::q164_mercenary_search_bog_glider_sacrifices_land_for_capped_search`
- `scenario q164_batch_a::q164_mercenary_search_cateran_slaver_swampwalk_blocking_restriction`
- `mechanic_registry::q164_batch_a::q164_mercenary_search_cards_match_printed_shape`
- `mechanic_registry::q164_batch_a::q164_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q164-red-simplest-canaries.log`) then green 3/3
  (`q164-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q164-red-hardest-canaries.log`) then green 3/3 (`q164-green-hardest-canaries.log`).
- Focused final-byte green after formatting: scenario **16/16** (`q164-green-scenario.log`),
  registry **4/4** (`q164-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`, run
  `build/verification-logs/card-data-fc43f29c-7bf2-483e-a0f2-f5d7a6c47c27/`): twelve normal-card
  fingerprint rows and twelve checklist flips (6,804 -> 6,816); no unrelated drift.
- Preflight: evidence preparation (`evidence-preparation.log`, 4,433 maps PASS); presentation
  audit (`presentation-audit.log`, problems 0); formatting PASS for both packages; Clippy with
  `-D warnings` PASS; `git diff --check` PASS.
- Independent round-1 review and batch gate: see Review and gate.

## Presentation, privacy, targets and choices

Map line paths: Rathi Fiend line 1 -> `/faces/0/triggered_abilities/0`, line 2 ->
`/faces/0/activated_abilities/0`; Cateran Slaver line 1 -> `/faces/0/evasions/0`, line 2 ->
`/faces/0/activated_abilities/0`; Cateran Overlord lines 1/2 -> `/faces/0/activated_abilities/0`
and `/1`; Rathi Assassin line 1 -> `/faces/0/activated_abilities/0` plus `/targeting`, line 2 ->
`/faces/0/activated_abilities/1`; Bog Glider line 1 -> `/faces/0/keywords`, line 2 ->
`/faces/0/activated_abilities/0`. Library searches are private resolution choices
(`choice.public_reveal` is none), with ineligible cards omitted from candidates; declining to find
is legal and still shuffles. Sacrifice costs are selections (not targets), so an opponent's
permanent is simply not offered; Rathi Assassin's destroy is the only targeted ability and
accepts only a tapped nonblack creature with stale/illegal paths rejected atomically. No
interactive, networking, hidden-information client or physical-identity surface changed. Manual/GUI
acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.6a, 119.3, 702.14a-c, 702.9a-b, 602.1/602.2,
107.5/118.3, 701.21a, 701.19a-b, 701.23a-b, 701.24, 115.1a/601.2c, 608.2b, 701.8 and 105/202.2.
No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q164-03-mercenary-search`, SHA-256
`225e942de8996bf8b18105c1f3746ca892723fe26020fed885ddf9b4a3cc1d8b`): **CHANGES REQUIRED** for
blocking evidence defects: Cateran Slaver misused MV4 `cateran_kidnappers` as an MV5 at-cap
candidate (and Rathi Assassin's message called MV4 "mana value 5"), so the true MV5 boundary was
not proven; Rathi Assassin lacked a stale-target resolution path; Bog Glider bypassed the
privacy/decider check; and missing-selection evidence lacked an available land. Fixed by using the
true MV5 Mercenary `primeval_shambler` for Slaver's at-cap candidate, asserting the complete exact
candidate set in every search test, adding Rathi Assassin untap-before-resolution and
leave-before-resolution fizzle paths with paid costs retained, asserting Bog Glider's private
library search/decider/controller and missing-selection rejection with a controlled Forest
available, and correcting this record and the affected map covers; no RON definition changed.

Round 2 delta (frozen bundle `delta-review-bundle-q164-03-mercenary-search`, SHA-256
`d0effa4e135751b3517852c96542543c0941d6f67bade40f9e0c109c3cb9b8d0`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nit:
stale "pending review" wording in this record/`preflight.md` was refreshed with the final outcome.
Optional runtime rejection of a noncreature sacrifice for Cateran Overlord was deferred as
non-blocking (registry test asserts `kind: Creature`; opponent-creature rejection and self-sacrifice
are exercised).

Batch gate `verify-6b46c40a-545f-4bb0-9dbd-69aefea369f6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q164-01-amass-zombie-spells`..`q164-03-mercenary-search` (12 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,865 passed /
0 failed / 1 ignored across 21 suites** (the 13,845 baseline plus the 20 new q164 tests: 16
scenario, 4 registry). No proto, relay or client change. Product commit
`03dcf8f135e08e4b0f3aac2fb600b2c1ee0efee9`; remote `origin/card-campaign` matched that SHA.
Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed.
