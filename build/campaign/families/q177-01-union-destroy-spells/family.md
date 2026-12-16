# q177-01-union-destroy-spells (8 cards)

## Selection

Queue-v177 family 1, eight cards. The stable typed shape is a one-line
`Destroy(subject: Chosen((any_of: Some([...]))))` spell with a printed two- or three-way
permanent-type/color union, exactly one target (`min: 1, max: 1`), and no other effect:
Bedevil (artifact, creature, or planeswalker), Fracture (artifact, enchantment, or planeswalker),
Creeping Mold and Reclaiming Vines (artifact, enchantment, or land), Desecration Plague
(enchantment or land), Lava Flow and Wrecking Ball (creature or land), and Stream of Acid (land
or nonblack creature). No new typed contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v177/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v177/families/q177-01-union-destroy-spells/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| bceecc64-96f1-4e7b-8904-0aef90377764 | Bedevil | {B}{B}{R} | Instant | Destroy target artifact, creature, or planeswalker. |
| f21d0319-0509-4ac1-b6e3-10955a26fd7a | Fracture | {W}{B} | Instant | Destroy target artifact, enchantment, or planeswalker. |
| 59180e94-ccdf-4d9f-9a4a-fe55497d0d63 | Creeping Mold | {2}{G}{G} | Sorcery | Destroy target artifact, enchantment, or land. |
| 3ec3d99d-2c49-469a-81d5-f1609b6e49ca | Reclaiming Vines | {2}{G}{G} | Sorcery | Destroy target artifact, enchantment, or land. |
| 131d55d1-7429-4940-b7d2-d759aabff47b | Desecration Plague | {3}{G} | Sorcery | Destroy target enchantment or land. |
| 91c0a76e-3992-437f-b85a-97b0b4adbb84 | Lava Flow | {3}{R}{R} | Sorcery | Destroy target creature or land. |
| 0a1b0910-3b0c-4aa3-b47f-8eb069122743 | Wrecking Ball | {2}{B}{R} | Instant | Destroy target creature or land. |
| 1b9c9083-62c3-46fd-a2a0-6de7de88a3c3 | Stream of Acid | {2}{B}{B} | Sorcery | Destroy target land or nonblack creature. |

Pinned ruling counts: all eight cards have zero pinned rulings. The oracle texts contain no
replacement, optional or hidden-information clauses.

## Rules and clauses

CR 701.8 (destroy moves the permanent from the battlefield to its owner's graveyard), CR 701.19
(a regeneration shield replaces ordinary destruction of the targeted permanent), CR 115.1/
115.1a/601.2c (one target chosen at cast), CR 608.2b (a stale sole target makes the whole spell
fizzle; a target that no longer matches the filter is illegal at resolution), CR 105.2/202.2
(colors from mana cost; nonblack excludes black and includes colorless), CR 301.1/302.1 (artifact
and creature card types), CR 110.1 (permanents), and CR 119.3/121.1 (no life or draw change).

Every printed clause is **EXERCISED** by actual-card scenarios:

- All eight cast at their exact printed costs, accept every printed union branch (including
  planeswalker, land, artifact, enchantment and creature branches where printed), destroy exactly
  that target to its owner's graveyard, leave bystanders and life totals unchanged, and put the
  spell into its owner's graveyard
  (`q177_union_destroy_cards_cast_at_exact_costs_and_destroy_each_legal_type`).
- All eight reject every excluded type, a player target, an absent target, and underfunded mana
  without spending mana or moving the card; all eight fizzle on a stale sole target without
  affecting a bystander (`q177_union_destroy_cards_reject_excluded_types_players_underfunded_and_stale_targets`).
- All eight use ordinary destruction, so a regeneration shield saves the target and is consumed;
  a target changed to an excluded type after casting makes the spell fizzle on its resolution
  filter recheck (`q177_union_destroy_cards_allow_regeneration_and_recheck_resolution`).
- Canaries: Lava Flow (simplest) and Stream of Acid (hardest, with black/colorless color boundary)
  (`q177_canary_union_simplest_lava_flow_destroys_creature_or_land`,
  `q177_canary_union_hardest_stream_of_acid_destroys_land_or_nonblack_creature`).

Stream of Acid explicitly accepts a nonblack green creature and a colorless artifact creature and
rejects a black creature; the shared filter test covers that color boundary. All eight cards are
untargeted apart from their single permanent target; there is no hidden-information interaction
(privacy N/A).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Bedevil | Mortify / Demolish `Destroy(Chosen(any_of))` | Three branches artifact/creature/planeswalker; `{B}{B}{R}` instant |
| Fracture | Mortify / Naturalize union | Artifact/enchantment/planeswalker branches; `{W}{B}` instant |
| Creeping Mold | Demolish artifact-or-land union | Adds enchantment branch; `{2}{G}{G}` sorcery |
| Reclaiming Vines | Demolish artifact-or-land union | Adds enchantment branch; `{2}{G}{G}` sorcery |
| Desecration Plague | Naturalize enchantment/artifact union | Enchantment/land branches; `{3}{G}` sorcery |
| Lava Flow | Demolish artifact-or-land union | Creature/land branches; `{3}{R}{R}` sorcery |
| Wrecking Ball | Demolish artifact-or-land union | Creature/land branches; `{2}{B}{R}` instant |
| Stream of Acid | Hideous End nonblack filter + Demolish land branch | Land or nonblack creature union; `{2}{B}{B}` sorcery |

All eight review maps cover line 1 with `/faces/0/spell_effect/0`, `/faces/0/targeting`, the
effect and filter-field primitive references, and executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Lava Flow** (`q177_canary_union_simplest_lava_flow_destroys_creature_or_land`).
- Hardest canary: **Stream of Acid** (`q177_canary_union_hardest_stream_of_acid_destroys_land_or_nonblack_creature`).
- Family tests: `q177_union_destroy_cards_cast_at_exact_costs_and_destroy_each_legal_type`,
  `q177_union_destroy_cards_reject_excluded_types_players_underfunded_and_stale_targets`,
  `q177_union_destroy_cards_allow_regeneration_and_recheck_resolution`.
- Registry: `mechanic_registry::q177_batch_a::q177_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q177_batch_a::q177_union_destroy_spells_match_printed_shapes`,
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
`round1-review-bundle-q177-01-union-destroy-spells`, SHA-256
`da9abf6960abbfb983da022a864538215e67fb706a43d78ebc0e641472abb45c`: **approved for reviewed
semantics**, no blocking defects, no missing required evidence. Accepted non-blocking evidence/
wording nits fixed before delivery: removed rejected card names from the shared test-module
headers; strengthened the stale-target helper to move the target to its owner's hand and assert
it stays there rather than moving to graveyard/exile; reran focused scenario 16/16, registry 5/5
and preparation (21 exact tests). These evidence-only corrections do not change card semantics,
so no delta review was required for this family.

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
changed beyond existing shared target/payment prompts and zone events. MTG applicability: all
eight cards are Commander-legal, normal single-face printed cards; current CR citations above
govern their mechanics and Oracle text is the card-specific authority.
