# q183-03-threaten-riders (4 cards)

## Selection

Queue-v183 family 3, four temporary-control spells whose stable typed shape is
`GainControl(UntilEndOfTurn)` + `Untap(Chosen Creature)` + printed rider(s), with one printed
single-creature target. This is the multi-clause composition 3–5 band.

Cards: Turn Against; Mark of Mutiny; Traitorous Instinct; Lose Calm.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v183/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v183/families/q183-03-threaten-riders/`. Pinned inputs: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f6256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text | Pinned rulings |
|---|---|---|---|---|---|
| 634d6357-af76-4e25-8c63-81522bc726f5 | Turn Against | {4}{R} | Instant | Devoid / Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. | 7 (2015-08-25) |
| 5599ddb6-1404-4884-b6ca-c1852a521079 | Mark of Mutiny | {2}{R} | Sorcery | Gain control of target creature until end of turn. Put a +1/+1 counter on it and untap it. That creature gains haste until end of turn. | 2 (2017-11-17) |
| 92d2df7e-9f5c-4c28-a891-b69010bc0001 | Traitorous Instinct | {3}{R} | Sorcery | Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gets +2/+0 and gains haste. | 1 (2010-06-15) |
| 73d71731-f694-471c-b2ad-a36854bb06a1 | Lose Calm | {3}{R} | Sorcery | Gain control of target creature until end of turn. Untap that creature. It gains haste and menace until end of turn. | 2 (2015-02-25) |

## Rules and clauses

CR 702.114a-e (Devoid characteristic-defining ability; colorless in every zone while printed
colored pips still define color identity), 611.2a/613.1b (until-end-of-turn control change),
122.1 (+1/+1 counters), 613.4c (layer-7c +2/+0 pump), 701.26 (untap), 702.10 (haste), 702.111
(menace), 508.1d/509.1b (combat restrictions), 514.2 (cleanup expiry) and 115.1/608.2b (single
creature target and stale-target fizzle). Every printed clause is **EXERCISED**:

- **Control, untap and cleanup reversion (all four):**
  `q183_canary_threaten_simplest_lose_calm` casts Lose Calm on a tapped opponent creature,
  asserts exact `{3}{R}`, control change, untap, Haste and Menace, reversion of control and both
  keywords after cleanup, graveyard spell and preserved life totals.
  `q183_canary_threaten_hardest_mark_of_mutiny` casts Mark of Mutiny on a tapped opponent
  creature, asserts control, untap, one +1/+1 counter and haste, then reversion of control/haste
  with the counter and 3/3 body persisting at cleanup.
  `q183_threaten_riders_cast_at_exact_costs_and_apply_printed_riders` covers Mark of Mutiny
  (+1/+1 counter persistence and cleanup reversion), Lose Calm (haste and menace with cleanup
  reversion), Traitorous Instinct (control, untap, +2/+0, haste, cleanup expiry/reversion) and
  Turn Against (colorless cast spell on stack and card in graveyard, exact `{4}{R}`,
  control/untap/haste, cleanup reversion).
- **Target legality and stale paths (all four):**
  `q183_threaten_riders_reject_wrong_targets_and_underfunded_casts` rejects artifact and player
  targets and underfunded casts atomically for every card, leaving mana/card/target unchanged;
  `q183_threaten_riders_fizzle_on_a_stale_target` destroys the sole creature target in response
  with Murder and verifies each spell fizzles with no control change, counter, pump or keyword.
  `q183_threaten_riders_allow_own_or_untapped_targets` exercises each card's printed ruling
  permission to target an untapped creature the caster already controls.
- **Lose Calm Menace:** `q183_lose_calm_menace_requires_two_blockers` targets a controlled
  attacker with Lose Calm, declares it attacking, rejects a single blocker and accepts two
  blockers for the same attacker.
- **Control does not move attachments:**
  `q183_threaten_does_not_move_attached_equipment` attaches an opponent-controlled Equipment and
  Aura to the stolen creature, verifies both stay controlled by the opponent and attached through
  the control change and after reversion.
- **Devoid (Turn Against):** scenario asserts colorless on the stack and in the graveyard;
  registry identity pins `colors() == []`, `color_identity() == [Red]`; shape test pins the Devoid
  characteristic-defining ability on line 1 and its presentation.
- **Exact typed shape (all four):** registry test `q183_threaten_riders_match_printed_shapes`
  pins printed effect order, chosen-creature subjects, counter/pump/keyword values, Devoid CDA
  and empty other abilities.

## Pinned rulings disposition

- **Turn Against (7, 2015-08-25):** losing devoid still leaves the card colorless -> **N/A** (no
  family effect removes abilities or colors); devoid works in every zone -> EXERCISED by the
  scenario's stack and graveyard colorless assertions and the registry face color assertion;
  card frame note -> **N/A** presentation only, no rules content; gaining control does not gain
  Auras/Equipment -> EXERCISED by `q183_threaten_does_not_move_attached_equipment` (shared
  GainControl primitive, also exercised by shipped control.rs scenarios); any creature is a legal
  target even if untapped or already controlled -> EXERCISED by
  `q183_threaten_riders_allow_own_or_untapped_targets`; devoid is just colorless (not colorless
  plus cost colors) -> EXERCISED by registry colors `[]` with red color identity and printed cost;
  other effects can give a devoid card color -> **N/A** (no family effect changes color).
- **Mark of Mutiny (2, 2017-11-17):** any creature legal even if already controlled or untapped
  -> EXERCISED by own/untapped target test; +1/+1 counter remains after control ends -> EXERCISED
  by the canary's post-cleanup counter/3-3 assertions.
- **Traitorous Instinct (1, 2010-06-15):** may target an already controlled or already untapped
  creature -> EXERCISED by own/untapped target test.
- **Lose Calm (2, 2015-02-25):** control does not gain Auras/Equipment -> EXERCISED by the
  attachment scenario (Equipment + Aura); any creature target even if untapped or already
  controlled -> EXERCISED by own/untapped target test.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Turn Against | Oblivion Strike Devoid CDA + Act of Treason control/untap/haste | `{4}{R}` Instant, Devoid colorless face with red identity |
| Mark of Mutiny | Act of Treason + Battlegrowth counter | `{2}{R}` Sorcery; +1/+1 counter before untap, haste |
| Traitorous Instinct | Traitorous Blood control/untap/grant | `{3}{R}` Sorcery; +2/+0 pump plus haste |
| Lose Calm | Act of Treason control/untap/grant | `{3}{R}` Sorcery; Haste and Menace |

All four faces have one `GainControl`, one `Untap`, one rider package (one or two effects), no
triggered/static/activated abilities or programs; Turn Against adds only the Devoid CDA.

## Canaries and tests

- Simplest canary: **Lose Calm**
  (`q183_canary_threaten_simplest_lose_calm`).
- Hardest canary: **Mark of Mutiny**
  (`q183_canary_threaten_hardest_mark_of_mutiny`).
- Family tests: `q183_threaten_riders_cast_at_exact_costs_and_apply_printed_riders`,
  `q183_threaten_riders_allow_own_or_untapped_targets`,
  `q183_lose_calm_menace_requires_two_blockers`,
  `q183_threaten_riders_reject_wrong_targets_and_underfunded_casts`,
  `q183_threaten_riders_fizzle_on_a_stale_target`,
  `q183_threaten_does_not_move_attached_equipment`.
- Registry tests: `q183_batch_identity_matches_the_pinned_bulk`,
  `q183_threaten_riders_match_printed_shapes`,
  `q183_cards_fingerprint_match_pinned_oracle_text`.

## Focused evidence

- Canary red (`../../queue-v183/evidence/q183-red-canaries.log`, exit 101): all six batch canaries
  failed with `MissingCard` before definitions existed (0 passed / 6 failed).
- Canary green (`../../queue-v183/evidence/q183-green-canaries.log`, exit 0): 6/6 passed;
  individual simplest/hardest logs `q183-green-simplest-3.log` and `q183-green-hardest-3.log`
  each passed 1/1.
- Focused scenario green (`../../queue-v183/evidence/scenario-tests.log`, exit 0): 22/22;
  focused registry green (`../../queue-v183/evidence/registry-tests.log`, exit 0): 5/5.
- Preparation (`../../queue-v183/evidence/evidence-preparation.log`, exit 0): formatting,
  canonical IDs, conformance, 27 exact focused tests, authoring lint `-D warnings`, 13 review
  maps with executable references, idempotent Refresh.
- Metadata Refresh (`../../queue-v183/evidence/metadata-refresh.log`, exit 0): 13 fingerprint
  rows, 13 checklist flips and count update; no unrelated drift.

## Presentation, privacy, targets and choices

Maps cover each raw Oracle line: Turn Against's Devoid line maps to the characteristic-defining
ability and its spell line maps to all three effects; Mark, Instinct and Lose Calm map their
single spell line to the ordered effect paths. Single creature target choice is public; control
changes and keyword/pump/counter state are public; no hidden-information or new interactive/
network/privacy/physical-identity surface exists; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. No production engine, protobuf, relay or client change.
Temporary control, untap, counters, pump, keyword grants, combat restriction and Devoid all reuse
shipped typed contracts.

## Review and gate

Round 1 independent review of frozen bundle `round1-review-bundle-q183-03-threaten-riders`
(manifest `bundle_sha256` `3ce064e52092fb70713433d7a82c1d4bac04f488f68d379af180edf8b0a4de50`):
**changes required** — add explicit Mark of Mutiny and Lose Calm blocks to the cast/riders test so
the map fixtures are true, and tighten Turn Against/Devoid registry fixture wording. All findings
were fixed in tests, maps, generator and records; optional underfunded target-state checks added;
focused tests and preparation rerun; round 2 delta review approved and combined batch gate
green (below).

Round 2 delta review of delta bundle `round2-delta-review-bundle-q183-03-threaten-riders`, SHA-256
`1b6629fe7fbf5f13779ef13e1de2ebc6d6329b1a763b9ce2dbdb334ed8da6429`: **approved for
reviewed semantics**, no blocking defects or missing evidence. Accepted non-blocking nits
recorded without another review: underfunded target is injected untapped so its !tapped
assertion is not load-bearing, and `delta.patch` is not in the delta manifest; no semantic
change.

`verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q183-01-token-creation-spells`..`q183-03-threaten-riders` (13 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,346 passed / 0 failed / 1 ignored across 21 suites** (the 14,319 q182
baseline plus 27 new q183 tests: 22 scenario, 5 registry). Logs:
`build/campaign/queue-v183/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04/summary.json`. Product
commit `f353921631fe2a7bcfbfe2a7467e1bf66b1596db`; remote `origin/card-campaign` matched that
SHA after the push.
