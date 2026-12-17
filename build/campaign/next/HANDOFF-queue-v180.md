# Handoff after queue-v180 (three families, 15 cards)

## Result

Three ready families, 15 cards, delivered on `card-campaign`:

- `q180-01-etb-gain-life-per-controlled` (5) — Speakeasy Server; Goldnight Redeemer;
  Filigree Angel; Aven Gagglemaster; Archway Angel.
- `q180-02-etb-graveyard-return` (6) — Eternal Witness; Sanctum Gargoyle; Treasure Hunter;
  Cartographer; Stoic Builder; Mnemonic Wall.
- `q180-03-etb-untap` (4) — Sparring Mummy; Hyrax Tower Scout; Breaching Hippocamp;
  Corridor Monitor.

Product commit `5f2695dab889535ead919991072fbbe6001b1dc7` (15 card definitions, 15 review maps,
two new test modules and their existing harness registrations, 15 presentation fingerprint rows
and 15 checklist flips) was pushed to `origin/card-campaign`; the remote matched that SHA after
the push. This delivery-record commit follows on the same branch. The session's three-family
budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing
typed support:
- gain-life-per-controlled creatures (5): one `WhenSelfEntersBattlefield` trigger with one
  counted `GainLife` effect (`Count(BattlefieldCreatures(...))` with `exclude_source` for
  other-creature counts, and `Count(Affine(...))` with coefficient 2/3 over
  `BattlefieldCreatures` / `BattlefieldPermanents` for printed per-permanent rates) plus Flying;
- graveyard-return creatures (6): one optional (`may: true`) `WhenSelfEntersBattlefield`
  trigger with one targeted `MoveGraveyardCards(filter, destination: Hand)` restricted to the
  controller's own graveyard, with any-card, artifact, land, or instant-or-sorcery filters and
  printed Flying/Defender keywords;
- untap creatures (4): one `WhenSelfEntersBattlefield` trigger with one targeted
  `Untap(subject: Chosen(ObjectFilter))` using any-creature, another-controlled-creature, or
  artifact-or-creature-you-control scopes, plus printed Flash on Breaching Hippocamp.

## Queue expansion and revalidation

The queue-v179 families were already delivered at the starting head. A fresh read-only scan
lives under `build/campaign/next/queue-v180-prep/` (30 strict-ready rows, 14,618 near-miss
shapes, 7 layout-ready rows). `build/campaign/queue-v180/` revalidates 15 selected remaining
pinned Commander-legal normal-layout cards (`revalidation.tsv` all 15 `PASS`; exact source JSON
and pinned-ruling snapshots under `queue-v180/families/<family>/`; rulings exist for Goldnight
Redeemer, Filigree Angel, Aven Gagglemaster, Eternal Witness, Sanctum Gargoyle and Hyrax Tower
Scout, and all are dispositioned in the family records and exercised or recorded as
comment-only evidence). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. No previously blocked
Oracle ID was retried; `blocked.tsv` is unchanged and no new blocker was found.

## Batch gate

`verify-4a406355-4f42-4edd-89a4-a71b01ca88c2` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q180-01-etb-gain-life-per-controlled`..`q180-03-etb-untap` (15 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,253 passed / 0 failed / 1 ignored across 21 suites** (the 14,228 q179
baseline plus 25 new q180 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v180/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-4a406355-4f42-4edd-89a4-a71b01ca88c2/summary.json`.

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a
single message:

- `q180-01-etb-gain-life-per-controlled` — `round1-review-bundle-q180-01-etb-gain-life-per-controlled`,
  SHA-256 `e27897b8018a9f1671a01d9ac456f61df9f4920da64aaabd8892cf202c3ec061`: **approved for
  reviewed semantics**, no blocking defects, missing evidence or optional improvements. An
  accepted evidence-only bookkeeping update after review refreshed the family-record batch test
  counts to the final 20 scenario / 25 exact focused totals; no family-1 definition, map or
  test semantics changed, so no delta review was needed.
- `q180-02-etb-graveyard-return` — `round1-review-bundle-q180-02-etb-graveyard-return`,
  SHA-256 `205e17b0d495fea53b5323957f2a6b3a017b336539ed5423728590c82e79a5e4`: **changes
  required** (Eternal Witness 2021-03-19 ruling wrongly dispositioned N/A; inaccurate
  per-fixture map covers/missing fixtures; no underfunded-cast rejection test for the six
  cards; unrestricted Eternal Witness filter exercised only with an instant; Mnemonic Wall
  instant-or-sorcery filter exercised only with a sorcery). Fixed with the Zombify reanimation
  scenario, multi-card-type Eternal Witness scenario, Mnemonic Wall instant-and-sorcery
  scenario, six-card underfunded-cast scenario, corrected map covers and fixtures. Round 2
  delta bundle `round2-delta-review-bundle-q180-02-etb-graveyard-return`, SHA-256
  `8f55bd91739b7827167f1499ea4133480ae3b92076560a12aae505d9d0e61f93`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted nits: refreshed the
  Eternal Witness RON comment to reference the Zombify scenario (comment-only, no semantic
  change), updated review bookkeeping, and accepted map-cover shorthand; no delta re-review
  was requested for evidence/wording/comment-only corrections.
