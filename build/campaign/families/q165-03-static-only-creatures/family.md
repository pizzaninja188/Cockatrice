# q165-03-static-only-creatures (5 cards)

## Selection

Queue-v165 family 3, five cards. The stable structural typed shape is a creature face whose rules
text consists only of printed characteristics, keywords or static abilities: no spell effect,
activated ability or triggered ability. Vanilla bodies (Icehide Golem, Yargle), a keyword bundle
(Inkwell Leviathan), `ProhibitCounters(Self_)` (Melira's Keepers) and
`MaximumHandSize(Controller, Unlimited)` (Graceful Adept). Shipped analogues: Grizzly Bears/Crimson
Kobolds vanilla bodies, Benthic Behemoth's `Evasion::Landwalk(Island)`, shipped Trample/Shroud
keywords, Tatterkite's `ProhibitCounters`, Decanter of Endless Water's unlimited maximum hand size
and Arcum's Astrolabe's `{S}` cost/snow shape. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v165/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 29b925e9-1e98-471c-9b23-e0372ac86485 | Icehide Golem | {S} | Snow Artifact Creature — Golem | 2/2 | ({S} can be paid with one mana from a snow source.) |
| 014d0bcd-b80f-4c43-8f00-f4c31e8f3370 | Yargle, Goliath of Otaria | {4}{U} | Legendary Creature — Frog Spirit | 3/9 | |
| dbdd0963-b395-4cb8-ad9a-ed85a3e9f2e5 | Inkwell Leviathan | {7}{U}{U} | Artifact Creature — Leviathan | 7/11 | Trample / Islandwalk / Shroud |
| 6f2f4c31-74dc-4a52-96ad-94c3d51398d1 | Melira's Keepers | {4}{G} | Creature — Human Warrior | 4/4 | This creature can't have counters put on it. |
| 684b2026-1589-4f59-bd72-5795fae44c1c | Graceful Adept | {2}{U} | Creature — Human Wizard | 1/3 | You have no maximum hand size. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v165/families/q165-03-static-only-creatures/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts: Icehide
Golem 0, Yargle 0, Inkwell Leviathan 0, Melira's Keepers 4, Graceful Adept 1 (5 total).

## Rulings and rules

Governing CR concepts: CR 107.4h (`{S}` paid only with mana from a snow source), CR 205.4g (snow supertype), CR 702.19a-b (trample), CR 702.14a-c (islandwalk), CR 702.18a-b (shroud), CR 122.1
and 614.1a/614.6 (counter prohibition), CR 514.1 and 613.11 (maximum hand size).

- **Icehide Golem**: no pinned ruling. **EXERCISED** by
  `q165_icehide_golem_requires_snow_mana_and_enters_as_a_2_2` (snow mana from a Snow-Covered Forest
  pays {S}; ordinary Forest mana is rejected atomically; enters 2/2).
- **Yargle**: no pinned ruling and no rules text. **EXERCISED** by
  `q165_canary_simplest_yargle_is_a_vanilla_3_9` (exact {4}{U}, 3/9, no Trample); its empty Oracle
  text intentionally has no fingerprint row (verified in the registry fingerprint test).
- **Inkwell Leviathan**: no pinned ruling. **EXERCISED** by
  `q165_inkwell_leviathan_has_shroud_and_its_evasion_and_trample_work_in_combat` (shroud rejects
  Lightning Bolt; Islandwalk rejects a block while the defender controls an Island; the block is
  legal without one; trample assigns 2 lethal to a 2/2 blocker and 5 to the player).
- **Melira's Keepers 2011-06-01 rulings**: any kind of counter is prohibited, damage is still dealt
  normally, and the creature enters without an entry counter. **EXERCISED** by
  `q165_canary_hardest_meliras_keepers_prohibits_counters_but_not_damage` (four -1/-1 counters from
  Blight Rot and one +1/+1 from Battlegrowth are both prevented; three Lightning Bolt damage is
  marked and does not destroy it, the second Bolt does) and
  `q165_meliras_keepers_enters_without_a_return_entry_counter` (Feign Death returns it tapped with
  zero +1/+1 entry counters and its printed 4/4 body). The "infect damage has no effect... damage is
  still dealt" clause is **N/A** for infect because no shipped source has the Infect keyword;
  ordinary damage is exercised. "If a creature with a counter becomes a copy of Melira's Keepers"
  is **N/A**: no shipped effect turns an existing counter-bearing creature into a copy of another
  permanent; Clone-style entry copies do not copy counters.
- **Graceful Adept 2009-10-01**: multiple hand-size modifiers apply in timestamp order.
  **EXERCISED** by `q165_graceful_adept_removes_only_its_controllers_hand_limit` (the controller
  keeps nine cards through cleanup; the opponent with nine cards still discards) and
  `q165_graceful_adept_and_twenty_toed_toad_use_timestamp_order` (with Twenty-Toed Toad's fixed
  twenty-card limit in both entry orders, Adept last keeps 21 cards and Toad last discards to 20).

## The stable typed shape

1. Icehide Golem: Snow Artifact Creature — Golem 2/2, mana cost `{S}`, no spell effect, keywords,
   evasions, static/activated/triggered abilities; only the reminder line maps to `/faces/0/mana_cost`
   with `ManaSymbol::S`.
2. Yargle: Legendary Creature — Frog Spirit 3/9, mana cost `{4}{U}`, no ability nodes; empty map
   spans and no fingerprint row.
3. Inkwell Leviathan: Artifact Creature — Leviathan 7/11, `keywords: [Trample, Shroud]`,
   `evasions: [Landwalk(Island)]`; lines 1, 2 and 3 map to keywords/evasions.
4. Melira's Keepers: 4/4 with one static `ProhibitCounters(affected: Self_)` mapped to line 1.
5. Graceful Adept: 1/3 with one static `MaximumHandSize(players: Controller, maximum: Unlimited)`
   mapped to line 1.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Icehide Golem | Arcum's Astrolabe `{S}` snow shape + Grizzly Bears vanilla body | {S} only; Snow Artifact Creature Golem 2/2; no abilities |
| Yargle | Grizzly Bears vanilla shape | {4}{U}; Legendary Frog Spirit 3/9 |
| Inkwell Leviathan | Benthic Behemoth Islandwalk + Algae Gharial Shroud + shipped Trample | {7}{U}{U}; artifact 7/11; both keywords |
| Melira's Keepers | Tatterkite `ProhibitCounters(Self_)` | {4}{G}; 4/4 Human Warrior; no flying |
| Graceful Adept | Decanter of Endless Water `MaximumHandSize(Unlimited)` | {2}{U}; 1/3 Human Wizard; no mana ability |

## Canaries and tests

- Simplest canary: **Yargle** — cast at {4}{U}, enters as a vanilla 3/9 with no Trample.
- Hardest canary: **Melira's Keepers** — prohibits -1/-1 and +1/+1 counters while damage is still
  dealt and a second Bolt destroys it.
- Remaining cards: Icehide Golem (snow cost/2/2), Inkwell Leviathan (shroud/islandwalk/trample),
  Graceful Adept (controller-only hand limit at cleanup).
- `scenario q165_batch_a::q165_canary_simplest_yargle_is_a_vanilla_3_9`
- `scenario q165_batch_a::q165_canary_hardest_meliras_keepers_prohibits_counters_but_not_damage`
- `scenario q165_batch_a::q165_meliras_keepers_enters_without_a_return_entry_counter`
- `scenario q165_batch_a::q165_graceful_adept_and_twenty_toed_toad_use_timestamp_order`
- `scenario q165_batch_a::q165_icehide_golem_requires_snow_mana_and_enters_as_a_2_2`
- `scenario q165_batch_a::q165_inkwell_leviathan_has_shroud_and_its_evasion_and_trample_work_in_combat`
- `scenario q165_batch_a::q165_graceful_adept_removes_only_its_controllers_hand_limit`
- `mechanic_registry::q165_batch_a::q165_static_only_creatures_match_printed_shape`
- `mechanic_registry::q165_batch_a::q165_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q165_batch_a::q165_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q165-red-simplest-canaries.log`) then green 3/3
  (`q165-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q165-red-hardest-canaries.log`) then green 3/3 (`q165-green-hardest-canaries.log`).
