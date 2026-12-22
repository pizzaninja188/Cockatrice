# q174-02-affinity-spells (5 cards)

## Selection

Queue-v174 family 2, five cards. The stable typed shape is a printed
`cost_modifiers: [BattlefieldCountGenericReduction(amount_per_match: 1, aggregate: Count,
filter: <printed permanent set>)]` on a direct Instant/Sorcery or Enchantment/Creature
definition, plus the card's printed effect/keywords: Banish to Another Universe (historic union
filter and ETB linked exile), Travel the Overworld (Town filter and draw four), Voyage Home
(artifact filter, draw three then gain 3 life), Thought Monitor (artifact filter, 2/2 artifact
creature Construct with Flying and ETB draw two), and Into Thin Air (artifact filter and
targeted artifact return to owner's hand). Shipped analogues: Myr Enforcer, Utrom Monitor,
Somber Hoverguard and Tangle Golem affinity; Banishing Light linked exile; Cloudblazer draw
trigger; Leave in the Dust bounce; shipped Flying keyword. No new typed contract, engine,
protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v174/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v174/families/q174-02-affinity-spells/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| ae6ef097-bd52-4bf8-81a8-2e6c643fc805 | Banish to Another Universe | {4}{W} | Enchantment | — | Affinity for historic permanents / When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield. |
| 61e3709e-7ecd-4a59-bca1-019d16795740 | Travel the Overworld | {5}{U}{U} | Sorcery | — | Affinity for Towns / Draw four cards. |
| 5c0cbc44-6c31-44fe-a3da-a97a37a01726 | Voyage Home | {5}{W}{U} | Sorcery | — | Affinity for artifacts / You draw three cards and gain 3 life. |
| 9deded8b-cec4-4ede-a50b-131404d456d4 | Thought Monitor | {6}{U} | Artifact Creature — Construct | 2/2 | Affinity for artifacts / Flying / When this creature enters, draw two cards. |
| 06df923f-916e-49f4-960a-7b3fb108c704 | Into Thin Air | {5}{U} | Instant | — | Affinity for artifacts / Return target artifact to its owner's hand. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Banish to Another Universe 1 (2023-10-13: if this enchantment leaves before its ETB trigger
resolves, the target is not exiled); the other four cards 0.

## Rulings and rules

