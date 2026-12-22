# q177-02-filtered-destroy-spells (8 cards)

## Selection

Queue-v177 family 2, eight cards. The stable typed shape is a one-line
`Destroy(subject: Chosen(ObjectFilter))` spell with one printed characteristic restriction and
one target (`min: 1, max: 1`): Defenestrate (creature without flying), Crush (noncreature
artifact), Saltblast (nonwhite permanent), Reach of Shadows (creature with one or more colors),
Ultimate Price (monocolored creature), Bramblecrush (noncreature permanent), Fragmentize
(artifact or enchantment with mana value 4 or less), and Natural State (artifact or enchantment
with mana value 3 or less). No new typed contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v177/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v177/families/q177-02-filtered-destroy-spells/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| caf840e8-c1d3-4570-8542-432a765c09ff | Defenestrate | {2}{B} | Instant | Destroy target creature without flying. |
| ad4dda1e-2236-45bf-b2f3-f63e790d837d | Crush | {R} | Instant | Destroy target noncreature artifact. |
| a6a9776b-87f4-4a08-8074-d49fbbe417ae | Saltblast | {3}{W}{W} | Sorcery | Destroy target nonwhite permanent. |
| e01382e0-a685-41c4-9ab6-727ffdbf2e0a | Reach of Shadows | {4}{B} | Instant | Destroy target creature that's one or more colors. |
| d740453b-d8f8-48d0-8c50-72a7cdb791b5 | Ultimate Price | {1}{B} | Instant | Destroy target monocolored creature. |
| 367282d6-956b-470d-a131-d22beff610b0 | Bramblecrush | {2}{G}{G} | Sorcery | Destroy target noncreature permanent. |
| f025c1da-734e-4cbb-99d8-9d700d6edbde | Fragmentize | {W} | Sorcery | Destroy target artifact or enchantment with mana value 4 or less. |
| f500f4cc-d5ee-4995-b7b5-96a5f63dfb47 | Natural State | {G} | Instant | Destroy target artifact or enchantment with mana value 3 or less. |

Pinned ruling counts: Defenestrate 0, Crush 1, Saltblast 0, Reach of Shadows 0, Ultimate Price 1,
Bramblecrush 0, Fragmentize 2, Natural State 1. The pinned rulings confirm: an artifact that is
also a creature when Crush tries to resolve is not a legal target and the spell does not resolve;
a monocolored creature is exactly one color and colorless creatures are not monocolored; X in a
mana cost is 0 and a non-copy token has mana value 0; and X in an artifact or enchantment's mana
cost is 0.

## Rules and clauses