- Focused final-byte green: scenario **19/19** (`q165-green-scenario.log`), registry **5/5**
  (`q165-green-registry.log`).
- Metadata Refresh: ten nonempty-Oracle fingerprints plus Yargle's intentional no-row; eleven
  checklist flips (6,816 -> 6,827); no unrelated drift.
- Evidence preparation: 4,444 maps PASS; presentation audit `problems: 0`; formatting PASS for
  both packages; Clippy `-D warnings` PASS; `git diff --check` PASS.
- Independent round-1 review and batch gate: see Review and gate.

## Presentation, privacy, targets and choices

Icehide Golem maps its reminder line to the `{S}` mana cost; its reminder text is not an ability.
Yargle has no lines or ability nodes. Inkwell Leviathan maps lines 1-3 to Trample, Islandwalk and
Shroud; its combat evasion and trample paths are exercised. Melira's Keepers maps line 1 to the
counter prohibition. Graceful Adept maps line 1 to the controller-only hand-size static. No hidden
information, target choice, player scope ambiguity or network surface changed. Manual/GUI
acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 107.4h, 205.4g, 702.19a-b, 702.14a-c, 702.18a-b,
122.1, 614.1a/614.6, 514.1 and 613.11. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q165-03-static-only-creatures`, SHA-256
`47fb1eab58f148b3b6542ebf92d88c27db89a48000343b0990b7becc6527222a`): **CHANGES REQUIRED** for two
missing pinned-ruling paths:
- Melira's Keepers' entry-counter ruling was falsely labeled EXERCISED. Added
  `q165_meliras_keepers_enters_without_a_return_entry_counter` (Feign Death returns the destroyed
  Keepers tapped with zero +1/+1 entry counters) and updated the RON comment, family record and
  map fixture.
- Graceful Adept's timestamp-order ruling was falsely marked N/A. Added
  `q165_graceful_adept_and_twenty_toed_toad_use_timestamp_order` (both entry orders: Adept last
  keeps 21 cards, Twenty-Toed Toad last discards to 20) and updated the RON comment, family record
  and map fixture.
- Also accepted the non-blocking nit to assert the empty ability fields of Inkwell Leviathan,
  Melira's Keepers and Graceful Adept in the registry shape test.

Round 2 delta (frozen bundle `delta-review-bundle-q165-03-static-only-creatures`, SHA-256
`74f62d28336c868fa1b54b472b13db7c2ffffcd469178f54bd0a88edb6429a01`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits:
`focused.json` is not in the frozen manifest (traceability only), and this record now includes the
delta bundle SHA.

Batch gate `verify-131e90b8-9433-4267-9ee9-603c2ad8e16b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q165-01-shrink-compositions`..`q165-03-static-only-creatures` (11 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,889 passed /
0 failed / 1 ignored across 21 suites** (the 13,865 baseline plus 24 new q165 tests: 19 scenario,
5 registry; the test-only conformance driver branch is included). No production proto, relay or
client change. Product commit `03052fa7ddb3603bd4810eefebda28103dd84d70`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
