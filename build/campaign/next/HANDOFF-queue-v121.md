# Handoff after queue-v121 (three families, ten cards)

## Result

Three ready families, ten cards, delivered on `card-campaign`:

- `q121-01-once-per-turn-pump` — Blazing Rootwalla, Cutthroat Contender, Putrid Leech
- `q121-02-equipment-modifiers` — Barbed Battlegear, Gilded Pinions, Hook Swords
- `q121-03-qualified-evasion` — Audacious Infiltrator, Bog Rats, Rampart Crawler, Vine Mare

Product commit `2c5b41c458dcc5482f2be31561bf37570a097f34`; `origin/card-campaign` matched that SHA
at push time (verified with `git ls-remote`). The delivery-record commit follows this handoff.

## Batch gate

`verify-def0f206-35fd-43e1-b35c-1541c0d60475` PASS exit 0 on the frozen final tree
(`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`). **13,007 tests
passed, 0 failed, 1 ignored** across 21 test suites. No engine, protobuf, relay or client file
changed. The gate included CardData, the dependency boundary, all package format checks, all-target
Clippy and the full Rust suite.

## Review

Round 1 on bundle `52e4eddccd30ebc883c0c9e8afbab423f8ab970e38fc012d5054a24b2273dbe4`
(three reviewers, one per family): family 2 approved; families 1 and 3 required fixes.

- Family 1: the nine pinned madness rulings were not disposed accurately, and Blazing Rootwalla's
  second-activation test could pass on an empty mana pool. The table was rewritten; the test now
  refills `{R}`, asserts the activation-limit rejection, asserts the red mana is retained, and
  asserts the exact Mad Prophet ability remains on the stack after the madness spell resolves.
- Family 3: the record/maps claimed permitted-blocker coverage that the tests did not assert, and
  four CR citations named the wrong rules. Every scenario now asserts a defender-controlled
  non-Wall/nonartifact/green blocker, accepts that block, and the comments cite 205.2b/300.2 and
  205.3m/302.3. The forbidden Wall was switched from Wall of Light (protection from black) to
  Wall of Wood to isolate the subtype restriction.

Round 2 on bundle `a90bed45e25c2a61b512123fbc1d20d66542b436cc464506a9050c5164ac8c71`
approved family 3 with no blocking defects and approved family 1's semantics; family 1's remaining
finding was an evidence-only overclaim about counter/copy coverage for ruling 3. Under the
two-round policy it was marked PARTIAL and accepted with no semantic or test-expectation change.
Family 2 had no round-2 delta because its reviewed content did not change. Final reviewed content
is bundle `0baccebfa59734eb5ad0665edd1710adbd908ec8faa387837914251540d0213e`
(`build/campaign/queue-v121/review/review-bundle-final/manifest.tsv`); the final corrections were
evidence/wording and a Wall swap that did not change any card's printed behavior.

## Evidence

- Final red on the reviewed bytes with all ten queue-v121 RONs absent: scenario **0 passed /
  13 failed** (`build/campaign/queue-v121/evidence/red-scenario-all-ron-absent.log`); registry
  **1 passed / 4 failed** (`red-registry-all-ron-absent.log`). The eleven direct `MissingCard`
  failures plus two downstream assertions are recorded.
- Final green on the same bytes: scenario exit 0 (`green-scenario-final.log`), registry exit 0
  (`green-registry-final.log`).
- Focused Clippy with `-D warnings`: exit 0 with non-empty output (`clippy-focused.log`).
- Metadata: one refresh added exactly 10 fingerprint rows and 10 checklist flips
  (`build/verification-logs/card-data-33edb881-a38e-4672-acd1-28e5e029b75a/`), no unrelated drift;
  `update-card-data.ps1 -Mode Check` passed in the batch gate.
- Review maps: all ten `check-card-evidence.ps1 -Preparation` maps passed.
- Review bundles/manifests under `build/campaign/queue-v121/review/`; queue selection, revalidation,
  source/rulings and evidence under `build/campaign/queue-v121/`.

## Blocked

`blocked.tsv` unchanged this run. #515, #518–#525, #529, #530, #532 and #540 remain authoritative
and were not touched. No new engine blocker was identified.

One pre-existing observation, not a blocker for this batch: Juggernaut prints the same
"can't be blocked by Walls" clause as Bog Rats/Rampart Crawler, but its RON does not encode that
restriction. This batch does not modify Juggernaut; the new cards use the positive
`required_subtypes: ["Wall"]` filter and prove both the forbidden and permitted block directions.

## State to resume from

- Queue-v121 is exhausted. The next session expands queue-v122 from the current head.
- Productive untried shapes observed but not selected: self cost-reduction spells (5),
  additional-cost sacrifice spells (5), upkeep drawback creatures (3), surveil permanents (3),
  countermagic variants (3), and the still-broad `flying`/`enchant creature` remainders.
- The batch gate remains `build/campaign/run-final-gate.sh`; one consolidated gate is valid for a
  batch with no new typed contract or shared-test change.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The gate ran with 15 GiB free at start and no disk recovery was needed.
- The final reviewed bundle is a snapshot for inspection; the product commit is the authoritative
  delivered content and the batch gate ran on those bytes.
