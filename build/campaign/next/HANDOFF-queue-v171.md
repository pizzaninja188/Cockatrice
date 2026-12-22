# Handoff after queue-v171 (three families, nine cards)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q171-01-delirium-self-modifiers` — Moldgraf Scavenger; Gnarlwood Dryad; Foul Watcher (3).
- `q171-02-powerstone-etb-tokens` — Koilos Roc; Stone Retrieval Unit; Argothian Opportunist (3).
- `q171-03-aura-regenerate-grants` — Regeneration; Gaea's Embrace; Serpent Skin (3).

Product commit `c9e2ea7a944cdc7d5a56862501ce21be0b893026` (card definitions, review maps, tests,
data-only Powerstone token and presentation metadata) was pushed to `origin/card-campaign`;
remote matched `c9e2ea7a944cdc7d5a56862501ce21be0b893026` after the push. This delivery-record
commit follows on the same branch. The session's three-family budget is reached, so this run
stops here.

No production engine, protobuf, relay or client file changed. Only handwritten RON definitions,
nine review maps, two new test modules and their existing harness registrations, one data-only
`data/tokens/powerstone.ron` token definition, one token-template presentation exception row,
blocked-row bookkeeping for the ejected near-miss lead, and presentation metadata/checklist
refresh were added. All mechanics reuse existing typed contracts:
- delirium self-modifiers: `ConditionalSelfModifier(condition: Quantity(count: GraveyardCards(
  owners: Controller, aggregate: DistinctCardTypes), min: Some(4)))` on Moldgraf Scavenger
  (+3/+0), Gnarlwood Dryad (+2/+2 with Deathtouch) and Foul Watcher (+1/+0 with Flying and entry
  surveil 1);
- powerstone ETB tokens: `WhenSelfEntersBattlefield` → `CreateTokens(token: "powerstone", count:
  1, tapped: true)` on Koilos Roc (Flash/Flying), Stone Retrieval Unit (artifact creature 2/3)
  and Argothian Opportunist (3/2); the data-only `Artifact — Powerstone` token reuses
  `ProduceMana` with the artifact-spell-or-nonspell-cost `ManaSpendingRestriction` matching
  Hydraulic Helper;
- aura regenerate grants: `AuraAttach()` plus top-level `{G}` `Regenerate(subject:
  AttachedObject)` on Regeneration, Gaea's Embrace (+3/+3 and Trample) and Serpent Skin (Flash,
  +1/+1).

## Queue expansion and revalidation

`build/campaign/queue-v171/` revalidates the remaining pinned Commander-legal normal-layout pool
after the v170 delivery. `revalidation.tsv` records nine cards, all `PASS`; source and pinned-
ruling snapshots live under `queue-v171/families/<family>/`. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

The near-miss lead `this creature has first strike as long as it's attacking` (Kor Scythemaster,
Voldaren Stinger, Thorned Moloch) was ejected during revalidation because a source-only live
combat-role static condition is not evaluated by the continuous layer pipeline. Capability issue
#561 records the exact Oracle IDs, missing contract and acceptance; all three rows were appended
to `blocked.tsv`. No existing blocked row was retried or changed and no engine changes were
attempted.

## Batch gate

