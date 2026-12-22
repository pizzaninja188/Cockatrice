# q182-03-keyword-only-creatures (7 cards)

## Selection

Queue-v182 family 3, seven cards. The stable typed shape is printed characteristic fields only
(`keywords`, `evasions`, `protections`, hybrid mana cost or red color indicator), with no
ability objects, triggers, static abilities or spell effects. No new typed contract, engine,
protobuf, relay or client change. This is the simple cohort 3–10 band.

Cards: Mirri, Cat Warrior; Stalker Hag; Rograkh, Son of Rohgahh; Azorius First-Wing; Horizon
Drake; Righteous Avengers; Zodiac Rooster.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v182/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v182/families/q182-03-keyword-only-creatures/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| f01efb04-ad2b-46fb-852c-dfb7e523e1b7 | Mirri, Cat Warrior | {1}{G}{G} | Legendary Creature — Cat Warrior | 2/3 | First strike, forestwalk, vigilance | none |
| c6aa6091-5503-4c22-91af-f999112b0081 | Stalker Hag | {B/G}{B/G}{B/G} | Creature — Hag | 3/2 | Swampwalk, forestwalk | none |
| 584cee10-f18c-4633-95cc-f2e7a11841ac | Rograkh, Son of Rohgahh | {0} | Legendary Creature — Kobold Warrior | 0/1 | First strike, menace, trample / Partner | 7 (2020-11-10 Partner/Commander pregame) |
| 08d02fdb-4b3f-4f55-b5fc-6bb4d2a14b1f | Azorius First-Wing | {W}{U} | Creature — Griffin | 2/2 | Flying, protection from enchantments | 3 (2006-05-01 protection from enchantments) |
| 9c724912-5afd-4813-affb-4dbda64fd4ee | Horizon Drake | {1}{U}{U} | Creature — Drake | 3/1 | Flying, protection from lands | 1 (2010-03-01 protection from lands) |
| e7c07e41-3654-47da-afe3-88aae4c034b6 | Righteous Avengers | {4}{W} | Creature — Human Soldier | 3/1 | Plainswalk | none |
| 7280b7c5-e4d0-4a20-8634-5e240e6b3ca0 | Zodiac Rooster | {1}{G} | Creature — Bird | 2/1 | Plainswalk | none |

## Rules and clauses

