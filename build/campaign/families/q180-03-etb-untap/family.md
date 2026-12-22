# q180-03-etb-untap (4 cards)

## Selection

Queue-v180 family 3, four cards. The stable typed shape is a one-line
`WhenSelfEntersBattlefield` trigger with a single targeted `Untap(subject: Chosen(ObjectFilter))`
effect and a printed target scope. No new typed contract, engine, protobuf, relay or client
change.

Cards: Sparring Mummy; Hyrax Tower Scout; Breaching Hippocamp; Corridor Monitor.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v180/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v180/families/q180-03-etb-untap/`. Pinned inputs: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 414c97a3-cf31-4145-a431-3b1ad4343947 | Sparring Mummy | {3}{W} | Creature — Zombie | 3/3 | When this creature enters, untap target creature. | none |
| c1261a72-ccbd-4be9-bc3b-c1bcb807eb85 | Hyrax Tower Scout | {2}{G} | Creature — Human Scout | 3/3 | When this creature enters, untap target creature. | 2020-01-24: may target an untapped creature, including itself, if there are no tapped creatures you wish to untap. |
| 5ba04e0d-a3eb-448d-8a97-08c155ef9694 | Breaching Hippocamp | {3}{U} | Creature — Horse Fish | 3/2 | Flash / When this creature enters, untap another target creature you control. | none |
| 07b6ee55-a77e-4ba7-9ab7-8a8375c7acc9 | Corridor Monitor | {1}{U} | Artifact Creature — Construct | 1/4 | When this creature enters, untap target artifact or creature you control. | none |

## Rules and clauses

CR 603.6a (enters-the-battlefield trigger), 115.1/603.3d (the one target is announced when the
trigger is put on the stack), 701.26 (untap; an untapped permanent is a legal target and the
effect is a no-op), 608.2b (a target that left the battlefield is illegal on resolution), 702.8a
(flash) and 110.5/508/509 (tapped status). Target scope is enforced from the printed Oracle:
any creature for Sparring Mummy and Hyrax Tower Scout; another creature you control for
Breaching Hippocamp; an artifact or creature you control for Corridor Monitor.

Pinned ruling is dispositioned as follows:

- Hyrax Tower Scout 2020-01-24: **EXERCISED** by
  `q180_untap_cards_accept_untapped_and_printed_self_or_opponent_targets`, which targets Hyrax
  Tower Scout itself while untapped and separately targets another untapped own creature, both
  accepted as no-ops.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All four cast at their exact printed costs with printed bodies and keywords (Flash on
  Breaching Hippocamp), park a single targeted entry trigger, reject printed-illegal targets
  (noncreature permanents for creature-only targets, the source itself and opponent creatures
  for "another target creature you control", and opponent/nonartifact-noncreature permanents for
  Corridor Monitor), untap exactly the chosen target while every non-target tapped permanent
  stays tapped, keep every injected permanent on the battlefield, preserve both players'
  hand/library sizes and life totals, and leave stack/triggers/prompts empty
  (`q180_untap_cards_cast_at_exact_costs_and_untap_only_the_target`,
  `q180_canary_untap_simplest_sparring_mummy_untaps_target_creature`,
  `q180_canary_untap_hardest_corridor_monitor_untaps_own_artifact_or_creature`).
- All four reject underfunded casts atomically without spending mana, moving the card or
  untapping the chosen target (`q180_untap_cards_reject_underfunded_casts`).
- Printed legal-target variations are exercised: Hyrax Tower Scout may target itself or an
  untapped creature; Sparring Mummy may target an opponent's creature; Breaching Hippocamp may
  target another untapped own creature but not itself; Corridor Monitor may target itself as an
  artifact creature you control. Each case also asserts all injected permanents remain on the
  battlefield and both players' hand/library counts are unchanged
  (`q180_untap_cards_accept_untapped_and_printed_self_or_opponent_targets`).
- For all four cards a target destroyed by Murder in response to the trigger is stale on
  resolution; the ability finishes without untapping a tapped non-target bystander, with target
  in the graveyard, source and bystander on the battlefield, hand/library counts and life
  totals unchanged, and no pending stack/trigger/prompt state
  (`q180_untap_cards_fizzle_on_stale_target`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Sparring Mummy | Seeker of Skybreak targeted `Untap(subject: Chosen)` effect on `WhenSelfEntersBattlefield` | Any creature target, no keyword, printed 3W 3/3 Zombie |
| Hyrax Tower Scout | Sparring Mummy | Printed 2G 3/3 Human Scout |
| Breaching Hippocamp | Sparring Mummy + Forensic Researcher another-controlled permanent filter | `controller: You, excluded_objects: [Source]`, Flash, printed 3U 3/2 Horse Fish |
| Corridor Monitor | Sparring Mummy + Trickster Mage artifact-or-creature permanent filter | `kind: AnyPermanent, permanent_types: [Artifact, Creature], controller: You`, artifact creature 1U 1/4 Construct |

All review maps cover the printed keyword and trigger lines with `/faces/0/keywords`,
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0`, and the
`Untap`/`EffectSubject::Chosen`/target-filter/keyword primitive references plus executable
scenario/registry test references.

