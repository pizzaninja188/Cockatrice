# q180-01-etb-gain-life-per-controlled (5 cards)

## Selection

Queue-v180 family 1, five cards. The stable typed shape is a one-line
`WhenSelfEntersBattlefield` trigger with a single `GainLife` effect whose amount is a counted
`BattlefieldCreatures` or `BattlefieldPermanents` expression over a printed controller scope,
optionally multiplied by a fixed coefficient. No new typed contract, engine, protobuf, relay or
client change.

Cards: Speakeasy Server; Goldnight Redeemer; Filigree Angel; Aven Gagglemaster; Archway Angel.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v180/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v180/families/q180-01-etb-gain-life-per-controlled/`. Pinned
inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 4e08e07f-ca30-4e34-b207-d8fe62c03777 | Speakeasy Server | {4}{W} | Creature — Bird Citizen | 3/3 | Flying / When this creature enters, you gain 1 life for each other creature you control. | none |
| 6fe35d1f-20b6-4fa8-a318-79e2d415701a | Goldnight Redeemer | {4}{W}{W} | Creature — Angel | 4/4 | Flying / When this creature enters, you gain 2 life for each other creature you control. | 2012-05-01: amount of life gained is based on the number of other creatures you control when the ability resolves. |
| 4a261c42-825d-4965-8ea7-80d50c43474e | Filigree Angel | {5}{W}{W}{U} | Artifact Creature — Angel | 4/4 | Flying / When this creature enters, you gain 3 life for each artifact you control. | 2009-05-01: counts Filigree Angel itself if it is still on the battlefield and still an artifact when the ability resolves. |
| 8c601628-b1ed-467b-ba92-8572343147f8 | Aven Gagglemaster | {3}{W}{W} | Creature — Bird Warrior | 4/3 | Flying / When this creature enters, you gain 2 life for each creature you control with flying. | 2020-06-23: amount determined only as the ability resolves; counts itself if still on the battlefield then. |
| f2cf087a-d89a-4145-9394-945ce41c8cca | Archway Angel | {5}{W} | Creature — Angel | 3/4 | Flying / When this creature enters, you gain 2 life for each Gate you control. | none |

## Rules and clauses

CR 603.6a (enters-the-battlefield trigger), 608.2h (the counted set is read as the trigger
resolves, not fixed at trigger time), 119.3/119.5 (life gain changes life totals), 702.9a-b
(flying), 109.1/205.2a/205.3m (artifact creature and Gate subtype characteristics), 115.1 (the
trigger targets nothing), and 608.2b (no target check applies). No card can be cast without
paying its exact printed mana cost (CR 601.2f-h and 202.1).

Pinned rulings are dispositioned as follows:

- Goldnight Redeemer 2012-05-01: **EXERCISED** by
  `q180_gain_life_cards_count_at_resolution_and_include_self_where_printed`, which destroys one
  other controlled creature after Goldnight Redeemer enters and before its trigger resolves, so
  the gain is 2 rather than 4.
- Filigree Angel 2009-05-01: **EXERCISED** both by the canary (2 controlled artifacts including
  Filigree Angel itself, 3 life each) and by the resolution-time scenario (Filigree Angel is
  destroyed before resolution so only the remaining artifact is counted, 3 life).
- Aven Gagglemaster 2020-06-23: **EXERCISED** by the resolution-time scenario (Aven is destroyed
  before resolution, leaving only one other controlled flier, 2 life) and the canary count test.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All five cast at their exact printed costs, keep their printed white/blue identity bodies and
  Flying keyword, gain exactly 1 life per other controlled creature (Speakeasy
  Server), 2 life per other controlled creature (Goldnight Redeemer), 3 life per controlled
  artifact including itself (Filigree Angel), 2 life per controlled flying creature including
  itself (Aven Gagglemaster), and 2 life per controlled Gate (Archway Angel), while excluding
  opponent-controlled matching permanents and preserving hand, library and opponent totals
  (`q180_gain_life_cards_cast_at_exact_costs_and_count_printed_controller_scope`,
  `q180_canary_gain_life_simplest_speakeasy_server_gains_one_per_other_creature`,
  `q180_canary_gain_life_hardest_filigree_angel_gains_three_per_artifact_including_itself`).
- All five reject an underfunded cast atomically without spending mana, moving the card,
  entering the battlefield or gaining life
  (`q180_gain_life_cards_reject_underfunded_casts_without_gaining_life`).
- Resolution-time counting, source self-inclusion where printed and source removal before
  resolution are proved for Speakeasy Server, Goldnight Redeemer, Filigree Angel and Aven
  Gagglemaster with a real instant (Murder) cast while the entry trigger is on the stack
  (`q180_gain_life_cards_count_at_resolution_and_include_self_where_printed`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Speakeasy Server | Dwarven Priest / Angel of Renewal `GainLife(Count(BattlefieldCreatures(...)))` | `exclude_source: true` for "other", Flying, printed 4W 3/3 Bird Citizen |
| Goldnight Redeemer | Speakeasy Server + Festival of Trokin coefficient | `Affine` coefficient 2, printed 4WW 4/4 Angel |
| Filigree Angel | Festival of Trokin coefficient + BattlefieldPermanents artifact count | coefficient 3, artifact permanent count includes source, printed 5WWU 4/4 artifact Angel |
| Aven Gagglemaster | Aerial Assault Flying keyword count + Festival of Trokin coefficient | coefficient 2, includes source flier, printed 3WW 4/3 Bird Warrior |
| Archway Angel | Festival of Trokin coefficient + Gate-subtype permanent count | coefficient 2, Gate subtype filter, printed 5W 3/4 Angel |

All review maps cover the printed keyword and trigger lines with `/faces/0/keywords`,
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0`, and the
`GainLife`/`CountExpression`/keyword primitive references plus executable scenario/registry
test references.

