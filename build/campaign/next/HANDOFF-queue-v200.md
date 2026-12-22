# Handoff after queue-v200 (three families, 14 cards)

## Result

Three ready families, 14 cards, delivered on `card-campaign`:

- `q200-01-flashback-riders` (5) — Strangling Soot; Gnaw to the Bone; Chill of Foreboding;
  Volcanic Spray; Howling Gale.
- `q200-02-etb-destroy-cohort` (4) — Angel of Despair; Dakmor Lancer; Indrik Stomphowler;
  Ravenous Chupacabra.
- `q200-03-spell-cost-reduction` (5) — Dragonspeaker Shaman; Stinkdrinker Daredevil; Kinjalli's
  Caller; Knight of the Stampede; Starnheim Aspirant.

Product commit `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` (14 handwritten RON definitions, 14
direct-RON review maps, two new test modules with existing harness registrations, 14 fingerprint
rows, 14 checklist flips, verified checklist count 7278 -> 7292, no new `blocked.tsv` rows) was
pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
`1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f`. The delivery-record commit follows on the same
branch. The session's three-family budget is reached; no fourth family was started.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families
(shared engine surfaces only; no new interactive, networking, privacy or physical-identity path).

All mechanics reuse existing typed support:

- Flashback riders (5): all five use face-level `flashback_cost` plus one supported spell effect:
  Strangling Soot `{2}{B}` Instant `Flashback {5}{R}` destroys a creature with toughness 3 or
  less (`Destroy(Chosen(Creature, toughness: AtMost(3)))`), including target filter/recheck,
  stale fizzle and color identity `{B,R}`; Gnaw to the Bone `{2}{G}` Instant `Flashback {2}{G}`
  gains 2 life per creature card in only its controller's graveyard (`GainLife(Count(Affine(
  GraveyardCards)))`); Chill of Foreboding `{2}{U}` Sorcery `Flashback {7}{U}` mills each player
  five (`Mill(5, EachPlayer)`); Volcanic Spray `{1}{R}` Sorcery `Flashback {1}{R}` deals 1 damage
  to each creature without flying then each player; Howling Gale `{1}{G}` Instant `Flashback
  {1}{G}` deals 1 damage to each creature with flying then each player. Tests cover exact normal
  and flashback payments, every printed scope/filter, resolution recheck, underfunded and
  wrong-zone/wrong-method casts, stale target fizzle, sorcery vs instant timing, countered
  flashback still exiling, and all six pinned flashback rulings per card.
- Entry-destroy cohort (4): each is a normal creature with one mandatory
  `WhenSelfEntersBattlefield` trigger and one `Destroy(Chosen(filter))` payload: Angel of Despair
  `{3}{W}{W}{B}{B}` 5/5 Flying destroys any permanent; Dakmor Lancer `{4}{B}{B}` 3/3 destroys a
  nonblack creature; Indrik Stomphowler `{4}{G}` 4/4 destroys an artifact or enchantment;
  Ravenous Chupacabra `{2}{B}{B}` 2/2 destroys a creature an opponent controls. Tests cover exact
  costs/bodies, every legal/illegal target filter (including Angel player rejection and own
  permanent legality), mandatory decline rejection, graveyard destinations, stale target
  fizzles/bystander preservation, and no-legal-target trigger absence. All four have zero pinned
  rulings.
- Spell-cost reductions (5): each is one controller-scoped `SpellGenericReduction` static:
  Dragonspeaker Shaman `{1}{R}{R}` 2/2 Dragon `{2}`; Stinkdrinker Daredevil `{2}{R}` 1/3 Giant
  `{2}`; Kinjalli's Caller `{W}` 0/3 Dinosaur `{1}`; Knight of the Stampede `{3}{G}` 2/4 Dinosaur
  `{2}`; Starnheim Aspirant `{2}{W}` 2/2 Angel `{2}`. Tests cover exact costs/bodies, subtype
  matching/nonmatching and noncreature spells, controller-only scope, generic-only reduction
  preserving colored pips/printed mana value, generic floor at zero, stacking of the two
  Dinosaur reducers, and underfunded reduced-cost rejection. All pinned rulings are dispositioned
  (Kinjalli's Caller 2, Knight of the Stampede 1, Starnheim Aspirant 3; Dragonspeaker Shaman and
  Stinkdrinker Daredevil 0).

## Queue expansion and revalidation

Queue-v199 was exhausted at the starting head. Queue-v200 was expanded under
`build/campaign/queue-v200/` from fresh pinned bulk reads; all 14 admitted Oracle IDs were absent
from `blocked.tsv`, `queue-exclusions.txt`, `partial-cards.tsv`, review maps and the live registry
(including generated/multiface data); each is Commander-legal, present in the pinned bulk and
`cards-validation.xml`, has a unique in-game pinned record, is normal single-face, and was
unchecked in live `CARDS.md`. `build/campaign/queue-v200/revalidate.py` / `revalidation.tsv`
recorded 14 PASS rows with exact source/rulings snapshots under
`build/campaign/queue-v200/families/<family>/source/` and `rulings/`.

Remaining Harmonize only has two unimplemented spells (Wild Ride and Channeled Dragonfire), below
the 3–5 composition band; Roamer's Routine and Ureni's Rebuff are already generated
implementations, and deferred Harmonize blockers are already recorded in `blocked.tsv`.
No engine or authoring-tooling changes were attempted; no new blocker issue was filed.

Pinned inputs unchanged: bulk `oracle-cards.jsonl.gz` SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`build/campaign/source/rulings.jsonl.gz` SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message in
round 1 (`build/campaign/queue-v200/review/`), followed by one round-2 delta bundle for the family
whose round 1 found blocking evidence/map defects:

- `q200-01-flashback-riders` round 1 bundle SHA-256
  `4f72eac9c508189574855b785b46b1ddaa166c2ebedea3eed09d86e550e70b3b`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence, optional improvements none.
- `q200-02-etb-destroy-cohort` round 1 bundle SHA-256
  `91fc8f1d394653c979266cfa310294f8942ee059c77b5abe63b7c487bb17d94a`: **changes required**
  (blocking: all four maps had their dedicated fixture slot pointing at the stale-target scenario
  because `gen_maps.py` swapped/overwrote fixture variables; Angel of Despair lacked the claimed
  actual-card illegal-target rejection assertion). Fixes: `gen_maps.py` and all four maps now
  name each card's dedicated actual-card scenario first with matching covers, keep the
  stale-target scenario second, and add the no-legal-target fixture only for Dakmor Lancer, Indrik
  Stomphowler and Ravenous Chupacabra; added Angel illegal player-target rejection (pending
  trigger/zones unchanged), owner-graveyard membership assertions for Angel/Dakmor/Indrik, a
  mandatory-decline rejection for Ravenous Chupacabra, and a Dakmor Lancer only-black-creature
  no-legal-target case (accepted non-blocking round-1 suggestions fixed together). Round 2 delta
  bundle SHA-256 `15778e7203ffa842c635c91069e1a9248a3ad4de1ed421f0dc11f63962d66812`: **approved
  for reviewed semantics**, no blocking defects and no missing evidence. No third round was
  needed; all changes were the requested evidence/map/test-assertion correction on unchanged
  definitions and expectations.
- `q200-03-spell-cost-reduction` round 1 bundle SHA-256
  `357637519f77c1c556012bc74e22194df0c00b4d098ad1cda31cba88466130a5`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence. Accepted non-blocking nit fixed without
  another review: removed the stray `702.9? none printed` comment fragment from
  `kinjallis_caller.ron` (comment-only; no semantics, map, fingerprint, checklist or test
  change).

## Gates and delivery records

Combined full batch gate on the unchanged committed product tree
`1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714` PASS exit 0:
  `build/campaign/queue-v200/evidence/20261219-105804-176-gate-batch-v200.log` (also copied to
  `gate-batch-v200.log` / `gate-batch-v200.exit`), summary
  `build/verification-logs/verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714/summary.json`. Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,739 passed / 0 failed / 1 ignored across 21 suites**
  (the 14,716 q199 baseline plus 23 new q200 tests: 18 scenario, 5 registry). Each family record
  and `status.tsv` carries the same batch-gate summary naming the batch and covered families.
  Pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f`.

