# Handoff after queue-v161 (three families, nine cards)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q161-01-dies-another-counter` — Algae Gharial, Scavenger Drake, Rockslide Elemental (3).
- `q161-02-creature-spell-mana` — Ancient Ziggurat, Beastcaller Savant, Humble Naturalist (3).
- `q161-03-cast-creature-sacrifice` — Skittering Horror, Skittering Monstrosity, Skittering
  Skirge (3).

Product commit `f4956fbfb9a01dba8b3c36560c8412c32aa0870d`.
`origin/card-campaign` matched that SHA after the push (and this delivery-record commit follows on
the same branch).

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
`WheneverCreatureDies` with `AnyPlayer`, `exclude_source`, `may: true` and `PutCounters`;
`{T}` five-color `ProduceMana` with `ManaSpendingRestriction { cast_spell: [Creature] }`; and
`WheneverPlayerCastsSpell { caster: Controller, filter: (card_type: Creature) }` with
`Sacrifice(subject: Source)`.

## Batch gate

`verify-00bc4b7e-716b-4369-bc6b-17e180f60f8d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family
batch:

**13,796 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target
Clippy and the full Rust suite. The count is exactly the prior 13,774 baseline plus the 22 new
q161 tests (18 scenario, 4 registry). No proto, relay or client change.

## Review

Round 1 used three independent read-only reviewers, one per family, dispatched together against
the frozen round-1 bundles. All three returned **APPROVED for reviewed semantics**, no blocking
defects and no missing required evidence:

- `round1-review-bundle-q161-01-dies-another-counter` — SHA-256
  `731abf772d32a04ac21991439cdbcbae6a3d3a95a5ed8514ff3764e78cff41dc`.
- `round1-review-bundle-q161-02-creature-spell-mana` — SHA-256
  `00411d1051bb48a9f74ed627eecbd64899348f8de885884d3ff03861973efc81`.
- `round1-review-bundle-q161-03-cast-creature-sacrifice` — SHA-256
  `9f9e9c94defb70486a009f1f2c8cd3e054a4e034974feb7e2d7e117196f77060`.

Accepted non-blocking nits (no semantic or test-expectation changes; no delta review required):

- Families 1 and 2: the preflight/family-record wording that all 18 red scenario tests fail
  `MissingCard` was corrected to the exact 14 `MissingCard` + 4
  `Illegal("no such activated ability")` split in `q161-red-scenario.log`. The intentional-red
  evidence remains valid 0/18.
- Family 1: an optional explicit mana-pool assertion after Algae Gharial's shroud rejection was
  deferred; the reused Murder with no additional mana already shows no spend.
- Family 2: the additional/alternative-cost tests assert the shipped non-source-bound
  `restriction_group_id` grouping invariant; accepted as-is.
- Evidence hygiene: early simplest/hardest canary logs predate later added shared tests, while the
  final-byte `q161-red-scenario.log` (0/18), `q161-red-registry.log` (1/4, fingerprint table
  passes), `q161-green-scenario.log` (18/18) and `q161-green-registry.log` (4/4) match the frozen
  tests.

Product semantics, product RON/maps/tests and expected values did not change after round 1; the
batch gate ran on the final product bytes.

## Evidence

- Queue expansion and revalidation: `build/campaign/queue-v161/scan_ready.py` (60 strict-ready
  cards; 16,101 near-miss cards across 14,693 shapes; 6 layout-ready),
  `revalidation.tsv` (9 cards, all `PASS`), `cards.tsv`, source/rulings snapshots and
  `selection.md`.
- Canary increments: simplest canaries red 0/3 (`q161-red-simplest-canaries.log`) then green 3/3
  (`q161-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q161-red-hardest-canaries.log`) then green 3/3 (`q161-green-hardest-canaries.log`).
- Final-byte intentional red with all nine definitions absent: scenario **0/18**
  (`q161-red-scenario.log`; 14 MissingCard + 4 Illegal no-such-activated-ability), registry
  **1/4** (`q161-red-registry.log`; fingerprint table passes). Focused green on restored
  definitions: scenario **18/18** (`q161-green-scenario.log`), registry **4/4**
  (`q161-green-registry.log`).
- Metadata Refresh `card-data-d6001ce6-72b0-4437-b5e3-ea050fdc3b50`: nine normal-card fingerprint
  rows and nine checklist flips (6,770 -> 6,779). No unrelated drift.
- `update-card-data.ps1 -Mode Check` PASS in `card-data-check.log`
  (`card-data-649bdf32-fc0a-4b74-b60a-0880f453d557`); presentation audit PASS; formatting PASS
  for both packages; Clippy with `-D warnings` PASS; `git diff --check` PASS.

## Semantic notes

- Algae Gharial, Scavenger Drake and Rockslide Elemental use `AnyPlayer` with `exclude_source`
  for "another creature dies", print Shroud/Flying/First strike respectively, add one optional
  +1/+1 counter for any player's other creature death, decline cleanly, ignore their own death
  and cannot add counters after simultaneous destruction; Algae Gharial's shroud rejects Murder
  without spending.
- Ancient Ziggurat, Beastcaller Savant and Humble Naturalist produce any one of the five colors
  as restricted mana spendable only on creature spells: all five options; Beastcaller Savant's
  Haste lets it tap on its entry turn while Humble Naturalist is summoning sick; restricted mana
  pays a kicked Viashino Branchrider's additional mana cost and Arrogant Wurm's madness
  alternative cost; it rejects noncreature spells (Lightning Bolt, Bonesplitter) and activated
  abilities (Fiery Hellhound) atomically without spending.
- Skittering Horror, Skittering Monstrosity and Skittering Skirge trigger only from the
  battlefield when their controller casts a creature spell (ordinary or artifact creature), not
  from casting themselves or from noncreature/opponent spells; the source is sacrificed before
  the new creature enters and even when that creature spell is countered; Skittering Skirge has
  Flying.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed.

## Blocked

No new blocker. `build/campaign/blocked.tsv` was not modified, and no listed Oracle ID was
retried. The existing `#515` through `#558` blocked rows remain unchanged. Remaining near-miss
groups were excluded in `selection.md` for unshipped mechanics or existing blocked contracts;
the `enchanted land is an Island` group lacks a typed attached subtype-only basic-land setting
(`AttachedModifier.set_types` emits a full type-line replacement that would drop non-land card
types, contrary to CR 305.7).

## State to resume from

Queue-v160 and queue-v161 are delivered (three families/twelve cards and three families/nine
cards; this session's three-family cap is reached). The remaining strict normal-layout ready pool
is the remaining singleton/pair remnants plus existing blocked groups; candidate next-session
one-missing groups should be revalidated against the current registry and pinned bulk. The
`build/campaign/queue-v161/` selection, sources, review bundles and evidence are retained for
audit.