CR 702.41a (affinity: this spell costs `{1}` less to cast for each matching permanent you
control), CR 702.41b (multiple instances each apply), CR 601.2f (total-cost determination;
reductions apply to the generic component while colored pips remain payable), CR 118.7a
(colored mana requirements), CR 202.3 (mana value stays the printed value), CR 700.6 (historic
means artifact, legendary permanent/card, or Saga), CR 603.6a/603.2/603.3 (ETB triggers),
CR 115.1/608.2b (target and stale target), CR 610.3/610.3b (linked exile until the source
leaves; if the named event already occurred before the one-shot effect, the object does not
move), CR 121.1 (draw), CR 119.3 (life gain), CR 702.9a-b (Flying), CR 111.1/111.4 (tokens, no
new token here) and CR 400.3 (return to owner's hand).

Every printed clause is **EXERCISED** by actual-card scenario evidence:

- All five cast at their full printed costs without matching permanents and reject a
  colorless/unreduced or partially reduced payment atomically (card stays in hand, mana pool
  unchanged, no effect occurs).
- Affinity counts only the controller's own matching permanents: each artifact counts once for
  artifact filters; a legendary artifact counts once (not twice) for Banish's historic union;
  Towns count for Travel; opponents' artifacts/Towns/historic permanents never reduce the cost.
  Colored pips remain in the payment (Banish keeps `{W}`, Travel keeps `{U}{U}`, Voyage keeps
  `{W}{U}`, Thought Monitor keeps `{U}`, Into Thin Air keeps `{U}`).
- Banish counts artifact OR legendary OR Saga permanents you control, enters, triggers its
  mandatory ETB ability, and requires an opponent's nonland permanent target (rejecting your
  own permanent and an opponent's land atomically); resolving exiles the target linked until
  Banish leaves, then returns it under its owner's control when Banish is destroyed. If Banish
  leaves before its trigger resolves, the target remains on the battlefield (pinned ruling);
  a stale chosen target that leaves before resolution stays in its new zone.
- Travel the Overworld draws exactly four; Voyage Home draws exactly three and gains exactly 3
  life to its controller only; Thought Monitor is a 2/2 Construct with Flying that draws two on
  entry; Into Thin Air rejects a non-artifact target atomically, returns the targeted artifact
  to its owner's hand (including an opponent-owned artifact) and fizzles when that target is
  gone. Travel, Voyage and Thought Monitor draw only for their controller, leaving the
  opponent's library and hand unchanged.

## The stable typed shape

Each card has one `cost_modifiers[0] = BattlefieldCountGenericReduction(amount_per_match: 1,
aggregate: Count, controllers: Controller, filter: <printed set>)`, and no other cost modifier,
additional cost, spell keyword, or activated/static ability. Artifact filters are
`kind: AnyPermanent, permanent_types: [Artifact]`; Travel uses `required_subtypes: ["Town"]`;
Banish uses `any_of` of three `Controller` branches: `permanent_types: [Artifact]`,
`required_supertypes: ["Legendary"]`, and `required_subtypes: ["Saga"]`. Banish has one
`WhenSelfEntersBattlefield` triggered ability mapped to line 2 with
`ExileUntilSourceLeaves(target: AnyPermanent, controller: Opponent,
excluded_permanent_types: [Land])`; Thought Monitor maps line 2 to `/faces/0/keywords` Flying and
line 3 to a `WhenSelfEntersBattlefield` draw-two trigger. Review maps cover every printed line
and declare the exact primitive symbols and target groups.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Banish to Another Universe | Banishing Light linked exile + Myr Enforcer affinity | `{4}{W}` Enchantment; affinity union for artifacts/legendary/Sagas; ETB linked exile of opponent nonland permanent until source leaves |
| Travel the Overworld | Myr Enforcer affinity + draw spell | `{5}{U}{U}` Sorcery; affinity for Towns; draws four |
| Voyage Home | Myr Enforcer affinity + draw/life spell | `{5}{W}{U}` Sorcery; affinity for artifacts; draws three then gains 3 life |
| Thought Monitor | Utrom Monitor / Cloudblazer artifact-creature ETB draw | `{6}{U}` 2/2 Construct with Flying; affinity for artifacts; ETB draws two |
| Into Thin Air | Somber Hoverguard affinity + Leave in the Dust bounce | `{5}{U}` Instant; affinity for artifacts; returns target artifact to owner's hand |

## Canaries and tests

- Simplest canary: **Into Thin Air** — casts after two own artifacts for `{3}{U}`, returns the
  chosen artifact to its owner's hand and goes to the graveyard.
- Hardest canary: **Banish to Another Universe** — four historic permanents pay exactly `{W}`,
  targets an opponent's nonland permanent, exiles it linked until Banish leaves, then returns it.
- Remaining three cards: Travel the Overworld, Voyage Home and Thought Monitor.
- `scenario q174_batch_a::q174_canary_affinity_simplest_into_thin_air_reduces_and_bounces_artifact`
- `scenario q174_batch_a::q174_canary_affinity_hardest_banish_to_another_universe_counts_historic_and_exiles_until_leaves`
- `scenario q174_batch_a::q174_affinity_historic_counts_each_permanent_once_and_keeps_colored_pips`
- `scenario q174_batch_a::q174_affinity_banish_target_remains_if_source_leaves_before_trigger_resolves`
- `scenario q174_batch_a::q174_affinity_travel_the_overworld_counts_towns_and_draws_four`
- `scenario q174_batch_a::q174_affinity_travel_the_overworld_rejects_unreduced_cost_and_ignores_opposing_towns`
- `scenario q174_batch_a::q174_affinity_voyage_home_artifacts_draw_three_and_gain_three`
- `scenario q174_batch_a::q174_affinity_voyage_home_ignores_opponent_artifacts_and_requires_full_cost`
- `scenario q174_batch_a::q174_affinity_thought_monitor_is_a_2_2_flyer_that_draws_two`
- `scenario q174_batch_a::q174_affinity_cards_cast_at_full_printed_cost_without_matching_permanents`
- `scenario q174_batch_a::q174_affinity_opposing_matching_permanents_never_reduce_or_partially_spend`
- `scenario q174_batch_a::q174_affinity_into_thin_air_fizzles_when_target_artifact_is_gone`
- `mechanic_registry::q174_batch_a::q174_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q174_batch_a::q174_affinity_cards_match_printed_cost_modifiers`
- `mechanic_registry::q174_batch_a::q174_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v174/evidence/q174-red-canaries.log`, exit 101): all six
  simplest/hardest canaries failed with `MissingCard` before any q174 definition existed.