## Canaries and tests

- Simplest canary: **Sparring Mummy**
  (`q180_canary_untap_simplest_sparring_mummy_untaps_target_creature`).
- Hardest canary: **Corridor Monitor**
  (`q180_canary_untap_hardest_corridor_monitor_untaps_own_artifact_or_creature`).
- Family tests: `q180_untap_cards_cast_at_exact_costs_and_untap_only_the_target`,
  `q180_untap_cards_reject_underfunded_casts`,
  `q180_untap_cards_accept_untapped_and_printed_self_or_opponent_targets`,
  `q180_untap_cards_fizzle_on_stale_target`.
- Registry: `mechanic_registry::q180_batch_a::q180_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q180_batch_a::q180_untap_creatures_match_printed_shapes`,
  `mechanic_registry::q180_batch_a::q180_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v180/evidence/q180-red-canaries.log`, exit 101, all
six final canaries failed with MissingCard before definitions); simplest green
(`q180-green-simplest-3.log`, exit 0, 1/1); hardest green
(`q180-green-hardest-3.log`, exit 0, 1/1); all six canaries green
(`q180-green-canaries.log`, exit 0, 6/6); focused scenario green (`scenario-tests.log`, exit 0,
20/20 across the three families); focused registry green (`registry-tests.log`, exit 0, 5/5);
preparation (`evidence-preparation.log`, exit 0) with workspace formatting, canonical card IDs,
conformance, all 25 exact focused tests, authoring lint with `-D warnings`, 15 direct-RON review
maps, and idempotent Metadata Refresh; metadata Refresh (`metadata-refresh.log`, exit 0) added
15 fingerprint rows and 15 checklist flips with no unrelated fingerprint, fragment, exception
or checklist drift.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. Tapped/untapped status and target choices are public; no cards are revealed or moved
and no hidden-information, interactive, networking or physical-identity surface changed.
Manual/GUI acceptance is **N/A** beyond existing shared tap/untap presentation and target
prompts. MTG applicability: all four cards are Commander-legal, normal single-face printed
cards; current CR citations above govern their mechanics and Oracle text is the card-specific
authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q180-03-etb-untap`, SHA-256
`50f4328b457cea42d9d6ddda2df65ff9cdf6290490f4a2516199b53d3e6a39d2`: **changes required** —
definitions, identities, typed shapes, fingerprints and mappings were approved, but stale-target
coverage existed only for Sparring Mummy, the tapped bystander was not asserted in the stale
path, and zone/hand/library preservation claims lacked assertions. Fixed: the stale-target
scenario now loops all four cards with a tapped non-target bystander and target/source/bystander
zones, hand/library counts and life totals; the canary, group-cast and legal-target scenarios
assert permanent zones and hand/library counts; all four maps carry accurate per-test covers and
stale fixtures; added the optional missing `TargetKind::Creature` and
`TargetKind::AnyPermanent`/`PermanentTypeFilter::Creature` navigation references.

Round 2 delta review of bundle `round2-delta-review-bundle-q180-03-etb-untap`, SHA-256
`e84b1fe8e315fafb92f18aaf12809ef363ee1214c6a7fc1bcb46723f1a8831f7`: round-1 findings 1 and 3
resolved, but the legal-target scenario still omitted life-total assertions despite its map
claims. Fixed by asserting both players remain at 20 life in all five legal-target blocks and
asserting non-target tapped permanents stay tapped in the Corridor Monitor canary. Round 3
delta review of bundle `round3-delta-review-bundle-q180-03-etb-untap`, SHA-256
`c9e193b89b29da63af1c26d7ba31039e377b2e4749aaa5df54a2058400636727`: **approved for reviewed
semantics**, no blocking defects or missing required evidence. The third round was permitted
because the round-2 delta defect changed required test expectations (missing life-total
assertions), as stated in the handoff; the delta was limited to those assertions, the
comment-only Eternal Witness RON bookkeeping nit for q180-02, and refreshed evidence.

## Batch gate

`verify-4a406355-4f42-4edd-89a4-a71b01ca88c2` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q180-01-etb-gain-life-per-controlled`..`q180-03-etb-untap` (15 cards): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy
and the full Rust suite. **14,253 passed / 0 failed / 1 ignored across 21 suites** (the 14,228
q179 baseline plus 25 new q180 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v180/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-4a406355-4f42-4edd-89a4-a71b01ca88c2/summary.json`. Product
commit `5f2695dab889535ead919991072fbbe6001b1dc7`; remote `origin/card-campaign` matched that
SHA after the push.