CR 702.7 (first strike), 702.9a-b (flying), 702.10 (haste not printed), 702.14a-c (landwalks),
702.16b-f (protection's five effects), 702.17 (reach not printed), 702.19 (trample), 702.20
(vigilance), 702.111 (menace), 702.124a (Partner pregame), 107.4e (hybrid mana), 205.4a
(Legendary supertype), 903.3 (Commander color identity) and 202.2 (color indicator). Every
printed clause is **EXERCISED**:

- **Exact costs, bodies, colors, supertypes, types, keywords, evasions and protections
  (all seven cards):**
  `q182_keyword_only_creatures_cast_at_exact_costs_with_printed_characteristics` casts each at
  exact printed cost, asserts P/T, supertypes (Legendary for Mirri/Rograkh), types, colors,
  keywords, evasions and protections. `q182_stalker_hag_accepts_every_black_green_hybrid_payment`
  exercises all-black, all-green and mixed `{B/G}{B/G}{B/G}` payments and an underfunded atomic
  rejection. Registry tests pin identities, color identities, empty ability lists, hybrid cost,
  red color indicator and fingerprints.
- **Mirri, Cat Warrior:** Legendary 2/3 with First strike, Vigilance, forestwalk. Forestwalk
  (unblockable only with defending Forest; wrong land or own Forest fails) is exercised by
  `q182_keyword_only_landwalk_creatures_evade_only_the_defenders_matching_land` and
  `q182_canary_keyword_only_hardest_mirri_cat_warrior_strikes_first_and_forestwalks`; first
  strike kills a 2/2 blocker before return damage and vigilance keeps Mirri untapped in combat
  by `q182_mirri_cat_warrior_first_strike_kills_a_blocker_before_return_damage` and the canary.
- **Stalker Hag:** 3/2 with Swampwalk and forestwalk; each evasion is exercised independently
  against defending Swamp/Forest and fails with Island or only the controller's matching land
  in `q182_keyword_only_landwalk_creatures_evade_only_the_defenders_matching_land`.
- **Rograkh, Son of Rohgahh:** `{0}` cost, red via printed color indicator, Legendary 0/1
  Kobold Warrior with First strike, Menace, Trample and Partner.
  `q182_rograkh_zero_cost_red_kobold_has_menace_first_strike_and_trample` checks zero-cost cast,
  red characteristics, all four keywords, single-blocker rejection under menace, two-blocker
  legality, first-strike damage killing 1/1 blockers before return damage and trample excess to
  the player. All seven pinned 2020-11-10 rulings concern pregame Commander deck construction,
  two-commander color identity, per-commander tax/damage and command-zone setup; current game
  setup accepts declarations without validating deck construction (the shipped Kodama of the
  East Tree precedent), so those pregame rules are **N/A in-game**; Partner is represented by
  its Keyword field and the red color identity is pinned by the registry test.
- **Azorius First-Wing:** 2/2 Flying, protection from enchantments.
  `q182_azorius_first_wing_flying_and_protection_from_enchantments` exercises ground blocker
  rejection, non-enchantment flying blocker legality, enchantment-creature block rejection,
  damage prevention from an enchantment creature, damage still dealt by a merely enchanted
  non-enchantment creature (final 2006-05-01 ruling), and Aura spell target rejection while an
  unprotected creature is a legal target; `q182_azorius_first_wing_rejects_an_enchantment_ability_target`
  exercises an enchantment's triggered ability (Seal Away) rejecting the protected target while
  exiling another tapped creature. The ruling about an effect trying to move an Aura onto it is
  **N/A** because no shipped effect moves an Aura; Aura spell targeting/attachment prevention is
  exercised.
- **Horizon Drake:** 3/1 Flying, protection from lands.
  `q182_horizon_drake_flying_and_protection_from_lands` exercises ground blocker rejection,
  rejection of a land's triggered ability (Teetering Peaks, including its own controller's) and
  activated ability (Slayers' Stronghold), prevention of combat damage from a land creature
  (Dryad Arbor) and rejection of a flying land creature as blocker, matching the pinned
  2010-03-01 ruling.
- **Righteous Avengers and Zodiac Rooster:** 3/1 Human Soldier and 2/1 Bird with Plainswalk.
  Both cast at exact costs and Plainswalk unblockability only with defending Plains, failure
  with wrong/own land, are exercised by their test entries in
  `q182_keyword_only_landwalk_creatures_evade_only_the_defenders_matching_land` and the Zodiac
  simplest canary.
- **Presentation/map:** each printed line maps to its characteristic field path(s)
  (`keywords`, `protections`, `evasions`), including Rograkh's two Oracle lines (keyword line
  and Partner line) both mapping to `/faces/0/keywords`, with no ability nodes.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Mirri, Cat Warrior | `Elite Cat Warrior` `Evasion::Landwalk(Forest)` + shipped `FirstStrike`/`Vigilance` fields | Legendary 2/3 Cat Warrior, `{1}{G}{G}` |
| Stalker Hag | `Elite Cat Warrior` landwalk field twice | 3/2 Hag, hybrid `{B/G}` x3, Swamp + Forest evasions |
| Rograkh, Son of Rohgahh | `Kobolds of Kher Keep` red color indicator on `{0}` + shipped FirstStrike/Menace/Trample/Partner fields | Legendary 0/1 Kobold Warrior |
| Azorius First-Wing | `Duskrider Falcon` Flying + `Tel-Jilad Archers` `CardType` protection | 2/2 Griffin, `CardType(Enchantment)` |
| Horizon Drake | `Duskrider Falcon` Flying + `Tel-Jilad Archers` `CardType` protection | 3/1 Drake, `CardType(Land)` |
| Righteous Avengers | `Elite Cat Warrior` landwalk field | 3/1 Human Soldier, `Landwalk(Plains)` |
| Zodiac Rooster | `Elite Cat Warrior` landwalk field | 2/1 Bird, `Landwalk(Plains)` |