## Evidence

- Intended red canary `build/campaign/queue-v200/evidence/20261219-093850-765-q200-red-canary.log`
  (wrapper exit 1; six simplest/hardest canaries failed 6/6 with `MissingCard` before RON
  admission).
- Green canary `build/campaign/queue-v200/evidence/20261219-095110-611-q200-green-canary.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v200/evidence/20261219-095920-577-q200-scenario-tests.log`
  (exit 0, 17/17 before the final counter fixture was added); focused registry
  `build/campaign/queue-v200/evidence/20261219-100406-089-q200-registry-tests.log`
  (exit 0, 5/5). Final preparation batch
  `prepare-card-batch-d77d4ad3-fc3a-4a33-aa9c-eaa0a941745c` / summary
  `build/campaign/queue-v200/evidence/20261219-104346-738-q200-prepare-post-review-fix.log`
  (exit 0: formatting, canonical IDs, conformance, all 23 focused tests, authoring lint, 14
  direct-RON maps with executable references, idempotent Refresh). Earlier failed preparation
  logs before freeze (formatting, test-message compile, map fixture) remain in
  `build/campaign/queue-v200/evidence/` as historical attempts.
- Metadata Refresh `card-data-4db5af0d-c9c0-443b-817f-a77016335f30` (initial; idempotent
  `card-data-43a67d8e-3d66-464b-9cfd-529bdd6347b3` during preparation): 14 fingerprint rows,
  14 checklist flips, checklist count 7278 -> 7292; no unrelated drift. Queue-v200
  review/evidence directories are retained under `build/campaign/queue-v200/`.

## Next-session prep

The three-family session budget is reached; no fourth family was started. Fresh read-only
next-session prep under `build/campaign/next/queue-v200-prep/` (`loose-ready.tsv` / `remaining-loose-ready.tsv` and `notes.md`, 16 candidates)
lists remaining loose-ready candidates after queue-v200: Claws of Wirewood, Decisive Denial,
Eel-Hounds, Fortifying Provisions, Fungal Reaches, Magus of the Jar, Molten Slagheap, Phyrexian
Snowcrusher, Primal Forcemage, Revelation, Rummaging Wizard, Shivan Gorge, Trespassing Souleater,
Wandering Eye, Wild Ride, Wilson, Refined Grizzly. Notes flag storage-land cycle non-fragmentation,
hand-reveal statics needing a typed static contract or dedupe, and the unimplemented Harmonize
pair. Next session must revalidate against live state before selecting and must not treat this
prep as verified.
