# Handoff after queue-v177 (three families, 21 cards)

## Result

Three ready families, 21 cards, delivered on `card-campaign`:

- `q177-01-union-destroy-spells` — Bedevil; Fracture; Creeping Mold; Reclaiming Vines;
  Desecration Plague; Lava Flow; Wrecking Ball; Stream of Acid (8).
- `q177-02-filtered-destroy-spells` — Defenestrate; Crush; Saltblast; Reach of Shadows;
  Ultimate Price; Bramblecrush; Fragmentize; Natural State (8).
- `q177-03-filtered-exile-spells` — Pillar of Light; Vanishing Verse; Shoot Down;
  Celestial Purge; Isolate (5).

Product commit `ac5818388690737a27b13727306170f02fb8798d` (21 card definitions, 21 review maps,
two new test modules and their harness registrations, 21 presentation fingerprint rows and 21
checklist flips) was pushed to `origin/card-campaign`; the remote matched
`ac5818388690737a27b13727306170f02fb8798d` after the push. This delivery-record commit follows on
the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- union destroy spells (8): one-line `Destroy(subject: Chosen(any_of(...)))` over printed
  artifact/creature/planeswalker/enchantment/land unions, with Stream of Acid's second branch
  using `Creature + not_color: Some(Black)`;
- filtered destroy spells (8): one-line `Destroy(subject: Chosen(ObjectFilter))` with `Flying`
  excluded (Defenestrate), noncreature artifact (Crush), nonwhite permanent (Saltblast),
  `min_colors: 1` (Reach of Shadows), `min_colors: 1, max_colors: 1` (Ultimate Price),
  `excluded_permanent_types: [Creature]` (Bramblecrush), and artifact-or-enchantment
  `max_mana_value` 4/3 (Fragmentize/Natural State);
- filtered exile spells (5): one-line `Exile(subject: Chosen(ObjectFilter))` with toughness >=4
  (Pillar of Light), monocolored any permanent (Vanishing Verse), artifact/enchantment/flying
  creature union (Shoot Down), black/red any permanent union (Celestial Purge), and exact mana
  value 1 (Isolate).

## Queue expansion and revalidation

