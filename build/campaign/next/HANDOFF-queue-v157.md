# Handoff after queue-v157 (three families, eleven cards)

## Result

Three ready families, eleven cards, delivered on `card-campaign`:

- `q157-01-flashback-compositions` — Devil's Play, Moan of the Unhallowed, Self-Reflection (3).
- `q157-02-creature-damage-spells` — Ambuscade, Blastfire Bolt, First Volley, Ground Assault,
  Stonefury (5).
- `q157-03-tap-creature-self-pump` — Bramblesnap, Llanowar Behemoth, Topan Ascetic (3).

Product commit: `2c2e9d09095919ba757de1aa3b36a1a7665b6e77`.
`origin/card-campaign` matched that SHA after the push.

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
`flashback_cost` with the shared exile replacement, the damage/attachment/controller-recipient
spell shapes, and the crew-style `TapPermanents` selection cost with a self-pump effect.

## Batch gate

`verify-2048026d-a121-45ba-8e96-d3660eba95a6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family batch:

**13,724 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target Clippy
and the full Rust suite. The count is exactly the prior 13,701 baseline plus the twenty-three new
q157 tests.

## Review

Round 1 used three independent read-only reviewers, one per family, dispatched together against the
frozen bundles. All three returned CHANGES REQUIRED with real evidence-coverage gaps:

- Flashback: no independent token-status assertion for the copies.
- Damage: red evidence predated formatting; Blastfire's bare/stale-target rulings, Ambuscade's
  own-creature-leaves branch, and the land-count-at-resolution/land-only filter were not exercised.
- Tap-pump: the registry test discarded the `ExactCount(1)` constraint; the no-untapped-creature
  path was untested; the bundle lacked focused-green logs.

All findings were fixed, re-tested and frozen again. Round 2 was a delta review of the fixes:
**APPROVED** for all three families, no blocking defects. Accepted non-blocking nits and fixes:
added independent `is_token()` assertions for flashback copies, regenerated red/green evidence on
the final test bytes, corrected family links and difference rows, and replaced generic map-fixture
text with behavior descriptions. These were evidence/wording corrections only; no card definition
or test expectation changed after the delta approval.

Final post-nit bundles:

- `review-bundle-q157-01-flashback-compositions-final` — SHA-256
  `098736d197d1eac117001ffe5cb28e7f3c166fe3878149a1f2ad9b27b09b75c8`.
- `review-bundle-q157-02-creature-damage-spells-final` — SHA-256
  `9e1596e612c99ea288bcc49f270da5686587b38c267dd520ab685b1229960b5a`.
- `review-bundle-q157-03-tap-creature-self-pump-final` — SHA-256
  `73830c587ea876dd2eddf2a58e6251b6a9df220ce83b1e3f89b53e74efb7e593`.

## Evidence

- Red on the final test bytes with all eleven definitions absent:
  `build/campaign/queue-v157/evidence/q157-red-scenario.log` (0/18 passed; missing-definition
  symptoms) and `q157-red-registry.log` (4/5 failed; the fingerprint test passed because its rows
  are source metadata).
- Focused green on the same bytes: scenario **18/18**, registry **5/5**
  (`q157-green-scenario.log`, `q157-green-registry.log`).
- Preparation batch `prepare-card-batch-d0049aef-d5d7-4c5d-8cf5-6ebe307afc38` PASS: formatting,
  canonical IDs, conformance, 23 exact tests, authoring lint, 11 direct-RON maps and checklist
  validation.
- Metadata Refresh `card-data-c33972ee-041b-4203-93d0-32eee6e73f9f` first added exactly eleven
  fingerprint rows and eleven checklist flips (6,728 → 6,739); the final preparation refresh
  `card-data-acaa1e19-b67d-49ae-a1cb-8713bad09ba6` was idempotent. No unrelated drift.
- `git diff --check` PASS.

## Semantic notes

- Devil's Play announces X once and uses it for both the printed and flashback damage; the spell's
  mana value stays the printed cost's value on both casts. Moan and Self-Reflection always exile
  after a flashback cast.
- Ambuscade keeps the +1/+0 when the opposing target leaves but has no effect when your creature
  leaves. Ground Assault and Stonefury count only your lands as they resolve.
- Blastfire Bolt can target a bare creature and destroys no Equipment when its sole target is stale.
- The tap-pump ability taps exactly one untapped creature you control, regardless of power; the
  source can pay by tapping itself because the cost has no tap symbol. Summoning sickness does not
  block a creature from paying that cost.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed.

## Blocked

The eight-card `protection from <subtype/color-count>` remnant is now recorded in `blocked.tsv`
under issue #558 (`ProtectionQuality` has no subtype or color-count variant; Knights of Thorn also
needs `Keyword::Banding`). No other new blocker.

## State to resume from

Queue-v157 is delivered (three families, eleven cards; the session's three-family cap is reached).
The remaining strict-ready normal-layout pool is about 54 cards, mostly singleton and pair remnants
(Crucible of Worlds/Ramunap Excavator, Ground Assault was delivered, Revelation/Wandering Eye,
Inkfathom Divers/Sage of Epityr, the protection group now blocked, storage lands, etc.) plus the
alternate-layout remnants. The next session should expand the queue from a shared typed axis or a
cycle-completion decision rather than force another identical-clause cohort. The
`build/campaign/queue-v157/` selection, sources, review bundles and evidence are retained for audit.