- Focused scenario green (`scenario-tests.log`, exit 0): **32/32**; focused registry green
  (`registry-tests.log`, exit 0): **5/5**.
- Preparation (`../../queue-v174/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 37 exact focused tests,
  authoring lint with `-D warnings`, 19 direct-RON review maps with executable test references,
  and idempotent metadata Refresh. Earlier attempts are retained
  (`evidence-preparation-attempt1..3.log` / `.exit`).
- Metadata Refresh (`metadata-refresh.log`, exit 0): 19 fingerprint rows and 19 checklist flips
  across the batch; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`, exit 0): PASS `problems: 0`; `git diff --check`
  PASS (`diff-check.log`, exit 0); map-evidence subset PASS for the 19 maps
  (`map-evidence-subset.log`, exit 0).
- Round 1 independent review required actual-card evidence additions (no definition, identity,
  map-identity or metadata defect): stale Banish ETB target (new scenario in `q174_batch_a` and
  map fixture), illegal Into Thin Air target and opponent-owned artifact owner's-hand destination,
  and controller-only draw assertions for Travel/Voyage/Thought Monitor.
  Focused/preparation rerun green; delta review and combined batch gate pending.

## Presentation, privacy, targets and choices

All five source line mappings are in their review maps; affinity is a public cost-reduction
calculation over public battlefield permanents. Banish and Into Thin Air use one public target
selection and the shared stale-target/recheck path; Banish's linked exile is public and returns
the card when Banish leaves. Thought Monitor's ETB draw is a public triggered ability drawing
private library cards; Travel and Voyage draw privately. No new interactive, networking, privacy
or physical-identity surface exists beyond shared casting, targeting, draw and trigger prompts;
manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 702.41a-b, 601.2f, 118.7a, 202.3, 700.6, 603.6a/603.2/
603.3, 115.1/608.2b, 610.3/610.3b, 121.1, 119.3, 702.9a-b and 400.3. No production engine,
protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q174-02-affinity-spells`, SHA-256
`ee14be0b84a8abc6e17edefc238860ae719db24d97dc7bd82a9ba4d284cb7639`): **changes required
(evidence only)** — missing stale-target path for Banish's ETB trigger, missing illegal
non-artifact target rejection for Into Thin Air, unasserted owner's-hand destination for an
opponent-owned artifact, and unasserted controller-only draw scope for Travel the Overworld,
Voyage Home and Thought Monitor. No definition, identity, map-identity or metadata defect was
found. Round 2 delta review (frozen bundle `round2-delta-review-bundle-q174-02-affinity-spells`,
SHA-256 `d8f94dbef5b42a993e6cc1078914d27423b405e04b695670789445411305be37`): **APPROVED for
reviewed semantics**, no blocking defects. The new `q174_affinity_banish_stale_target_stays_in_its_new_zone`
scenario and Banish map fixture; Into Thin Air illegal-target and owner-hand assertions; and
Travel/Voyage/Thought Monitor opponent-library/hand snapshots close all four gaps; definitions,
maps (other than the two fixture descriptions), fingerprints and metadata were unchanged across
the delta. Accepted non-blocking observations (no product bytes changed): the registry artifact
affinity loop does not separately assert `amount_per_match`/`aggregate` for the three
artifact-affinity cards (Banish/Travel assert them and scenarios prove behavior), and the Banish
ruling scenario does not additionally assert an unchanged `zone_change_generation`.

Batch gate `verify-344c4782-4be8-456a-86d7-c3acb846e4bb` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q174-01-rebound-spells`..`q174-03-onna-spirit-bounce` (19 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite.
**14,105 passed / 0 failed / 1 ignored across 21 suites** (the 14,068 q173 baseline plus 37 new
q174 tests: 32 scenario, 5 registry). Logs:
`build/campaign/queue-v174/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-344c4782-4be8-456a-86d7-c3acb846e4bb/summary.json`. Product commit
`7e593d646e2c12805e8a2d52ff7f663918265ef2`; remote `origin/card-campaign` matched that SHA after
the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or
physical-identity surface changed.
