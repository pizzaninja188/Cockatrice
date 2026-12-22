# q177-03-filtered-exile-spells (5 cards)

## Selection

Queue-v177 family 3, five cards. The stable typed shape is a one-line
`Exile(subject: Chosen(ObjectFilter))` spell with one printed characteristic restriction and one
target (`min: 1, max: 1`): Pillar of Light (creature with toughness 4 or greater), Vanishing Verse
(monocolored permanent), Shoot Down (artifact, enchantment, or creature with flying), Celestial
Purge (black or red permanent), and Isolate (permanent with mana value 1). No new typed contract,
engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v177/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v177/families/q177-03-filtered-exile-spells/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 643c1ee3-a653-4a6c-b705-a61f3b67e38c | Pillar of Light | {2}{W} | Instant | Exile target creature with toughness 4 or greater. |
| 5b8f0cdf-572d-4025-b930-79291f7c35be | Vanishing Verse | {W}{B} | Instant | Exile target monocolored permanent. |
| 2a89feeb-9e66-4539-bd75-7d9d53f52d49 | Shoot Down | {3}{G} | Sorcery | Exile target artifact, enchantment, or creature with flying. |
| ec1f6188-2516-46ac-8a03-7b7285b23a62 | Celestial Purge | {1}{W} | Instant | Exile target black or red permanent. |
| f42d4556-5be2-4861-9f88-1b630b43eff2 | Isolate | {W} | Instant | Exile target permanent with mana value 1. |

Pinned ruling counts: Pillar of Light 0, Vanishing Verse 1, Shoot Down 0, Celestial Purge 1,
Isolate 1. The pinned rulings confirm: a monocolored permanent is exactly one color and
colorless permanents are not monocolored; lands are colorless even if their frames have colored
elements, so a Swamp, Mountain, or other land is not a legal target for Celestial Purge unless
another effect makes it black or red; and X in a mana cost is considered 0 for Isolate.

## Rules and clauses