CR 701.8 (destroy), CR 701.19 (a regeneration shield replaces ordinary destruction), CR 115.1/
115.1a/601.2c (target at cast), CR 608.2b (stale or rechecked sole target fizzles the spell),
CR 702.9a-b (flying), CR 105.2/105.2b/202.2 (nonwhite, one-or-more colors, monocolored, colorless),
CR 301.1/302.1 (artifact/creature card types), CR 110.1 (permanents), CR 202.3/202.3e (mana
value from printed cost, with X in a permanent's mana cost as 0), CR 202.3a (non-copy token mana
value 0) and CR 707.2 (a token copy inherits the copied object's mana cost) for the printed
bounds.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All eight cast at their exact printed costs, destroy each legal target type/boundary (including
  noncreature artifacts, noncreature permanents, nonwhite permanents, colored and multicolored
  creatures, monocolored creatures, and mana-value boundary artifacts/enchantments), leave
  bystanders and life totals unchanged, and put the spell into its owner's graveyard
  (`q177_filtered_destroy_cards_cast_at_exact_costs_and_destroy_matching_types`).
- All eight reject every excluded case (a flier for Defenestrate, artifact creature/nonartifact
  for Crush, white permanent for Saltblast, colorless creature for Reach of Shadows, multicolored
  and colorless creatures for Ultimate Price, a creature for Bramblecrush, over-bound and
  non-artifact/non-enchantment cases for Fragmentize/Natural State), a player target, an absent
  target, and underfunded mana without spending mana or moving the card; all eight fizzle on a
  stale sole target without affecting a bystander
  (`q177_filtered_destroy_cards_reject_nonmatching_targets_players_underfunded_and_stale`).
- All eight use ordinary destruction, so a regeneration shield saves the target and is consumed;
  changing the target's characteristics/type/mana value after casting makes the spell fizzle on
  its resolution filter recheck
  (`q177_filtered_destroy_cards_allow_regeneration_and_recheck_target_characteristics`).
- Canaries: Defenestrate (simplest) and Ultimate Price (hardest, with color-count boundary)
  (`q177_canary_filtered_simplest_defenestrate_destroys_nonflying_creature`,
  `q177_canary_filtered_hardest_ultimate_price_destroys_monocolored_creature`).

No card reads hidden information; player scope is the spell's controller choosing one legal
permanent target, and privacy is N/A. The mana-value rulings for Fragmentize/Natural State are
reflected by the `max_mana_value` filter and exercised at fixed and dynamic boundaries: Juggernaut
(mana value 4) is legal for Fragmentize and illegal for Natural State; copied Nyxborn Brute
(enchantment mana value 5) is illegal for Fragmentize and copied Juggernaut is illegal for Natural
State; Fragmentize and Natural State also target an Astral Cornucopia cast with X=4
(battlefield mana value 0), a Clue artifact token created by Air Nomad Legacy (non-copy token mana
value 0), and Three Steps Ahead token copies of Juggernaut (copied artifact mana value 4), Nyxborn
Brute (copied enchantment mana value 5), and Nyxborn Courser (copied enchantment mana value 3),
proving X-as-0, non-copy token mana value 0, and copied-object mana-cost inheritance
(`q177_fragmentize_and_natural_state_apply_x_and_token_mana_value_rulings`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Defenestrate | Vanquish the Weak filtered `Destroy` | Creature with `Flying` excluded |
| Crush | Rock Soldiers noncreature-artifact filter | Exact noncreature artifact filter; `{R}` instant |
| Saltblast | Hideous End `not_color` filter | Nonwhite over any permanent; `{3}{W}{W}` sorcery |
| Reach of Shadows | Vanquish the Weak filtered `Destroy` | `min_colors: 1` over creature |
| Ultimate Price | Vanquish the Weak filtered `Destroy` | `min_colors: 1, max_colors: 1` over creature |
| Bramblecrush | Buy Your Silence nonland filter | `excluded_permanent_types: [Creature]` over any permanent |
| Fragmentize | Smother/Requiting Hex mana-value bound + Naturalize union | Artifact or enchantment, `max_mana_value: 4` |
| Natural State | Smother/Requiting Hex mana-value bound + Naturalize union | Artifact or enchantment, `max_mana_value: 3` |

All eight review maps cover line 1 with `/faces/0/spell_effect/0`, `/faces/0/targeting`, the
effect and filter-field primitive references, and executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Defenestrate** (`q177_canary_filtered_simplest_defenestrate_destroys_nonflying_creature`).
- Hardest canary: **Ultimate Price** (`q177_canary_filtered_hardest_ultimate_price_destroys_monocolored_creature`).
- Family tests: `q177_filtered_destroy_cards_cast_at_exact_costs_and_destroy_matching_types`,
  `q177_filtered_destroy_cards_reject_nonmatching_targets_players_underfunded_and_stale`,
  `q177_filtered_destroy_cards_allow_regeneration_and_recheck_target_characteristics`,
  `q177_fragmentize_and_natural_state_apply_x_and_token_mana_value_rulings`.
- Registry: `mechanic_registry::q177_batch_a::q177_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q177_batch_a::q177_filtered_destroy_spells_match_printed_shapes`,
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
`round1-review-bundle-q177-02-filtered-destroy-spells`, SHA-256
`455931eccc6d912e8c74803d2a22bcc549a4b94bd4a58b9e942b2890783dd28f`: **changes required
(missing evidence only)**. Definitions, maps, identities and fingerprints were correct, but the
pinned Fragmentize/Natural State rulings on `{X}` and token mana value were not exercised by an
actual-card scenario. Fixed by adding
`q177_fragmentize_and_natural_state_apply_x_and_token_mana_value_rulings` covering an Astral
Cornucopia cast with X=4 (battlefield mana value 0), an Air Nomad Legacy-created Clue token
(non-copy artifact token mana value 0), and Three Steps Ahead token copies of Juggernaut (artifact
mana value 4), Nyxborn Brute (enchantment mana value 5), and Nyxborn Courser (enchantment mana
value 3), including legal destruction and illegal rejection paths. Accepted non-blocking nits:
shared test-module headers cleaned of rejected cards, and the stale-target helper strengthened to
assert the departed target stays in its owner's hand rather than graveyard/exile. Focused scenario
16/16, registry 5/5 and preparation (21 exact tests) reran green. Round 2 delta review of frozen
bundle `round2-delta-review-bundle-q177-02-filtered-destroy-spells`, SHA-256
`61d11431029cf38304ba4e6a4b5a10f24b75fcc7e9049c0f95a69eeaf4d83ef8`: **approved for reviewed
semantics**, no blocking defects and no missing evidence. Accepted non-blocking wording nits:
corrected CR citation in the test comment to 202.3e and in this record to 202.3e/202.3a/707.2,
and clarified the tested copy-rejection matrix wording; no semantic or test-expectation change.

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
