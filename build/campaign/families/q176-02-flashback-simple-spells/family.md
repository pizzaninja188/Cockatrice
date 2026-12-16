# q176-02-flashback-simple-spells (4 cards)

## Selection

Queue-v176 family 2, four cards. The stable typed shape is a face-level
`flashback_cost: Some(...)` alternative graveyard cast plus one supported direct spell effect:
Homestead Courage (`PutCounters(PlusOnePlusOne)` then `GrantKeywords(Vigilance)` on a chosen
creature you control), Flaring Pain (`DamageCantBePreventedThisTurn`), Dreams of Laguna
(`LibraryPartition(kind: Surveil)` then `Draw`), and Faithful Mending (`GainLife`, `Draw`, then
private `Discard` of two cards). Shipped analogues: Firebolt/Geistflame/Artful Dodge face-level
flashback, Adamant Will/Due Diligence counter/keyword shape, Impractical Joke
`DamageCantBePreventedThisTurn`, Curate/Otherworldly Gaze Surveil, Nourish/Rejuvenate GainLife and
Faithless Looting draw-then-discard. No new typed contract, engine, protobuf, relay or client
change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v176/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v176/families/q176-02-flashback-simple-spells/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 203eb24c-f135-44e2-bdae-80b7b3d0fb15 | Homestead Courage | {W} | Sorcery | Put a +1/+1 counter on target creature you control. It gains vigilance until end of turn. / Flashback {W} |
| cad19ad2-3ea9-43f5-bb5a-b0793402fab0 | Flaring Pain | {1}{R} | Instant | Damage can't be prevented this turn. / Flashback {R} |
| e060bf7a-f266-40b4-9772-e243dcbf965b | Dreams of Laguna | {1}{U} | Instant | Surveil 1, then draw a card. / Flashback {3}{U} |
| b997a982-09e1-4ae1-a972-3c2e5f101e8c | Faithful Mending | {W}{U} | Instant | You gain 2 life, draw two cards, then discard two cards. / Flashback {1}{W}{U} |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Homestead Courage 6, Flaring Pain 8, Dreams of Laguna 6, Faithful Mending 6. The pinned rulings
confirm: a flashback spell is cast from its owner's graveyard for its alternative cost rather than
its mana cost, preserves the printed mana value, always follows timing restrictions based on card
type, can be cast even if put into the graveyard without having been cast (and during the turn's
priority after it arrives), and is exiled afterward whether it resolves, is countered or leaves
the stack in another way. Flaring Pain's 2004 rulings confirm that damage replacement/redirection
is unaffected and that "damage can't be prevented" overrides all prevention without making
prevention spells illegal.

## Rulings and rules

