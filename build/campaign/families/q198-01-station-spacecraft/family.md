# q198-01-station-spacecraft (4 cards)

Queue-v198 family 1 (multi-clause composition, 4 cards). All four are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v198/families/q198-01-station-spacecraft/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v198/revalidation.tsv`
(4 PASS). Pinned ruling counts: 13 shared Station rulings (2026-10-07) for each card.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Class-F Shuttlecraft | 4ccc91f2-4d6e-4d64-b438-3d8b4361040a | {T}: Add one mana of any color. / Station / 6+ \| Flying, vigilance | `tricerules/tricerules-cards/data/class-f_shuttlecraft.ron`; `authoring/review-maps/class-f_shuttlecraft.json` |
| Enterprise NX-01 | 947729a8-f8b0-4e08-9a87-6602af0e3c0a | When Enterprise NX-01 enters, tap target creature an opponent controls and put a stun counter on it. / Station / 6+ \| Flying, vigilance | `.../data/enterprise_nx-01.ron`; `.../review-maps/enterprise_nx-01.json` |
| Suurok-Class Science Vessel | 5d2016ed-3ea0-4938-b95e-ee582307e475 | When this Spacecraft enters, draw a card. / Station / 5+ \| Flying | `.../data/suurok-class_science_vessel.ron`; `.../review-maps/suurok-class_science_vessel.json` |
| Oberth-Class Starship | fb5e53cf-e12e-469b-b9ea-9debc967e77e | When this Spacecraft enters, search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. / Station / 6+ \| Flying | `.../data/oberth-class_starship.ron`; `.../review-maps/oberth-class_starship.json` |

## Typed semantics and shipped analogues

- **Class-F Shuttlecraft**: `Artifact — Spacecraft` for `{3}`, printed face power/toughness 2/4
  (the threshold-striation box; not a creature below 6). Activated line 1 is `{T}`:
  `ProduceMana(options: [(w:1),(u:1),(b:1),(r:1),(g:1)])` (Birds of Paradise analogue). Activated
  line 2 is Station (CR 702.184a): `TapPermanents(ExactCount(1), filter Creature/You,
  exclude_source: true)` sorcery-speed, adding `PutCounters(Charge, Count(
  CardResultCharacteristicSum(Payment, Tap, Controller, Creature/Power)), Source)` (Synthesizer
  Labship/Wurmwall Sweeper analogue). Static line 3 is `ConditionalSelfModifier` at
  `Quantity(SourceCounterCount(Charge), min: Some(6))` adding Creature, base 2/4, `Flying` and
  `Vigilance` (CR 722.2/722.2a-b, 611.3/613). Colorless identity.
- **Enterprise NX-01**: `Legendary Artifact — Spacecraft` for `{3}{U}`, printed face 4/3.
  Entry trigger line 1 is `WhenSelfEntersBattlefield` with `Tap(Chosen(Creature, Opponent))` then
  `PutCounters(Stun, 1, same chosen)` and one mandatory 1/1 opponent-creature target group
  (Type-2 Phaser analogue; CR 603.6a, 701.26, 122.1f, 115.1/608.2b). Station activated line 2
  and the 6+ `ConditionalSelfModifier` line 3 grant Creature, base 4/3, `Flying`, `Vigilance`
  (Synthesizer Labship analogue). Legendary supertype; blue identity.
- **Suurok-Class Science Vessel**: `Artifact — Spacecraft` for `{2}{U}`, printed face 3/2.
  Entry trigger line 1 is `WhenSelfEntersBattlefield` → `Draw(Controller, 1)` (Wall of Omens/Dusk
  Legion Zealot analogue; CR 603.6a, 121.1). Station activated line 2 as above; static line 3
  `ConditionalSelfModifier` at 5+ adds Creature, base 3/2, `Flying` (Synthesizer Labship
  analogue). Blue identity.
- **Oberth-Class Starship**: `Artifact — Spacecraft` for `{1}{W}`, printed face 2/2. Entry trigger
  line 1 is `WhenSelfEntersBattlefield` → `SearchLibrary(Controller, count 1,
  filter: Some(ZoneCardFilter { card_type: Some(BasicLand), required_subtypes: ["Plains"] }),
  destination: Hand, shuffle: true, reveal: true)` (Lay of the Land/Starfield Shepherd
  analogue; CR 603.6a, 701.20, 701.23/701.24). Station activated line 2 as above; static line 3
  `ConditionalSelfModifier` at 6+ adds Creature, base 2/2, `Flying`. White identity.

No new typed contract, primitive, keyword or presentation shape was added: Station's printed
ability, the threshold conditional self-modifier, stun counters, five-color mana production and
basic-land hand search all exist in shipped definitions. The presentation maps cover every raw
printed line (including the Station reminder line on line 2 and the threshold striation on line
3); no tokens are referenced. Manual/GUI acceptance is **N/A** (shared engine surfaces only; no
new interactive, networking, privacy or physical-identity path).

## Pinned Station rulings (2026-10-07, shared by all four cards; 13 each)

1. A station symbol in the same striation as a P/T box means "as long as N+ charge counters, it
   has [abilities] and is a creature with base P/T [P/T] in addition to its other types" —
   **exercised** by each card's exact threshold `ConditionalSelfModifier` (Creature type + base
   P/T + keyword list) and threshold-crossing/de-animation scenarios.
2. Spacecraft is an artifact type with no special meaning and grants no intrinsic ability —
   **exercised** by registry type-line assertions and all actual-card casts/ability tests; all
   behavior comes from printed abilities.
3. A station card with P/T box in a striation is not a creature unless it has the threshold
   counters and has no P/T in any other zone — **exercised** on the battlefield before threshold
   (Suurok canary, Enterprise test, Class-F test and copied token all assert P/T None and no
   Creature type); shared zone-characteristic engine rules govern other zones.
4. Copying a station permanent copies printed abilities including station symbols, not counters
   or threshold characteristics; the copy's abilities depend on its own counters — **exercised**
   by Suurok canary: Cackling Counterpart copies the animated Spacecraft, producing a token with
   0 charge counters, noncreature/no P/T/no Flying, that then activates its copied Station
   ability to gain 2 counters.
5. A station permanent that becomes a creature can attack if controlled continuously since the
   turn began, regardless of when it animated — shared CR 302.6/702.184 engine timing path; the
   cards add no haste or combat-specific override.
6. Each station striation is a continuously evaluated threshold ability consisting of all
   abilities in that striation — **exercised** for each card's exact striation (Flying alone or
   Flying + Vigilance) at the exact printed threshold.
7. A tapped creature with negative power adds/removes no charge counters — shared
   `CardResultCharacteristicSum` final clamp path already covered by
   `issue_147_station::station_uses_generation_lki_and_clamps_negative_final_amounts`; all four
   definitions reuse that exact count expression.
8. The Station keyword means "Tap another untapped creature you control: Put charge counters
   equal to its power on this permanent. Activate only as a sorcery." — **exercised** by the
   exact TapPermanents cost/effect shape, sorcery-timing rejection, opponent/tapped/self/foreign
   rejection and valid summoning-sick-creature payment in `q198_station_shared_activation_validation`.
9. Use the tapped creature's power as Station resolves; if it left the battlefield use its last
   known power — **exercised** by Suurok canary: Lightning Bolt kills the tapped 3/3 while
   Station is on the stack, and Station adds its last known 3 power (5 → 8 charge counters);
   shared generation-bound payment coverage is also in `issue_147_station`.
10. Even with equal or greater counters than the last striation threshold, Station remains
    activatable — **exercised** by Class-F Shuttlecraft activating again above 6 counters (6 → 12).
11. Abilities are based on current charge counters, so effects that add/remove counters change
    abilities — **exercised** by Suurok at 5 counters animating and at 4 counters de-animating
    (Creature/P/T/Flying removed), plus exact 6+ Class-F / Enterprise thresholds.
12. (Counter-based abilities) Each stripped ruling is covered above: threshold statics are
    reevaluated continuously from the current charge counter count (Suurok 5 → 4 de-animates);
    this is the same continuous-layer engine path already exercised by issue_423.
13. If an effect makes a station permanent a creature by other means, it does not use printed
    striation P/T and uses the effect's base P/T — shared engine layer/characteristic contract;
    the new definitions add no card-specific override.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q198_batch_a.rs` (18 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q198_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q198_canary_station_simplest_suurok`: casts Suurok for `{2}{U}`, draws exactly one card on
  entry (library -1, opponent unchanged), activates Station with a summoning-sick 5-power
  creature, animates at 5 counters as a 3/2 Flying artifact creature, de-animates at 4 counters,
  uses the killed tapped creature's last-known 3 power for 5 → 8 counters, and copies the
  animated card for a 0-counter noncreature token that activates its copied Station ability.
- `q198_canary_station_hardest_oberth`: casts Oberth for `{1}{W}`, offers only the controller's
  own basic Plains from its library (excluding a non-Plains basic, a nonbasic Plains-subtype
  land and an opponent's Plains), moves it to hand and shuffles once; Station taps 4-power and
  2-power creatures to reach exactly 6 counters and animate as a 2/2 Flying artifact creature.
- `q198_class_f_shuttlecraft_mana_station_and_threshold`: casts for `{3}`; exercises all five
  `{T}` mana color options exactly, foreign-activation rejection, Station with a 6-power
  creature animating as 2/4 Flying Vigilance, continued activation above threshold (6 → 12),
  rejection of self as the "another" creature, and foreign/upkeep timing rejections.
- `q198_enterprise_nx01_entry_tap_stun_and_threshold`: casts for `{3}{U}`; entry trigger rejects
  own creature, taps and puts one stun counter on an already-tapped opponent creature, the stun
  counter replaces the next untap and is removed, Station animates at 6+ as 4/3 Flying
  Vigilance, and a stale entry target fizzles with no counter.
- `q198_station_shared_activation_validation`: all four cards reject opponent-creature, source,
  tapped-creature, foreign and upkeep-time Station payments without side effects, then accept a
  summoning-sick untapped creature and add charge counters equal to its power.
- `q198_all_cards_reject_underfunded_casts_atomically`: shared 11-card cast matrix includes all
  four Station cards.

Registry: `q198_batch_identity_matches_the_pinned_bulk`,
`q198_cards_fingerprint_match_pinned_oracle_text`, and `q198_station_spacecraft_shapes` assert
exact printed identity, colors, color identities, P/T, fingerprints, Station cost/effect shape,
threshold conditions/base characteristics/keywords, Class-F's five-color mana ability, and the
Earth/Enterprise Suurok/Oberth entry effects and search filter.

## Presentation and evidence

Preparation and focused evidence (review/gate verdicts appended after those steps):
- Intended red canary `build/campaign/queue-v198/evidence/20261219-031944-881-q198-red-canary.log`
  (cargo test exit 101; all six batch canaries failed with `MissingCard` before RON admission;
  `red-canary.exit` records wrapper exit 1).
- Green canary `build/campaign/queue-v198/evidence/20261219-032904-226-q198-green-canary.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v198/evidence/20261219-041347-310-q198-scenario-tests.log`
  (exit 0, 18/18).
- Focused registry `build/campaign/queue-v198/evidence/20261219-034559-277-q198-registry-tests.log`
  (exit 0, 5/5).
- Metadata Refresh `card-data-27c85af6-222a-49fe-9cef-644305972a55` added 14 fingerprint rows
  (one per printed face) and 11 checklist flips (7252 → 7263 full, 8 partial unchanged), with no
  unrelated drift.
- Review map evidence check `build/campaign/queue-v198/evidence/20261219-034835-056-q198-map-evidence-check.log`
  (exit 0; 11 maps and executable references).

Preparation `prepare-card-batch-ba7cdb9e-78d2-4a6b-9e02-dbf9bac7309f` /
`card-evidence-e14c536d-cc79-4e43-bdb2-218d15de5f44` (exit 0; `build/campaign/queue-v198/evidence/prepare-summary.log`
and `prepare.exit`): every package format check, canonical card IDs, card conformance, all 23
focused tests (18 scenario, 5 registry), authoring Clippy lint, 11 direct-RON maps with
executable references, and idempotent Refresh `card-data-3ce150ea-83a3-4a00-a3ef-ebaca63ee87c`
(byte-identical metadata/checklist) passed. `git diff --check` passed at freeze.

## Review

Round 1 review of the frozen batch bundle (`build/campaign/queue-v198/review/round1-review-bundle-q198-01-station-spacecraft/`,
bundle SHA-256 `cdc7bf613844490d2f238208b5a2642e4af2c9e24d7d720e62e9b67fd77bbae0`): **approved for reviewed semantics**, no blocking defects and no missing
required evidence. Reviewers verified manifest row hashes and recomputed pinned-source
fingerprints/source/rulings snapshots inspection-only. Accepted non-blocking nits:
- Enterprise's scenario observes an already-tapped target rather than a live untapped-to-tapped
  transition (typed `Tap` effect and shared engine paths cover it).
- Oberth checks `reveal: true` by typed shape rather than a public reveal event.
- Intermediate focused logs predate final formatting/lint cleanup; final prepare reran all tests.
The final preparation run (`prepare-summary.log`, `prepare.exit`) re-ran all 23 focused tests,
format, lint, map evidence and idempotent Refresh on the frozen content after formatting/lint
cleanup; earlier focused logs predate that cleanup and remain as intermediate evidence only.
No delta review was required (only evidence/wording nits were accepted).

Final combined batch gate on the unchanged committed product tree `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-8004f167-dca0-4817-b47c-2459d2cfb33c` PASS exit 0:
  `build/campaign/queue-v198/evidence/gate-batch-v198.log` / `.exit`, summary
  `build/verification-logs/verify-8004f167-dca0-4817-b47c-2459d2cfb33c/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,693 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,670 q197 baseline plus 23 new q198 tests: 18 scenario, 5 registry).
  The combined gate covers `q198-01-station-spacecraft`,
  `q198-02-warp-creatures` and `q198-03-split-spells` (11 cards). Product commit
  `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
