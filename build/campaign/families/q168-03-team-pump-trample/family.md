# q168-03-team-pump-trample (3 cards)

## Selection

Queue-v168 family 3, three cards. The stable typed shape is a paired `PumpAll` +
`GrantKeywordsAll(keywords: [Trample])` over controlled creatures as a spell (Overcome), a
repeatable `{5}{G}` activated ability (Spectral Hunt-Caller), or a creature's entry trigger that
excludes the source (Earthshaker Giant). Shipped analogues: Overrun's exact `PumpAll` +
`GrantKeywordsAll` pair, Inspiring Captain's entry-trigger team pump, Loxodon Partisan's
`exclude_self: true` scope, and trample/activated-pump cards. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v168/revalidation.tsv` (all `PASS`). Overcome and Spectral Hunt-Caller were
strict-ready rows; Earthshaker Giant was a near-miss row whose entry-trigger other-creature pump
maps to the shipped PumpAll/GrantKeywordsAll pair with `exclude_self: true`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 15353e27-96ca-48c7-83d7-efd57c094643 | Overcome | {3}{G}{G} | Sorcery | | Creatures you control get +2/+2 and gain trample until end of turn. |
| d03ef35b-0609-46b5-ab8a-64d8007eab26 | Spectral Hunt-Caller | {4}{G} | Creature — Wolf Spirit | 4/4 | {5}{G}: Creatures you control get +1/+1 and gain trample until end of turn. |
| cd6250ae-9079-4a62-8a70-0d94fbac21bc | Earthshaker Giant | {4}{G}{G} | Creature — Giant Druid | 6/6 | Trample / When this creature enters, other creatures you control get +3/+3 and gain trample until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v168/families/q168-03-team-pump-trample/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Overcome 1, Spectral Hunt-Caller 0, Earthshaker Giant 0.

## Rulings and rules

Governing CR concepts: CR 602.1/602.2 (activation), CR 118.3 (activation cost), CR 603.6a (entry
trigger), CR 611.2a/611.2c (one-shot affected set fixed at resolution; later entrants/control
changes unaffected), CR 613.4c (layer-7c pump), CR 613.1f (layer-6 keyword grant), CR 514.2
(until-end-of-turn expiry), CR 702.19 (Trample) and CR 120.3a/510.2 (combat damage).

- **Overcome 2019-07-12**: "Overcome affects only creatures you control at the time it resolves.
  Creatures you begin to control later in the turn won't get +2/+2 or gain trample." **EXERCISED**
  by the simplest canary, which injects a controlled creature after resolution and asserts it
  remains 2/2 without trample.
- **Earthshaker Giant**: no pinned ruling. Its printed Trample and entry trigger are **EXERCISED**
  by the hardest canary: self remains 6/6 with printed Trample, another controlled creature gets
  +3/+3 and Trample, an opponent's creature is unaffected, and the pump/trample expires at
  cleanup while the Giant keeps printed Trample.
- **Spectral Hunt-Caller**: no pinned ruling. Its repeatable `{5}{G}` activation is **EXERCISED**
  by its scenario: unpaid activation rejected, exact cost paid twice without tapping while
  summoning sick, self and other controlled creatures accumulate +2/+2 and trample, opponent
  unaffected, and cleanup removes accumulated pump/trample.
- **Overcome** combat outcome is **EXERCISED** by
  `q168_overcome_trample_deals_excess_combat_damage_through_a_blocker`: a pumped 4/3 trample
  attacker assigns 2 lethal to a 2/2 blocker and 2 to the defending player.

## The stable typed shape

All cards use two adjacent effects over `CreatureScopeFilter` with
`controller: Some(YouControl)` and default matching:
- Overcome: spell_effect `[PumpAll(power: 2, toughness: 2), GrantKeywordsAll(keywords: [Trample])]`,
  `exclude_self: false`.
- Spectral Hunt-Caller: one activated ability `ability_id: "activated_01"` with `costs:
  [Mana("{5}{G}")]` and effect `[PumpAll(power: 1, toughness: 1), GrantKeywordsAll(keywords:
  [Trample])]`, `exclude_self: false`, no tap cost.
- Earthshaker Giant: printed `keywords: [Trample]`; one `triggered_01` with `trigger:
  WhenSelfEntersBattlefield` and effect `[PumpAll(power: 3, toughness: 3),
  GrantKeywordsAll(keywords: [Trample])]`, both `exclude_self: true`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Overcome | Overrun | +2/+2 instead of +3/+3; Sorcery at `{3}{G}{G}` |
| Spectral Hunt-Caller | Overrun + activated ability cards | +1/+1/trample as a repeatable `{5}{G}` activated ability on a 4/4 Wolf Spirit |
| Earthshaker Giant | Inspiring Captain + Loxodon Partisan scope + overrun | Entry trigger with `exclude_self: true` and +3/+3/trample on a 6/6 Trample Giant Druid at `{4}{G}{G}` |

## Canaries and tests

- Simplest canary: **Overcome** — exact cost, +2/+2 and trample to controlled creatures only,
  later-controlled creature unaffected, cleanup expiry.
- Hardest canary: **Earthshaker Giant** — casts as 6/6 green Giant Druid with printed Trample;
  other controlled creatures get +3/+3 and trample; self not pumped; opponent unaffected; cleanup
  expiry preserves printed Trample.
- Remaining card: **Spectral Hunt-Caller** — cast body, unpaid activation rejection, repeated
  exact `{5}{G}` activations with no tap cost, team pump/trample accumulation, opponent exclusion,
  cleanup expiry; cohort test covers all three printed bonus values, and the combat test covers
  trample excess damage.
- `scenario q168_batch_a::q168_canary_simplest_overcome_pumps_team_and_grants_trample`
- `scenario q168_batch_a::q168_canary_hardest_earthshaker_giant_pumps_other_creatures_only`
- `scenario q168_batch_a::q168_spectral_hunt_caller_activates_repeatedly_for_printed_cost_and_pump`
- `scenario q168_batch_a::q168_team_pump_trample_cards_apply_exact_printed_bonus_to_controlled_creatures`
- `scenario q168_batch_a::q168_overcome_trample_deals_excess_combat_damage_through_a_blocker`
- `mechanic_registry::q168_batch_a::q168_team_pump_trample_matches_printed_shape`
- `mechanic_registry::q168_batch_a::q168_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q168_batch_a::q168_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Simplest canaries red 0/3 (`q168-red-simplest-canaries.log`), then green 3/3
  (`q168-green-simplest-canaries.log`).
