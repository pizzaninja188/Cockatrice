# q199-03-regenerate-auras (5 cards)

Queue-v199 family 3 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v199/families/q199-03-regenerate-auras/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v199/revalidation.tsv`
(5 PASS). Pinned ruling counts: all five cards 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Jolrael's Favor | bf71cca7-be71-4429-9cb6-1eb34ff847eb | Flash / Enchant creature / {1}{G}: Regenerate enchanted creature. | `tricerules/tricerules-cards/data/jolraels_favor.ron`; `authoring/review-maps/jolraels_favor.json` |
| The Brute | 99587b7a-cbd0-4ade-b517-50aaf0635fb1 | Enchant creature / Enchanted creature gets +1/+0. / {R}{R}{R}: Regenerate enchanted creature. | `.../data/the_brute.ron`; `.../review-maps/the_brute.json` |
| Blessing of Leeches | 923b725a-e189-4b61-b01a-c5056f1328ba | Flash / Enchant creature / At the beginning of your upkeep, you lose 1 life. / {0}: Regenerate enchanted creature. | `.../data/blessing_of_leeches.ron`; `.../review-maps/blessing_of_leeches.json` |
| Dark Privilege | 29f4c69a-ca59-4e9f-a808-87ba85b34f2f | Enchant creature / Enchanted creature gets +1/+1. / Sacrifice a creature: Regenerate enchanted creature. | `.../data/dark_privilege.ron`; `.../review-maps/dark_privilege.json` |
| Keldon Mantle | 170cc0c4-0fba-4751-8613-e934b0438364 | Enchant creature / {B}: Regenerate enchanted creature. / {R}: Enchanted creature gets +1/+0 until end of turn. / {G}: Enchanted creature gains trample until end of turn. | `.../data/keldon_mantle.ron`; `.../review-maps/keldon_mantle.json` |

## Typed semantics and shipped analogues

- **Jolrael's Favor**: `Enchantment — Aura` for `{1}{G}`, `keywords: [Flash]`, line 2
  `AuraAttach()` to a creature, line 3 top-level `Regenerate(subject: AttachedObject)` at
  `Mana("{1}{G}")`. Copy of Serpent Skin/Regeneration with the printed Flash and cost, no static
  modifier (CR 702.8a, 303.4a, 602.1/602.2, 701.19a-b).
- **The Brute**: Aura for `{1}{R}`, `AuraAttach`, line 2 `AttachedModifier(delta_power 1,
  delta_toughness 0)` and line 3 `Regenerate(AttachedObject)` at `{R}{R}{R}`. Copy of Carapace/
  Gaea's Embrace (CR 303.4a, 613.4c, 602.1/602.2, 701.19a-b).
- **Blessing of Leeches**: Aura for `{2}{B}`, `Flash`, `AuraAttach`, line 3
  `AtBeginningOfUpkeep(Controller)` trigger with `LoseLife(amount: Fixed(1), who: Controller)`,
  line 4 `Regenerate(AttachedObject)` at `Mana("{0}")`. Copy of Serpent Skin, Moroii's upkeep loss
  and Regeneration/Flowstone Hellion's zero-mana activation form (CR 702.8a, 303.4a, 503.1a/603.1,
  119.3, 602.1/602.2, 701.19a-b).
- **Dark Privilege**: Aura for `{1}{B}`, `AuraAttach`, line 2 `AttachedModifier(+1/+1)` and line 3
  `SacrificePermanent(filter: Creature, controller: You)` cost with `Regenerate(AttachedObject)`.
  Copy of Carapace/Thrull Retainer and Bloodflow Connoisseur's sacrifice cost (CR 303.4a, 613.4c,
  602.1/602.2, 701.21a, 701.19a-b, 608.2h).
- **Keldon Mantle**: Aura for `{1}{R}` with black-green-red color identity from its activation
  symbols. Line 1 `AuraAttach`; line 2 `{B}` `Regenerate(AttachedObject)`; line 3 `{R}`
  `PumpTarget(power 1, toughness 0, subject AttachedObject)`; line 4 `{G}`
  `GrantKeywords(subject AttachedObject, keywords [Trample])`. Copy of Regeneration/Gaea's
  Embrace, Firebreathing and the shipped attached Trample grant (CR 303.4a, 602.1/602.2,
  701.19a-b, 611.2a/613.4c/514.2, 613.1f/702.19, 903.4).

No new typed contract, primitive, keyword or presentation shape was added. Maps cover every raw
printed line; no tokens are referenced. Manual/GUI acceptance is **N/A** (shared engine surfaces
only; no new interactive, networking, privacy or physical-identity path).

## Pinned rulings disposition

All five cards have zero pinned rulings in `build/campaign/source/rulings.jsonl.gz`; each empty
ruling snapshot is retained under `queue-v199/families/q199-03-regenerate-auras/rulings/`.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q199_batch_a.rs` (18 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q199_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q199_canary_aura_simplest_jolraels_favor`: cast `{1}{G}`, Flash keyword, attach, no P/T
  modifier, unpaid regeneration rejection, `{1}{G}` shield, first destruction replaced while
  attached, second destruction kills creature and Aura, expiry logic.
- `q199_canary_aura_hardest_keldon_mantle`: cast `{1}{R}`, attach, per-color activation validation
  (`{B}`/`{R}`/`{G}` exact costs and wrong-color rejection), shield, +1/+0 and Trample until
  cleanup, aura stays attached and shield expires at cleanup.
- `q199_aura_regenerate_brute_and_blessing_costs_flash_upkeep`: The Brute +1/+0 and `{R}{R}{R}`
  underfunded/valid shield with cleanup expiry; Blessing of Leeches Flash cast on opponent's turn,
  `{0}` activation without mana, shield, controller-only upkeep 1-life trigger on own vs opponent
  upkeep.
- `q199_aura_regenerate_dark_privilege_sacrifice_and_stale_attachment`: +1/+1, opponent/artifact/
  departed-creature sacrifice rejections, controlled creature sacrifice shield and cleanup expiry,
  self-sacrifice of enchanted creature leaving the Aura behind with no shield.
- `q199_aura_regenerate_land_stale_target_and_flash_timing`: all five reject land targets
  atomically and fizzle on stale creature targets without attaching; Flash lets Jolrael's Favor
  and Blessing of Leeches cast on opponent's turn while The Brute, Dark Privilege and Keldon
  Mantle are rejected atomically.
- `q199_all_cards_reject_underfunded_casts_atomically`: shared 15-card underfunded-cast matrix.
- Registry `q199_batch_identity_matches_the_pinned_bulk`,
  `q199_cards_fingerprint_match_pinned_oracle_text`, `q199_regenerate_aura_shapes` assert exact
  identity/color identity including Keldon Mantle's B,R,G order, fingerprints, AuraAttach,
  modifiers, trigger, costs and Regenerate/Pump/GrantKeywords subjects.

## Evidence and delivery

- Canaries: simplest Jolrael's Favor and hardest Keldon Mantle were red before RON admission
  (`build/campaign/queue-v199/evidence/20261219-053446-111-q199-red-canary.log`, wrapper exit 1,
  6/6 canaries MissingCard) and green after canary RONs
  (`build/campaign/queue-v199/evidence/20261219-054410-974-q199-green-canary.log`, exit 0, 6/6).
- Focused scenario tests `build/campaign/queue-v199/evidence/20261219-070139-012-q199-scenario-tests.log`
  (exit 0, 18/18); focused registry tests
  `build/campaign/queue-v199/evidence/20261219-070850-036-q199-registry-tests.log` (exit 0, 5/5).
- Preparation `prepare-card-batch-baf9a8f7-2790-43f8-ad28-6a1ebe264361` /
  `card-evidence-86c875c7-bf96-4522-89a9-ff1451a089df` (exit 0, all 23 focused tests, 15 maps,
  idempotent Refresh); summary
  `build/campaign/queue-v199/evidence/20261219-070920-338-q199-prepare.log`.
- Metadata Refresh: initial `card-data-b1bbfb59-f84c-4235-b73e-50897f369cc2` and idempotent
  preparation `card-data-003bcb41-7e35-4dfb-951a-5836e46d4ae1`: 15 fingerprint rows,
  15 checklist flips, implemented count 7263 -> 7278 full (8 partial unchanged); no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `9e7cd14a9c911474b4b75ffc4f1e5f8ac4652c83cc708cb804fd169194035f70`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence (final gate pending).
- Round 2 delta bundle SHA-256
  `c9dd6253a9ad0572c63383e7ea3197033cdd1ee4e7ff5e55f6398dd4d70e2007`: **approved for reviewed
  semantics**, confirming the corrected bundle now hashes the actual q199 test modules and that no
  reviewed semantic content changed.
- Audit-trail note: pre-fix round-1 bundle files on disk were overwritten during re-freeze;
  original hash/findings are preserved in `delta-review-brief.md` and the round-2 bundle.
- Combined final batch gate on the unchanged committed product tree
  `457418922ed6ab18eabe14d834613e9e15e45abd` via `build/campaign/run-final-gate.sh`:
  passing combined gate `verify-c5fb0543-4f07-473d-955a-29eb4036d9b5` PASS exit 0
  (`build/campaign/queue-v199/evidence/gate-batch-v199.log` / `.exit`, summary
  `build/verification-logs/verify-c5fb0543-4f07-473d-955a-29eb4036d9b5/summary.json`).
  Git diff check, Card Data Check and dependency boundary, every package format check, all-target
  Clippy and the full Rust suite passed: **14,716 passed / 0 failed / 1 ignored across 21
  suites** (the 14,693 q198 baseline plus 23 new q199 tests: 18 scenario, 5 registry). The
  combined gate covers `q199-01-additional-cost-or-pay`, `q199-02-typecycling-riders` and
  `q199-03-regenerate-auras` (15 cards). Product commit
  `457418922ed6ab18eabe14d834613e9e15e45abd` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
