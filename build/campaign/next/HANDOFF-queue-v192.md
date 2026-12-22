# Handoff after queue-v192 (three families, 12 cards)

## Result

Three ready families, 12 cards, delivered on `card-campaign`:

- `q192-01-damage-activated-permanents` (4) — Aladdin's Ring; Rod of Ruin; Stinging Barrier;
  Lightning-Core Excavator.
- `q192-02-snow-activated-creatures` (5) — Boreal Griffin; Frostpeak Yeti; Grim Draugr;
  Hailstorm Valkyrie; Pilfering Hawk.
- `q192-03-etb-exile-until-leaves` (3) — Stasis Snare; Thopter Arrest; Vault Guardsman.

Product commit `e40f81a1d958bf1f5e96b0fc747ae5ae93cf4bc1` (12 handwritten RON definitions, 12
direct-RON review maps, two new test modules with harness registrations, 12 fingerprint rows, 12
checklist flips and generated implemented-count update 7180 -> 7192 full, 8 partial unchanged)
was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
`e40f81a1d958bf1f5e96b0fc747ae5ae93cf4bc1`. Delivery-record commits follow on the same branch.
The session's three-family budget is reached, so this run stops here; no fourth family was
started. No context compaction occurred.

No production engine, protobuf, relay or client code changed. No shared conformance fixture or
shared semantic contract changed; the two new test modules were added to the existing scenario
and mechanic_registry harnesses. Manual/GUI acceptance is **N/A** for all three families (no new
interactive, networking, privacy or physical-identity surface beyond existing shared casting/
targeting/activation/cost/combat/trigger/library/discard display surfaces).

All mechanics reuse existing typed support:

- Damage-activated permanents (4): each card is an Artifact or artifact creature with one
  printed fixed-damage `DamageTarget(AnyTarget)` activation at its exact mana + `{T}` cost
  (`{8}`/4 on Aladdin's Ring, `{3}`/1 on Rod of Ruin, `{U}`/1 with Defender 0/4 Wall on Stinging
  Barrier, `{5}`/3 plus `SacrificeSelf` on 0/3 Golem Lightning-Core Excavator). Scenarios prove
  exact cast/activation costs, bodies/colors/keywords/costs, player and creature damage, tap and
  sacrifice costs, stale-target fizzle with costs retained and bystanders/players unharmed,
  illegal/missing/non-any-target rejection, underfunded/foreign/summoning-sick rejection and
  atomic underfunded casts.
- Snow activated creatures (5): every card has the `Snow` supertype and one `{S}`-bearing
  activated ability at its printed cost: `{S}` source first-strike grant (Boreal Griffin),
  `{1}{S}` source-only unblockable (Frostpeak Yeti), `{1}{S}` source +1/+0 then menace (Grim
  Draugr), `{S}{S}` source +2/+2 with Flying/trample (Hailstorm Valkyrie), and `{S}, {T}` Draw
  then Discard Program with Flying (Pilfering Hawk). Scenarios prove exact casts/characteristics/
  supertypes/keywords, snow-source `{S}` payment, nonsnow and wrong-source rejection, self-only
  effects, cleanup expiry, tap lockout, private mandatory discard ordering/controller scope,
  nonsnow/tapped/foreign rejection and atomic underfunded casts. Pinned 2021-02-05 snow rulings
  and block-persistence consequences are dispositioned via shared engine evidence.
- ETB exile-until-leaves (3): Stasis Snare combines Flash with Banisher Priest's creature-only
  linked exile on an enchantment; Thopter Arrest uses Dusk Rose Reliquary's artifact-or-creature
  linked exile on an enchantment; Vault Guardsman combines Convoke with the same linked exile on
  a 3/4 artifact creature. Scenarios prove exact costs/bodies/colors/types, Flash instant-timing
  cast, Convoke with summoning-sick outlets, creature vs artifact-or-creature filters, illegal
  own/land/player/wrong-type target rejection, source-left-first no exile, stale-target fizzle,
  counter removal and new-object/generation return to owner, token cessation, foreign trigger-
  target choice rejection, foreign Convoke contributor rejection and atomic underfunded casts.
  Pinned Stasis Snare 2024-11-08 and Thopter Arrest 2017-02-09 rulings are dispositioned with
  direct new coverage plus shared `ExileUntilSourceLeaves` evidence.

## Queue expansion and revalidation

Queue-v191 was already delivered at the starting head. A fresh read-only scan
(`build/campaign/next/queue-v192-prep/scan_loose.py`) expanded parameter-flattened clause shapes
and found a large loosely-ready pool; after exact pinned bulk/rulings revalidation
(`build/campaign/queue-v192/revalidate.py`, `revalidation.tsv` all 12 `PASS`) these three cohorts
were selected. All 12 admitted Oracle IDs are absent from `blocked.tsv`,
`queue-exclusions.txt`, `partial-cards.tsv`, review maps and the live registry at revalidation
time; each name has a single pinned record and each is Commander-legal normal single-face in the
pinned bulk and `cards-validation.xml`. Exact source JSON and pinned-ruling snapshots live under
`build/campaign/queue-v192/families/<family>/source/` and `rulings/`. Pinned inputs were
unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. No previously blocked Oracle
ID was retried; `blocked.tsv` is unchanged and no new blocker or issue was created.

## Gates and delivery records

