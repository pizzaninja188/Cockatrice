# Handoff after queue-v162 (three families, sixteen cards)

## Result

Three ready families, sixteen cards, delivered on `card-campaign`:

- `q162-01-token-doubling` — Adrix and Nev, Twincasters; Exalted Sunborn; Bard, King of Dale (3).
- `q162-02-dies-return-grant` — Supernatural Stamina, Undying Malice, Feign Death, Infuse with
  Vitality, Pain 101 (5).
- `q162-03-library-reorder` — Inkfathom Divers, Sage of Epityr, Aven Fateshaper, Crystal Seer,
  Halimar Depths, Gilt-Leaf Seer, Index, Discombobulate (8).

Product commit `ef3f2f753f23ea743aedc4a365ea18cbfa8df902`.
`origin/card-campaign` matched that SHA after the push (and this delivery-record commit follows on
the same branch).

No engine, protobuf, relay or client file changed. The batch reused existing typed contracts:
`StaticAbilityDef::DoubleTokensCreatedUnderYourControl` with shipped Ward {2} Program, Warp cost
and draw replacement companions; `GrantTriggeredAbility { trigger: WhenSelfDies }` with
`ReturnTriggeredCard { reference: AbilitySource, from: [Graveyard], tapped: true }`, optional
entry counters, `GrantKeywords(Deathtouch)`, `PumpTarget(+2/+0)` and `GainLife(2)`; and private
`SpellEffectKind::LibraryPartition { count: N, top_min: N, top_max: Some(N), kind: Look }` held by
ETB triggers, activated abilities and spells.

## Batch gate

`verify-7625f9c5-1f72-4938-b9ce-6b73278800d9` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, run once for the three-family
batch:

**13,829 passed / 0 failed / 1 ignored across 21 suites.**

The gate included CardData, the dependency boundary, every package format check, all-target
Clippy and the full Rust suite. The count is exactly the prior 13,796 baseline plus the 33 new
q162 tests (29 scenario, 4 registry). No proto, relay or client change.

## Review

Round 1 used independent read-only reviewers against frozen bundles:

- `round1-review-bundle-q162-01-token-doubling` — SHA-256
  `ef66396908cac4f49d5ff3537c1d271b3935f4c7f2c0db527f656f3acf0f0145` — **APPROVED for reviewed
  semantics**.
- `round1-review-bundle-q162-02-dies-return-grant` — SHA-256
  `d0ee9731d4342263fb7f9163fbff2619973c9a84381c1bf0ec03dc1993e2e005` — changes required only for
  missing target-isolation evidence.
- `round1-review-bundle-q162-03-library-reorder` — SHA-256
  `1300f4c578ed577fb5d74ca167f635d28a8660b1775df40d9e8ee6f5d9b2205a` — **APPROVED for reviewed
  semantics**.

Family 2 delta: added focused scenario
`q162_dies_return_cards_affect_only_the_targeted_creature` and the untargeted sibling token
deathtouch assertion for Pain 101, and added the new scenario reference to each of the five
Family 2 review maps. Product semantics, RON definitions and existing expectations were
unchanged. `delta-review-bundle-q162-02-dies-return-grant` — SHA-256
`d2fabfcb468c8bdda65092e7ebfc817818c8e07f967471da126df21bc5f874e1` — was **APPROVED for reviewed
semantics**.

Accepted non-blocking documentation/evidence nits (no further product semantic or
test-expectation changes; no further review required). Evidence preparation predated the Family 2
delta maps/test; the full batch gate CardData Check validated the final reviewed tree.

## Evidence

- Queue expansion and revalidation: `build/campaign/queue-v162/scan_ready.py` (60 strict-ready
  cards; 16,095 near-miss cards across 14,692 shapes; 6 layout-ready),
  `revalidation.tsv` (16 cards, all `PASS`), `cards.tsv`, source/rulings snapshots and
  `selection.md`.
- Canary increments: simplest canaries red 0/3 (`q162-red-simplest-canaries.log`) then green 3/3
  (`q162-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q162-red-hardest-canaries.log`) then green 3/3 (`q162-green-hardest-canaries.log`).
- Focused final-byte green: scenario **29/29** (`q162-green-scenario.log`), registry **4/4**
  (`q162-green-registry.log`).
- Metadata Refresh once (`metadata-refresh.log`,
  `build/verification-logs/card-data-bdc55e1f-2644-47e1-98eb-2a17828bae37/`): sixteen normal-card
  fingerprint rows, five quoted-fragment rows and sixteen checklist flips (6,779 -> 6,795). No
  unrelated fingerprint or checklist drift.
- Presentation audit (`presentation-audit.log`) PASS `problems: 0`; direct-RON evidence
  preparation (`evidence-preparation.log`) PASS 4,412 maps and executable test references;
  formatting PASS for both packages; Clippy with `-D warnings` PASS; `git diff --check` PASS.
- Batch gate logs: `build/campaign/queue-v162/evidence/batch-gate.log` and `batch-gate.exit`
  (exit 0); full run under
  `build/verification-logs/verify-7625f9c5-1f72-4938-b9ce-6b73278800d9/`.

## Semantic notes

- Adrix and Nev, Exalted Sunborn and Bard, King of Dale use controller-scoped token doubling for
  every created-token event, preserving tapped/attacking characteristics, multi-kind creation and
  delayed sacrifices; Ward {2} pay/decline works; Exalted Sunborn's Warp exiles and grants the
  later cast; Bard's draw replacement doubles draws except the first successful own-draw-step draw
  and doubles amass Armies, with the unchosen 0/0 Army dying.
- All five dies-return grants apply only to the targeted creature (caster's or opponent's), return
  it tapped under its owner's control with exactly the printed counters, work once as a new
  object, expire at cleanup, fizzle on stale/noncreature targets without life gain, and do not
  return a targeted token; Infuse with Vitality gains 2 life once on resolution.
- All eight library-reorder cards use private `ChoiceKind::LibraryLook` with `public_reveal: None`
  and exact printed counts (4/4/4/4/3/2/5/4), `top_min == top_max == count`; companion clauses
  (Islandwalk, Flying, `{4}{U}` self-return/look, EntersTapped + blue mana, `{G},{T}`, counter
  then look, short library) are exercised, including stale/illegal Discombobulate targets.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
  surface changed beyond the existing private library-look prompt.

## Blocked

Capability issue **#559** filed for the source-bound owner-library top placement cohort: no typed
source-bound top-of-library move exists for an activated or triggered ability. The six Oracle IDs
(Sensei's Divining Top, Wayward Soul, Fencer Clique, Thalakos Mistfolk, Shivan Wumpus, Argothian
Wurm) were appended to `build/campaign/blocked.tsv`; none was retried. Existing `#515` through
`#558` blocked rows remain unchanged.

## State to resume from

Queue-v162 is delivered (three families/sixteen cards; this session's three-family cap is
reached). The remaining strict normal-layout ready pool is the remaining singleton/pair remnants
plus existing blocked groups; candidate next-session one-missing groups should be revalidated
against the current registry and pinned bulk. The `build/campaign/queue-v162/` selection, sources,
frozen review bundles and evidence are retained for audit.
