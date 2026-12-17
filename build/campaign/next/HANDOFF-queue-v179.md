# Handoff after queue-v179 (three families, 14 cards)

## Result

Three ready families, 14 cards, delivered on `card-campaign`:

- `q179-01-dies-mill` — Koma's Faithful; Returned Reveler; Forsaken Drifters; Burrowing
  Razormaw; Mindeye Drake; Rotcrown Ghoul (6).
- `q179-02-etb-token-creatures` — Elturgard Ranger; Ferocious Pup; Valorous Steed; Gallant
  Cavalry (4).
- `q179-03-named-self-search` — Squadron Hawk; Nesting Wurm; Skyshroud Sentinel; Howling Wolf
  (4).

Product commit `9d55a9db51214002c89b63b60bce8f7500aa2cd8` (14 card definitions, 14 review maps,
two new test modules and their harness registrations, 14 presentation fingerprint rows and 14
checklist flips) was pushed to `origin/card-campaign`; the remote matched
`9d55a9db51214002c89b63b60bce8f7500aa2cd8` after the push. This delivery-record commit follows
on the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- dies-mill creatures (6): one-line `WhenSelfDies` trigger with one `Mill { count, who }`
  (controller or each player) or `MillTargetPlayer { count: 5, target: (kind: AnyPlayer) }`
  effect; Koma's Faithful carries Lifelink and Mindeye Drake carries Flying;
- ETB-token creatures (4): one-line `WhenSelfEntersBattlefield` trigger with one
  `CreateTokens(token, count: 1)` using existing `wolf_g_2_2` (Elturgard Ranger, Ferocious Pup)
  and `knight_w_2_2_vigilance` (Valorous Steed, Gallant Cavalry) tokens plus printed Reach /
  Vigilance keywords;
- named-self-search creatures (4): one-line `WhenSelfEntersBattlefield` trigger with one
  optional flat `SearchLibrary(filter: Some((exact_name: Some(<printed name>))), optional: true,
  count: 3, reveal: true)` effect plus printed Flying / Trample keywords.

## Queue expansion and revalidation

`build/campaign/queue-v179/` revalidates 14 selected remaining pinned Commander-legal
normal-layout cards (`revalidation.tsv` all `PASS`; exact source/rulings snapshots under
`queue-v179/families/<family>/`, all 14 cards have zero pinned rulings). Pinned inputs unchanged:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. No previously blocked
Oracle ID was retried; `blocked.tsv` is unchanged. The fresh read-only scan lives under
`build/campaign/next/queue-v179-prep/` (30 strict-ready rows, 14,624 near-miss shapes, 7
layout-ready rows). Before the next selection, refresh a read-only scan against the live
registry, `CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`, then expand
under a fresh `build/campaign/queue-v180/` directory.

## Batch gate

`verify-58d6f524-7877-4221-a5c8-7bb08a6dbb10` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q179-01-dies-mill`..`q179-03-named-self-search` (14 cards): Git diff check, CardData
Check and dependency boundary, every package format check, all-target Clippy and the full Rust
suite. **14,228 passed / 0 failed / 1 ignored across 21 suites** (the 14,203 q178 baseline plus
25 new q179 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v179/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-58d6f524-7877-4221-a5c8-7bb08a6dbb10/summary.json`.

## Review

Round 1 dispatched one independent read-only reviewer per frozen family bundle in a single
dispatch:

- `round1-review-bundle-q179-01-dies-mill` — SHA-256
  `bfdc43f9ae12bf3f54baed057f4a04f650c5552de2efdafc85ca198a14f42739` — **changes required
  (missing evidence only)**, no blocking definition/map/identity defect. Fixed: added
  `q179_dies_mill_targeted_cards_reject_illegal_targets` proving Mindeye Drake and Rotcrown
  Ghoul reject a non-player creature object and an out-of-game player atomically before a legal
  target; added opponent-hand preservation to the cast test; added graveyard-list membership,
  empty stack/triggers, both-life-total and out-of-scope zone assertions to the exact-mill and
  short-library tests; corrected the Forsaken Drifters copy-from comment. Round 2 delta bundle
  `round2-delta-review-bundle-q179-01-dies-mill`, SHA-256
  `f3ac18bbe027efadfab87873c9464653ae5018f1d112a84c4997144e4f6ef325` — **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking nits fixed:
  aligned the Forsaken Drifters copy-from table row to Laboratory Brute and refreshed
  `preflight.md` counts to 20/20 scenario and 25 focused tests. No third round opened.
- `round1-review-bundle-q179-02-etb-token-creatures` — SHA-256
  `d81bd9924338c7b4bf45c4c4d620c260d248aa48fef940b45398294052e2aa67` — **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking nit: canary
  `semantic_fixtures[*].covers` strings repeat family-test boilerplate while the referenced
  family tests actually assert those behaviors; actual coverage is complete, so no delta review
  or map change was needed.
- `round1-review-bundle-q179-03-named-self-search` — SHA-256
  `d43559da7b206cd78fbce5c0dea01f2b26238f217a6e03af79bee94542244620` — **approved for reviewed
  semantics**, no blocking defects, missing evidence or nits. No delta review needed.

Manual/GUI acceptance is **N/A** for all three families (no interactive, networking, privacy or
physical-identity surface changed beyond existing shared target/payment/search prompts and zone
events).

## Evidence

- Canary red (`queue-v179/evidence/q179-red-canaries.log`, exit 101): all six final
  simplest/hardest canaries failed with `MissingCard` before final definitions existed
  (0 passed / 6 failed).
- Simplest green (`q179-green-simplest-1.log`..`-3.log`, exit 0): 3/3 individual runs; hardest
  green (`q179-green-hardest-1.log`..`-3.log`, exit 0): 3/3 individual runs; all six canaries
  green (`q179-green-canaries.log`, exit 0): 6/6.
- Focused scenario green (`scenario-tests.log`, exit 0): **20/20** actual-card scenarios;
  focused registry green (`registry-tests.log`, exit 0): **5/5** identity/shape/fingerprint
  tests.
- Preparation (`evidence-preparation.log`, exit 0): workspace formatting checks, canonical card
  IDs, card conformance baseline, all 25 exact focused tests, authoring lint with `-D warnings`,
  14 direct-RON review maps with executable test references, and idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 14 fingerprint rows and 14 checklist flips;
  no unrelated fingerprint, fragment, exception or checklist drift. `git diff --check` PASS;
  combined final CardData Check validated the complete corpus.

## Semantic notes

- Dies-mill creatures: all six cast at exact printed costs and printed bodies/keywords, reject
  underfunded casts atomically, do not trigger on exile, mill exactly their printed counts to
  the correct players (controller, each player, or targeted player with legal-target validation
  and both self/opponent target choices), mill as much as possible from a short library,
  preserve bystander zones/life totals and empty stack/triggers, and Koma's Faithful's lifelink
  gains life for actual combat damage.
- ETB-token creatures: all four cast at exact printed costs and printed bodies/keywords and
  create exactly one printed token with its exact name/types/colors/P-T/keywords under the
  controller, untapped, with no opponent token and unchanged hand/library/opponent/life totals;
  underfunded casts are rejected without creating a token.
- Named-self-search creatures: all four cast at exact printed costs and printed bodies/keywords,
  offer the optional search, filter candidates to only the controller's own exact-name copies
  (excluding other names and the opponent's copy), accept choosing 0, 1, 2 or 3 copies, reveal
  and move chosen cards to hand, shuffle exactly once, allow decline without shuffle/reveal and
  fail-to-find with one shuffle, reject non-candidate submissions atomically, and preserve
  opponent/bystander zones.