CR 701.13 (exile moves the permanent to its owner's exile), CR 115.1/115.1a/601.2c (target at
cast), CR 608.2b (stale or rechecked sole target fizzles the spell), CR 105.2/105.2b/202.2
(colors from mana cost, multicolored, monocolored, colorless lands), CR 202.3/202.3e (mana value
from printed cost, with X in a permanent's mana cost as 0), CR 702.9a-b (flying), and CR 110.1
(permanents). Exile is not destroy:
regeneration does not replace it.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All five cast at their exact printed costs, exile each legal target type/boundary (a 4-toughness
  creature, monocolored creatures/permanents, artifacts, enchantments, a flying creature, black
  and red permanents, and a mana-value-1 permanent), leave bystanders and life totals unchanged,
  put the target in its owner's exile (not graveyard), and put the spell into its owner's
  graveyard (`q177_filtered_exile_cards_cast_at_exact_costs_and_exile_matching_permanents`).
- All five reject every excluded case (a creature below toughness 4 and noncreature for Pillar of
  Light, multicolored/colorless/land cases for Vanishing Verse and Celestial Purge, a nonflying
  creature/land/planeswalker for Shoot Down, and mana-value 0/2/3 cases for Isolate), a player
  target, an absent target, and underfunded mana without spending mana or moving the card; all
  five fizzle on a stale sole target without affecting a bystander
  (`q177_filtered_exile_cards_reject_nonmatching_targets_players_underfunded_and_stale`).
- Changing the target's characteristics/type after casting makes the spell fizzle on its
  resolution filter recheck (`q177_filtered_exile_cards_recheck_target_characteristics_on_resolution`).
- Canaries: Pillar of Light (simplest) and Shoot Down (hardest, with three-way union and flying)
  (`q177_canary_exile_simplest_pillar_of_light_exiles_toughness_four`,
  `q177_canary_exile_hardest_shoot_down_exiles_artifact_enchantment_or_flier`).

Celestial Purge explicitly rejects a forest land target per the pinned ruling and accepts black
and red creatures; Vanishing Verse rejects colorless artifacts/lands and accepts monocolored
permanents; Isolate rejects mana-value-0/2/3 permanents (including Astral Cornucopia, an
`{X}{X}{X}` artifact whose battlefield mana value is 0, exercising the pinned 2018-07-13 X-as-0
ruling) and accepts mana-value-1 permanents. No card reads hidden information; privacy is N/A.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Pillar of Light | Expel `Exile(Chosen(...))` + Sungold Barrage toughness threshold | Creature filter `toughness: Some(AtLeast(4))`; exile instead of destroy |
| Vanishing Verse | Expel `Exile(Chosen(...))` | Any permanent with `min_colors: 1, max_colors: 1` |
| Shoot Down | Altar's Light / Shattered Wings union | Artifact/enchantment/flying creature union; Exile without surveil |
| Celestial Purge | Shivan Wurm color union | Black/red any-permanent branches; Exile |
| Isolate | Smother/Requiting Hex mana-value bounds + Expel | Exact mana value 1 over any permanent |

All five review maps cover line 1 with `/faces/0/spell_effect/0`, `/faces/0/targeting`, the
effect and filter-field primitive references, and executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Pillar of Light** (`q177_canary_exile_simplest_pillar_of_light_exiles_toughness_four`).
- Hardest canary: **Shoot Down** (`q177_canary_exile_hardest_shoot_down_exiles_artifact_enchantment_or_flier`).
- Family tests: `q177_filtered_exile_cards_cast_at_exact_costs_and_exile_matching_permanents`,
  `q177_filtered_exile_cards_reject_nonmatching_targets_players_underfunded_and_stale`,
  `q177_filtered_exile_cards_recheck_target_characteristics_on_resolution`.
- Registry: `mechanic_registry::q177_batch_a::q177_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q177_batch_a::q177_filtered_exile_spells_match_printed_shapes`,
  `mechanic_registry::q177_batch_a::q177_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v177/evidence/q177-red-canaries.log`, exit 101, all 6
final canaries missing cards); simplest green 3/3 (`q177-green-simplest-canaries.log`, exit 0);
hardest green 3/3 (`q177-green-hardest-canaries.log`, exit 0); focused scenario green 16/16
(`scenario-tests.log`, exit 0); focused registry green 5/5 (`registry-tests.log`, exit 0);
preparation (`evidence-preparation.log`, exit 0) with formatting, canonical IDs, conformance,
all 21 exact focused tests, authoring lint, 21 map checks and idempotent metadata Refresh;
metadata Refresh (`metadata-refresh.log`, exit 0) added 21 fingerprint rows and 21 checklist
flips with only the expected count line change.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q177-03-filtered-exile-spells`, SHA-256
`3ba7957a78f9775e4b2d26e76981a92cb0215c1e24bf8fd36ab4580afbcd1e77`: **changes required
(missing evidence only)**. Definitions, maps, identities and fingerprints were correct, but
Isolate's pinned 2018-07-13 X-as-0 ruling was not exercised because the illegal fixture list used
only a land for mana value 0. Fixed by adding Astral Cornucopia (`{X}{X}{X}`, battlefield mana
value 0) to Isolate's illegal fixtures in the shared rejection scenario. Accepted non-blocking
nits fixed: shared test-module headers cleaned of rejected cards; stale-target helper strengthened
to assert the departed target stays in its owner's hand; clarifying comment wording in
`shoot_down.ron` (comment only; the definition already omitted surveil). Focused scenario 16/16,
registry 5/5 and preparation (21 exact tests) reran green. Round 2 delta review of frozen bundle
`round2-delta-review-bundle-q177-03-filtered-exile-spells`, SHA-256
`018c730fd9f528e8c6795d3d926222c47a418265c147f9173ca3b604ea6cbe00`: **approved for reviewed
semantics**, no blocking defects and no missing evidence. Accepted non-blocking nit: Astral
Cornucopia's `{X}{X}{X}` cost would also be rejected under a buggy positive-X treatment, but the
same module explicitly asserts its battlefield mana value is 0 after casting with X=4, so the
pinned ruling is independently anchored; no further round was opened (two-round batch cap).

## Batch gate

`verify-a1deb07f-2dab-4621-9573-ed9d3c0a71ac` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q177-01-union-destroy-spells`..`q177-03-filtered-exile-spells` (21 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,179 passed / 0 failed / 1 ignored across 21 suites** (the 14,158 q176
baseline plus 21 new q177 tests: 16 scenario, 5 registry). Logs:
`build/campaign/queue-v177/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-a1deb07f-2dab-4621-9573-ed9d3c0a71ac/summary.json`. Product commit
`ac5818388690737a27b13727306170f02fb8798d`; remote `origin/card-campaign` matched that SHA after
the push.

## Acceptance

Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity surface
changed beyond existing shared target/payment prompts and zone events. MTG applicability: all five
cards are Commander-legal, normal single-face printed cards; current CR citations above govern
their mechanics and Oracle text is the card-specific authority.
