# q200-02-etb-destroy-cohort (4 cards)

Queue-v200 family 2 (multi-clause composition, 4 cards). All four are Commander-legal normal
single-face creatures with an enters-the-battlefield destroy trigger, verified against pinned
bulk SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v200/families/q200-02-etb-destroy-cohort/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v200/revalidation.tsv`
(4 PASS). Pinned ruling counts: Angel of Despair 0, Dakmor Lancer 0, Indrik Stomphowler 0,
Ravenous Chupacabra 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Angel of Despair | 02520741-d7f0-46e6-acbe-010b65fc24c0 | Flying / When this creature enters, destroy target permanent. | `tricerules/tricerules-cards/data/angel_of_despair.ron`; `authoring/review-maps/angel_of_despair.json` |
| Dakmor Lancer | 00efb113-ba5a-4749-b42b-5693b980f26f | When this creature enters, destroy target nonblack creature. | `.../data/dakmor_lancer.ron`; `.../review-maps/dakmor_lancer.json` |
| Indrik Stomphowler | de47a1e8-9c69-4af6-9d72-1bdd41352b32 | When this creature enters, destroy target artifact or enchantment. | `.../data/indrik_stomphowler.ron`; `.../review-maps/indrik_stomphowler.json` |
| Ravenous Chupacabra | 7b459306-149b-4f43-abc1-2dd70c748c0e | When this creature enters, destroy target creature an opponent controls. | `.../data/ravenous_chupacabra.ron`; `.../review-maps/ravenous_chupacabra.json` |

## Typed semantics and shipped analogues

- **Angel of Despair**: `Creature — Angel` for `{3}{W}{W}{B}{B}`, 5/5, Flying. One mandatory
  `WhenSelfEntersBattlefield` trigger presents `Destroy(subject: Chosen((kind: AnyPermanent)))`
  with one target group (`min 1/max 1`, effect index `[0]`). Copy of Spine of Ish Sah / Meteor
  Sword's unrestricted any-permanent Destroy with Cloudchaser Eagle / Aven Cloudchaser's entry
  trigger and Flying keyword (CR 603.6a, 603.3d/115.1, 701.8, 702.9a-b, 608.2b).
- **Dakmor Lancer**: `Creature — Human Knight` for `{4}{B}{B}`, 3/3. One mandatory entry trigger
  presents `Destroy(subject: Chosen((kind: Creature, not_color: Some(Black))))`. Copy of Manic
  Vandal's entry Destroy trigger and Doom Blade / Dark Offering's nonblack filter (CR 603.6a,
  603.3d/115.1, 701.8, 105/202.2, 608.2b).
- **Indrik Stomphowler**: `Creature — Beast` for `{4}{G}`, 4/4. One mandatory entry trigger
  presents `Destroy(subject: Chosen((kind: AnyPermanent, permanent_types: [Artifact,
  Enchantment])))`. Copy of Manic Vandal's mandatory entry Destroy trigger and Conclave
  Naturalists / Hivespine Wolverine's artifact-or-enchantment filter (CR 603.6a, 603.3d/115.1,
  701.8, 608.2b).
- **Ravenous Chupacabra**: `Creature — Beast Horror` for `{2}{B}{B}`, 2/2. One mandatory entry
  trigger presents `Destroy(subject: Chosen((kind: Creature, controller: Opponent)))`. Copy of
  Manic Vandal's entry Destroy trigger and Feed the Swarm / Elektra's opponent-creature filter
  (CR 603.6a, 603.3d/115.1, 701.8, 109.5/115.1, 608.2b).

No new typed contract, primitive, keyword or presentation shape was added. Maps cover the keyword
line (where present), each raw trigger line, the trigger's typed paths and target group; no tokens
are referenced. Manual/GUI acceptance is **N/A** (shared engine surfaces only).

## Pinned rulings disposition

None of the four cards has a pinned ruling in the pinned rulings dataset. Their rules
interactions are nevertheless exercised by actual-card scenarios: entry trigger placement and
mandatory target choice, illegal target rejection, legal target destruction into the owner's
graveyard, control-scope filters, and stale-target fizzle/bystander preservation. When a card has
no legal target at trigger placement, no trigger with an impossible target is put on the stack.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q200_batch_a.rs` (part of the 18-test
batch), registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q200_batch_a.rs`, registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q200_canary_etb_destroy_simplest_ravenous_chupacabra_kills_an_opponent_creature`: exact
  `{2}{B}{B}` cost, 2/2 body, opponent creature target destroyed into its owner's graveyard, own
  creature and mandatory-target decline rejected while the trigger remains pending, and own
  creature left alive before choosing the legal target.
- `q200_canary_etb_destroy_hardest_angel_of_despair_destroys_any_permanent_and_flies`: exact
  `{3}{W}{W}{B}{B}` cost, 5/5 Flying body, illegal player target rejected while the trigger stays
  pending, opponent land destroyed into its owner's graveyard, own artifact legal and destroyed
  on a second cast into its owner's graveyard, bystander untouched.
