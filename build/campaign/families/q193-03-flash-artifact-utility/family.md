# q193-03-flash-artifact-utility (3 cards)

Queue-v193 family 3 (multi-clause composition, 3 cards). All cards are Commander-legal normal
single-face cards verified against the pinned bulk and rulings hashes in the queue selection.
Exact snapshots: `build/campaign/queue-v193/families/q193-03-flash-artifact-utility/source/`
and `rulings/`. Revalidation: `revalidation.tsv` (3 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Etherium Astrolabe | 8d7194f7-1525-4f6e-b974-b947a254f437 | Flash / {B}, {T}, Sacrifice an artifact: Draw a card. | `tricerules/tricerules-cards/data/etherium_astrolabe.ron`; `.../review-maps/etherium_astrolabe.json` |
| Supply Drop | 9594b8e0-a176-447a-a52e-e1a77175b748 | Flash / When this artifact enters, target creature you control gets +2/+2 until end of turn. / {4}, {T}, Sacrifice this artifact: Draw a card. | `.../data/supply_drop.ron`; `.../review-maps/supply_drop.json` |
| Galvanic Key | d8a552ca-2c7b-410e-bd7e-1bb81465277a | Flash / {3}, {T}: Untap target artifact. | `.../data/galvanic_key.ron`; `.../review-maps/galvanic_key.json` |

## Typed semantics and shipped analogues

- Etherium Astrolabe maps printed `Flash`, blue artifact `{2}{U}` with blue-black color identity
  derived from the `{B}` activation cost, and one activated ability with costs
  `[Mana("{B}"), Tap, SacrificePermanent(filter: (kind: AnyPermanent, controller: You,
  permanent_types: [Artifact]))]` and `Draw(count: 1)` (Trading Post artifact-sacrifice draw
  analogue, printed `{B}` instead of `{1}`). CR 702.8a, 602.1/602.2, 118.3, 701.26, 701.21a,
  121.1. Pinned ruling (2008-10-01): a colored artifact behaves as an artifact and keeps its
  color in every zone; implemented as blue artifact with blue-black Commander color identity.
- Supply Drop maps printed `Flash`, one `WhenSelfEntersBattlefield` trigger with
  `PumpTarget(power: 2, toughness: 2, subject: Chosen((kind: Creature, controller: You)))` and
  one friendly-creature singleton target group (Haazda Officer entry pump analogue with printed
  +2/+2), plus one activated ability `[Mana("{4}"), Tap, SacrificeSelf]` with `Draw(count: 1)`
  (Brass Secretary / Letter of Acceptance analogue). CR 702.8a, 603.6a, 115.1,
  611.2c/613.4c/514.2, 602.1/602.2, 118.3, 701.26, 701.21a, 121.1, 608.2b.
- Galvanic Key maps printed `Flash` and one `[Mana("{3}"), Tap]` activated ability with
  `Untap(subject: Chosen((kind: AnyPermanent, permanent_types: [Artifact])))` and one artifact
  target group (Blossom Dryad / Voltaic Key analogue, printed `{3}` cost). CR 702.8a,
  602.1/602.2, 118.3, 701.26, 701.26b, 115.1, 608.2b.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q193_batch_a.rs`:

- `q193_canary_flash_simplest_galvanic_key`: flashes in for `{2}` on the opponent's main phase,
  then pays `{3}`, `{T}` to untap a tapped artifact on resolution and rejects tapped reuse.
- `q193_canary_flash_hardest_supply_drop`: flashes in for `{3}`, pumps a chosen own creature
  +2/+2 on the entry trigger, then pays `{4}`, `{T}`, sacrifice-self to draw the known top card.
- `q193_flash_cards_cast_at_instant_speed_with_exact_characteristics`: all three flash-cast on
  the opponent's main phase for their exact costs, enter untapped as artifacts with printed
  colors (Etherium Astrolabe blue) and printed Flash; Etherium Astrolabe also has its blue
  registry color checked while in hand per the pinned colored-artifact ruling.
- `q193_etherium_astrolabe_sacrifices_controlled_artifact_to_draw`: pays `{B}`, `{T}`, sacrifices
  another controlled artifact to draw the known top card; can sacrifice itself and still draws;
  rejects opponent artifacts and nonartifact permanents atomically; rejects underfunded (generic
  only), tapped-source and foreign activations; still draws when source is destroyed after
  activation.
- `q193_supply_drop_pumps_only_owned_creature_target_and_fizzles_stale_target`: rejects
  opponent/artifact/player/empty targets while pending, pumps only the chosen own creature
  +2/+2 until cleanup, fizzles on a stale target without pumping a bystander, stages no trigger
  with no friendly creature, and rejects a foreign chooser.
- `q193_galvanic_key_untaps_any_artifact_and_fizzles_stale_target`: untaps own or opponent
  tapped artifacts and an already-untapped artifact (legal no-op) for exact `{3}`, `{T}`;
  rejects nonartifact/underfunded/tapped/foreign attempts; stale target fizzles retaining costs.
- `q193_supply_drop_cost_rejections_and_underfunded_casts`: Supply Drop rejects underfunded,
  tapped-source and foreign activations and the shared matrix rejects all 9 underfunded casts.

Registry module: `q193_batch_identity_matches_the_pinned_bulk`,
`q193_flash_artifact_shapes`, `q193_cards_fingerprint_match_pinned_oracle_text`.

## Rulings / acceptance

One pinned ruling (Etherium Astrolabe, 2008-10-01) is dispositioned in definition comments,
registry identity (blue artifact, blue-black color identity; color in hand checked) and tests;
it adds no new interactive surface. All other cards have no pinned rulings. Shared Flash timing,
entry-trigger targeting, pump, sacrifice-cost and untap behavior only. Manual/GUI acceptance:
**N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`cb5e718dca5928ee0884975cfb86ae5b38453e5aa3868679f968dd5deb4dbb54`:
**APPROVED for reviewed semantics**, no blocking defects, no missing required evidence.
Non-blocking optional nits (stronger in-hand engine color assertion for Astrolabe and Supply
Drop map wording) accepted/deferred with no product change; no delta review opened for this
family.

## Final gate and delivery

Combined full batch gate on unchanged committed tree
`9f04c0ce43cd4d7a764e3a9296bc380f625def9f` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-10e9b7c0-25fe-43b0-9dc8-ad5d0d09400b` PASS exit 0:
  `build/campaign/queue-v193/evidence/gate-batch-v193.log` / `.exit`, summary
  `build/verification-logs/verify-10e9b7c0-25fe-43b0-9dc8-ad5d0d09400b/summary.json`.
  Verification environment, Git diff check, Card Data Check and dependency boundary, every
  package format check, all-target Clippy and full Rust suite passed: **14,564 passed / 0 failed
  / 1 ignored across 21 suites** (14,540 q192 baseline plus 24 new q193 tests: 19 scenario, 5
  registry). Batch covers q193-01-graveyard-return-activations,
  q193-02-artifact-etb-utility and q193-03-flash-artifact-utility (9 cards). Pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `9f04c0ce43cd4d7a764e3a9296bc380f625def9f`.
