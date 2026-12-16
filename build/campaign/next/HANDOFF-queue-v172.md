# Handoff after queue-v172 (three families, nine cards)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q172-01-activated-sacrifice-damage` — Divebomber Griffin; Dive Bomber; Expendable Troops (3).
- `q172-02-rg-etb-return` — Horned Kavu; Sparkcaster; Shivan Wurm (3).
- `q172-03-opponent-or-planeswalker-damage` — Inferno Jet; Burning Fields; Searing Flesh (3).

Product commit `eac723ac1957b8b6682d627c047781db3fff44ae` (card definitions, review maps,
tests, presentation fingerprints and checklist metadata) was pushed to `origin/card-campaign`;
remote matched `eac723ac1957b8b6682d627c047781db3fff44ae` after the push. This delivery-record
commit follows on the same branch. The session's three-family budget is reached, so this run
stops here.

No production engine, protobuf, relay or client file changed. Only handwritten RON definitions,
nine review maps, two new test modules and their existing harness registrations, nine
fingerprint rows, nine checklist flips and the delivery records were added. All mechanics reuse
existing typed support:
- activated-sacrifice damage: `{T}, SacrificeSelf` activated ability with
  `DamageTarget(amount: 3|2|2, target: (kind: Creature, combat_role: AttackingOrBlocking))`,
  floating single-target prompt and printed Flying on Griffin/Dive Bomber;
- red-or-green ETB return: `WhenSelfEntersBattlefield` resolution program `ChoosePermanents(
  filter: any_of([Creature/You/Red, Creature/You/Green]), min: 1, max: 1)` then
  `ReturnToOwnersHand(subject: PreviousEffectObject)` on Horned Kavu, Sparkcaster and Shivan Wurm,
  plus Sparkcaster's second simultaneous entry trigger
  `DamageTarget(amount: 1, target: any_of([AnyPlayer, AnyPermanent[Planeswalker]]))` and Shivan
  Wurm's Trample;
- opponent-or-planeswalker damage: Sorcery `DamageTarget(amount: 6|5|7, target: any_of([
  OpponentPlayer, AnyPermanent[Planeswalker]]))` on Inferno Jet, Burning Fields and Searing
  Flesh, plus Inferno Jet's hand-zone Cycling `{2}` (`source_zone: Hand`, costs `[Mana("{2}"),
  DiscardSelf]`, effect `[Draw(count: 1)]`).

## Queue expansion and revalidation

`build/campaign/queue-v172/` revalidates the selected remaining pinned Commander-legal
normal-layout pool after the queue-v171 delivery, using the read-only `queue-v172-prep` leads.
`revalidation.tsv` records nine cards, all `PASS`; exact source/rulings snapshots live under
`queue-v172/families/<family>/`. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

No previously blocked Oracle ID was retried; no new blocker was found and `blocked.tsv` is
unchanged. The preliminary named-card ETB search lead (Screaming Seahawk, Avarax, Daru Cavalier,
Embermage Goblin, Andromedan Automatons, Legion Conquistador, Gathering Throng, Battalion Foot
Soldier, Squadron Hawk, Nesting Wurm, Skyshroud Sentinel, Howling Wolf) was not selected this
round; its any-number/up-to-three bounds still need dedicated support revalidation before
admission.

## Batch gate

`verify-c2c533ca-ed55-4fa3-ad0c-f771d60ba0f9` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q172-01-activated-sacrifice-damage`..`q172-03-opponent-or-planeswalker-damage`
(9 cards): CardData, the dependency boundary, every package format check, all-target Clippy and
the full Rust suite. **14,043 passed / 0 failed / 1 ignored across 21 suites** (the 14,020
baseline plus 23 new q172 tests: 18 scenario, 5 registry). Logs:
`build/campaign/queue-v172/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-c2c533ca-ed55-4fa3-ad0c-f771d60ba0f9/summary.json`.

Gate recovery: attempt 1 stopped in the environment preflight with 9.9 GiB free against the
10.0 GiB requirement; `cargo clean --profile dev` reclaimed 29.5 GiB as documented. Attempt 2 was
interrupted externally during the cold Rust test build by the shell timeout; the attempted
retry on unchanged content (attempt 3) passed exit 0. Logs for the first two attempts are
retained as `batch-gate-attempt1.log` / `.exit` and
`batch-gate-attempt2-killed-by-shell-timeout.log`.

## Review

Round 1 used independent read-only reviewers against three frozen bundles:

- `round1-review-bundle-q172-01-activated-sacrifice-damage` — SHA-256
  `f7e2a82a7353c1bf207eadaeb5e3844d17bd2814c38726b66d429f5dbec285d0` — **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
  reviewer verified the manifest and all 54 file hashes, recomputed fingerprints, and traced
  costs, combat-role targeting, exact damage and stale-target paths.
