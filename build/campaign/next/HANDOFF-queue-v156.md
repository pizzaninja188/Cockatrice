# Handoff after queue-v156 (three families, fourteen cards)

## Result

Three ready families, fourteen cards, delivered on `card-campaign`:

- `q156-01-equipment-entry-attach` — Scavenged Blade, Pirate's Cutlass, Rosethorn Halberd, Maul of
  the Skyclaves, Shining Armor (5).
- `q156-02-upkeep-self-loss` — Juzám Djinn, Moroii, Benthic Djinn, Rumbling Slum (4).
- `q156-03-tap-or-untap` — Twiddle, Jolt, Elder Druid, Trickster Mage, Mind Over Matter (5).

Product commit: `573c7c09945dd5aa5447b4f62443523b2fda0e53`.
`origin/card-campaign` matched that SHA after the push.

No engine, protobuf, relay or client file changed. The batch added one `TapOrUntap` composition in
the activated-ability context, which was already supported by the shared dispatch and branch
parking; no new typed contract was introduced.

## Batch gate

`verify-d10ce712-4cc9-4c2c-ab83-2d93e12ebc35` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family batch:

**13,701 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target Clippy
and the full Rust suite. The count is exactly the prior 13,681 baseline plus the twenty new q156
tests.

## Review

Round 1 used three independent read-only reviewers, one per family, dispatched together against the
frozen bundles:

- `review-bundle-q156-01-equipment-entry-attach` (reviewed SHA-256
  `45a61c61201779d2f0c2e9c509f98db7b42893d4b586439d7da8bf21876a7aca`) — APPROVED.
- `review-bundle-q156-02-upkeep-self-loss` (reviewed SHA-256
  `c19fe269de90bf1d41a77417653a16c199d2d3d84ebfb6f1c7b4d84a19474dd6`) — APPROVED.
- `review-bundle-q156-03-tap-or-untap` (reviewed SHA-256
  `2fe589f95cadf9e9acb1bdb8a358e314e0a3a05bc4304ce8c77885dfb6bd5a13`) — APPROVED.

Accepted evidence-only nits and fixes: tightened subtype-empty assertions and move-on-equip
assertions; added Juzám Djinn to the shared upkeep test and a whole-opponent-upkeep no-trigger
assertion to the Moroii canary; corrected activation-cost citations to CR 601.2h/602.2b; added the
nested target-kind/type references and the decline/stale/activated-cost fixtures to the maps; and
removed a duplicate Twiddle injection in the illegal-target test. No card definition changed after
review, so no delta review was requested.

Final post-nit bundles:

- `review-bundle-q156-01-equipment-entry-attach-final` — SHA-256
  `1698b37bb2f86d8a659e309664d958caebe4affe3cae1f6d14301da8873abf17`.
- `review-bundle-q156-02-upkeep-self-loss-final` — SHA-256
  `3836dd5ece6756335bd629e030965d9cffe42487178adfe3d88f63b99a36d6c0`.
- `review-bundle-q156-03-tap-or-untap-final` — SHA-256
  `6ad77f2f3b9a84340390481c9cdeb8861c862408ffb8ab316b762df579d97436`.

## Evidence

- Red on the final fifteen scenario tests and the registry identity test with all fourteen
  definitions absent: `build/campaign/queue-v156/evidence/q156-red-scenario.log` (0/15 passed,
  `MissingCard` for every case) and `q156-red-registry.log` (identity test failed).
- Focused green: scenario **15/15**, registry **5/5**.
- Preparation batches `prepare-card-batch-e38ebd6d-287e-4309-bdb5-d9f5e269ba46` and the final
  `prepare-card-batch-d5d6482f-faec-4891-b69c-342a8c9995ad` PASS: formatting, canonical IDs,
  conformance, 20 exact tests, authoring lint, all 4,345 preparation maps and checklist validation.
- Metadata Refresh `card-data-1bc9efd5-c4b3-4338-9804-e46a00da972b` first added exactly fourteen
  fingerprint rows and fourteen checklist flips (6,714 → 6,728); the final refresh
  `card-data-d98af18a-f3d8-4c15-8100-5c1bd497ecca` was idempotent. No unrelated drift.
- `git diff --check` PASS.

## Semantic notes

- Equipment entry attach is not the equip ability: the entry trigger attaches without paying the
  equip cost, and a stale target leaves the Equipment unattached. Pirate's Cutlass and Shining Armor
  enforce their printed subtype filters; Shining Armor is castable at flash timing.
- Juzám Djinn and Rumbling Slum deal damage; Moroii and Benthic Djinn cause life loss. The
  prevention-shield canary locks that distinction. Rumbling Slum's each-player damage is checked in
  a three-player game.
- `TapOrUntap` parks tap/untap/decline on resolution, not at cast or activation. Jolt's draw is a
  delayed trigger at the next turn's upkeep. Trickster Mage's discard is cost index 2; Mind Over
  Matter's only cost is the discard.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed.

## Blocked

No new blocker. `blocked.tsv` is unchanged.

## State to resume from

Queue-v156 is delivered (three families, fourteen cards; the session's three-family cap is
reached). The remaining v154 ready pool is 63 normal-layout cards in singleton/pair remnants plus
the five alternate-layout cards (the Young Blue Dragon pair and three #557-blocked Preparation
cards). The next session should expand the queue from a shared typed axis or a cycle-completion
decision rather than force another identical-clause cohort. The `build/campaign/queue-v156/`
selection, sources, review bundles and evidence are retained for audit.
