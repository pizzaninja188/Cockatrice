# Handoff after queue-v178 (three families, 16 cards)

## Result

Three ready families, 16 cards, delivered on `card-campaign`:

- `q178-01-destroy-prevent-regeneration` — Befoul; Dark Banishing; Fissure; Purge; Putrefy;
  Terror (6).
- `q178-02-dies-token-creatures` — Tukatongue Thallid; Deathbloom Thallid; Doomed Traveler;
  Doomed Dissenter; Discordant Piper; Garrison Cat; Hunted Witness (7).
- `q178-03-etb-minus-counters` — Cultbrand Cinder; Pith Driller; Skinrender (3).

Product commit `ffcc4e49bf519cf3d839ed1538ad40e8062bb533` (16 card definitions, 16 review maps,
two new test modules and their harness registrations, 16 presentation fingerprint rows and 16
checklist flips) was pushed to `origin/card-campaign`; the remote matched
`ffcc4e49bf519cf3d839ed1538ad40e8062bb533` after the push. This delivery-record commit follows
on the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- destroy-prevent-regeneration spells (6): one-line
  `DestroyPreventingRegeneration(subject: Chosen(ObjectFilter))` with Dark Banishing's nonblack
  creature filter, Befoul's land-or-nonblack-creature `any_of`, Fissure's creature-or-land
  `any_of`, Purge's artifact-creature-or-black-creature `any_of`, Putrefy's
  artifact-or-creature `any_of`, and Terror's nonartifact/nonblack creature filter;
- dies-token creatures (7): one-line `WhenSelfDies` -> single
  `CreateTokens(token: existing, count: 1)` for `saproling_g_1_1` (Tukatongue Thallid,
  Deathbloom Thallid), `spirit_w_1_1_flying` (Doomed Traveler), `zombie_b_2_2` (Doomed
  Dissenter), `goat_w_0_1` (Discordant Piper), `human_soldier_w_1_1` (Garrison Cat), and
  `soldier_w_1_1_lifelink` (Hunted Witness);
- ETB minus-counter creatures (3): one-line `WhenSelfEntersBattlefield` -> single
  `PutCounters(counter: MinusOneMinusOne, count: 1 or 3, subject: Chosen(Creature))` with one
  mandatory target-creature group (Cultbrand Cinder, Pith Driller, Skinrender).

## Queue expansion and revalidation

`build/campaign/queue-v178/` revalidates 16 selected remaining pinned Commander-legal
normal-layout cards (`revalidation.tsv` all `PASS`; exact source/rulings snapshots under
`queue-v178/families/<family>/`). Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Fatal Blow and Tunnel were
initially selected and revalidated but ejected before admission because the shared generic
conformance fixture has no damaged creature target or Wall creature target respectively; no
engine blocker applies and neither was recorded in `blocked.tsv`. No previously blocked Oracle
ID was retried; `blocked.tsv` is unchanged. The retained initial red log is
`queue-v178/evidence/q178-red-canaries-initial.log`; the final red log is
`queue-v178/evidence/q178-red-canaries.log`.

The existing `build/campaign/next/queue-v178-prep/` scan predates this delivery. Before the next
selection, refresh a read-only scan against the live registry, `CARDS.md`,
`queue-exclusions.txt`, `partial-cards.tsv` and updated `blocked.tsv`, then expand under a fresh
`build/campaign/queue-v179/` directory.

## Batch gate