All seven cards have no activated/triggered/static abilities, spell effects, programs or
tokens; registry shape tests pin every characteristic field and map all Oracle lines.

## Canaries and tests

- Simplest canary: **Zodiac Rooster**
  (`q182_canary_keyword_only_simplest_zodiac_rooster_plainswalks_past_a_plains`).
- Hardest canary: **Mirri, Cat Warrior**
  (`q182_canary_keyword_only_hardest_mirri_cat_warrior_strikes_first_and_forestwalks`).
- Family tests: `q182_keyword_only_creatures_cast_at_exact_costs_with_printed_characteristics`,
  `q182_stalker_hag_accepts_every_black_green_hybrid_payment`,
  `q182_keyword_only_landwalk_creatures_evade_only_the_defenders_matching_land`,
  `q182_mirri_cat_warrior_first_strike_kills_a_blocker_before_return_damage`,
  `q182_rograkh_zero_cost_red_kobold_has_menace_first_strike_and_trample`,
  `q182_azorius_first_wing_flying_and_protection_from_enchantments`,
  `q182_azorius_first_wing_rejects_an_enchantment_ability_target`,
  `q182_horizon_drake_flying_and_protection_from_lands`.
- Registry:
  `mechanic_registry::q182_batch_a::q182_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q182_batch_a::q182_keyword_only_cards_match_printed_shapes`,
  `mechanic_registry::q182_batch_a::q182_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v182/evidence/q182-red-canaries.log`, exit 101,
pre-definition run with MissingCard for Mirri and Zodiac Rooster); simplest green
(`q182-green-simplest-3.log`, exit 0, exact filtered 1/1); hardest green
(`q182-green-hardest-3.log`, exit 0, exact filtered 1/1); all six canaries green
(`q182-green-canaries.log`, exit 0, 6/6); focused scenario green (`scenario-tests.log`, exit 0,
34/34); focused registry green (`registry-tests.log`, exit 0, 5/5); preparation
(`evidence-preparation.log`, exit 0) with 39 exact focused tests, formatting, lint, 16 maps and
idempotent metadata Refresh; metadata Refresh (`metadata-refresh.log`, exit 0) added 16
fingerprint rows and 16 checklist flips plus implemented-count line with no unrelated drift.

## Presentation, privacy and acceptance

All characteristic lines map to typed keyword/evasion/protection paths in the review maps. No
hidden information, search, networking or physical-identity surface changed; all keyword,
protection and landwalk prompts/display reuse existing shared paths. Manual/GUI acceptance is
**N/A** beyond existing shared combat/targeting display. MTG applicability: all seven cards are
Commander-legal, normal single-face printed cards; current CR citations above govern their
mechanics and Oracle text is the card-specific authority (Rograkh's pregame Partner rules are
recorded N/A in-game as described above).

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q182-03-keyword-only-creatures`, SHA-256
`ea8893c4186af66fbf1172ce3ca64f26ca08fef05517806c27987d6762372bfa`: **approved for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking defects
reported. No card definition, map mapping, expectation or evidence path for this family changed
after approval; later edits in the shared test modules were family-1 evidence additions and a
wording-only registry assertion message. Review approval remains valid without another round.

## Batch gate

`verify-1d4b0024-0e11-4bb3-998b-cab81b6c401b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q182-01-double-typecycling-creatures`..`q182-03-keyword-only-creatures` (16 cards):
Git diff check, CardData Check and dependency boundary, every package format check, all-target
Clippy and the full Rust suite. **14,319 passed / 0 failed / 1 ignored across 21 suites** (the
14,280 q181 baseline plus 39 new q182 tests: 34 scenario, 5 registry). Logs:
`build/campaign/queue-v182/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-1d4b0024-0e11-4bb3-998b-cab81b6c401b/summary.json`. Product
commit `0af4809cbe138dd8ddfdc4a82b7d51afd61ba163`; remote `origin/card-campaign` matched that
SHA after the push.