- `q180-03-etb-untap` — `round1-review-bundle-q180-03-etb-untap`, SHA-256
  `50f4328b457cea42d9d6ddda2df65ff9cdf6290490f4a2516199b53d3e6a39d2`: **changes required**
  (definitions/identities/shapes/fingerprints/mappings approved; stale-target scenario covered
  only Sparring Mummy and lacked tapped-bystander preservation, and zone/hand/library claims
  were unasserted). Fixed and refrozen. Round 2 delta bundle
  `round2-delta-review-bundle-q180-03-etb-untap`, SHA-256
  `e84b1fe8e315fafb92f18aaf12809ef363ee1214c6a7fc1bcb46723f1a8831f7`: round-1 findings 1 and 3
  resolved, but round-2 delta found missing life-total assertions in the legal-target scenario
  and unsupported map claims. Fixed by asserting both players' life totals in all five
  legal-target blocks and strengthening the Corridor Monitor canary's non-target tapped
  assertions. Round 3 delta bundle `round3-delta-review-bundle-q180-03-etb-untap`, SHA-256
  `c9e193b89b29da63af1c26d7ba31039e377b2e4749aaa5df54a2058400636727`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. The third round is justified
  under the campaign cap because the round-2 delta defect changed required test expectations
  (missing life-total assertions), and the delta was limited to those assertions plus the
  comment-only Eternal Witness bookkeeping nit and refreshed evidence.

Note: standalone `evidence/metadata-refresh.log` records the initial 23:20 Refresh; the later
`evidence/evidence-preparation.log` records fresh Refresh and Validate steps (exit 0,
idempotent). This timestamp clarity nit is non-blocking.

Manual/GUI acceptance is **N/A** for all three families (no new interactive, networking,
privacy or physical-identity surface beyond existing shared target/life/tap/graveyard prompts
and zone state changes).

## Evidence

- Canary red (`queue-v180/evidence/q180-red-canaries.log`, exit 101): all six final
  simplest/hardest canaries failed with `MissingCard` before final definitions existed
  (0 passed / 6 failed).
- Simplest green (`q180-green-simplest-1.log`..`-3.log`, exit 0): 3/3 individual runs; hardest
  green (`q180-green-hardest-1.log`..`-3.log`, exit 0): 3/3 individual runs; all six canaries
  green (`q180-green-canaries.log`, exit 0): 6/6.
- Focused final scenario green (`scenario-tests.log`, exit 0): **20/20** actual-card scenarios
  (16 initial + 4 round-2 additions covering Eternal Witness Zombify/multi-type, Mnemonic Wall
  instant+sorcery, and q180-02 underfunded casts).
- Focused registry green (`registry-tests.log`, exit 0; also rerun by preparation):
  **5/5** identity/shape/fingerprint tests.
- Final preparation (`evidence-preparation.log`, exit 0): workspace formatting checks, canonical
  card IDs, card conformance baseline, all 25 exact focused tests, authoring lint with
  `-D warnings`, 15 direct-RON review maps with executable test references, and idempotent
  metadata Refresh + checklist validation.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 15 fingerprint rows, 15 checklist flips and
  the generated implemented-count update; no unrelated fingerprint, fragment, exception or
  checklist drift. `git diff --check` PASS; combined final CardData Check validated the complete
  corpus in the batch gate.

## Semantic notes

- Gain-life-per-controlled creatures: all five cast at exact printed costs/printed bodies with
  Flying, count only controlled matching permanents (opponent decoys excluded), apply printed
  coefficients (1/2/3), include or exclude the source exactly as printed, read counts at
  resolution (tested by removing another creature or the source with Murder while the trigger
  is on the stack), and reject underfunded casts atomically without life change.
- Graveyard-return creatures: all six cast at exact printed costs/printed bodies/keywords,
  offer an optional own-graveyard target of the printed card type (any card, artifact, land or
  instant/sorcery), reject opponent graveyards and wrong-type own cards while pending, accept
  the optional return or decline it, return only the chosen card, preserve all bystander zones
  and hand sizes, fizzle on a target exiled in response, reject underfunded casts, return the
  resolving Zombify that reanimated Eternal Witness, return creature/land/instant for Eternal
  Witness, and return both instant and sorcery for Mnemonic Wall.
- Untap creatures: all four cast at exact printed costs/printed bodies/keywords (Flash on
  Breaching Hippocamp), enforce printed target scope (any creature; another controlled
  creature excluding source; controlled artifact or creature including source), untap only the
  chosen target (including no-op for legal untapped/self targets), reject printed-illegal
  targets while pending, fizzle on a target destroyed in response while preserving a tapped
  bystander, reject underfunded casts, and preserve all injected permanents, hand/library
  counts and both life totals.
