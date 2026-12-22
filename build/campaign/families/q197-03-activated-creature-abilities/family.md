# q197-03-activated-creature-abilities (5 cards)

Queue-v197 family 3 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v197/families/q197-03-activated-creature-abilities/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v197/revalidation.tsv`
(5 PASS). Pinned ruling counts: all five 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Thornscape Apprentice | ebb68e03-b2a5-4c5c-8e3b-968cd241d1f0 | {R}, {T}: Target creature gains first strike until end of turn. / {W}, {T}: Tap target creature. | `tricerules/tricerules-cards/data/thornscape_apprentice.ron`; `authoring/review-maps/thornscape_apprentice.json` |
| Marshal of Zhalfir | 9ad01fb2-2ba7-447a-a5ef-e57d46421635 | Other Knights you control get +1/+1. / {W}{U}, {T}: Tap another target creature. | `.../data/marshal_of_zhalfir.ron`; `.../review-maps/marshal_of_zhalfir.json` |
| Poison Dart Frog | e88a2b71-c90d-4e16-99a3-93d11fe7a968 | Reach / {T}: Add one mana of any color. / {2}: This creature gains deathtouch until end of turn. | `.../data/poison_dart_frog.ron`; `.../review-maps/poison_dart_frog.json` |
| Carnivorous Moss-Beast | 32f5f67b-bba3-427c-ab24-13a50acdc611 | {5}{G}{G}: Put a +1/+1 counter on this creature. | `.../data/carnivorous_moss-beast.ron`; `.../review-maps/carnivorous_moss-beast.json` |
| Uktabi Faerie | 447f1cce-bbc5-473b-a838-34070f8fd2dc | Flying / {3}{G}, Sacrifice this creature: Destroy target artifact. | `.../data/uktabi_faerie.ron`; `.../review-maps/uktabi_faerie.json` |

## Typed semantics and shipped analogues

- **Thornscape Apprentice**: 1/1 Human Wizard for `{G}` (color identity Green, Red, White from
  printed activation costs); ability line 1 `{R}, {T}` →
  `GrantKeywords(Chosen(Creature), [FirstStrike])` and line 2 `{W}, {T}` →
  `Tap(Chosen(Creature))`, both with one 1/1 creature target group (Shaper Guildmage analogue).
  CR 602.1/602.2, 118.3, 115.1, 302.6/602.5a, 611.2a/514.2, 701.26 and 702.7a-b. No pinned ruling.
- **Marshal of Zhalfir**: 2/2 Human Knight for `{W}{U}`; static line 1
  `AnthemPt(filter controller YouControl, exclude_self true, matching Creature required_subtypes
  ["Knight"], delta_power 1, delta_toughness 1)` (Corsair Captain analogue); activated line 2
  `{W}{U}, {T}` → `Tap(Chosen(Creature, excluded_objects: [Source]))` with one 1/1 target group
  (Legion Guildmage's excluded-source tap analogue). CR 604.2/611.3b, 613.4c, 109.5, 602.1/602.2,
  118.3, 115.1, 302.6/602.5a and 701.26. No pinned ruling.
- **Poison Dart Frog**: 1/1 Frog for `{1}{G}` with `keywords: [Reach]`; activated line 2 `[Tap]`
  → `ProduceMana(options: [W, U, B, R, G])` (Birds of Paradise analogue; color identity remains
  Green only because any-color mana output does not add symbols); activated line 3 `[Mana("{2}")]`
  → `GrantKeywords(Source, [Deathtouch])` (Riveteers Initiate analogue). CR 702.17, 605.1a/605.3b,
  302.6/602.5a, 106.1/106.4, 602.1/602.2, 118.3, 611.2a/514.2 and 702.2a-c. No pinned ruling.
- **Carnivorous Moss-Beast**: 4/5 Plant Elemental Beast for `{4}{G}{G}`; activated line 1
  `[Mana("{5}{G}{G}")]` → `PutCounters(PlusOnePlusOne, 1, subject: Source)` (Unburied Earthcarver
  analogue). CR 602.1/602.2, 118.3, 122.1 and 613.4c. No pinned ruling.
- **Uktabi Faerie**: 1/1 Faerie for `{1}{G}` with `keywords: [Flying]`; activated line 2
  `[Mana("{3}{G}"), SacrificeSelf]` → `Destroy(Chosen(AnyPermanent, permanent_types [Artifact]))`
  with one 1/1 target group (Torch Fiend analogue). CR 702.9a-b, 602.2b, 701.21a, 115.1/601.2c,
  701.8 and 608.2b. No pinned ruling.

All five clauses map to existing typed support and shipped analogues; no new typed contract,
primitive, keyword or presentation shape was added. The family has no new private hidden-zone or
interactive surface beyond shared activated-ability/keyword/anthem/mana behavior; manual/GUI
acceptance is **N/A**.

## Actual-card evidence

- `q197_canary_activated_simplest_carnivorous_moss_beast`: casts for `{4}{G}{G}` as a 4/5 and
  pays `{5}{G}{G}` for one +1/+1 counter on itself (5/6).
- `q197_canary_activated_hardest_thornscape_apprentice`: casts for `{G}` as a 1/1, then pays
  `{R}, {T}` to grant first strike and `{W}, {T}` to tap a creature target.
- `q197_thornscape_apprentice_timing_targets_expiry_and_rejections`: summoning-sickness rejection,
  land/player target rejection, missing-red and missing-white rejections, foreign activation
  rejection, first strike to an opponent's creature with cleanup expiry and next-turn untap,
  already-tapped target legality, and stale-target fizzles for both abilities with paid costs.
- `q197_marshal_of_zhalfir_anthem_and_tap_another`: +1/+1 only to other controlled Knights
  (self/non-Knight/opponent verified unchanged), two Marshals buff each other and the anthem ends
  when one leaves, summoning-sickness/self-target/underfunded/foreign rejections, exact `{W}{U},
  {T}` tap of own and opponent targets, already-tapped target legality, and stale-target fizzle.
- `q197_poison_dart_frog_reach_mana_and_deathtouch`: Reach, 1/1 body, summoning-sickness/foreign
  rejection on the tap mana ability, tap-free `{2}` deathtouch while summoning sick with cleanup
  expiry and underfunded rejection, and all five printed mana colors produced one at a time with
  no stack use.
- `q197_carnivorous_moss_beast_repeat_counters_and_rejections`: two activations add two counters
  and raise the body to 6/7, underfunded/missing-green/foreign activations reject atomically, and
  the source leaving before resolution leaves the card in the graveyard with a clean stack.
- `q197_uktabi_faerie_sacrifice_destroy_and_stale_paths`: Flying, exact `{3}{G}` + sacrifice cost
  paid before resolution, opponent artifact and own artifact/artifact-creature targets destroyed
  on resolution, nonartifact/player/underfunded/foreign rejections preserving state, and a stale
  target keeping the paid sacrifice without touching a bystander.
- `q197_all_cards_reject_underfunded_casts_atomically`: shared 14-card cast matrix.

Registry: `q197_batch_identity_matches_the_pinned_bulk`,
`q197_cards_fingerprint_match_pinned_oracle_text`, and `q197_activated_creature_shapes` assert
exact printed identity/fingerprints, Thornscape's two targeted {colored}, {T} abilities,
Marshal's other-Knight anthem and excluded-source tap, Poison Dart Frog's five-color mana and
green-only identity plus deathtouch, Carnivorous Moss-Beast's source counter, and Uktabi Faerie's
sacrifice-artifact destruction.

## Presentation and evidence

Review maps cover every normalized Oracle line with exact typed paths; no `Fallback`, no token
dependencies. Five fingerprint rows match pinned normalized text. Intended red canary
`build/campaign/queue-v197/evidence/20261219-003341-818-q197-red-canary.log` (cargo test exit 101;
wrapper `red-canary.exit` records 1, including the Carnivorous Moss-Beast and Thornscape
Apprentice canaries as missing-card failures);
green canary `build/campaign/queue-v197/evidence/20261219-004204-059-q197-green-canary.log`
(exit 0, 6/6). Focused scenario
`build/campaign/queue-v197/evidence/20261219-012751-360-q197-scenario-tests.log` (exit 0, 21/21);
focused registry `build/campaign/queue-v197/evidence/20261219-013507-069-q197-registry-tests.log`
(exit 0, 5/5). Preparation `prepare-card-batch-0acbe6e6-6dd0-4dae-854c-3865b285e023` /
`card-evidence-3fc4a1a1-dc05-44f9-ab0d-69b3588b4a5c` (exit 0: format, canonical IDs, conformance,
all 26 focused tests, authoring lint, 14 maps with executable references, idempotent Refresh).
Metadata Refresh `card-data-cb9ab306-9701-40d1-87b2-673eda6379e1` (initial
`card-data-b36c7252-baa0-489e-aac5-33c34dd5bc7f`) added 14 batch fingerprint rows and 14 checklist
flips (7238 → 7252 full, 8 partial unchanged), no unrelated drift. `git diff --check` passed at
freeze.

## Review and delivery

Round 1 review (`round1-review-bundle-q197-03-activated-creature-abilities`, bundle SHA-256
`ed880dacd00c9e1b42eb80fa59b847f3f29c7a7b5578ddf22201fb970fd07759`): **approved for reviewed
semantics**, no blocking defects and no missing required evidence. Deferred optional non-blocking
nits recorded by the reviewer: Poison Dart Frog's foreign-activation check occurs while summoning
sick (a repeat after the next-turn advance could isolate it further); Thornscape Apprentice's
land/player target rejection is exercised on the first-strike ability and covered by registry
creature-only targeting shape for the tap ability; a few stale/source-left assertions could also
check emptied pools or absent counters; Marshal registry shape could also assert matching kind
and empty triggered abilities. Combined batch gate passed.

Final combined batch gate on the unchanged committed product tree `2624aea3eb034d70fbe6cdf90ab7340f9cad13c5`
via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-2b05aee7-6538-47dc-a90c-60507802b530` PASS exit 0:
  `build/campaign/queue-v197/evidence/gate-batch-v197.log` / `.exit`, summary
  `build/verification-logs/verify-2b05aee7-6538-47dc-a90c-60507802b530/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,670 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,644 q196 baseline plus 26 new q197 tests: 21 scenario, 5 registry).
  The combined gate covers `q197-01-artifact-utility`,
  `q197-02-return-to-hand-creatures` and `q197-03-activated-creature-abilities` (14 cards).
  Product commit `2624aea3eb034d70fbe6cdf90ab7340f9cad13c5` was pushed to
  `origin/card-campaign`; `git ls-remote` verified that remote SHA. Manual/GUI acceptance:
  **N/A** (shared engine surfaces only; no new interactive, networking, privacy or
  physical-identity path).
