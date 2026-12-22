# Handoff after queue-v160 (three families, twelve cards)

## Result

Three ready families, twelve cards, delivered on `card-campaign`:

- `q160-01-magecraft-cast-copy` — Witherbloom Apprentice, Lorehold Pledgemage, Eager First-Year,
  Clever Lumimancer (4).
- `q160-02-aura-death-return` — False Demise, Minion's Return, Fool's Demise, Unhallowed Pact (4).
- `q160-03-additional-exile-creature` — Makeshift Mauler, Stitched Drake, Headless Skaab, Weigh
  Down (4).

Product commit: `12c1ca13deda7d622c8ff069a321077ffc74eba2`.
`origin/card-campaign` matched that SHA after the push (and this delivery-record commit follows on
the same branch).

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
`WheneverPlayerCastsOrCopiesSpell` with `PumpTarget(Source)` or `LoseLife(EachOpponent)` +
`GainLife`, `AuraAttach` + `WheneverAttachedObjectDies`/`WhenSelfDies` + `ReturnTriggeredCard`,
and mandatory `additional_costs` with exact-count `ExileGraveyardCards`.

## Batch gate

`verify-7905dea5-50f1-46ed-9554-cd3e52567b2d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family
batch:

**13,774 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target
Clippy and the full Rust suite. The count is exactly the prior 13,756 baseline plus the eighteen
new q160 tests (fourteen scenario, four registry). No proto, relay or client change.

## Review

Round 1 used three independent read-only reviewers, one per family, dispatched together against
the frozen round-1 bundles. All three returned **APPROVED for reviewed semantics**, no blocking
defects and no missing required evidence:

- `round1-review-bundle-q160-01-magecraft-cast-copy` — SHA-256
  `51d31909ed0036b9b88b79df05946a1d646255ac17f5b32cb98867ccd7bbe660`.
- `round1-review-bundle-q160-02-aura-death-return` — SHA-256
  `6c08274f5f9cf57ad8eceb61a7ecb1499da6e12a62b09073eb69b361f8a9be0a`.
- `round1-review-bundle-q160-03-additional-exile-creature` — SHA-256
  `d8b1673cd06c6ab203aa91bda0a9e795bd152cf0b1c6cb8ef0f5cafd8f8ed549`.

Accepted non-blocking nits (no semantic or test-expectation changes; no delta review required):

- Family 1: family-record ruling coverage wording was corrected clerically to match the actual
  shared loop and Witherbloom canary, and to cite the existing engine unit test
  `magecraft_nonstack_cards_are_not_copy_events_but_virtual_cast_facts_match`; the Eager First-Year
  RON comment was corrected from "one ruling" to the five shared pinned rulings; the CR 800.4a
  shorthand was removed from the MTG applicability list; optional assertion additions were
  deferred.
- Family 2: `ReturnTriggeredCard` is matched with `..` rather than asserting empty
  `entry_counters`/`set_types`/default `ReturnController::Owner`; returned-object generation and
  all-four token-loop coverage are optional additions deferred; the False Demise RON comment now
  attributes Rancor only as the AuraAttach base shape.
- Family 3: Headless Skaab's registry assertion matches `EntersTapped { .. }` rather than exact
  fields; optional direct on-stack length, opponent-graveyard candidate-scope, and Weigh Down
  `effect_indices` assertions were deferred (the typed consumers enforce those invariants).
- Evidence hygiene: the early simplest/hardest canary red logs predate minor test-file line
  cleanup; the final-byte `q160-red-scenario.log` (1/14, only the rejection-only test passes without
  definitions), `q160-red-registry.log` (1/4, fingerprint test passes), and green logs (14/14 and
  4/4) match the frozen tests and are authoritative.

Product semantics, tests and expected values did not change after round 1; the batch gate ran on
the final product bytes.

## Evidence

- Queue expansion and revalidation: `build/campaign/queue-v160/scan_ready.py` (61 strict-ready
  cards; 16,106 near-miss cards across 14,692 shapes), `revalidation.tsv` (12 cards, all `PASS`),
  `cards.tsv`, source/rulings snapshots and `selection.md`.
- Canary increments: simplest canaries red 0/3 (`q160-red-simplest-canaries.log`) then green 3/3
  (`q160-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q160-red-hardest-canaries.log`) then green 3/3 (`q160-green-hardest-canaries.log`).
- Final-byte intentional red with all twelve definitions absent: scenario **1/14**
  (`q160-red-scenario.log`; rejection-only test green, all 13 positive tests MissingCard) and
  registry **1/4** (`q160-red-registry.log`; fingerprint table passes). Focused green on restored
  definitions: scenario **14/14** (`q160-green-scenario.log`), registry **4/4**
  (`q160-green-registry.log`).
- Metadata Refresh `card-data-23d0eb83-705c-410a-8c8c-f98487737ad0`: twelve normal-card fingerprint
  rows and twelve checklist flips (6,758 → 6,770). No unrelated drift.
- `update-card-data.ps1 -Mode Check` PASS in `card-data-f3b03204-e923-45b3-a28a-1dbebc1970fa`;
  presentation audit PASS; formatting PASS for both packages; Clippy with `-D warnings` PASS;
  `git diff --check` PASS.

## Semantic notes

- Witherbloom Apprentice, Lorehold Pledgemage, Eager First-Year and Clever Lumimancer use the
  printed cast-or-copy instant/sorcery trigger; Witherbloom drains each opponent 1 and gains only
  1 in a three-player game; Lorehold has First strike and pays `{1}{R/W}{R/W}` with red and white
  and rejects three colorless mana; the pump cards apply and expire their exact printed pumps;
  creature spells and opponents' spells do not trigger; Twincast and its copied Divination each
  trigger without casting the copy.
- False Demise, Minion's Return, Fool's Demise and Unhallowed Pact return the exact enchanted
  creature card under the Aura controller's control, not its owner's; Minion's Return flashes on
  the opponent's turn; Fool's Demise returns both creature and itself on simultaneous Nevinyrral's
  Disk destruction per its ruling and self-returns alone; tokens do not return; Unhallowed Pact
  does nothing when the card leaves the graveyard before resolution; noncreature targets are
  rejected and stale creature targets fizzle.
- Makeshift Mauler, Stitched Drake, Headless Skaab and Weigh Down require exactly one creature
  card from the caster's graveyard, exiled during casting before responses; missing, noncreature,
  stale-generation, extra-card and (for Weigh Down) land-target attempts fail atomically; Stitched
  Drake is a flying 3/4, Headless Skaab a 3/6 entering tapped, Makeshift Mauler a 4/5, and Weigh
  Down shrinks a target -3/-3 until cleanup and fizzles without refund when its target leaves.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed.

## Blocked

No new blocker. `build/campaign/blocked.tsv` was not modified, and no listed Oracle ID was retried.
The existing `#515` through `#558` blocked rows remain unchanged.

## State to resume from

Queue-v160 is delivered (three families, twelve cards; the session's three-family cap is reached).
The remaining strict normal-layout ready pool is the remaining singleton/pair remnants plus the
already-blocked protection/other groups; candidate next-session one-missing groups should be
revalidated against the current registry and pinned bulk. The `build/campaign/queue-v160/`
selection, sources, review bundles and evidence are retained for audit.
