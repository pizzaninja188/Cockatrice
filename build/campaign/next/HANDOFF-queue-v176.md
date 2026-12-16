# Handoff after queue-v176 (three families, 12 cards)

## Result

Three ready families, 12 cards, delivered on `card-campaign`:

- `q176-01-protection-choice-spells` — Gods Willing; Center Soul; Emerge Unscathed; Shelter (4).
- `q176-02-flashback-simple-spells` — Homestead Courage; Flaring Pain; Dreams of Laguna; Faithful
  Mending (4).
- `q176-03-cycling-two-spells` — Without Weakness; Stinging Shot; Fend Off; Rebuild (4).

Product commit `029be729ebe76893b91fee555c0c814cbc53ee11` (12 card definitions, 12 review maps,
two new test modules and their harness registrations, 12 presentation fingerprint rows and 12
checklist flips) was pushed to `origin/card-campaign`; the remote matched
`029be729ebe76893b91fee555c0c814cbc53ee11` after the push. This delivery-record commit follows on
the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- protection-choice spells (4): face-level
  `GrantProtection(subject: Chosen((kind: Creature, controller: You)), protection: Choose(five
  colors))` on instants with a simple rider — Gods Willing (`Scry 1`), Center Soul and Emerge
  Unscathed (`spell_keywords: [Rebound]`), Shelter (`Draw 1`);
- flashback spells (4): face-level `flashback_cost: Some(...)` alternative graveyard cast plus
  one direct spell effect — Homestead Courage (+1/+1 counter and vigilance on a controlled
  target), Flaring Pain (`DamageCantBePreventedThisTurn`), Dreams of Laguna (private Surveil 1
  then Draw 1), Faithful Mending (Gain 2, Draw 2, private Discard 2);
- cycling-two spells (4): identical printed hand-zone `Cycling {2}` (`source_zone: Hand`, costs
  `Mana("{2}")` + `DiscardSelf`, effect `Draw 1`) plus one direct spell effect — Without Weakness
  (indestructible grant on a controlled target), Stinging Shot (three -1/-1 counters on a target
  with flying), Fend Off (prevent all combat damage dealt by a target creature this turn), and
  Rebuild (untargeted `ReturnAllToOwnersHand` of all artifacts).

## Queue expansion and revalidation

