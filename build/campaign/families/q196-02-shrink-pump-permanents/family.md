# q196-02-shrink-pump-permanents (3 cards)

Queue-v196 family 2 (multi-clause composition, 3 cards). All three are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v196/families/q196-02-shrink-pump-permanents/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v196/revalidation.tsv`
(3 PASS). Pinned ruling counts: Flowstone Embrace 1 (2007-05-01), Flowstone Hellion 1
(2004-10-04), Storm God's Oracle 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Flowstone Embrace | 18a45b81-1946-4be6-8f2c-8c21d11c86f8 | Enchant creature / {T}: Enchanted creature gets +2/-2 until end of turn. | `tricerules/tricerules-cards/data/flowstone_embrace.ron`; `authoring/review-maps/flowstone_embrace.json` |
| Flowstone Hellion | 69ea4ef2-794d-4c76-904f-0435b0efd6a0 | Haste / {0}: This creature gets +1/-1 until end of turn. | `.../data/flowstone_hellion.ron`; `.../review-maps/flowstone_hellion.json` |
| Storm God's Oracle | 21613fac-d959-44ba-9bcb-0a30b5e6545e | {1}: This creature gets +1/-1 until end of turn. / When this creature dies, it deals 3 damage to any target. | `.../data/storm_gods_oracle.ron`; `.../review-maps/storm_gods_oracle.json` |

## Typed semantics and shipped analogues

- **Flowstone Embrace**: `Enchantment — Aura` for `{1}{R}`; `AuraAttach` with default creature
  target (controller/owner Any); activated ability line 2 costs `[Tap]` and is
  `PumpTarget(power: 2, toughness: -2, subject: EffectSubject::AttachedObject)`. Copied from
  Flowstone Blade's attached-object pump with the printed `{T}` cost rather than `{R}`. CR 303.4a,
  113.7a/113.10a, 602.1/602.2, 118.3, 611.2a/613.4c, 514.2, 704.5f/704.5m. Pinned 2007-05-01
  ruling: the ability is the Aura's, not the creature's, and only the Aura's controller may
  activate it — **exercised** by the foreign-player activation rejection (pool, zone, tapped
  state and P/T preserved) and the controller's own activation.
- **Flowstone Hellion**: 3/3 Hellion Beast for `{4}{R}` with `keywords: [Haste]`; activated line
  2 costs `[Mana("{0}")]` and is `PumpTarget(power: 1, toughness: -1, subject: Source)`, copied
  from Flowstone Shambler. CR 702.10a-b, 602.1/602.2, 118.3, 611.2a/613.4c, 704.5f, 514.2.
  Pinned 2004-10-04 ruling: a resolution putting toughness to zero sends the creature to the
  graveyard as a state-based action before further activations — **exercised** by the three
  activations to 6/0, immediate graveyard placement, and the rejected further activation.
- **Storm God's Oracle**: `Enchantment Creature — Human Shaman` 1/3 for `{1}{U}{R}`; activated
  line 1 `[Mana("{1}")]` → `PumpTarget(+1/-1, Source)`; triggered line 2 `WhenSelfDies` →
  `DamageTarget(amount: Fixed(3), target: {kind: AnyTarget})` with one shared 1/1 target group
  (Footlight Fiend dies any-target shape). CR 602.1/602.2, 118.3, 611.2a/613.4c, 704.5f,
  603.6c/700.4, 115.1/115.4, 120.3 and 608.2b. No pinned ruling.

No new typed contract, primitive, keyword or presentation shape was added. The family has no
private hidden-zone or interactive surface beyond shared pump/Aura/dies-trigger behavior;
manual/GUI acceptance is **N/A**.

## Actual-card evidence

Scenario and registry modules and registrations as in the family-01 record.

- `q196_canary_shrink_simplest_flowstone_hellion`: casts for `{4}{R}` as 3/3 Haste, pays `{0}`
  with zero mana for +1/-1 to 4/2, and expires at cleanup to 3/3.
- `q196_canary_shrink_hardest_storm_gods_oracle`: casts for `{1}{U}{R}` as 1/3 Enchantment
  Creature, pays `{1}` for +1/-1, dies at zero toughness after further activations, and its dies
  trigger deals exactly 3 to the chosen opponent.
- `q196_flowstone_embrace_pumps_only_the_enchanted_creature`: cast/attach for `{1}{R}`, tap only
  the Aura for +2/-2 on the enchanted 6/4 only (bystander untouched), tapped re-activation
  rejected, cleanup expiry; foreign-player activation rejection with full foreign pool per the
  2007 ruling; illegal player/land targets and missing-generic/missing-red casts rejected
  atomically; pumping a 2/2 to toughness zero sends both creature and unattached Aura to the
  graveyard.
- `q196_flowstone_hellion_zero_toughness_and_haste`: exact `{0}` activations through 4/2 and 5/1
  to 6/0 with immediate state-based death and rejected later activation; Haste lets the
  just-cast summoning-sick creature attack; a source that leaves after activation fizzles the
  source-bound pump cleanly.
- `q196_storm_gods_oracle_pump_dies_trigger_scope_and_stale`: Enchantment Creature types and body
  plus pump cleanup expiry; dies trigger damages a creature lethally, removes exactly 3 loyalty
  from a planeswalker, and fizzles without damage when its chosen target is bounced in response;
  Swords to Plowshares exiles it without a dies trigger (and gains the controller 1 life for
  power 1).
- `q196_shrink_pump_cards_reject_underfunded_scope_and_foreign_activations`: Flowstone Embrace
  underfunded cast; Flowstone Hellion underfunded and missing-red casts plus foreign activation;
  Storm God's Oracle missing-generic, missing-blue and missing-red casts plus foreign activation;
  all preserve pools, zones, P/T and stack.
- `q196_shrink_pump_cards_source_left_resolution`: Flowstone Embrace destroyed by Naturalize in
  response still applies its pending `+2/-2` to the creature it last enchanted (6/4 → 8/2,
  expiring at cleanup; CR 303.4m/608.2h and the Shiv's Embrace analogue from q126); Murdering
  Storm God's Oracle in response to its pump still resolves the dies trigger for 3 damage and
  fizzles the source-bound pump.
- `q196_all_cards_reject_underfunded_casts_atomically`: shared matrix covers all three casts.
- Registry: `q196_batch_identity_matches_the_pinned_bulk`, `q196_cards_fingerprint_match_pinned_oracle_text`,
  `q196_shrink_pump_shapes` assert exact printed identity, single-face fingerprints, Flowstone
  Embrace AuraAttach/Tap/+2/-2 AttachedObject, Flowstone Hellion Haste/{0}/+1/-1 Source, and
  Storm God's Oracle {1}/+1/-1 Source plus WhenSelfDies DamageTarget(3, AnyTarget).

## Presentation and evidence

Review maps cover every normalized Oracle line with the exact typed paths; no `Fallback`, no
token dependencies. The cards contribute three fingerprint rows matching pinned normalized text.
Focused evidence: red canary `.../20261218-210414-q196-red-canary.log` (exit 101, all six batch
canaries including both shrink canaries missing-card failures); green canary
`.../20261218-211152-q196-green-canary.log` (exit 0, 6/6); post-fix focused scenario
`.../20261218-223929-q196-scenario-tests-post-review-fix.log` (exit 0, 22/22; round-1 scenario
log `20261218-221054-q196-scenario-tests.log` retained); post-fix preparation
`prepare-card-batch-709906d9-97b3-41e0-90e7-067eaa7d5934` / `card-evidence-56f786ff-04ea-4208-b709-a21751ca6306`
(exit 0; all 27 tests, format, IDs, conformance, authoring lint, 11 maps, idempotent Refresh;
round-1 preparation `prepare-card-batch-06892a45-d7da-49f3-8991-8363c18b20ea` retained).
Metadata Refresh `card-data-61fe5ff5-8e86-444f-9d24-920a6c4883dd` added 14 batch fingerprint rows
and 11 checklist flips (7227 → 7238 full, 8 partial unchanged), no unrelated drift.
`git diff --check` passed at freeze.

## Review and delivery

Round 1 review (`round1-review-bundle-q196-02-shrink-pump-permanents`, bundle SHA-256
`e09d2c7f9e79314937cedef866be26c54b38387e54456197a18099385614cfaa`): **changes required** for one
blocking correctness defect (definitions, registry coverage and other scenario paths otherwise
clean): the Flowstone Embrace source-left subcase expected a fizzle when the Aura was moved by a
direct state helper, contrary to CR 113.7a/303.4m/608.2h and the Shiv's Embrace last-known-attached
analogue. Fixed by destroying the Aura with Naturalize in response through the real zone-change
path and asserting `+2/-2` on the last-enchanted 6/4 (8/2, expiring to 6/4 at cleanup); updated
the Flowstone Embrace map/record/review-brief wording. Optional non-blocking nits: Flowstone
Embrace targeting only own creature (AuraAttach controller/owner Any is asserted in registry
shape), explicit stack-empty assertions in some illegal-cast subcases, and map wording — left
deferred as non-blocking.

Round 2 delta review (`round2-delta-review-bundle-q196-02-shrink-pump-permanents`, bundle SHA-256
`b5b5e733f1c3642ef6d13ba93cd5284d14c0a17fd100149be1ba6f23326bb9d4`): **approved for reviewed
semantics (delta)**, no blocking defects or missing evidence. Accepted non-blocking delta nits:
the family record now cites the post-fix scenario log
`.../20261218-223929-q196-scenario-tests-post-review-fix.log` and preparation
`prepare-card-batch-709906d9-97b3-41e0-90e7-067eaa7d5934` / `card-evidence-56f786ff-04ea-4208-b709-a21751ca6306`
as current evidence; the delta brief's “all other maps unchanged” wording omitted one
Final combined batch gate on the unchanged committed product tree `f216e67831e79ce105b8f1827c4989e3264a9b1e`
via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-6563df73-e29a-4872-b16d-8c6fc98b0d96` PASS exit 0:
  `build/campaign/queue-v196/evidence/gate-batch-v196.log` / `.exit`, summary
  `build/verification-logs/verify-6563df73-e29a-4872-b16d-8c6fc98b0d96/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,644 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,617 q195 baseline plus 27 new q196 tests: 22 scenario, 5 registry).
  The combined gate covers `q196-01-adventure-utility-spells`,
  `q196-02-shrink-pump-permanents` and `q196-03-cost-reduction-compositions` (11 cards).
  A first attempt failed preflight with 9.0 GiB free versus the 10.0 GiB reserve; it is retained
  as `build/campaign/queue-v196/evidence/gate-batch-v196-attempt1-env-free-space.log` / `.exit`.
  `cargo clean --profile dev` freed 30 GiB as documented disk recovery, after which the gate
  passed on the unchanged committed tree. Product commit `f216e67831e79ce105b8f1827c4989e3264a9b1e`
  was pushed to `origin/card-campaign`; `git ls-remote` verified that remote SHA. Manual/GUI
  acceptance: **N/A** (shared engine surfaces only; no new interactive, networking, privacy or
  physical-identity path).
