# q178-01-destroy-prevent-regeneration (6 cards)

## Selection

Queue-v178 family 1, six cards. The stable typed shape is a one-line
`DestroyPreventingRegeneration(subject: Chosen(ObjectFilter))` spell with a printed
characteristic/type filter, exactly one target (`min: 1, max: 1`), and no other effect:
Befoul (land or nonblack creature), Dark Banishing (nonblack creature), Fissure (creature or
land), Purge (artifact creature or black creature), Putrefy (artifact or creature), and Terror
(nonartifact, nonblack creature). No new typed contract, engine, protobuf, relay or client
change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v178/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v178/families/q178-01-destroy-prevent-regeneration/`. Pinned
inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Fatal Blow and Tunnel
passed revalidation but were ejected before admission because the shared generic conformance
fixture has no damaged creature target or Wall creature target respectively; no engine blocker
applies and neither is recorded in `blocked.tsv`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text | Pinned rulings |
|---|---|---|---|---|---|
| c573c59a-5a79-4fe1-a6d8-5e0153b5c059 | Befoul | {2}{B}{B} | Sorcery | Destroy target land or nonblack creature. It can't be regenerated. | 2004-10-04: not modal; the target must be a land or non-black creature when announced and on resolution. |
| 0df450be-9bd2-45be-ae59-fa8d19f6a391 | Dark Banishing | {2}{B} | Instant | Destroy target nonblack creature. It can't be regenerated. | none |
| c8b1e9f3-b014-4e57-b278-6d84a7e88b23 | Fissure | {3}{R}{R} | Instant | Destroy target creature or land. It can't be regenerated. | none |
| d06f0f7c-0270-44be-991a-a5ebbddb0900 | Purge | {1}{W} | Instant | Destroy target artifact creature or black creature. It can't be regenerated. | none |
| 9b271430-f53d-42d6-a547-2f286dd9bcb6 | Putrefy | {1}{B}{G} | Instant | Destroy target artifact or creature. It can't be regenerated. | 2006-02-01: not modal; when it resolves it destroys the target if it is a creature or an artifact, even if it changed between the two. |
| b81f041d-98db-4408-9472-c483e4a502bc | Terror | {1}{B} | Instant | Destroy target nonartifact, nonblack creature. It can't be regenerated. | none |

## Rules and clauses

CR 701.8 (destroy moves the permanent from the battlefield to its owner's graveyard), CR 701.19c
(destruction that says it can't be regenerated is not replaced by a regeneration shield), CR
115.1/115.1a/601.2c (one target chosen at cast), CR 608.2b (a stale sole target fizzles; a
target that no longer matches the filter is illegal at resolution), CR 105.2/202.2 (colors from
mana cost; nonblack excludes black and includes colorless), CR 301.1/302.1 (artifact and
creature card types), CR 110.1 (permanents), and CR 119.3/121.1 (no life or draw change).
Befoul's and Putrefy's pinned rulings confirm the disjunctions are not modal and recheck the
target's current type on resolution.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All six cast at their exact printed costs, accept every printed legal branch/target shape
  (including lands, artifacts, artifacts creatures, nonblack creatures, and black creatures as
  printed), destroy exactly that target to its owner's graveyard, leave bystanders and life
  totals unchanged, and put the spell into its owner's graveyard
  (`q178_destroy_prevent_regeneration_cards_cast_at_exact_costs_and_destroy_legal_targets`).
- All six reject every excluded type/color, a player target, an absent target, and underfunded
  mana without spending mana or moving the card; all six fizzle on a stale sole target without
  affecting a bystander
  (`q178_destroy_prevent_regeneration_cards_reject_illegal_players_underfunded_and_stale`).
- All six bypass a regeneration shield (target still goes to the graveyard) and recheck their
  filter on resolution, with a target that stopped matching surviving as the spell fizzles
  (`q178_destroy_prevent_regeneration_cards_bypass_regeneration_and_recheck_filters`).
- The four disjunction spells (Befoul, Fissure, Purge, Putrefy) prove non-modal current-branch
  rechecks: changing the same permanent from one matching branch to the other preserves
  legality and destruction; changing Putrefy's target to an enchantment (neither branch) makes
  the spell fizzle
  (`q178_union_destroy_prevent_regeneration_cards_apply_nonmodal_recheck_rulings`).
- Canaries: Dark Banishing (simplest) and Purge (hardest, with artifact-creature/black-creature
  branches) (`q178_canary_destroy_simplest_dark_banishing_destroys_nonblack_creature`,
  `q178_canary_destroy_hardest_purge_destroys_artifact_or_black_creature`).

Terror explicitly accepts a colorless nonartifact creature and rejects black and artifact
creatures; Dark Banishing accepts colorless/nonblack creatures and rejects black; Purge accepts
an artifact creature and a black creature and rejects a green nonartifact creature. All cards
are untargeted apart from their single permanent target; no hidden-information interaction
(privacy N/A).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Befoul | q177 Stream of Acid / Demolish `Destroy(Chosen(any_of))` + Flesh to Dust | Land or nonblack creature branches with `DestroyPreventingRegeneration`; `{2}{B}{B}` sorcery |
| Dark Banishing | Hideous End nonblack creature filter + Flesh to Dust | Nonblack creature filter with `DestroyPreventingRegeneration`; `{2}{B}` instant |
| Fissure | q177 Lava Flow creature-or-land union + Flesh to Dust | Creature/land branches with `DestroyPreventingRegeneration`; `{3}{R}{R}` instant |
| Purge | q177 union destroy + Flesh to Dust | Artifact creature (kind Creature + Artifact type) or black creature branches; `{1}{W}` instant |
| Putrefy | q177 Creeping Mold artifact/enchantment/land union + Flesh to Dust | Artifact or creature branches with `DestroyPreventingRegeneration`; `{1}{B}{G}` instant |
| Terror | q177 union/filter destroy + Flesh to Dust | Nonartifact, nonblack creature filter with `DestroyPreventingRegeneration`; `{1}{B}` instant |

All six review maps cover line 1 with `/faces/0/spell_effect/0`, `/faces/0/targeting`, the
effect and filter-field primitive references, and executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Dark Banishing** (`q178_canary_destroy_simplest_dark_banishing_destroys_nonblack_creature`).
- Hardest canary: **Purge** (`q178_canary_destroy_hardest_purge_destroys_artifact_or_black_creature`).
- Family tests: `q178_destroy_prevent_regeneration_cards_cast_at_exact_costs_and_destroy_legal_targets`,
  `q178_destroy_prevent_regeneration_cards_reject_illegal_players_underfunded_and_stale`,
  `q178_destroy_prevent_regeneration_cards_bypass_regeneration_and_recheck_filters`,
  `q178_union_destroy_prevent_regeneration_cards_apply_nonmodal_recheck_rulings`.
- Registry: `mechanic_registry::q178_batch_a::q178_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q178_batch_a::q178_destroy_prevent_regeneration_spells_match_printed_shapes`,
  `mechanic_registry::q178_batch_a::q178_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v178/evidence/q178-red-canaries.log`, exit 101, all
six final canaries missing cards); simplest green 3/3
(`q178-green-simplest-canaries.log`, exit 0); hardest green 3/3
(`q178-green-hardest-canaries.log`, exit 0); focused scenario green 19/19
(`scenario-tests.log`, exit 0); focused registry green 5/5 (`registry-tests.log`, exit 0);
preparation (`evidence-preparation.log`, exit 0) with workspace formatting, canonical card IDs,
conformance, all 24 exact focused tests, authoring lint, 16 map checks and idempotent metadata
Refresh; metadata Refresh (`metadata-refresh.log`, exit 0) added 16 fingerprint rows and 16
checklist flips with only the expected count line change.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q178-01-destroy-prevent-regeneration`, SHA-256
`6f6e59da83f4e77ab3d4577a47835d6db2f932930bb4bf8416cfeed8df1e1781`: **changes required
(missing evidence only)**, no blocking definition/map/identity defect. Blocking evidence gap
fixed: added `changeling_wayfinder` as a colorless nonartifact creature legal fixture for Terror
in the shared scenario test (exercises CR 105.2/202.2 colorless/nonblack acceptance; the
recorded family expectation was unchanged). Accepted non-blocking nits fixed: corrected
`fissure.ron`'s copy-from comment to cite Lava Flow (not Demolish); corrected the Putrefy row's
Creeping Mold union wording to artifact/enchantment/land. Reran focused scenario 19/19 (exit
0) and preparation (exit 0; conformance, 24 exact tests, lint, maps, refresh).
Round 2 delta review of bundle `round2-delta-review-bundle-q178-01-destroy-prevent-regeneration`,
SHA-256 `4f8e8edd3e65f015fa0763b5b0caefeac450c443abdf9d79328638cb0c79b8ba`: **approved for
reviewed semantics**, no blocking defects, missing evidence or non-blocking nits. No third
review round opened.

## Batch gate

`verify-6df81560-a038-4df4-ad1b-a7489bdd6029` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q178-01-destroy-prevent-regeneration`..`q178-03-etb-minus-counters` (16 cards): Git
diff check, CardData Check and dependency boundary, every package format check, all-target
Clippy and the full Rust suite. **14,203 passed / 0 failed / 1 ignored across 21 suites** (the
14,179 q177 baseline plus 24 new q178 tests: 19 scenario, 5 registry). Logs:
`build/campaign/queue-v178/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-6df81560-a038-4df4-ad1b-a7489bdd6029/summary.json`. Product
commit `ffcc4e49bf519cf3d839ed1538ad40e8062bb533`; remote `origin/card-campaign` matched that
SHA after the push.

## Acceptance

Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed beyond existing shared target/payment prompts and zone events. MTG
applicability: all six cards are Commander-legal, normal single-face printed cards; current CR
citations above govern their mechanics and Oracle text is the card-specific authority.
