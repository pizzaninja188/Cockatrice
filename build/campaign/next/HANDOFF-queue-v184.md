# Handoff after queue-v184 (three families, 18 cards)

## Result

Three ready families, 18 cards, delivered on `card-campaign`:

- `q184-01-attack-flying-grant` (4) — Trained Condor; Heavenly Qilin; Trusted Pegasus;
  Roc Charger.
- `q184-02-dies-simple-effects` (7) — Tattered Mummy; Blistergrub; Sell-Sword Brute;
  Smoldering Efreet; Youthful Scholar; Bogardan Firefiend; Infectious Host.
- `q184-03-etb-team-pump-and-keywords` (7) — Viashino Firstblade; Minotaur Skullcleaver;
  Dawnfeather Eagle; Angel of the Dawn; Drogskol Shieldmate; Loxodon Sergeant;
  Thundering Ceratok.

Product commit `88921acf4940e2afb07f9a66a7cb786297aae9de` (18 card definitions, 18 review maps,
two new test modules and their existing harness registrations, 18 presentation fingerprint rows
and 18 checklist flips) was pushed to `origin/card-campaign`; `git ls-remote` verified the remote
at that SHA. This delivery-record commit follows on the same branch. The session's three-family
budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- Attack-flying grants (4): one `WheneverSelfAttacks { minimum_other_attackers: 0 }` trigger with
  one targeted `GrantKeywords([Flying])` until end of turn. Trained Condor/Heavenly Qilin target
  another controlled creature (`controller: You`, `excluded_objects: [Source]`); Trusted Pegasus/
  Roc Charger target a currently attacking creature without flying (`combat_role: Attacking`,
  `excluded_keywords: [Flying]`). Exact target-scope rejection, mandatory-target no-legal-target
  removal, stale-target fizzle, combat/cleanup expiry and printed bodies/costs/flying are tested.
- Dies simple effects (7): `WhenSelfDies` with one simple typed instruction — each opponent loses
  2 life (Tattered Mummy, Blistergrub; Blistergrub also printed Swampwalk `Evasion::Landwalk`),
  deal 2 damage to controller (Sell-Sword Brute, Smoldering Efreet), draw two (Youthful Scholar),
  deal 2 damage to target creature (Bogardan Firefiend; one required creature target and 2004-10-04
  ruling), target player loses 2 life (Infectious Host; any player). Two- and three-player source-
  controller-relative scopes, controller-vs-opponent effects, target legality, stale-target
  fizzle, no-legal-target removal and exile-is-not-dying are tested.
- ETB team pump/keyword grants (7): `WhenSelfEntersBattlefield` with printed self pump +2/+2 or
  +2/+0 (Viashino Firstblade, Minotaur Skullcleaver), controlled-team `PumpAll` +1/+1 and
  `GrantKeywordsAll` vigilance including self (Dawnfeather Eagle, Angel of the Dawn), other
  controlled `PumpAll` +0/+1 (Drogskol Shieldmate), other controlled vigilance (Loxodon Sergeant)
  or trample (Thundering Ceratok). Fixed-at-resolution affected set (later entrants/opponents
  excluded), "other" exclusion, printed keywords, cleanup expiry and the 2019-05-03 Loxodon
  Sergeant vigilance-after-attack-does-not-untap ruling are tested.

## Queue expansion and revalidation

Queue-v183 was already delivered at the starting head. This session created
`build/campaign/queue-v184/` and revalidated all 18 selected cards against the live pinned state
and registry/map/CARDS/exclusions/blocked snapshots. All 18 revalidation checks `PASS`
(`revalidation.tsv`); exact source JSON and pinned-ruling snapshots live under
`build/campaign/queue-v184/families/<family>/`; `cards.tsv` and `selection.md` retain exact pinned
print lines. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and rulings
`84f4c793e6d4f6256206b915da007111e1a445fe7cad99147802086454e8a95d`. No previously blocked Oracle
ID was retried; `blocked.tsv` is unchanged and no new blocker or issue was created.

## Batch gate