`build/campaign/queue-v176/` revalidates 12 selected remaining pinned Commander-legal
normal-layout cards (`revalidation.tsv` all `PASS`; exact source/rulings snapshots under
`queue-v176/families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. No previously blocked Oracle
ID was retried; no new blocker was found and `blocked.tsv` is unchanged.

Read-only next-queue preparation with the q176 definitions present is under
`build/campaign/next/queue-v177-prep/` (`README.md`, `scan_ready.py`, `scan.log`,
`all-ready.tsv` with 27 strict-ready rows, `near-miss.tsv` with 14,654 shapes / 15,989 cards and
`layout-ready.tsv` with 6 rows). Re-scan/revalidate against the live registry, `CARDS.md`,
`queue-exclusions.txt`, `partial-cards.tsv` and updated `blocked.tsv` before selecting; expand
under a fresh `build/campaign/queue-v177/` directory.

## Batch gate

`verify-5d4c0f3f-be25-416d-b351-80bc9975326a` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q176-01-protection-choice-spells`..`q176-03-cycling-two-spells` (12 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,158 passed / 0 failed / 1 ignored across 21 suites** (the 14,133 q175
baseline plus 25 new q176 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v176/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-5d4c0f3f-be25-416d-b351-80bc9975326a/summary.json`.

## Review

Round 1 dispatched one independent read-only reviewer per frozen family bundle in a single
dispatch; all three returned **changes required (evidence only)** with no semantic or
typed-definition defect:

- `round1-review-bundle-q176-01-protection-choice-spells` — SHA-256
  `663bfcbeeff76c8933c831b791d65b3de943e674b1b4ec6d8c10fd54133a66c2` — required evidence gaps:
  Rebound decline/no-retry covered only Center Soul (not Emerge Unscathed), and cleanup expiry
  of protection was not asserted for Gods Willing and Shelter. Fixed by looping both Rebound
  cards in the decline/no-retry test, ending the turn and asserting protection expiry for all
  four cards across all five colors, checking the kept Scry card stays the library front,
  advancing stale-target Rebound cases to the next own upkeep (no trigger), and aligning the
  Shelter canary with its white choice. Round 2 delta bundle
  `round2-delta-review-bundle-q176-01-protection-choice-spells` — SHA-256
  `1d48b22cde925659641f6db02f41fd908dd8412ac914d95c1c1a41968a74fe12` — **approved for reviewed
  semantics**, no blocking defects or missing evidence.
- `round1-review-bundle-q176-02-flashback-simple-spells` — SHA-256
  `f5e371a5c1914aa5cbfa2a5c3c851d2ffa149c12c6140073b53c3bb3d0678f31` — required evidence gap:
  Homestead Courage's underfunded flashback attempt was rejected for a missing target before
  payment validation. Fixed by supplying its legal controlled-creature target; also corrected a
  comment-only ruling-date attribution in `faithful_mending.ron` to the pinned 2025-06-06
  snapshot. Round 2 delta bundle
  `round2-delta-review-bundle-q176-02-flashback-simple-spells` — SHA-256
  `597fdad00b5abfb0379cb11740c875c36337d87010e0c93370e4bc51d87b1fa8` — **approved for reviewed
  semantics**, no blocking defects or missing evidence.
- `round1-review-bundle-q176-03-cycling-two-spells` — SHA-256
  `2e5da6a46f158de69b9b67c22cb206225fdf36df1d19599f97a43c36fb176aa1` — required evidence gaps:
  Cycling reuse rejection was confounded by zero mana remaining, and Fend Off's cleanup-expiry
  assertion was vacuous because the 2/2 target died before cleanup. Fixed by refunding `{2}`
  before the rejected second cycling activation (pool unchanged, graveyard, empty stack) and
  using a surviving 5/5 Fend Off target to prove noncombat 3 damage, the active prevention while
  it remains on the battlefield, and cleanup expiry. Accepted non-blocking comment/attribution
  corrections (no product semantics): Rebuild's RON comment cites its pinned 2019-06-14 ruling
  rather than the 2008 Cycling ruling, and the selection record's ruling SHA typo was corrected.
  Round 2 delta bundle `round2-delta-review-bundle-q176-03-cycling-two-spells` — SHA-256
  `ac31348c1d4641148bf3571634b25b6e2c2e659b87f619278240603920bf61e4` — **approved for reviewed
  semantics**, no blocking defects or missing evidence.

No third review round was opened. Manual/GUI acceptance is **N/A** for all three families (no
interactive, networking, privacy or physical-identity surface changed beyond existing shared
prompts/events).

## Evidence

- Canary red (`queue-v176/evidence/q176-red-canaries.log`, exit 101): all six simplest/hardest
  canaries failed with `MissingCard` before any q176 definition existed (0 passed / 6 failed).
- Simplest green (`q176-green-simplest-canaries.log`, exit 0): 3/3; hardest green
  (`q176-green-hardest-canaries.log`, exit 0): 3/3.
- Focused scenario green (`scenario-tests.log`, exit 0): **20/20** actual-card scenarios;
  focused registry green (`registry-tests.log`, exit 0): **5/5** identity/shape/fingerprint
  tests.
- Preparation (`evidence-preparation.log`, exit 0): workspace formatting checks, canonical card
  IDs, card conformance baseline, all 25 exact focused tests, authoring lint with `-D warnings`,
  12 direct-RON review maps with executable test references, and idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 12 fingerprint rows and 12 checklist flips;
  no unrelated fingerprint, fragment, exception or checklist drift. `git diff --check` PASS;
  final CardData Check validated the complete corpus.

## Semantic notes

- Protection-choice spells: all four cast at exact printed costs, target only a creature you
  control, offer all five color branches in White/Blue/Black/Red/Green order, and apply the
  chosen protection; chosen red prevents Pyroclasm's red damage and rejects red Lightning Bolt
  targeting while bystanders still take damage, chosen blue rejects blue Unsummon targeting;
  Shelter draws even when choosing white; Gods Willing scries 1 after protection, including after
  choosing white, and a stale target fizzles without Scry/Draw/Rebound; protection expires at
  cleanup. Center Soul/Emerge Unscathed hand casts exile and offer the optional free Rebound
  recast at the next own upkeep; the exact card recasts for protection and goes to the graveyard,
  while declining leaves it exiled with no retry; failed/stale casts never rebound.
- Flashback spells: all four cast for exact normal and flashback costs, reject underfunded casts
  and exile after flashback; Homestead Courage adds one +1/+1 counter and vigilance until cleanup
  on a controlled target while rejecting opponent targets and stale targets without affecting
  bystanders; Flaring Pain overrides a pre-existing prevention shield without consuming it and
  expires at cleanup; Dreams of Laguna surveils exactly one private top card before drawing via
  either branch; Faithful Mending gains 2, draws two, discards two through the private hand
  choice on both casts, and rejects reuse after exile.
- Cycling-two spells: all four hand-zone Cycling {2} abilities pay exactly `{2}` plus
  `DiscardSelf`, draw exactly one card, reject one-mana/underfunded activation and cannot be
  reused after discarding even when funded; Without Weakness grants indestructible until cleanup
  and prevents Murder's destroy effect; Stinging Shot places exactly three -1/-1 counters on a
  flying target (5/5 becomes 2/2), rejects nonflying targets and stale targets; Fend Off prevents
  only the targeted creature's combat damage (the blocker survives while the attacker still
  takes lethal combat damage), does not prevent noncombat Lightning Bolt damage, and expires at
  cleanup; Rebuild returns every battlefield artifact to its owner's hand including a
  foreign-controlled artifact, leaves nonartifact permanents and outside-battlefield artifacts
  untouched, and rejects supplied targets.
