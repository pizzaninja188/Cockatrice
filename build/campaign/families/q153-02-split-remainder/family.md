# q153-02-split-remainder

Three split cards whose shared typed shape is `Layout::Split`: two independently castable faces,
each with one supported effect (one face is a compound of two effects). This completes the split
pool left after queue-v152's `q152-02-split-spells`.

## Cards

| Card | Oracle ID | Left half (cost / effect) | Right half (cost / effect) |
|---|---|---|---|
| Collision // Colossus | `197ce21b-3387-4e76-a49c-04b9c371c031` | `{1}{R/G}`: 6 damage to target creature with flying | `{R}{G}`: target creature gets +4/+2 and gains trample until end of turn |
| Integrity // Intervention | `12f252b1-d3da-43af-ab31-0c8a6807c3c4` | `{R/W}`: target creature gets +2/+2 until end of turn | `{2}{R}{W}`: 3 damage to any target and you gain 3 life |
| Said // Done | `5d1d76e0-049c-4a33-96ec-8e60deed16d5` | `{2}{U}`: return target instant or sorcery card from your graveyard to your hand | `{3}{U}`: tap up to two target creatures; they don't untap during their controller's next untap step |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v153/families/q153-02-split-remainder/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling count:
**7 / 8 / 7**.

## Rulings

The shared 2022-12-08 split rulings are dispositioned once for the cohort:

- To cast a split card, choose one half; both halves can never be cast. **Exercised** by every
  cast in `q153_split_canary_simplest_said_done_returns_and_skips_untap`,
  `q153_split_canary_hardest_integrity_intervention_damages_gains_and_fizzles` and
  `q153_split_collision_colossus_apply_their_halves`.
- Each split card is a single card; a split card in the graveyard counts as one card. **Exercised**
  by the fizzled-Intervention assertion (one graveyard card after the failed resolution).
- Each split card has two names; a name choice may use either. **N/A**: no selected fixture names
  the card.
- A split card's characteristics combine both halves off the stack. **Exercised** by the registry
  identity test (each face keeps its printed cost/types; the whole card resolves by face).
- Casting permissions consider only the half being cast. **Exercised** by the hybrid `{R/W}` and
  `{1}{R/G}` casts paying a single branch from the pool.
- The uncast half's characteristics are ignored while the spell is on the stack. **Exercised** by
  the face-indexed casts and the face-specific effects.
- A copy of a split spell copies that same half. **N/A**: no selected fixture copies a half.

Intervention's extra 2018-10-05 ruling: if the chosen target is illegal as Intervention resolves,
the spell doesn't resolve and you don't gain 3 life. **Exercised** by the illegal-target case in
`q153_split_canary_hardest_integrity_intervention_damages_gains_and_fizzles`.

## The stable typed shape

1. `CardDefinition.layout == Layout::Split`, two faces, both instant or sorcery.
2. Each face has one target group and one or two effects; no authored program.
3. Hybrid pips are printed costs, not alternative-cost permissions; the engine pays one branch from
   the pool (no `FlexPipPayment` is needed for ordinary hybrid).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Collision | Thunderbolt's flying-creature damage mode | six damage and a hybrid cost |
| Colossus | Wildsize's pump-plus-trample grant | +4/+2 and no draw |
| Integrity | Giant Growth's pump | hybrid `{R/W}` cost |
| Intervention | Lightning Helix's damage-plus-life pair | exact same effect at `{2}{R}{W}` |
| Said | Mystic Retrieval's graveyard filter | no flashback; sorcery half |
| Done | Frost Breath's up-to-two tap plus skip-untap | instant half at `{3}{U}` |

## Canaries and tests

- Simplest canary: **Said // Done** — Said returns one instant-or-sorcery card from its
  controller's graveyard and rejects an opponent's graveyard card; Done taps up to two creatures,
  records exactly those two incarnations in the skip set, skips their controller's next untap step,
  and lets an untargeted control creature untap after it was tapped for the check. Zero targets
  still resolves.
- Hardest canary: **Integrity // Intervention** — the hybrid red branch gives +2/+2, Intervention
  deals 3 and gains 3, and an illegal target stops the whole spell without life gain.
- Tests: `tricerules-core/tests/scenario/q153_batch_b.rs`:
  - `q153_split_canary_simplest_said_done_returns_and_skips_untap`
  - `q153_split_canary_hardest_integrity_intervention_damages_gains_and_fizzles`
  - `q153_split_collision_colossus_apply_their_halves`
- Registry: `tricerules-cards/tests/q153_batch_b.rs` identity, half shapes and fingerprints.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the card absent (`MissingCard`, exit 101):
  `evidence/q153-red-split-simplest.log`, `evidence/q153-red-split-hardest.log`.
- Focused green: `evidence/q153-green-split-simplest.log`,
  `evidence/q153-green-split-hardest.log`, `evidence/q153-split-family-green.log`,
  `evidence/q153-split-registry-green.log`.
- Post-ejection rebaseline: 7 scenario tests and 4 registry tests green in
  `evidence/q153-family-green-after-ejection.log` and
  `evidence/q153-registry-green-after-ejection.log`.
- Post-review-fix green: `evidence/q153-family-green-review-fixes.log` (7 scenario tests) and
  `evidence/q153-registry-green-review-fixes.log` (4 registry tests).
- Metadata Refresh `card-data-e038c423-df65-4a4f-9eac-79b61ac640c4` added two rows per card and the
  checklist flips; the post-ejection Refresh removed only the ejected cards' rows.
- `git diff --check` is recorded in the batch evidence.

## Review

Round 1 (frozen bundle `0154a14a…`): **NOT APPROVED** for one required-evidence gap, no
card-semantic defect. The Done test's untargeted control creature started untapped, so the
assertion that only the chosen creatures skip their next untap step was vacuous.
Fix: the control creature is tapped before player 1's untap step and asserted untapped afterward,
and the `skip_next_untap` set is asserted to contain exactly the two chosen incarnations (and be
empty after the step). The review-map symbol label for Collision was corrected to
`ObjectFilter.required_keywords`, and the test now pins Said's rejection of a card in an opponent's
graveyard. No card definition changed.

Round 2 (delta bundle `52b74341…`): **APPROVED**. The Done finding is closed by the exact skip-set
and control-creature assertions; no definition, cost, target or expected outcome changed. Accepted
non-blocking nits: the registry test repeats the Said filter assertion (harmless duplication), and
the delta manifest needed the post-fix logs added for completeness (included in the final bundle).

## Batch gate

`verify-2b9b3705-34cf-4e75-8c0a-df9c0530c672` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the product tree (`-Side Rust -CardData
-OracleBulk oracle-cards.jsonl.gz -CardsXml build/campaign/source/cards-validation.xml`).
Batch queue-v153 consolidated gate covering `q153-01-adventure-abilities` and
`q153-02-split-remainder` (8 cards): CardData, the dependency boundary, every package format check,
all-target Clippy and the full Rust suite. **13,652 passed / 0 failed / 1 ignored across 21
suites.** No proto, relay or client change; manual/GUI acceptance is **N/A**.

Final post-record bundle: `review-bundle-q153-02-split-remainder-final`, bundle
`d37a00af12fcb6357e188382c6cf35f7a1e70da9302884036b5987b4cb527e5c` (frozen before the
delivery-record text was added to this working copy).