`verify-17712eb6-8861-4e7d-8e3a-781d432b6620` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q184-01-attack-flying-grant`..`q184-03-etb-team-pump-and-keywords` (18 cards): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy and
the full Rust suite. **14,372 passed / 0 failed / 1 ignored across 21 suites** (the 14,346 q183
baseline plus 26 new q184 tests: 21 scenario, 5 registry). Logs:
`build/campaign/queue-v184/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-17712eb6-8861-4e7d-8e3a-781d432b6620/summary.json`. Customer-facing
manual/GUI acceptance is **N/A** for all three families (no new interactive, networking, privacy or
physical-identity surface beyond existing shared casting/combat/target/trigger/life/zone display).

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a
single message (whole batch frozen first; each bundle contains all 18 RON/maps, shared tests/docs/
evidence and the family's source/rulings/family record):

- `q184-01-attack-flying-grant` — round 1 bundle
  `round1-review-bundle-q184-01-attack-flying-grant`, SHA-256
  `3f235af3608e2248e40052bf2e80f8adbfbe187d2ac88f5ab53c0b89dfe6f71b`: **changes required** —
  (1) map fixture text said generic "printed 1/3 or 2/2 body", misstating Trained Condor's 2/1;
  (2) family-1 actual-card scenarios lacked explicit bystander/source zone and hand/library/
  graveyard preservation assertions. Fixed: per-card printed body text in all four maps and
  `gen_maps.py`; explicit battlefield/zone-count/life preservation assertions added across cast,
  target-scope, no-legal-target, cleanup-expiry and stale-target scenarios as applicable (cast
  asserts opponent zone counts and bystander/source battlefield preservation; cleanup-expiry
  asserts battlefield/zone-count preservation only because combat changes life totals). Focused
  scenario tests (21/21) and preparation rerun green. Round 2 delta bundle
  `round2-delta-review-bundle-q184-01-attack-flying-grant`, SHA-256
  `3c1769a2d3220db3fc1ded496bce1bc7e4cb4b87c602c06ad44a4b69928296c7`: no card-definition, map,
  test-semantics, identity or evidence-execution defect; verdict "changes required" solely for two
  evidence-wording overclaims in the delta narrative/family record. Accepted as evidence-only nits
  under the two-round policy and corrected in the live family record (no test, map, RON or
  semantic change; frozen delta bundle preserved as inspected; no third review opened).
- `q184-02-dies-simple-effects` — round 1 bundle
  `round1-review-bundle-q184-02-dies-simple-effects`, SHA-256
  `77777d0bd22f139d3cd11ff7834722413e1f40c62f0477b9e094dbc6b30acfbf`: **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking observation: the
  individual simplest/hardest canary log labels predate the final 21-test tree; the aggregate
  canary log and preparation log cover the frozen 26-test set.
- `q184-03-etb-team-pump-and-keywords` — round 1 bundle
  `round1-review-bundle-q184-03-etb-team-pump-and-keywords`, SHA-256
  `7237d2e05288a3864f44a39166495ce848771b1cb3289e164c879fa59c91f941`: **approved for reviewed
  semantics**, no blocking defects or missing evidence; no optional improvements.

Only two review rounds were used for the batch; no third round was needed.

## Evidence

- Canary red (`queue-v184/evidence/q184-red-canaries.log`, exit 101): historical pre-definition
  run; all six simplest/hardest canaries failed with `MissingCard` (0 passed / 6 failed).
- Simplest green (`q184-green-simplest-1.log`..`-3.log`, exit 0): each exact fully-qualified
  canary run `1 passed; 0 failed` (3/3 aggregate). Hardest green
  (`q184-green-hardest-1.log`..`-3.log`, exit 0): each `1 passed; 0 failed` (3/3 aggregate). All
  six canaries green (`q184-green-canaries.log`, exit 0): 6/6.
- Focused final scenario green (`scenario-tests.log`, exit 0): **21/21** actual-card scenarios
  covering all 18 cards. Focused registry green (`registry-tests.log`, exit 0): **5/5**
  identity/shape/fingerprint tests.
- Preparation (`evidence-preparation.log`, exit 0): workspace formatting checks, canonical card
  IDs, card conformance, all 26 exact focused tests, authoring lint `-D warnings`, 18 direct-RON
  review maps with executable test references, and idempotent metadata Refresh. Metadata Refresh
  (`metadata-refresh.log`, exit 0): 18 fingerprint rows, 18 checklist flips and generated
  implemented-count update (7075 -> 7093 full; 8 partial unchanged); no unrelated fingerprint,
  fragment, exception or checklist drift. `git diff --check` PASS at freeze.
- `blocked.tsv` unchanged; no new blocker or issue created. Queue-v184 local review/evidence
  directories retained under `build/campaign/queue-v184/` (round 1 bundles and F1 round 2 delta
  bundle preserved).
- During review, read-only prep for the next queue was written under
  `build/campaign/next/queue-v185-prep/` (`scan.log`, `all-ready.tsv`, `near-miss.tsv`,
  `layout-ready.tsv`, notes): fresh scan after delivery reports 29 strict-ready rows, 14,571
  near-miss shapes, 15,878 near-miss cards, 8 layout-ready rows. Unverified prep only, not selected
  or revalidated.

## Next-session prep

The three-family budget is reached; no fourth family was started. Next session should read live
state from disk, revalidate remaining candidates against the pinned bulk and live registry/CARDS/
blocked/exclusions, and expand under a new `build/campaign/queue-v185/` directory if fewer than 3
ready families remain in the latest queue selection, using the unverified `queue-v185-prep` scan
as a starting point.
