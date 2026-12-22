# q158-03-eldrazi-scion-etb (3 cards)

## Selection

Queue-v158 family 3. The stable typed shape is `Devoid` plus one `WhenSelfEntersBattlefield`
trigger that creates the registered `eldrazi_scion_c_1_1` token. Shipped analogues: From Beyond
creates the same token at upkeep; Dread Drone creates the sibling Eldrazi Spawn token from the same
entry-trigger shape; Complete Disregard and From Beyond ship the Devoid characteristic-defining
ability. The cohort is the exact one-missing-clause group from `queue-v157/near-miss.tsv`; the token
and its sacrifice-for-{C} mana ability are already registered and need no new data.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v158/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 088d63ec-bd5e-4e80-acf9-2af270a9b395 | Incubator Drone | {3}{U} | Creature — Eldrazi Drone 2/3 | Devoid / When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}." |
| b5661289-a03c-40fc-a1e4-f602adb56f81 | Eldrazi Skyspawner | {2}{U} | Creature — Eldrazi Drone 2/1 | Devoid / Flying / When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}." |
| fa60f3a6-5834-4059-adea-dd17366b7885 | Scion Summoner | {2}{G} | Creature — Eldrazi Drone 2/2 | Devoid / When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}." |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v158/families/q158-03-eldrazi-scion-etb/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **9 / 9 / 0**.

## Rulings

The shared 2015-08-25 Eldrazi/Devoid rulings are dispositioned once for the cohort:

- Eldrazi Scions are 1/1, not 0/1 like the older Spawn. **Exercised** by the exact token power and
  toughness assertions.
- Eldrazi and Scion are separate creature types; effects that care about Eldrazi affect the token.
  **Exercised** by the token type assertions.
- Sacrificing an Eldrazi Scion to add {C} is a mana ability: it does not use the stack and cannot be
  responded to. **Exercised** by activating the registered token ability and asserting immediate
  colorless mana with an empty stack.
- Devoid makes the card colorless in every zone; it is not the colors of mana in its cost. The color
  identity still reads the mana cost. **Exercised** by the in-hand and battlefield colorless
  assertions and by the registry color-identity assertions.
- A card that loses Devoid is still colorless (CR 613 layer interaction). **N/A**: no selected
  fixture removes Devoid.
- Other cards/abilities can grant a Devoid card a color; the new color replaces, rather than joins,
  colorless. **N/A**: no selected fixture grants a color.
- The instants/sorceries-targets ruling is **N/A** for creature entry triggers.

## The stable typed shape

1. `characteristic_defining_abilities` contains `Devoid`, presented on line 1.
2. One `WhenSelfEntersBattlefield` trigger creates exactly one `eldrazi_scion_c_1_1` token.
3. `Eldrazi Skyspawner` additionally has `Keyword::Flying`; the other two have no keywords.
4. The token's own activated ability is registered in `data/tokens/eldrazi_scion_c_1_1.ron`; the
   card definitions reference it by ID.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Incubator Drone | From Beyond's registered Scion token + Complete Disregard's Devoid | entry trigger instead of upkeep; 2/3 body |
| Eldrazi Skyspawner | Incubator Drone | adds flying; 2/1 body; cheaper cost |
| Scion Summoner | Incubator Drone | green; 2/2 body; no flying |

## Canaries and tests

- Simplest canary: **Scion Summoner** — the Summoner is colorless in hand and on the battlefield,
  and its entry creates exactly one 1/1 colorless Eldrazi Scion whose sacrifice ability adds {C}
  without using the stack.
- Hardest canary: **Eldrazi Skyspawner** — colorless in hand and on the battlefield, flying, and
  the same token trigger, with the token's exact identity and mana ability.
- `scenario q158_batch_a::q158_scion_canary_scion_summoner_creates_one_colorless_1_1`
- `scenario q158_batch_a::q158_scion_canary_hardest_skyspawner_devoid_flying_and_token`
- `scenario q158_batch_a::q158_scion_incubator_drone_creates_one_colorless_1_1_scion`
- `mechanic_registry::q158_batch_a::q158_scion_cards_match_devoid_and_token_trigger`
- `mechanic_registry::q158_batch_a::q158_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

All three scenario tests also assert the in-hand colorless characteristic, pinning the
all-zones Devoid ruling.

## Focused evidence

- Intentional red on the final test bytes with all ten definitions absent:
  `../../queue-v158/evidence/q158-red-scenario.log` (**0/12**) and `q158-red-registry.log`
  (**1/4** passed: the three definition-reading tests fail, while the source-metadata fingerprint
  contract test passes).
- Focused green: scenario **12/12** (`q158-green-scenario.log`) and registry **4/4**
  (`q158-green-registry.log`).
- `update-card-data.ps1 -Mode Check` PASS. Formatting PASS for both packages.

## MTG applicability

CR 702.114a-e (Devoid), 603.6a (entry triggers), 111.1 (tokens), 605.1a/605.3b (the Scion's mana
ability), 119.3 (life; N/A) and 613.1e (color layer). All three are Commander-legal normal
single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `review-bundle-q158-03-eldrazi-scion-etb`, SHA-256
`e30afd6aee8ea86a1cbb093391c87b84cc66f3c586ff60cb9a100dd3a7abebc0`): **CHANGES REQUIRED** for
map/evidence defects, no card-semantic defect. The Devoid definitions, token ID/characteristics,
mana ability, entry trigger and flying were confirmed correct. Findings and fixes: all three maps
used the nonexistent `StaticAbilityDef::Devoid` symbol instead of
`CharacteristicDefiningAbility::Devoid`; Skyspawner and Incubator Drone did not actually assert the
in-hand Devoid characteristic despite the map wording; the red logs predated the final bytes. Fixes:
corrected the map symbols, added in-hand colorless assertions for both cards (the Summoner already
had one), regenerated red/green on the final bytes, and added exact pinned fingerprint hashes for
the six normal cards.

Round 2 (delta bundle `review-bundle-q158-03-eldrazi-scion-etb`, SHA-256
`3db875c1d51129798fa4bbd2a1cb73819d6f26fa2d7e18bd4e6bf50b6488fb5a`): **APPROVED**, no blocking
defects. Accepted non-blocking nits: the RON/family note cites CR 702.114a-e where the current text
uses 702.114a; the pre-refresh registry log is historical only. No product change was made after the
delta approval.

Batch gate `verify-7fb3103d-d1b4-40ce-9ce2-eac7b4204038` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined gate covering
`q158-01-adventure-vanilla-fronts`..`q158-03-eldrazi-scion-etb` (10 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,740 passed /
0 failed / 1 ignored across 21 suites** (the 13,724 baseline plus the 16 new q158 tests). No proto,
relay or client change. Product commit `47069dff302382b21144b6c3865128d02b2b8386`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