- `q200_etb_destroy_dakmor_lancer_destroys_only_a_nonblack_creature`: exact `{4}{B}{B}` cost,
  3/3 body, black creature rejected, artifact rejected, nonblack creature destroyed into its
  owner's graveyard, and own nonblack creature legal and destroyed on a second cast.
- `q200_etb_destroy_indrik_stomphowler_destroys_only_artifact_or_enchantment`: exact `{4}{G}`
  cost, 4/4 body, creature/land rejected, artifact and enchantment each destroyed into their
  owner's graveyard on separate casts, bystander untouched.
- `q200_etb_destroy_cohort_fizzles_stale_targets_and_leaves_bystanders`: all four cards cast at
  exact printed cost, choose their legal target, remove it to exile with a generation bump before
  resolution, and leave the stale target exiled, bystander alive, and cast creature on the
  battlefield.
- `q200_etb_destroy_cohort_without_a_legal_target_leaves_no_trigger`: Indrik Stomphowler with no
  artifact/enchantment, Ravenous Chupacabra with no opponent creature, and Dakmor Lancer with
  only a black creature resolve without putting an impossible-target trigger on the stack.
- Registry `q200_batch_identity_matches_the_pinned_bulk`,
  `q200_cards_fingerprint_match_pinned_oracle_text`, and
  `q200_etb_destroy_cohort_matches_printed_shapes` assert exact identities, bodies, keyword,
  trigger presentation lines `[2]` for Angel and `[1]` for the others, mandatory (`may: false`)
  entry triggers, filters and single target groups.

## Evidence and delivery

- Red canary `build/campaign/queue-v200/evidence/20261219-093850-765-q200-red-canary.log`
  (wrapper exit 1; 6/6 canaries failed with MissingCard before RON admission).
- Green canary `build/campaign/queue-v200/evidence/20261219-095110-611-q200-green-canary.log`
  (exit 0, 6/6).
- Preparation batch `prepare-card-batch-d77d4ad3-fc3a-4a33-aa9c-eaa0a941745c` (exit 0:
  formatting, canonical IDs, conformance, 23 focused tests, authoring lint, 14 map checks,
  idempotent Refresh; summary `build/campaign/queue-v200/evidence/20261219-104346-738-q200-prepare-post-review-fix.log`).
- Metadata Refresh `card-data-4db5af0d-c9c0-443b-817f-a77016335f30` added 14
  fingerprint rows and 14 checklist flips; the preparation refresh
  `card-data-43a67d8e-3d66-464b-9cfd-529bdd6347b3` was idempotent; no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `91fc8f1d394653c979266cfa310294f8942ee059c77b5abe63b7c487bb17d94a`: **changes required**
  (blocking: all four review maps had their dedicated fixture slot pointing at the stale-target
  scenario because `gen_maps.py` swapped dedicated/stale fixture variables and overwrote the
  second fixture; Angel of Despair lacked the claimed actual-card illegal-target rejection
  assertion). Fixes: corrected `gen_maps.py` and the four maps so `semantic_fixtures[0]` names
  each card's dedicated actual-card scenario with matching `covers`, kept the stale-target
  scenario second, and added the no-legal-target fixture only for Dakmor Lancer, Indrik
  Stomphowler and Ravenous Chupacabra; added Angel illegal player-target rejection with pending
  trigger and unchanged zones; accepted non-blocking round-1 suggestions were fixed at the same
  time: explicit owner-graveyard membership assertions for Angel/Dakmor/Indrik destruction,
  mandatory-decline rejection for Ravenous Chupacabra, and a Dakmor Lancer only-black-creature
  no-legal-target case. Preparation reran green (`prepare-card-batch-d77d4ad3-fc3a-4a33-aa9c-eaa0a941745c`,
  23 focused exact tests, 14 maps, lint, refresh).
- Round 2 delta review bundle SHA-256
  `15778e7203ffa842c635c91069e1a9248a3ad4de1ed421f0dc11f63962d66812`: **approved for reviewed
  semantics**, no blocking defects and no missing required evidence. No third round was
  requested because every change was the frozen evidence/map/test-assertion correction requested
  by round 1; unchanged definitions and expectations were reused.
- Combined final batch gate on the unchanged committed product tree
  `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` via `build/campaign/run-final-gate.sh`:
  passing gate `verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714` PASS exit 0
  (`build/campaign/queue-v200/evidence/20261219-105804-176-gate-batch-v200.log`,
  summary `build/verification-logs/verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714/summary.json`).
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,739 passed / 0 failed / 1 ignored
  across 21 suites**. The combined gate covers `q200-01-flashback-riders`,
  `q200-02-etb-destroy-cohort` and `q200-03-spell-cost-reduction` (14 cards). Product commit
  `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