CR 702.34a-d and 601.2b (flashback alternative graveyard cost and exile after leaving stack),
CR 707.10/202.3 (printed mana value from mana cost), CR 115.1/601.2c/608.2b (Homestead Courage
target and stale target), CR 122.1/122.6 (one +1/+1 counter), CR 611.2a/613.1f/514.2 (vigilance
until cleanup), CR 615.12 (damage can't be prevented this turn), CR 701.25 (surveil 1), CR 121.1
(draw), CR 119.3/118.3 (gain 2 life), CR 701.9a-b and 402.2 (private hand discard of two cards),
and CR 608.2c (printed resolution order: gain, draw, discard; surveil then draw).

Every printed clause is **EXERCISED** by actual-card scenarios:

- Homestead Courage casts for {W}, adds one +1/+1 counter and vigilance, flashes back for {W} for a
  second counter, exiles, and its vigilance expires at cleanup while counters persist; it rejects
  an opponent target and underfunded normal/flashback casts and fizzles on a stale target without
  affecting a bystander (`q176_canary_flashback_simplest_homestead_courage_counters_and_vigilance`,
  `q176_flashback_spells_reject_opponent_targets_underfunded_casts_and_stale_targets`).
- Flaring Pain casts for {1}{R}, resolves into the graveyard, flashes back for {R} to exile, makes a
  pre-existing 3-point shield fail to prevent Lightning Bolt's full 3 damage without consuming the
  shield, and clears the prohibition at cleanup (`q176_flaring_pain_stops_prevention_and_flashbacks`).
- Dreams of Laguna casts for {1}{U}, parks the private Surveil 1 `LibraryLook` choice `(0..1)`
  showing only the top card, moves the chosen card to the graveyard before drawing the next card,
  then flashes back for {3}{U} (keep-top branch draws the kept card), exiles, and rejects a second
  flashback (`q176_canary_flashback_hardest_dreams_of_laguna_surveils_and_flashbacks`).
- Faithful Mending casts for {W}{U}, gains 2 life, draws two, and discards two through a private
  `HandCards` `(2..2)` choice, then flashes back for {1}{W}{U} for another 2 life/draw two/discard
  two, exiles and rejects reuse; it also rejects underfunded normal/flashback casts
  (`q176_faithful_mending_gains_draws_discards_and_flashbacks`,
  `q176_flashback_spells_reject_opponent_targets_underfunded_casts_and_stale_targets`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Homestead Courage | Adamant Will/Might of the Ancestors target effects + Firebolt face-level `flashback_cost` | Sorcery {W}, Flashback {W}; +1/+1 counter and vigilance on one controlled creature |
| Flaring Pain | Impractical Joke `DamageCantBePreventedThisTurn` + Firebolt `flashback_cost` | Instant {1}{R}, Flashback {R}; no damage target |
| Dreams of Laguna | Curate `LibraryPartition(kind: Surveil)` then `Draw` + Firebolt `flashback_cost` | Surveil 1 then Draw 1; Instant {1}{U}, Flashback {3}{U} |
| Faithful Mending | Faithless Looting draw-then-discard sequence + Nourish/Rejuvenate `GainLife` + Firebolt `flashback_cost` | Gain 2, Draw 2, Discard 2; Instant {W}{U}, Flashback {1}{W}{U} |

All 12 batch review maps cover every printed Oracle line and declare the typed effects, targeting
definitions, flashback costs and executable test references.

## Canaries and tests

- Simplest canary: **Homestead Courage** (`q176_canary_flashback_simplest_homestead_courage_counters_and_vigilance`).
- Hardest canary: **Dreams of Laguna** (`q176_canary_flashback_hardest_dreams_of_laguna_surveils_and_flashbacks`).
- Family tests: `q176_flaring_pain_stops_prevention_and_flashbacks`,
  `q176_faithful_mending_gains_draws_discards_and_flashbacks`,
  `q176_flashback_spells_reject_opponent_targets_underfunded_casts_and_stale_targets`.
- Registry: `mechanic_registry::q176_batch_a::q176_batch_identity_matches_the_pinned_bulk`,
  `q176_flashback_spells_match_printed_shapes`,
  `q176_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v176/evidence/q176-red-canaries.log`, exit 101, all 6
batch canaries missing card); simplest green 3/3 (`q176-green-simplest-canaries.log`, exit 0);
hardest green 3/3 (`q176-green-hardest-canaries.log`, exit 0); scenario green 20/20
(`scenario-tests.log`, exit 0); registry green 5/5 (`registry-tests.log`, exit 0); preparation
(`evidence-preparation.log`, exit 0) with all 25 exact tests, formatting, authoring lint and 12
map checks; metadata Refresh 12 rows/flips (`metadata-refresh.log`, exit 0).

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q176-02-flashback-simple-spells`, SHA-256
`f5e371a5c1914aa5cbfa2a5c3c851d2ffa149c12c6140073b53c3bb3d0678f31`: **changes required
(evidence only)**. No semantic or typed-definition defect was found; the four definitions, maps,
identities, fingerprints and assertions matched the pinned Oracle data and rulings. Required
evidence gap: the underfunded flashback branch rejected Homestead Courage for its empty target
list before reaching payment validation, so it did not isolate the unpaid flashback cost. Fixed by
supplying a legal controlled creature target for Homestead Courage in that underfunded flashback
branch; the comment-only ruling-date attribution in `faithful_mending.ron` was also corrected to
the pinned 2025-06-06 snapshot. Focused scenario 20/20, registry 5/5 and preparation (25 exact
tests, formatting, lint, 12 maps, refresh) reran green. Round 2 delta review of
`round2-delta-review-bundle-q176-02-flashback-simple-spells`, SHA-256
`597fdad00b5abfb0379cb11740c875c36337d87010e0c93370e4bc51d87b1fa8`: **approved for reviewed
semantics**, no blocking defects and no missing evidence; accepted non-blocking: none.

## Batch gate

`verify-5d4c0f3f-be25-416d-b351-80bc9975326a` PASS exit 0 via `build/campaign/run-final-gate.sh` on the reviewed committed tree,
one combined full gate covering `q176-01-protection-choice-spells`..`q176-03-cycling-two-spells`
(12 cards): Git diff check, CardData Check and dependency boundary, every package format check,
all-target Clippy and the full Rust suite. **14,158 passed / 0 failed / 1 ignored across 21
suites** (the 14,133 q175 baseline plus 25 new q176 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v176/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-5d4c0f3f-be25-416d-b351-80bc9975326a/summary.json`. Product commit
`029be729ebe76893b91fee555c0c814cbc53ee11`; remote `origin/card-campaign` matched that SHA after
the push.

## Acceptance

Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed beyond existing shared prompts/events. The combined batch gate passed as
recorded above.
