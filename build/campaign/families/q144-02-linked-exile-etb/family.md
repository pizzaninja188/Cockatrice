# q144-02-linked-exile-etb

Three white creatures whose shared typed shape is one entry trigger carrying the delivered
`ExileUntilSourceLeaves` paired one-shot effect, narrowed to one opponent's creature. Hieromancer's
Cage ships the same linked exile; Seal Away ships the creature-only target group on the same
trigger. The card bodies and Alabaster Host Intercessor's Plainscycling are the differences.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Alabaster Host Intercessor | `d1d719e9-9c02-40cf-8849-91a5c120a516` | `{5}{W}` | Creature — Phyrexian Samurai | 3/4 | When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield. / Plainscycling `{2}` |
| Banisher Priest | `9f560b83-32d4-4bb4-a956-8f5db18599db` | `{1}{W}{W}` | Creature — Human Cleric | 2/2 | When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield. |
| Fairgrounds Warden | `388b7b0f-b26d-4de9-bfa6-8c3cbcc2e284` | `{2}{W}` | Creature — Dwarf Soldier | 1/3 | When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v144/families/q144-02-linked-exile-etb/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.
Pinned rulings: Banisher Priest 2013-07-01 (source left first never exiles; tokens cease to exist;
the returned card is a new object and Auras/counters follow it); Fairgrounds Warden 2016-09-20
(the return is immediate before state-based actions; a token ceases to exist; in multiplayer the
card returns if the Aura's owner leaves); Alabaster Host Intercessor 2023-04-14 (same stale-source
ruling).

## The stable typed shape

1. `triggered_abilities[0].trigger == WhenSelfEntersBattlefield` (CR 603.6a).
2. The effect is `ExileUntilSourceLeaves { target: (kind: Creature, controller: Opponent) }`,
   with a mandatory `min: 1, max: 1` target group and the prompt "Choose target creature an
   opponent controls" (CR 115.1, 610.3). The paired one-shot exile/return is the Hieromancer's
   Cage primitive; the target group is Seal Away's creature-target shape.
3. Alabaster Host Intercessor also prints Plainscycling `{2}`: a hand-zone activated ability with
   `Mana("{2}")` + `DiscardSelf` that searches `required_subtypes: ["Plains"]`, reveals the found
   card and puts it into hand (CR 702.29a-b, 701.23/701.24). This is Jennika, Bad Apple Big
   Sister's shipped shape.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Banisher Priest | Hieromancer's Cage's linked exile + Seal Away's creature target group | `{1}{W}{W}` 2/2 Human Cleric; one creature target |
| Fairgrounds Warden | Banisher Priest | `{2}{W}` 1/3 Dwarf Soldier |
| Alabaster Host Intercessor | Banisher Priest + Jennika's Plainscycling | `{5}{W}` 3/4 Phyrexian Samurai; adds the hand-zone search |

## Canaries and tests

- Simplest canary: **Banisher Priest** — exact `{1}{W}{W}`, the entry trigger exiles the chosen
  opponent's creature, and leaving the battlefield returns it as a new object under its owner's
  control.
- Hardest canary: **Alabaster Host Intercessor** — the same exile/return plus Plainscycling for
  exactly `{2}`: the card is discarded as the cost, the private search offers only Plains, the
  found card is revealed into hand, and the library is shuffled.
- Tests: `tricerules-core/tests/scenario/q144_batch_a.rs`:
  - `q144_exile_canary_simplest_banisher_priest_exiles_and_returns`
  - `q144_exile_canary_hardest_alabaster_host_intercessor_cycles_for_a_plains`
  - `q144_exile_fairgrounds_warden_returns_the_chosen_creature`
  - `q144_exile_cards_reject_own_creatures_and_lands_as_targets`
  - `q144_exile_cards_do_not_exile_when_the_source_left_first`
- Registry: `tricerules-cards/tests/q144_batch_a.rs` identity, fingerprint and
  `q144_exile_cards_match_the_printed_entry_trigger`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `banisher_priest.ron` absent: `MissingCard("banisher_priest")`, exit
  101 — `build/campaign/queue-v144/evidence/q144-canary-red.log`.
- Final focused green: scenario **15/15** across the batch and registry **5/5**
  (`q144-scenario-green.log`, `q144-registry-green.log`; `q144-preflight-summary.log` records the
  exact PASS labels and exit codes).
- Preflight: formatting, focused Clippy on both test packages, direct-RON evidence check,
  metadata Check and `git diff --check` all exit 0
  (`q144-fmt.log`, `q144-clippy-core.log`, `q144-clippy-cards.log`, `metadata-check.log`,
  `q144-diff-check.log`).
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`build/verification-logs/card-data-3bd3bf5c-48ab-4e5d-aa45-66e48f856080/`).

## Review

Round 1 on frozen bundle `review-bundle-q144-02-linked-exile-etb`
(`93eb210b18e91bf57fe0e9e3080a7966dd4015adef215d98c85573ad24c63190`): **APPROVED**, no blocking
defects. Accepted non-blocking nits fixed without another review:
- Banisher Priest's 2013-07-01 ruling comment no longer borrows the immediate-return wording that
  belongs to Fairgrounds Warden's 2016-09-20 ruling;
- the stale-source scenario now asserts the target's zone-change generation is unchanged, matching
  the shared Hieromancer's Cage test;
- the three review maps now name the `TargetingDef` primitive;
- selection.md ruling counts corrected to the revalidation values (1/4/5 for this family).
Final inspection bundle is recorded in the handoff. No delta review was needed for the
comment/evidence-only corrections.

## Batch

Queue-v144 consolidated full gate `verify-d02e7591-778c-4d25-b1a2-ef71a854c31f`, exit 0: **13,469
passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v144 families (9 cards;
`q144-01-power-threshold-block`..`q144-03-aura-shrink-strip`). The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite. Product
commit `d6d1d5c64`; `origin/card-campaign` matched
`d6d1d5c6487ac2b37d0a70a40c1005d5f0e11dfa`. The gate ran on the frozen reviewed tree; only
`build/` records changed afterwards.

## Blockers and gaps

No blocked card and no partial admission. Stale-source and illegal-target paths are asserted for
all three cards; the shared primitive owns the token/return semantics named in the pinned rulings.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 603.6a (entry trigger),
115.1 (target), 610.3 (linked one-shot exile), 608.2b (stale target), 400.7 (new object),
702.29a-b (Plainscycling) and 701.23/701.24 (search and shuffle). Manual/GUI acceptance is
**N/A**; the cards reuse shipped target and search prompts.