- Hardest canaries red 0/3 (`q168-red-hardest-canaries.log`), then green 3/3
  (`q168-green-hardest-canaries.log`).
- Remaining increment red (`q168-red-remaining.log`: 8 passed / 7 failed on still-missing
  definitions), then final scenario file green **15/15** (`q168-green-scenario.log`) and registry
  **5/5** (`q168-green-registry.log`).
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside `evidence-preparation.log`):
  final ten-card content produced 10 fingerprint rows and 10 checklist flips (6850 -> 6860); no
  unrelated fingerprint, fragment or checklist drift.
- Preparation (`evidence-preparation.log`): PASS across all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 20 exact focused tests, authoring lint with
  `-D warnings`, and 4,477 direct-RON review maps with executable test references; presentation
  audit PASS `problems: 0` (`presentation-audit.log`) and `git diff --check` PASS
  (`diff-check.log`).

## Presentation, privacy, targets and choices

Overcome maps its single printed line to the two ordered spell effects. Spectral Hunt-Caller maps
its line to the activated ability. Earthshaker Giant maps line 1 to `keywords` (Trample) and line
2 to the entry trigger's pump and keyword grant. None of the cards targets, chooses, touches
hidden zones or changes network/client/physical-identity surfaces; manual/GUI acceptance is
**N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 602.1, 602.2, 118.3, 603.6a, 611.2a, 611.2c, 613.4c,
613.1f, 514.2, 702.19, 120.3a and 510.2. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q168-03-team-pump-trample`, SHA-256
`8ebf2652cf0dbcd8f30710bf9339fa6409948410ee5cc9ef9220024876a760e6`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking evidence
nit (deferred): the `q168-green-scenario.log` and `q168-green-registry.log` timestamps predate the
final rustfmt-only test-file edits; final-byte execution is evidenced by the 20 exact focused
tests passing in `evidence-preparation.log`, with no semantic rework.

Batch gate `verify-aa101c04-324b-41d2-833b-aab56af23364` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q168-01-graveyard-creature-reduction`..`q168-03-team-pump-trample` (10 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,958 passed / 0 failed / 1 ignored across 21 suites** (the 13,938 baseline plus 20 new q168
tests: 15 scenario, 5 registry). Logs:
`build/campaign/queue-v168/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-aa101c04-324b-41d2-833b-aab56af23364/summary.json`.
Product commit `d1f71281e`; remote `origin/card-campaign` matched
`d1f71281e9a42897cb9f8678f9723980024bbfa9` after the push. Manual/GUI acceptance is **N/A**:
no interactive, networking, privacy or physical-identity surface changed.