`verify-6df81560-a038-4df4-ad1b-a7489bdd6029` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q178-01-destroy-prevent-regeneration`..`q178-03-etb-minus-counters` (16 cards): Git
diff check, CardData Check and dependency boundary, every package format check, all-target
Clippy and the full Rust suite. **14,203 passed / 0 failed / 1 ignored across 21 suites** (the
14,179 q177 baseline plus 24 new q178 tests: 19 scenario, 5 registry). Logs:
`build/campaign/queue-v178/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-6df81560-a038-4df4-ad1b-a7489bdd6029/summary.json`.

## Review

Round 1 dispatched one independent read-only reviewer per frozen family bundle in a single
dispatch:

- `round1-review-bundle-q178-01-destroy-prevent-regeneration` — SHA-256
  `6f6e59da83f4e77ab3d4577a47835d6db2f932930bb4bf8416cfeed8df1e1781` — **changes required
  (missing evidence only)**, no blocking definition/map/identity defect. Fixed: added
  `changeling_wayfinder` as a colorless nonartifact creature legal fixture for Terror in the
  shared scenario test; corrected Fissure's copy-from comment to Lava Flow; corrected Putrefy's
  Creeping Mold union wording. Accepted non-blocking nits fixed as above. Round 2 delta bundle
  `round2-delta-review-bundle-q178-01-destroy-prevent-regeneration`, SHA-256
  `4f8e8edd3e65f015fa0763b5b0caefeac450c443abdf9d79328638cb0c79b8ba` — **approved for reviewed
  semantics**, no blocking defects, missing evidence or non-blocking nits. No third round opened.
- `round1-review-bundle-q178-02-dies-token-creatures` — SHA-256
  `40c10a0b805e357b06255302ec7fddc7c445d7a5e56e6f6e380cb2b86c35199b` — **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking nits: shared map
  covers wording repeated across valid executable test refs; family record wording tightened to
  the asserted hand/library/opponent-hand/life/no-opposing-token invariants; retained initial red
  log is outside the final bundle while the final six-canary red log is included. No delta review
  needed.
- `round1-review-bundle-q178-03-etb-minus-counters` — SHA-256
  `1150fcfce44e3933cf69c280370e3b37fb4f8337a22f4315b2a07387b31a948c` — **approved for reviewed
  semantics**, no blocking defects, missing evidence or nits. No delta review needed.

Manual/GUI acceptance is **N/A** for all three families (no interactive, networking, privacy or
physical-identity surface changed beyond existing shared target/payment prompts and zone events).

## Evidence

- Canary red (`queue-v178/evidence/q178-red-canaries.log`, exit 101): all six final
  simplest/hardest canaries failed with `MissingCard` before final definitions existed
  (0 passed / 6 failed).
- Simplest green (`q178-green-simplest-canaries.log`, exit 0): 3/3; hardest green
  (`q178-green-hardest-canaries.log`, exit 0): 3/3.
- Focused scenario green (`scenario-tests.log`, exit 0): **19/19** actual-card scenarios;
  focused registry green (`registry-tests.log`, exit 0): **5/5** identity/shape/fingerprint
  tests; focused conformance check (`conformance-check.log`, exit 0): 1/1.
- Preparation (`evidence-preparation.log`, exit 0): workspace formatting checks, canonical card
  IDs, card conformance baseline, all 24 exact focused tests, authoring lint with `-D warnings`,
  16 direct-RON review maps with executable test references, and idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 16 fingerprint rows and 16 checklist flips;
  no unrelated fingerprint, fragment, exception or checklist drift. `git diff --check` PASS;
  combined final CardData Check validated the complete corpus.

## Semantic notes

- Destroy-prevent-regeneration spells: all six cast at exact printed costs, enforce their
  printed target filters (including colorless nonartifact acceptance under Terror and
  black/artifact boundaries), move exactly the target to its owner's graveyard and the spell to
  its owner's graveyard, bypass a regeneration shield, allow non-modal type/branch changes for
  Befoul/Fissure/Purge/Putrefy with ruling rechecks, reject excluded/player/no-target/
  underfunded casts, and fizzle on stale targets; bystanders and life totals are unchanged.
- Dies-token creatures: all seven cast at exact costs and printed bodies, die into exactly one
  printed token under the dying creature's controller (including when an opponent's creature
  dies), leave the dying card in its owner's graveyard, reject underfunded casts, and do not
  trigger on exile; hand/library/opponent-hand/life invariants are unchanged.
- ETB minus-counter creatures: all three cast at exact costs, place their exact printed -1/-1
  counters on any creature target (own or opponent), reject noncreature targets while keeping
  the pending trigger, handle stale targets without moving counters to the source, must target
  themselves when alone (with Skinrender dying at zero toughness), pay Cultbrand Cinder's
  hybrid `{B/R}` with either color, and exercise Pith Driller's black-mana and 2-life Phyrexian
  branches including the 1-life rejection ruling.
