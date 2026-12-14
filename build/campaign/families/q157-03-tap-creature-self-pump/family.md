# q157-03-tap-creature-self-pump (3 cards)

## Selection

Queue-v157 family 3. The stable typed shape is one activated ability whose only cost is
`TapPermanents(ExactCount(1), Creature, You)` and whose only effect is `PumpTarget(Source)`.
Shipped analogues: the crew cards (Aradara Express, Dragonfly Suit, Esika's Chariot) use the same
tap-a-creature selection cost; Akoum Hellhound and Adarkar Sentinel use the self-pump effect.

This cohort came from the near-miss scan: each card's only unmatched normalized line is the
activated-ability line, and both of its typed components are already shipped. No new contract is
introduced.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 312ce96b-6abe-4f72-a205-9b27c885a5fe | Bramblesnap | {1}{G} | Creature — Elemental | Trample / Tap an untapped creature you control: This creature gets +1/+1 until end of turn. |
| 4364bef8-f7ec-487c-9b64-b55c4afb864e | Llanowar Behemoth | {3}{G}{G} | Creature — Elemental | Tap an untapped creature you control: This creature gets +1/+1 until end of turn. |
| e5868cf5-9fdc-442d-95cb-3bc5e2727981 | Topan Ascetic | {2}{G} | Creature — Human Monk | Tap an untapped creature you control: This creature gets +1/+1 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v157/families/q157-03-tap-creature-self-pump/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **1 / 1 / 1**.

## Rulings

- All three (2010-06-15, 2008-04-01, 2008-10-01): the activated ability has no tap symbol in its
  cost, so a creature that has not been under your control since your most recent turn began —
  including the source itself — may pay the tap cost.
- The chosen creature must be untapped and controlled by the activating player; the cost is not a
  target and does not use the stack (CR 601.2h/602.2b).

## The stable typed shape

1. One `activated_abilities[0]` with a single `TapPermanents` cost:
   `constraint: ExactCount(1)`, `filter: (kind: Creature, controller: You)`, and
   `exclude_source` left at its false default so the source itself is a legal payment.
2. One effect: `PumpTarget(power: 1, toughness: 1, subject: Source)`, lasting until end of turn.
3. Bramblesnap additionally has the parameterless `Keyword::Trample`; the other two have no keywords.
4. The source does not tap when another creature pays the cost; after paying by tapping itself, it
   can still activate again by tapping another creature.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Bramblesnap | crew `TapPermanents` cost + Akoum Hellhound self-pump | 1/1 with trample; +1/+1 |
| Llanowar Behemoth | same | 4/4, no keyword; +1/+1 |
| Topan Ascetic | same | 2/2 Human Monk; +1/+1 |

## Canaries and tests

- Simplest canary: **Bramblesnap** — tap another creature, source stays untapped, becomes 2/2;
  trample is present.
- Hardest canary: **Llanowar Behemoth** — pay by tapping itself (the printed ruling), then activate
  again from the tapped source by tapping another creature; 5/5 then 6/6.
- `scenario q157_batch_a::q157_tap_pump_canary_simplest_bramblesnap_taps_another_creature_and_pumps`
- `scenario q157_batch_a::q157_tap_pump_canary_hardest_llanowar_behemoth_can_tap_itself_and_repeat`
- `scenario q157_batch_a::q157_tap_pump_rejects_tapped_and_opposing_creatures_as_the_cost`
- `scenario q157_batch_a::q157_tap_pump_accepts_a_zero_power_payer_and_rejects_two_payers`
- `scenario q157_batch_a::q157_tap_pump_requires_an_untapped_creature_you_control`
- `scenario q157_batch_a::q157_tap_pump_a_summoning_sick_creature_can_pay_the_tap_cost`
- `mechanic_registry::q157_batch_a::q157_reuse_cohort_identity_matches_the_pinned_bulk`
- `mechanic_registry::q157_batch_a::q157_tap_pump_cards_share_the_printed_tap_creature_cost_and_self_pump`
- `mechanic_registry::q157_batch_a::q157_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all eleven definitions absent:
  `build/campaign/queue-v157/evidence/q157-red-scenario.log` (0/18 passed) and
  `q157-red-registry.log` (4/5 failed).
- Restored-focused green on the same final bytes: scenario **18/18**, registry **5/5**;
  retained as `evidence/q157-green-scenario.log` and `evidence/q157-green-registry.log`.
- Preparation batch `prepare-card-batch-d0049aef-d5d7-4c5d-8cf5-6ebe307afc38` PASS: formatting,
  canonical IDs, conformance, 23 exact tests, authoring lint, 11 direct-RON maps and checklist
  validation.
- Metadata Refresh `card-data-c33972ee-041b-4203-93d0-32eee6e73f9f` added exactly eleven
  fingerprint rows and eleven checklist flips (6,728 → 6,739); the preparation refresh
  `card-data-acaa1e19-b67d-49ae-a1cb-8713bad09ba6` was idempotent. No unrelated drift.
- `git diff --check` PASS.

## MTG applicability

CR 118.3/601.2h (costs are paid on activation), 602.1a/602.2b (activated abilities and timing),
611.2a/613.4c/514.2 (the +1/+1 lasts until end of turn), 701.26 (tap), 702.19 (trample). All three
are Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1: three independent read-only reviewers, one per family, against the frozen bundles. All
returned CHANGES REQUIRED with blocking evidence-coverage findings (token status, final-byte red,
Blastfire/Ambuscade/Ground-Assault branches, ExactCount and no-payer paths). The fixes were
re-gated through the preparation batch and frozen again.

Round 2 (delta review): **APPROVED** for each family against final bundles
`review-bundle-q157-01-flashback-compositions` (SHA-256
`972c21885069b8cb3b9d343f14896135fe29eb841a6329afe33cfed98ec88a31` before the accepted-nit
evidence edits), `review-bundle-q157-02-creature-damage-spells`
(`c02eac3b231243cd3c29e0e2779f43a0d554033b74eb138390cbfcd5f67cff44`) and
`review-bundle-q157-03-tap-creature-self-pump`
(`ae2b20d5dfb155b0b96c630d19dda66b976986d01e1f13a5988c00ddc8976753`). The delta review found no
blocking defects. Accepted non-blocking nits and fixes: added independent token-status assertions
for the flashback copies, regenerated red/green evidence on the final test bytes, corrected family
links and difference rows, described the new map fixtures instead of using generic text, and
removed map fixtures that named cards the test does not execute. These are evidence and wording
corrections only; no card definition or test expectation changed after the delta approval.

Final post-nit bundle: `review-bundle-q157-03-tap-creature-self-pump-final`, SHA-256
`73830c587ea876dd2eddf2a58e6251b6a9df220ce83b1e3f89b53e74efb7e593`.

Batch queue-v157 covered `q157-01-flashback-compositions`, `q157-02-creature-damage-spells`
and `q157-03-tap-creature-self-pump` (11 cards; the eight-card protection-quality cohort was
ejected to issue #558).

Batch gate `verify-2048026d-a121-45ba-8e96-d3660eba95a6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,724 passed / 0 failed / 1
ignored across 21 suites** (the prior 13,701 baseline plus the twenty-three new q157 tests). The
gate included CardData, the dependency boundary, every package format check, all-target Clippy and
the full Rust suite. Product commit `2c2e9d090`; `origin/card-campaign` matched
`2c2e9d09095919ba757de1aa3b36a1a7665b6e77` after the push.
