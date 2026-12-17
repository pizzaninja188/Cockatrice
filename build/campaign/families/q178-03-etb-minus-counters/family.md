# q178-03-etb-minus-counters (3 cards)

## Selection

Queue-v178 family 3, three cards. The stable typed shape is a one-line
`WhenSelfEntersBattlefield` triggered ability with a single
`PutCounters(counter: MinusOneMinusOne, count: 1 or 3, subject: Chosen(Creature))` effect and one
mandatory target-creature group: Cultbrand Cinder, Pith Driller, and Skinrender. No new typed
contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v178/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v178/families/q178-03-etb-minus-counters/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| cbb030aa-ba4f-4d9e-920d-001a40982f5e | Cultbrand Cinder | {4}{B/R} | Creature — Elemental Shaman | 3/3 | When this creature enters, put a -1/-1 counter on target creature. | 2008-05-01: mandatory; if it is the only creature on the battlefield when it enters, it must target itself. |
| 62d293a6-4fad-4aaa-af87-62d705e243ca | Pith Driller | {4}{B/P} | Artifact Creature — Phyrexian Horror | 2/4 | ({B/P} can be paid with either {B} or 2 life.) When this creature enters, put a -1/-1 counter on target creature. | 2011-06-01: mandatory self-target if alone; Phyrexian symbols chosen at cast; card color comes from the mana cost regardless of payment; 1 life or less cannot pay 2 life; Phyrexian mana is not a new color; each symbol counts 1 for mana value. |
| c5c225a6-6a5e-4905-9412-dad15ba645b4 | Skinrender | {2}{B}{B} | Creature — Phyrexian Zombie | 3/3 | When this creature enters, put three -1/-1 counters on target creature. | 2011-01-01: mandatory; if there are no other creatures on the battlefield, it must target itself. |

Pith Driller's source Oracle text has two raw lines: line 1 is the printed Phyrexian reminder,
line 2 is the triggered ability; its presentation mapping uses `OracleLines([2])` and its review
map covers both lines.

## Rules and clauses

CR 603.6a (entry trigger), CR 115.1/601.2c (one creature target chosen as the trigger is put on
the stack), CR 122.1 (placing counters), CR 107.4e/107.4f (hybrid and Phyrexian mana payment),
CR 119.4 (Phyrexian life payment), CR 202.2/202.3 (color and mana value from printed mana cost),
CR 608.2b (stale target fizzles the trigger), and CR 704.5f (zero toughness sends a creature to
the graveyard). The pinned rulings confirm each trigger is mandatory, must target the source
itself when it is the only creature, and that Pith Driller's color/mana value are unaffected by
how its Phyrexian symbol was paid.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All three cast at their exact printed costs, put the exact printed number of -1/-1 counters
  on any target creature (own or opponent's), reduce only that creature's power and toughness
  by the printed amount, leave the source's body and all other counters/life totals unchanged
  (`q178_etb_minus_counter_cards_place_printed_counters_on_any_creature`).
- All three require a creature target: choosing an artifact is rejected while the pending
  trigger remains, then a legal creature receives the counters
  (`q178_etb_minus_counter_cards_require_a_creature_target_and_reject_noncreatures`).
- All three handle a stale target: if the chosen creature leaves before resolution, no counters
  are placed on it or moved to the source
  (`q178_etb_minus_counter_cards_handle_stale_targets`).
- All three can target themselves when alone: Cultbrand Cinder and Pith Driller remain with
  reduced printed P/T; Skinrender's three -1/-1 counters reduce its own 3/3 to 0 toughness and
  it goes to its owner's graveyard, matching the mandatory self-target rulings
  (`q178_etb_minus_counter_cards_must_target_themselves_when_alone`).
- Cultbrand Cinder pays `{4}{B/R}` with either black or red mana and is black and red either
  way (`q178_cultbrand_cinder_pays_either_hybrid_color`).
- Pith Driller pays either `{4}{B}` or `{4}` plus 2 life; at 1 life the life branch is rejected
  without spending or moving the card, and the black-mana branch still casts it
  (`q178_pith_driller_rejects_life_payment_at_one_life_and_keeps_black_branch`; the canary also
  exercises both successful payment modes).
- Canaries: Skinrender (simplest, three counters) and Pith Driller (hardest, Phyrexian payment
  and artifact body) (`q178_canary_etb_minus_simplest_skinrender_places_three_counters`,
  `q178_canary_etb_minus_hardest_pith_driller_pays_mana_or_life_then_places_counter`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Cultbrand Cinder | Skinrender / Ornery Kudu `WhenSelfEntersBattlefield -> PutCounters` | One -1/-1 counter on unrestricted creature; hybrid `{4}{B/R}`, 3/3 |
| Pith Driller | Skinrender / Baleful Ammit + Dismember `{B/P}` | One -1/-1 counter on unrestricted creature; Phyrexian `{4}{B/P}`, Artifact 2/4, `OracleLines([2])` |
| Skinrender | Ornery Kudu / Baleful Ammit | Three -1/-1 counters on unrestricted creature; `{2}{B}{B}`, 3/3 |

All three review maps cover the printed Oracle line(s), `/faces/0/triggered_abilities/0`,
`/faces/0/triggered_abilities/0/targeting`, the `WhenSelfEntersBattlefield`, `PutCounters` and
`CounterKind::MinusOneMinusOne` primitive references, and executable scenario/registry test
references; Pith Driller's map also covers line 1 at `/faces/0/mana_cost`.

## Canaries and tests

- Simplest canary: **Skinrender** (`q178_canary_etb_minus_simplest_skinrender_places_three_counters`).
- Hardest canary: **Pith Driller** (`q178_canary_etb_minus_hardest_pith_driller_pays_mana_or_life_then_places_counter`).
- Family tests: `q178_etb_minus_counter_cards_place_printed_counters_on_any_creature`,
  `q178_etb_minus_counter_cards_require_a_creature_target_and_reject_noncreatures`,
  `q178_etb_minus_counter_cards_handle_stale_targets`,
  `q178_etb_minus_counter_cards_must_target_themselves_when_alone`,
  `q178_cultbrand_cinder_pays_either_hybrid_color`,
  `q178_pith_driller_rejects_life_payment_at_one_life_and_keeps_black_branch`.
- Registry: `mechanic_registry::q178_batch_a::q178_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q178_batch_a::q178_etb_minus_counter_creatures_match_printed_shapes`,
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
`round1-review-bundle-q178-03-etb-minus-counters`, SHA-256
`1150fcfce44e3933cf69c280370e3b37fb4f8337a22f4315b2a07387b31a948c`: **approved for reviewed
semantics**, no blocking defects or missing required evidence, no non-blocking nits. No delta
review required.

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
surface changed beyond existing shared cast/payment prompts and counter zone events. MTG
applicability: all three cards are Commander-legal, normal single-face printed cards; current CR
citations above govern their mechanics and Oracle text is the card-specific authority.
