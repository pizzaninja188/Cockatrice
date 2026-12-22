# Handoff after queue-v122 (three families, twelve cards)

## Result

Three ready families, twelve cards, delivered on `card-campaign`:

- `q122-01-additional-cost-sacrifice` — Infernal Plunge, Demon of Catastrophes, Kuldotha Rebirth,
  Incendiary Sabotage, Final Flare
- `q122-02-self-cost-reduction` — Bone Picker, Cryptic Serpent, Wizard's Retort, Fantastic Bounce
- `q122-03-combat-self-pump` — Sustainer of the Realm, Pygmy Troll, Fortress Cyclops

Product commit `aebb51c0a43b25a72dd6264d900411f538331907`; `origin/card-campaign` matched that SHA at
push time (verified with `git ls-remote`). The delivery-record commit follows this handoff.

## Batch gate

`verify-0f665743-e4c5-47e8-9915-2a128072dfbb` PASS exit 0 on the frozen final tree
(`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`). **13,031 tests passed,
0 failed, 1 ignored** across 21 test suites. No engine, protobuf, relay or client file changed. The gate
included CardData, the dependency boundary, every package format check, all-target Clippy and the full
Rust suite.

## Review

Round 1 on bundle `836ec90fccf552033d2cf58de5b4e48a0e754e59a58053afdb5a85202f8cc031` (three
reviewers, one per family): family 3 approved; families 1 and 2 required changes.

- Family 1: the Final Flare map claimed coverage that did not exist; the noncreature-enchantment
  branch and no-sacrifice/artifact rejection paths were unexercised; duplicate-selection rejection and
  EndOfStep mana expiry were unasserted; the stale-target test did not prove no damage; 500.4/120.3a/
  120.1 citations were wrong. All were fixed with dedicated tests and corrected citations.
- Family 2: the blocking semantic finding was real. Wizard's Retort counted `BattlefieldCreatures`, so
  a noncreature Wizard would not reduce the cost although Oracle says "if you control a Wizard"
  (CR 109.2). The definition now uses the shipped permanent-scoped `BattlefieldPermanents` subtype
  count; the shape test pins `AnyPermanent`/`Controller`, and the scenario rejects an opponent's
  Wizard and the unreduced cost. Remaining findings were evidence-only.

Round 2 on bundle `e9cea458cca9092b7afe1ad7f3b65883cbdede9509351a89725d64bdbfe7be8d` approved the
Wizard's Retort semantics and confirmed family 1's new evidence, with only evidence/record
corrections remaining: the Demon second-selection test passed on an illegal target instead of a second
sacrifice, the Final Flare map still carried the round-1 stale fixture, the Wizard's Retort map still
named the old condition symbol, and the Sustainer engine-scope rationale was inaccurate. All were
fixed. Under the two-round policy these evidence-only corrections were accepted without a third round;
no card semantics or test expectation changed after the round-2 approval.

Final bundle for audit: `build/campaign/queue-v122/review/review-bundle-final/manifest.tsv`
(bundle SHA-256 `4e3321118488f127016a0a83a60a7f611048c4de14b93e44229e9375ff353d66`).

## Evidence

- Final red on the reviewed bytes with all twelve queue-v122 RONs absent: scenario **0 passed /
  19 failed** (`build/campaign/queue-v122/evidence/red-scenario-all-ron-absent.log`); registry
  **1 passed / 4 failed** (`red-registry-all-ron-absent.log`). All 19 scenario failures are direct
  `MissingCard` or registration failures.
- Final green on the same bytes: scenario exit 0, **19/19** (`green-scenario-final.log`); registry exit
  0, **5/5** (`green-registry-final.log`).
- Focused Clippy with `-D warnings`: exit 0 (`clippy-focused.log`); full all-target Clippy is in the
  batch gate.
- Metadata: one refresh added exactly 12 fingerprint rows and 12 checklist flips.
  `update-card-data.ps1 -Mode Check` passed; logs under
  `build/verification-logs/card-data-1b47578c-7713-45b8-a024-b51297768719/` (refresh) and
  `build/verification-logs/card-data-67e7e5d9-761d-4bc7-a1c3-3b9a85cd679e/` (full Check).
- Review maps: all twelve `check-card-evidence.ps1 -Preparation` maps passed
  (`build/verification-logs/card-evidence-923aadbd-379b-4721-a2c1-1b4cd2aea22e/`).
- Review bundles/manifests under `build/campaign/queue-v122/review/`; queue selection, revalidation,
  source/rulings and evidence under `build/campaign/queue-v122/`.

## Blocked

`blocked.tsv` unchanged this run. #515, #518–#525, #529, #530, #532 and #540 remain authoritative and
were not touched. No new engine blocker was identified.

## State to resume from

- Queue-v122 is exhausted. The next session expands queue-v123 from the current head.
- Productive untried shapes observed but not selected: modal two-mode instants (3), upkeep surveil
  permanents (2), token doublers (2), hand-reveal permanents (2), "play lands from graveyard" (2),
  "damage equal to lands" (2), and the still-broad `flying` / `enchant creature` remainders.
- Accepted evidence limits: no implemented noncreature Wizard permanent exists, so Wizard's Retort's
  noncreature-Wizard positive is supported by the permanent-scoped typed condition and the shipped
  Visions of Villainy analogue rather than a runtime fixture. Sustainer of the Realm's multi-block
  ruling is N/A because a blocker may block only one attacker (CR 509.1a) and the engine does not model
  effects that add blockers. Beyond-the-first-turn multiplayer player-loss for Bone Picker is PARTIAL
  for the same two-player fixture reason.
- The batch gate remains `build/campaign/run-final-gate.sh`; one consolidated gate is valid for a batch
  with no new typed contract or shared-test change.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The gate ran with 11 GiB free at start; no disk recovery was needed.
- The final reviewed bundle is a snapshot for inspection; the product commit is the authoritative
  delivered content and the batch gate ran on those bytes.
