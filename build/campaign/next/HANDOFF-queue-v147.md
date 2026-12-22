# Handoff after queue-v147 (one family, three cards)

## Result

One ready family, three cards, delivered on `card-campaign`:

- `q147-01-granted-mana-aura` — Karametra's Favor, Multani's Harmony, Utopia Vow (3)

Product commit `bf1ec44efd72ce5d415981034d3d1faa2cfc09ec`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, the family record and
this handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-fde782bb-d99e-4388-b659-0fb670915b7d` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree
(`-Side Rust -CardData -OracleBulk oracle-cards.jsonl.gz
-CardsXml build/campaign/source/cards-validation.xml`). **13,506 tests passed, 0 failed, 1 ignored
across 21 suites.** The gate included CardData, the dependency boundary, every package format
check, all-target Clippy and the full Rust suite.

## Review

Round 1 on frozen bundle `review-bundle-q147-01-granted-mana-aura`
(`8947c325f82a6b32a3d786f459725366e5990ffd8e1699205a51739cbc6c01f0`): **changes required,
test/evidence only**. The summoning-sickness fixture placed the creature under player 1 but
activated as player 0, so the rejection could succeed for control rather than sickness.

Fix: the creature is now under player 0, the sick activation is rejected without tapping, and the
same object/controller then succeeds once the sickness flag is cleared. The map also cites the
entry trigger. Round 2 delta review on final bundle
`review-bundle-q147-01-granted-mana-aura-final`
(`3c651fc148a48c37d5c9b3d806ab845084af4a979cd40c138f4bfda5fcf10e9a`): **APPROVED**, no blocking
defects. Optional polish was deferred.

## Evidence

- Red with the cards absent: `MissingCard("multanis_harmony")` and
  `MissingCard("karametras_favor")`, exit 101
  (`build/campaign/queue-v147/evidence/q147-canary-red.log`).
- Focused green: scenario **5/5**, registry **3/3**
  (`q147-scenario-green.log`, `q147-registry-green.log`).
- Preflight: format check, focused Clippy, direct-RON/map evidence, metadata Check and
  `git diff --check` all exit 0 (`q147-fmt.log`, `q147-clippy.log`, `q147-map-evidence.log`,
  `q147-metadata-check.log`, `q147-diff-check.log`).
- Metadata Refresh added exactly 3 fingerprint rows, 3 quoted-fragment rows and 3 checklist flips.
- Final gate summary: `build/verification-logs/verify-fde782bb-d99e-4388-b659-0fb670915b7d/`.

## Semantic notes worth carrying forward

- `AttachedModifier { activated_abilities: [{ Tap → ProduceMana(five one-mana colors) }] }` is the
  shipped creature-granted mana-ability shape; Gift of Paradise grants the same production on a
  land and Hermetic Study grants a creature ability. The granted ability is a mana ability, does
  not use the stack, and still obeys summoning sickness (CR 302.6).
- Utopia Vow composes the same grant with Pacifism's `cant_attack`/`cant_block` restriction; the
  creature can still tap for mana.
- The `OracleFragment { line, part: Quote(1) }` presentation is backed by the refreshed
  `oracle_fragments.tsv` rows.

## Blocked

No new blocker. Issue #555 (from queue-v146 family 02) remains the only open capability blocker
added by this run.

## State to resume from

- Queue-v147 is exhausted. The next session expands queue-v148 from the delivery-record head.
- Reuse the final-byte scenario/registry/canary logs and gate evidence; only new content or
  environment changes need reruns.
- If issue #555 is fixed, re-check Enigma Drake, Haughty Djinn and Spellheart Chimera before
  re-admitting the blocked q146-02 family.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is the authoritative delivered content; the gate ran before the commit on the
  same bytes.
- Review bundles are inspection snapshots; the final gate ran after the evidence-only fix.