- `round1-review-bundle-q172-02-rg-etb-return` — SHA-256
  `ec3778372d30aa61e3ba2c3081d8fed33743a51fd65078240eb927ad69f66191` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. The reviewer verified the
  manifest, pinned bulk/rulings (1/2/1), recomputed fingerprints, and traced return-program
  filtering, singleton selection, trigger ordering, damage targeting and stale-target behavior.
  Accepted non-blocking observations (no product bytes changed): singleton return assertions
  accept either engine auto-selection or a prompt (engine confirms auto-selection and the return
  outcome is asserted); the owner-hand versus controller-hand distinction is not separately
  scenario-tested with a cross-owner controlled creature, while the typed primitive and consumer
  resolve by object owner.
- `round1-review-bundle-q172-03-opponent-or-planeswalker-damage` — SHA-256
  `cf677953498b0798df02cc891b6b9199a0189661d236e086d20455af22d9fda2` — **APPROVED for reviewed
  semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
  reviewer verified the manifest and 54 file hashes, pinned bulk/rulings (0 each), recomputed
  fingerprints, target legality/planeswalker behavior, stale-target fizzling and Inferno Jet
  cycling.

No semantic rework and no delta round was required. All three frozen bundles remain the reviewed
product bytes in commit `eac723ac1957b8b6682d627c047781db3fff44ae`.

## Evidence

- Canary red (`queue-v172/evidence/q172-red-canaries.log`, exit 101): all six simplest/hardest
  canaries failed with `MissingCard` before any q172 definition existed (0 passed / 6 failed).
  Focused simplest green (`q172-green-simplest-canaries.log`, exit 0): **3/3**; focused hardest
  green (`q172-green-hardest-canaries.log`, exit 0): **3/3**.
- Final focused green after all nine definitions: scenario **18/18**
  (`q172-green-scenario.log`, exit 0) and registry **5/5** (`q172-green-registry.log`, exit 0).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 23 exact focused tests, authoring lint with
  `-D warnings`, 9 direct-RON review maps with executable test references, and idempotent
  metadata Refresh. The first preparation attempt failed only on test-file formatting and is
  retained as `evidence-preparation-attempt1.log` / `.exit`.
- Metadata Refresh (`metadata-refresh.log`, exit 0; idempotent repeat inside preparation): nine
  fingerprint rows and nine checklist flips; no unrelated fingerprint, fragment or checklist
  drift.
- Presentation audit (`presentation-audit.log`, exit 0): PASS `problems: 0`; `git diff --check`
  PASS (`diff-check.log`, exit 0); map-evidence subset PASS for the nine maps
  (`map-evidence-subset.log`, exit 0).

## Semantic notes

- Activated sacrifice damage: all three cast at exact printed costs (`{3}{W}{W}`, `{3}{W}`,
  `{1}{W}`), keep their printed 3/2, 2/2 and 2/1 bodies and Flying on the first two only. The
  ability pays tap and sacrifice as costs (source already in the graveyard on activation), deals
  exactly 3/2/2 damage to one attacking or blocking creature of any controller, rejects
  missing/idle/player targets and tapped sources atomically, and fizzles on a stale target after
  costs were paid.
- Red-or-green ETB return: all three cast at exact printed costs (`{R}{G}`, `{2}{R}{G}`,
  `{3}{R}{G}`), keep their printed bodies and Trample on Shivan Wurm. The return trigger is not
  targeted, resolves after the source leaves, offers only your red or green creatures (including
  the source), excludes blue/colorless/opponent-controlled creatures and returns to owner's
  hand. Sparkcaster orders both simultaneous entry triggers in either controller-chosen order;
  its damage trigger targets any player (including the controller) or any planeswalker
  (including a controlled one), rejects creatures, deals 1 damage and fizzles on a stale
  planeswalker target.
- Opponent-or-planeswalker damage: all three Sorceries cast at exact printed costs (`{5}{R}`,
  `{4}{R}`, `{6}{R}`) and deal exactly 6/5/7 damage to a target opponent or any planeswalker
  (controlled or opposing); the controller and creatures are rejected atomically, stale
  planeswalker targets fizzle without player damage, and Inferno Jet's Cycling `{2}` is a
  hand-zone `{2}` + discard-self activated ability that draws exactly one card and leaves the
  opponent's hand unchanged.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information client
  or physical-identity surface changed beyond existing shared combat/damage/trigger/choice prompts.

## State to resume from

Queue-v172 is delivered (three families/nine cards; three-family cap reached). Worktree is on
`card-campaign` at this delivery record. Read-only next-queue preparation from the current
registry is under `build/campaign/next/queue-v173-prep/` with `README.md`, `scan_ready.py`,
`scan.log`, `all-ready.tsv` (30 strict-ready rows), `near-miss.tsv` (16,020 cards across 14,668
shapes) and `layout-ready.tsv` (6 layout rows). Re-scan/revalidate against the live registry,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and updated `blocked.tsv` before
selecting; expand under a fresh `build/campaign/queue-v173/` directory. The `build/campaign/queue-v172/`
selection, sources, review bundles and evidence are retained for audit.