`build/campaign/queue-v177/` revalidates 21 selected remaining pinned Commander-legal
normal-layout cards (`revalidation.tsv` all `PASS`; exact source/rulings snapshots under
`queue-v177/families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Clear a Path and Radiant
Purge were also initially considered but dropped before admission because the shared generic
conformance fixture has no legal defender creature or multicolor permanent for them; no engine
blocker applies and neither was recorded in `blocked.tsv`. No previously blocked Oracle ID was
retried; `blocked.tsv` is unchanged.

Read-only next-queue preparation with the q177 definitions present is under
`build/campaign/next/queue-v178-prep/` (`README.md`, `scan_ready.py`, `scan.log`,
`all-ready.tsv` with 27 strict-ready rows, `near-miss.tsv` with 14,636 shapes / 15,968 cards and
`layout-ready.tsv` with 6 rows). Re-scan/revalidate against the live registry, `CARDS.md`,
`queue-exclusions.txt`, `partial-cards.tsv` and updated `blocked.tsv` before selecting; expand
under a fresh `build/campaign/queue-v178/` directory.

## Batch gate

`verify-a1deb07f-2dab-4621-9573-ed9d3c0a71ac` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q177-01-union-destroy-spells`..`q177-03-filtered-exile-spells` (21 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,179 passed / 0 failed / 1 ignored across 21 suites** (the 14,158 q176
baseline plus 21 new q177 tests: 16 scenario, 5 registry). Logs:
`build/campaign/queue-v177/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-a1deb07f-2dab-4621-9573-ed9d3c0a71ac/summary.json`.

## Review

Round 1 dispatched one independent read-only reviewer per frozen family bundle in a single
dispatch; all three returned with no typed-definition/map/identity defect:

- `round1-review-bundle-q177-01-union-destroy-spells` — SHA-256
  `da9abf6960abbfb983da022a864538215e67fb706a43d78ebc0e641472abb45c` — **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking evidence/wording nits
  fixed: removed rejected card names from shared test headers; strengthened stale-target helper to
  assert the departed target stays in its owner's hand (not graveyard/exile). Evidence-only
  corrections did not require delta review.
- `round1-review-bundle-q177-02-filtered-destroy-spells` — SHA-256
  `455931eccc6d912e8c74803d2a22bcc549a4b94bd4a58b9e942b2890783dd28f` — **changes required
  (missing evidence only)**: Fragmentize/Natural State pinned rulings on `{X}` and token mana value
  were unproven. Fixed by adding
  `q177_fragmentize_and_natural_state_apply_x_and_token_mana_value_rulings` covering an Astral
  Cornucopia cast with X=4 (asserted four Charge counters and battlefield mana value 0), an Air
  Nomad Legacy-created Clue token (non-copy artifact token mana value 0), and Three Steps Ahead
  token copies of Juggernaut (artifact MV4), Nyxborn Brute (enchantment MV5), and Nyxborn Courser
  (enchantment MV3), with legal destruction and illegal rejection paths. Accepted non-blocking
  nits: shared headers cleaned; stale-target helper strengthened; CR citations/record wording
  corrected to 202.3e/202.3a/707.2. Round 2 delta bundle
  `round2-delta-review-bundle-q177-02-filtered-destroy-spells`, SHA-256
  `61d11431029cf38304ba4e6a4b5a10f24b75fcc7e9049c0f95a69eeaf4d83ef8` — **approved for reviewed
  semantics**, no blocking defects or missing evidence.
- `round1-review-bundle-q177-03-filtered-exile-spells` — SHA-256
  `3ba7957a78f9775e4b2d26e76981a92cb0215c1e24bf8fd36ab4580afbcd1e77` — **changes required
  (missing evidence only)**: Isolate's pinned 2018-07-13 X-as-0 ruling was unproven. Fixed by
  adding Astral Cornucopia (`{X}{X}{X}`, battlefield mana value 0) to Isolate's illegal fixtures
  in the shared rejection scenario. Accepted non-blocking nits: shared headers cleaned;
  stale-target helper strengthened; clarifying Shoot Down comment wording (comment only); single-
  `{X}` permanent suggestion recorded as accepted nit because the module explicitly asserts
  battlefield mana value 0 after casting Astral Cornucopia with X=4. Round 2 delta bundle
  `round2-delta-review-bundle-q177-03-filtered-exile-spells`, SHA-256
  `018c730fd9f528e8c6795d3d926222c47a418265c147f9173ca3b604ea6cbe00` — **approved for reviewed
  semantics**, no blocking defects or missing evidence.

No third review round was opened. Manual/GUI acceptance is **N/A** for all three families (no
interactive, networking, privacy or physical-identity surface changed beyond existing shared
target/payment prompts and zone events).

## Evidence

- Canary red (`queue-v177/evidence/q177-red-canaries.log`, exit 101): all six final simplest/
  hardest canaries failed with `MissingCard` before the final definitions existed (0 passed / 6
  failed).
- Simplest green (`q177-green-simplest-canaries.log`, exit 0): 3/3; hardest green
  (`q177-green-hardest-canaries.log`, exit 0): 3/3.
- Focused scenario green (`scenario-tests.log`, exit 0): **16/16** actual-card scenarios;
  focused registry green (`registry-tests.log`, exit 0): **5/5** identity/shape/fingerprint tests.
- Preparation (`evidence-preparation.log`, exit 0): workspace formatting checks, canonical card
  IDs, card conformance baseline, all 21 exact focused tests, authoring lint with `-D warnings`,
  21 direct-RON review maps with executable test references, and idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 21 fingerprint rows and 21 checklist flips;
  no unrelated fingerprint, fragment, exception or checklist drift. `git diff --check` PASS;
  combined final CardData Check validated the complete corpus.

## Semantic notes

- Union destroy spells: all eight cast at exact printed costs, accept every printed union branch
  (artifacts, creatures, planeswalkers, enchantments, lands; Stream of Acid accepts land, green
  and colorless nonblack creatures and rejects black creatures), put exactly the target in its
  owner's graveyard, preserve bystanders and life totals, reject excluded types/player/no-target/
  underfunded casts without spending, allow a regeneration shield to save the target, and fizzle
  on stale or filter-rechecked targets.
- Filtered destroy spells: all eight cast at exact costs and enforce their printed characteristic
  filters (nonflying creature; noncreature artifact; nonwhite permanent; one-or-more-color and
  monocolored creatures; noncreature permanent; artifact/enchantment mana-value 4/3 bounds),
  reject excluded/player/no-target/underfunded casts, allow regeneration, fizzle on stale/rechecked
  targets, and exercise X-as-0 (Astral Cornucopia cast with X=4), non-copy token mana value 0
  (Air Nomad Legacy Clue token), and copied mana-cost inheritance (Three Steps Ahead copies of
  Juggernaut MV4, Nyxborn Brute MV5, Nyxborn Courser MV3).
- Filtered exile spells: all five cast at exact costs and enforce toughness >=4, monocolored,
  artifact/enchantment/flying, black/red (with colorless lands rejected per the pinned ruling),
  and exact mana value 1 (including Astral Cornucopia `{X}{X}{X}` rejected as X=0), send exactly
  the target to its owner's exile and the spell to its owner's graveyard, preserve bystanders/life,
  reject excluded/player/no-target/underfunded casts, and fizzle on stale or rechecked targets.