Combined full batch gate on unchanged committed tree
`e40f81a1d958bf1f5e96b0fc747ae5ae93cf4bc1` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-4da217c4-36f6-4051-9a6d-fc6956f2fc5b` PASS exit 0:
  `build/campaign/queue-v192/evidence/gate-batch-v192.log` / `.exit`, summary
  `build/verification-logs/verify-4da217c4-36f6-4051-9a6d-fc6956f2fc5b/summary.json`. Git diff
  check, CardData Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,540 passed / 0 failed / 1 ignored across 21 suites** (the
  14,516 q191 baseline plus 24 new q192 tests: 19 scenario, 5 registry). Each family record and
  `status.tsv` carries the same batch-gate summary naming the batch and covered families.

## Review

Whole batch frozen with three independent read-only reviewer bundles dispatched in one message
(`build/campaign/queue-v192/round1-findings.md`):

- `q192-01-damage-activated-permanents` — round 1 bundle SHA-256
  `1b05a508ba52bd83f4928129cab5e1a313feb1fec4fbe6797b7bb742aaef0988`: **CHANGES REQUIRED** for
  missing actual-card CR 608.2b stale-target fizzle evidence. Fixed by adding
  `q192_damage_cards_fizzle_on_stale_targets_preserving_costs_and_bystanders` over all four
  cards plus maps/focused manifest; non-blocking record overstatement and map wording accepted
  and fixed. Round 2 delta bundle SHA-256
  `986f455894f0513a366e095a88122cdf2a325da22d4e6987f674c61e1ce1acb4`: **APPROVED for reviewed
  semantics**, no blocking defects and no missing evidence; accepted non-blocking Lightning-Core
  Excavator map-wording nit fixed after approval (prose only).
- `q192-02-snow-activated-creatures` — round 1 bundle SHA-256
  `3b6ce9477df19a80ca530f97d95b22f4c3a09f9667b7bc05ea870ff91dff7491`: **APPROVED for reviewed
  semantics**, no blocking defects and no missing evidence. Optional non-blocking nits
  accepted/deferred (Frostpeak rejection prose/annotation shared evidence, shared block-rejection
  and mixed-snow-payment coverage, Pilfering Hawk summoning-sickness shared tap-cost path). No
  delta review opened for this family.
- `q192-03-etb-exile-until-leaves` — round 1 bundle SHA-256
  `14e91067cf09fe9df2293dc42e60498420925309ad27aa28a3a3f6b40ba87961`: **CHANGES REQUIRED** for
  missing foreign entry-trigger target-choice rejection and Vault Guardsman foreign Convoke
  contributor rejection evidence. Fixed by adding
  `q192_exile_cards_reject_foreign_trigger_target_choice_and_convoke_contributors` and updated
  maps/focused manifest; shared-evidence citation nit corrected. Round 2 delta bundle SHA-256
  `88c532dfa77d489f9256f3f8eb880410b7f9ac9710af714f7359d986bb64cb3a`: **APPROVED for reviewed
  semantics**, no blocking defects and no missing evidence; accepted non-blocking nits preflight
  log citation and map prose trailing punctuation fixed (documentation/prose only), prior optional
  comment/attribution nits deferred.

All reviewers verified both bundle hashes/manifests and inspected sources/rulings, definitions/
maps, tests, harness scope, fingerprints/checklist and logs (inspection-only; execution evidence
inspected, not independently reproduced). Hard cap of two review rounds respected; no third round
opened. All post-approval changes were accepted evidence/wording/attribution nits only.

## Evidence

- Intended red (`evidence/20261218-105841-342-q192-red-canary.log`, exit 101): six exact
  simplest/hardest canaries failed with `MissingCard` while definitions were staged outside
  `data/` under `build/campaign/queue-v192/staging-ron/`.
- Green canaries (`evidence/20261218-111335-127-q192-green-canary.log`, exit 0): all six exact
  fully-qualified canary tests passed 1/1 on final content.
- Focused scenario green (`evidence/20261218-120501-243-q192-scenario-tests-round2.log`, exit
  0): **19/19** actual-card scenarios covering all 12 cards. Focused registry green
  (`evidence/20261218-112936-726-q192-registry-tests.log`, exit 0): **5/5** identity/shape/
  fingerprint tests.
- Preparation (`evidence/evidence-preparation.log`, exit 0): workspace formatting checks,
  canonical card IDs, card conformance, all 24 exact focused tests, authoring lint `-D warnings`,
  12 direct-RON maps with executable test references, and idempotent metadata Refresh. Earlier
  preparation attempts failed only at test-file rustfmt ordering and a Clippy `type_complexity`
  lint in the underfunded-cast test; both corrected and rerun passed. Metadata Refresh diff:
  12 fingerprint rows and 12 checklist flips plus count 7180 -> 7192 full (8 partial unchanged);
  no unrelated drift. `git diff --check` passed at freeze and gate.
- Queue-v192 local review/evidence directories retained under `build/campaign/queue-v192/`
  (round 1 and delta bundles preserved; no round 3).

## Next-session prep

The three-family session budget is reached; no fourth family was started. Read-only loose-shape
prep remains under `build/campaign/next/queue-v192-prep/` (`scan_loose.py`, `loose-ready.tsv`,
`loose-near-miss.tsv`, `loose-near-cards.tsv`) and older prep directories remain unverified.
Likely follow-up cohorts from the loose-ready pool (all unverified; revalidate against live
pinned bulk/rulings, registry, `CARDS.md`, `queue-exclusions.txt`, `blocked.tsv`, maps, partial
state and presentation ambiguity before selecting) include graveyard-return activated cards
(Blessed Ghoul, Clattering Augur, Talons of Wildwood), Aura/Flash/regen compositions (Blessing of
Leeches, Flowstone Embrace), artifact/flash/graveyard-return or loot compositions (Etherium
Astrolabe, Rummaging Wizard), and fixed-damage/ETB compositions (Meteorite,
Hierophant's Chalice, Pendulum of Patterns). Do not infer support from grouping or normalized text
alone; verify each clause against typed primitives, shipped analogues, exact costs/timing/
presentation and Commander legality. Next session should read live state from disk and expand
under `build/campaign/queue-v193/` if needed.