## Canaries and tests

- Simplest canary: **Speakeasy Server**
  (`q180_canary_gain_life_simplest_speakeasy_server_gains_one_per_other_creature`).
- Hardest canary: **Filigree Angel**
  (`q180_canary_gain_life_hardest_filigree_angel_gains_three_per_artifact_including_itself`).
- Family tests: `q180_gain_life_cards_cast_at_exact_costs_and_count_printed_controller_scope`,
  `q180_gain_life_cards_reject_underfunded_casts_without_gaining_life`,
  `q180_gain_life_cards_count_at_resolution_and_include_self_where_printed`.
- Registry: `mechanic_registry::q180_batch_a::q180_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q180_batch_a::q180_gain_life_creatures_match_printed_shapes`,
  `mechanic_registry::q180_batch_a::q180_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v180/evidence/q180-red-canaries.log`, exit 101, all
six final canaries failed with MissingCard before definitions); simplest green
(`q180-green-simplest-1.log`, exit 0, 1/1); hardest green
(`q180-green-hardest-1.log`, exit 0, 1/1); all six canaries green
(`q180-green-canaries.log`, exit 0, 6/6); focused scenario green (`scenario-tests.log`, exit 0,
20/20 across the three families); focused registry green (`registry-tests.log`, exit 0, 5/5);
preparation (`evidence-preparation.log`, exit 0) with workspace formatting, canonical card IDs,
conformance, all 25 exact focused tests, authoring lint with `-D warnings`, 15 direct-RON review
maps, and idempotent metadata Refresh; metadata Refresh (`metadata-refresh.log`, exit 0) added
15 fingerprint rows and 15 checklist flips with no unrelated fingerprint, fragment, exception
or checklist drift.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. Life gain is a public life-total change; no cards are revealed, searched, milled or
targeted, and no hidden-information, interactive, networking or physical-identity surface
changed. Manual/GUI acceptance is **N/A** beyond existing shared life-total display. MTG
applicability: all five cards are Commander-legal, normal single-face printed cards; current CR
citations above govern their mechanics and Oracle text is the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q180-01-etb-gain-life-per-controlled`, SHA-256
`e27897b8018a9f1671a01d9ac456f61df9f4920da64aaabd8892cf202c3ec061`: **approved for reviewed
semantics**, no blocking defects, no missing required evidence and no optional improvements. An
accepted evidence-only bookkeeping update after review refreshed the family-record batch-test
counts (20 scenario / 25 exact focused tests after q180-02/03 round-2 additions); no family-1
definition, map or test semantics changed, so no delta review was required.

## Batch gate

`verify-4a406355-4f42-4edd-89a4-a71b01ca88c2` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q180-01-etb-gain-life-per-controlled`..`q180-03-etb-untap` (15 cards): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy
and the full Rust suite. **14,253 passed / 0 failed / 1 ignored across 21 suites** (the 14,228
q179 baseline plus 25 new q180 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v180/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-4a406355-4f42-4edd-89a4-a71b01ca88c2/summary.json`. Product
commit `5f2695dab889535ead919991072fbbe6001b1dc7`; remote `origin/card-campaign` matched that
SHA after the push.