`verify-14d5b63e-fa40-480f-86eb-f4de27706eb7` PASS exit 0 via `build/campaign/run-final-gate.sh`
on the reviewed committed tree, one combined full gate covering
`q171-01-delirium-self-modifiers`..`q171-03-aura-regenerate-grants` (9 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,020 passed / 0 failed / 1 ignored across 21 suites** (the 14,002 baseline plus 18 new q171
tests: 13 scenario, 5 registry). Logs: `build/campaign/queue-v171/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-14d5b63e-fa40-480f-86eb-f4de27706eb7/summary.json`.

## Review

Round 1 used independent read-only reviewers against three frozen bundles:

- `round1-review-bundle-q171-01-delirium-self-modifiers` — SHA-256
  `ab266d8c84f5ce9f9752accab401e600883b93c9d309662d04d8f8637a92f1e7` — **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
  reviewer independently recomputed fingerprints from the pinned source and verified manifest
  hashes and supplied execution evidence.
- `round1-review-bundle-q171-02-powerstone-etb-tokens` — SHA-256
  `e3e6ab8300cbc80610f823d7bc238894ea640beaef9411460f6f9ce425aa3a47` — **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
  reviewer verified token identity/subtype, restricted-mana spell/ability/rejection behavior,
  `CreateTokens(tapped: true)` vs token definition, presentation exception and metadata refresh.
- `round1-review-bundle-q171-03-aura-regenerate-grants` — SHA-256
  `ad7070d8e2b1eefe1d2d4cab422553f2ee399fe8ab5f7fa39fdaead85cf82f95` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nit
  (deferred wording-only): `review-maps/serpent_skin.json` line 68 `covers` wording is garbled and
  appears to describe Serpent Skin being rejected for Regeneration; the referenced test, spans
  and typed paths are correct. The frozen reviewed product bytes were preserved.

No semantic rework and no delta round was required. All three frozen bundles remain the reviewed
product bytes in commit `c9e2ea7a944cdc7d5a56862501ce21be0b893026`.

## Evidence

- Canary red (`../queue-v171/evidence/q171-red-canaries.log`, exit 101): all six simplest/hardest
  canaries failed with the intended `MissingCard` before any q171 definition existed. Focused
  simplest green (`q171-green-simplest-canaries.log`, exit 0): **3/3**; focused hardest green
  (`q171-green-hardest-canaries.log`, exit 0): **3/3**.
- Final test-byte focused red (`q171-red-final-scenario.log`, exit 101): all nine q171 card
  definitions temporarily absent and restored byte-identically (SHA-256 checked); **0 passed / 13
  failed**, every failure `MissingCard`. Final green after restoration: scenario **13/13**
  (`q171-green-scenario.log`, exit 0) and registry **5/5** (`q171-green-registry.log`, exit 0).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 18 exact focused tests, authoring lint with
  `-D warnings`, 9 direct-RON review maps with executable test references, and idempotent
  metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0; idempotent repeat inside
  `evidence-preparation.log`): 9 fingerprint rows, 9 checklist flips and one token-template
  presentation exception row; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 9 maps (`map-evidence-subset.log`).

## Semantic notes

- Delirium self-modifiers: all three cast at exact printed costs (`{1}{G}`, `{G}`, `{1}{U}`),
  keep printed bodies/keywords, and receive exactly the printed P/T bonus iff there are four or
  more distinct card types in their controller's graveyard. Four creatures count as one type;
  opponents' graveyards do not count; the condition reevaluates after entry. Foul Watcher's entry
  surveil 1 is private (`LibraryLook`, min 0/max 1, top card only), turns on delirium when the
  looked card is put into the graveyard as the fourth type, and leaves the card on top without
  the bonus when kept.
- Powerstone ETB tokens: all three create exactly one tapped Powerstone for their controller and
  none for opponents; underfunded casts reject atomically with no token. The token is Artifact —
  Powerstone, colorless, no P/T, and has `{T}: Add {C}` restricted to artifact spells and all
  nonspell costs. Actual-card tests prove restricted {C} casts an artifact spell and pays a
  nonartifact creature's activated ability while rejecting a nonartifact spell atomically.
  Entering tapped is on `CreateTokens`, not the token definition; copy-token branch is N/A.
- Aura regenerate grants: all three attach only to creatures (land target rejected atomically,
  stale creature target fizzles), apply printed P/T/Trample/Flash, and activate `{G}: Regenerate
  enchanted creature` without sacrificing the Aura. Unpaid activation is rejected; resolved
  activation creates one shield, first Murder is replaced (tapped, shield consumed), second
  Murder destroys the creature/Aura, and unused shields expire at cleanup. Serpent Skin's Flash
  casts during the opponent's turn while non-Flash Regeneration is rejected there.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information client
  or physical-identity surface changed beyond existing shared surveil/token/Aura prompts.

## State to resume from

Queue-v171 is delivered (three families/nine cards; three-family cap reached). Worktree is on
`card-campaign` at this delivery record. Read-only next-queue preparation from the current
registry is under `build/campaign/next/queue-v172-prep/` (30 strict-ready rows, 16,029 near-miss
cards across 14,671 shapes, 6 layout-ready rows; see `README.md`, `triage-leads.md`,
`preliminary-checks.md`, `leading-candidates.md`, `candidate-packet.md`,
`candidate-revalidation.tsv`, `candidate-sources/`, `analogue-notes.md` and draft staging under
`staging/`). Re-scan/revalidate against the live registry, `CARDS.md`, `queue-exclusions.txt` and
updated `blocked.tsv` (including the new #561 rows) before selecting; expand under a fresh
`build/campaign/queue-v172/` directory. The `build/campaign/queue-v171/` selection, sources,
review bundles and evidence are retained for audit.
