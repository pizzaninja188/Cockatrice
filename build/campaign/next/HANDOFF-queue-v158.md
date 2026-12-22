# Handoff after queue-v158 (three families, ten cards)

## Result

Three ready families, ten cards, delivered on `card-campaign`:

- `q158-01-adventure-vanilla-fronts` — Embereth Shieldbreaker // Battle Display, Garenbrig Carver //
  Shield's Might, Silverflame Squire // On Alert, Tuinvale Treefolk // Oaken Boon (4).
- `q158-02-life-per-creature` — Folk Medicine, Festival of Trokin, Peach Garden Oath (3).
- `q158-03-eldrazi-scion-etb` — Incubator Drone, Eldrazi Skyspawner, Scion Summoner (3).

Product commit: `47069dff302382b21144b6c3865128d02b2b8386`.
`origin/card-campaign` matched that SHA after the push.

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
`Layout::Adventure` with simple shipped Adventure effects, counted `GainLife` over
`BattlefieldCreatures`, and `Devoid` plus the registered `eldrazi_scion_c_1_1` token.

## Batch gate

`verify-7fb3103d-d1b4-40ce-9ce2-eac7b4204038` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family batch:

**13,740 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target Clippy
and the full Rust suite. The count is exactly the prior 13,724 baseline plus the sixteen new q158
tests (twelve scenario, four registry).

## Review

Round 1 used three independent read-only reviewers, one per family, dispatched together against
the frozen bundles. All three returned CHANGES REQUIRED with evidence/attribution findings and no
card-semantic defect:

- Adventure: red logs predated the final test bytes; On Alert's untap clause was a no-op on an
  already-untapped target; Shield's Might, On Alert and Oaken Boon lacked noncreature-target and
  stale-target/no-permission coverage; the registry test under-asserted their target schema; map
  fingerprint wording claimed rows the textless-front collector does not emit.
- Life-per-creature: red logs predated the final test bytes; the Festival of Trokin map wrongly
  cited the Peach Garden Oath zero-creature scenario.
- Eldrazi Scion: the three maps named the nonexistent `StaticAbilityDef::Devoid` instead of
  `CharacteristicDefiningAbility::Devoid`; Skyspawner and Incubator Drone did not actually assert
  the in-hand Devoid characteristic; red logs predated the final test bytes.

All findings were fixed, the tests and maps were re-frozen, and red/green evidence was regenerated
on the final bytes. Round 2 was a delta review of the fixes: **APPROVED** for all three families, no
blocking defects. Accepted non-blocking nits (no product change after approval): the pre-refresh
registry log is historical; the adventure noncreature probe uses a player rather than a noncreature
permanent; the adventure stable-shape wording is slightly broad; the life maps' optional primitive
navigation paths name the `Amount` wrapper; the Scion note cites CR 702.114a-e rather than the
current 702.114a.

Round-2 approved bundles:

- `review-bundle-q158-01-adventure-vanilla-fronts` — SHA-256
  `ce77279edf4c99097af40258a00a168f8d1ab7aa9f798a9c9237e50430c6a75f`.
- `review-bundle-q158-02-life-per-creature` — SHA-256
  `0e941f6677d7538ff892f1e9fffc6c805ff2aaf3d5d0b67f466fe6ea5bc57b19`.
- `review-bundle-q158-03-eldrazi-scion-etb` — SHA-256
  `3db875c1d51129798fa4bbd2a1cb73819d6f26fa2d7e18bd4e6bf50b6488fb5a`.

## Evidence

- Intentional red on the final test bytes with all ten definitions absent:
  `build/campaign/queue-v158/evidence/q158-red-scenario.log` (**0/12**; `MissingCard`/absent-
  characteristics symptoms) and `q158-red-registry.log` (**1/4** passed; the three definition-
  reading tests fail, while the source-metadata fingerprint contract test passes).
- Focused green on the same bytes: scenario **12/12**, registry **4/4**
  (`q158-green-scenario.log`, `q158-green-registry.log`).
- Metadata Refresh `card-data-644fff14-c5cd-4678-9e5a-9f3e0d939600`: six normal-card fingerprint
  rows and ten checklist flips (6,739 → 6,749). No unrelated drift. The four Adventure cards have
  no fingerprint rows because the pinned collector drops a multi-face card when any face has no
  Oracle text; `update-card-data.ps1 -Mode Check` passes and the completed maps cover the Adventure
  lines. No manual fingerprint row was invented.
- Formatting PASS for `tricerules-core` (4 targets) and `tricerules-cards` (9 targets);
  all-target Clippy with `-D warnings` PASS; `git diff --check` PASS.

## Semantic notes

- The four Adventure fronts are vanilla; each Adventure half is one simple shipped effect (destroy
  artifact, +2/+2, +2/+2 plus untap, or two +1/+1 counters). Casting an Adventure exiles the card
  with the front-face cast permission; a fizzled Adventure with no legal targets goes to the
  graveyard and creates no permission. On Alert can target an already-untapped creature and still
  pumps it, and untaps a tapped target.
- Festival of Trokin and Peach Garden Oath gain two life per creature you control as one life-gain
  event, counted as the spell resolves; Folk Medicine gains one per creature and has flashback
  `{1}{W}` that still exiles afterward and preserves the printed mana value.
- All three Scion cards are colorless under Devoid in hand and on the battlefield while keeping
  their mana-cost color identity; their entry trigger creates exactly one 1/1 colorless Eldrazi
  Scion whose sacrifice-for-{C} ability is a mana ability.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed.

## Blocked

No new blocker. `build/campaign/blocked.tsv` was not modified, and no listed Oracle ID was retried.
The existing `#557` Preparation, `#558` protection-quality and other blocked rows remain the same.

## State to resume from

Queue-v158 is delivered (three families, ten cards; the session's three-family cap is reached). The
remaining strict-ready normal pool is roughly the same ~54-card set of singleton/pair remnants plus
the already-blocked protection group. The alternate-layout remainder is the two-card keyword-only
Adventure pair Young Blue Dragon // Sand Augury and Young Red Dragon // Bathe in Gold (below the
3–5 multi-clause band). The next session should expand the queue again: candidate coherent
one-missing groups include the three 4/4 green Beast token spells (needs a new registered token
definition), the three second-from-top library spells, and the three "another artifact enters"
self-pump creatures; revalidate typed support and presentation before selecting. The
`build/campaign/queue-v158/` selection, sources, review bundles and evidence are retained for audit.
