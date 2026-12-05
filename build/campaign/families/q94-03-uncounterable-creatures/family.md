# 03-uncounterable-creatures — four printed "This spell can't be countered" bodies

- Queue: `build/campaign/queue-v94` (ignored; this tracked record is the delivery evidence).
- Cards: 4.
- Band: multi-clause composition (3–5).
- Status: **in progress**.

## Typed shape and analogue

Each card prints `This spell can't be countered.` plus printed keyword and/or protection lines. The
payload is `StaticAbilityDef::SpellCannotBeCountered` — **Blurred Mongoose**, **Scragnoth**, **Terra
Stomper**, **Surrak, Elusive Hunter**, **Dovin's Veto**, **Last Word**, **Supreme Verdict**,
**Inevitable Defeat**, **Long Goodbye**, **Out Cold**, **Slice from the Shadows**, **Suspicious
Detonation**, **Void Rend** and **Wreak Havoc** already carry it, and `q64_batch_a` executes the
counter attempt for three creatures.

| Card | Oracle ID | Cost | Printed lines | Body | Rulings |
|---|---|---|---|---|---|
| Skylasher | `153a4c11-e75f-46d7-b684-17d500ea13e6` | `{1}{G}` | Flash; uncounterable; Reach, protection from blue | 2/2 | 0 |
| Carnage Tyrant | `8c411f4e-a091-447c-9450-d895b10b4985` | `{4}{G}{G}` | uncounterable; Trample, hexproof | 7/6 | 0 |
| Great Sable Stag | `d6dbb83d-3215-4446-8480-8f1bf8cf2938` | `{1}{G}{G}` | uncounterable; protection from blue and from black | 3/3 | 2 |
| Hit-Monkey | `e27d1993-8d83-449d-8a64-8b66086db995` | `{3}{G}` | uncounterable; Reach, vigilance, deathtouch, hexproof, haste | 3/3 | 0 |

**Great Sable Stag is the trap.** It is the only card in the batch with *two* protected colors
(`protections: [Color(Blue), Color(Black)]`) and the only one with no printed keyword line at all.
Its `SpellCannotBeCountered` static is line 1 and its protection is line 2, so the two presentation
nodes cover both printed lines and nothing else.

**Hit-Monkey is the ordering trap.** The card's five keyword lines print in the order Reach,
vigilance, deathtouch, hexproof, haste, and the authored vector is in that order. The loader does not
sort keywords, so authored order is what reaches the face; note that `Keyword` derives `Ord` in a
*different* order (Reach, Vigilance, Haste, Deathtouch, Hexproof), so sorting would actively
contradict the printed line. Skylasher shows the rule is "match the printed line", not "match the
line numbers": its vector is `[Reach, Flash]` because line 1 prints Flash and line 3 prints Reach.

## Exact Oracle text (pinned bulk)

- Skylasher — `Flash` / `This spell can't be countered.` / `Reach, protection from blue`
- Carnage Tyrant — `This spell can't be countered.` / `Trample, hexproof`
- Great Sable Stag — `This spell can't be countered.` / `Protection from blue and from black (This creature can't be blocked, targeted, dealt damage, or enchanted by anything blue or black.)`
- Hit-Monkey — `This spell can't be countered.` / `Reach, vigilance, deathtouch, hexproof, haste`

All four are Commander-legal, normal layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple (mana cost, type line, power, toughness, Oracle text) in both pins,
present in `build/campaign/source/cards-validation.xml`, absent from the live registry, review maps
and `partial-cards.tsv`, unchecked in `CARDS.md` at admission (the refresh flips all four to `[x]`),
and absent from `blocked.tsv` and `queue-exclusions.txt`. See
`build/campaign/queue-v94/revalidation.tsv`.

## Pinned rulings

Two of the four extracts are empty. **Great Sable Stag** has two pinned 2009-10-01 rulings:

1. "Great Sable Stag can be targeted by spells that try to counter it (such as Cancel). Those spells
   will resolve, but the part of their effect that would counter Great Sable Stag won't do anything.
   Any other effects those spells have will work as normal."
2. "Although the reminder text doesn't say so, Great Sable Stag also can't be equipped by blue or
   black Equipment."

Ruling 1 is the shipped `SpellCannotBeCountered` contract exactly as Scragnoth's own 2004-10-04
rulings state it, and it is what the counter-attempt scenario asserts (the counterspell still goes
to the graveyard; the creature stays). Ruling 2 is protection: CR 702.16c covers Auras (put into their owners' graveyards) and CR 702.16d
covers Equipment (become unattached but stay on the battlefield). Sabertooth Nishoba's two-color
protection already models the same protection quality check. Neither needs new support.

## Copy-from and differences

Copy `terra_stomper` for the uncounterable static plus keywords, `scragnoth` for the
uncounterable-plus-protection shape, and `sabertooth_nishoba` for multi-color protection. Differences:
one card prints Flash on line 1 above the uncounterable line (Skylasher), one prints no keyword line
at all (Great Sable Stag), one prints five keywords (Hit-Monkey), and all four print the
uncounterable line at different positions (2, 1, 1, 1).

## Rules evidence

CR 113.6g (an ability that says a spell can't be countered functions on the stack) and CR 701.6
(countering) are the payload. CR 702.16a-b (protection) is the rider on two cards; CR 702.8 (flash),
702.17 (reach), 702.11a-b (hexproof), 702.19 (trample), 702.2 (deathtouch), 702.10 (haste) and
702.20 (vigilance) are the printed keyword lines.

## Semantic evidence

- `scenario q94_batch_a::q94_uncounterable_canary_simplest_skylasher_resists_a_counter_and_keeps_protection`
- `scenario q94_batch_a::q94_uncounterable_canary_hardest_great_sable_stag_unblockable_by_blue_or_black`
- `scenario q94_batch_a::q94_uncounterable_cards_all_resolve_through_a_counter_attempt`
- `scenario q94_batch_a::q94_uncounterable_cards_keep_their_printed_keywords`
- `mechanic_registry::q94_batch_a::q94_uncounterable_creatures_map_definitions`
- `mechanic_registry::q94_batch_a::q94_uncounterable_creatures_keep_their_printed_keywords_and_protections`
- `mechanic_registry::q94_batch_a::q94_uncounterable_creatures_have_no_activated_or_triggered_abilities`

## Canaries

- Simplest: **Skylasher** — one printed keyword pair, one single-color protection, one mana symbol
  beyond generic. Its canary casts it, answers with a counterspell, and asserts the creature reaches
  the battlefield with its printed 2/2 body while the counterspell still goes to the graveyard.
- Hardest: **Great Sable Stag** — two protected colors, no keyword line of its own, two pinned
  rulings. Its canary asserts both protections are loaded, that the card prints no keyword line, its
  3/3 body, and that **both** a blue targeted spell (`unsummon`) and a black targeted spell
  (`victim_of_night`) are rejected without spending a card from hand.
- The shared loop proves all four resolve through a counter attempt with their exact printed bodies.

## Defects found and fixed before review

**Hit-Monkey's printed "Legendary" is a supertype, not a type.** The first draft authored
`types: ["Legendary", "Creature", "Monkey", "Assassin"]`. `update-card-data.ps1 -Mode Check` rejected
it with `draft face 0 type line does not match the source`, because `review.rs` parses the Scryfall
type line into `supertypes` and `types` separately and compares both. The fix moves `Legendary` into
`supertypes`; the registry test now asserts the two fields independently rather than treating the
printed type line as one flat list.

## Round-1 review findings (fixed)

Round 1 returned **CHANGES REQUIRED** with two blocking findings, both citation accuracy, plus a
genuine evidence gap.

1. **Wrong CR number for hexproof.** `carnage_tyrant.ron`, `hit-monkey.ron` and this record cited
   `702.18`/`702.18a`, which is Shroud (`MagicCompRules-20261106.txt` line 4118). Hexproof is
   **702.11a-b** (line 4018). Fixed in all three. The error is pre-existing corpus-wide
   (`swiftfoot_boots.ron`, `blor_the_impervious.ron`), but these are new bytes.
2. **Conflated protection citation for the Equipment ruling.** The record merged the Aura clause and
   the Equipment clause into `702.16c`. CR 702.16c is the Aura rule (line 4086) and CR 702.16d is the
   Equipment rule (line 4088: "become unattached ... but remain on the battlefield"). Both are now
   cited separately.
3. **No focused family-03 red.** Only family 01 had a recorded intended red. A family-03 red now
   exists: `build/verification-logs/red-q94-f3.log` holds out all four family-03 RON files and fails
   `q94_uncounterable_cards_all_resolve_through_a_counter_attempt` with
   `MissingCard("skylasher")`, `0 passed; 1 failed`.
4. **No executable fixture for the stag's Equipment ruling.** The generic machinery
   (`equipment_attachment_legal` comparing Equipment colours against the recipient's protections)
   existed but was only exercised for type-based protection. The batch now has
   `q94_uncounterable_great_sable_stag_rejects_blue_and_black_equipment`, which places a blue
   Equipment (`illvoi_light_jammer`) and a black one (`barbed_bloodletter`), asserts each is rejected as a
   stag recipient and stays unattached, and asserts an unprotected creature in the same deck is a
   legal recipient.

Accepted nit recorded, not re-reviewed: the Hit-Monkey ordering rationale cited `Ord` as the
reason, but the map addresses the whole `/faces/0/keywords` vector, so order is enforced by the
registry test and by the printed line rather than by the map. The authored order is unchanged and
correct.

## Accepted nits (round 2)

Round 2 returned **APPROVED**; B1, B2 and all three evidence gaps (family-03 red, clippy staleness,
Equipment fixture) were confirmed resolved. The delta reviewer specifically assessed the Equipment
test as non-vacuous: equip targets are validated through `object_targetable_by`, so the only rejection
path for a creature you control is the protection quality match, and the unprotected-recipient control
succeeds and attaches, ruling out a broken equip path or mana shortfall.

Remaining findings were wording/evidence class, recorded rather than opening a third round:

- The Hit-Monkey ordering rationale in this record claimed `Ord` was the reason. It also noted
  `Keyword`'s derived order is Reach, Vigilance, Haste, Deathtouch, Hexproof — which *contradicts*
  the printed order, so authored order (not sorting) is what enforces it. Wording corrected.
- The record named `bespoke_bo` as the blue Equipment; the test uses `illvoi_light_jammer`.
  `bespoke_bo`'s id is the diacritic `bespoke_bō`, so it could not be addressed by that name.
  Corrected.
- `clippy-q94.log` shows no argv line, so `--all-targets` is consistent-but-unproven from the log.
- The r1 manifest preserves hashes but not r1 bytes, so the exact r1→r2 hunks cannot be replayed;
  current-content semantics were verified directly instead.

**Round 2 verdict: APPROVED.** `manifest-r2.json` SHA-256
`7c999ab398356d49498f614292f55ded0fbba231d87d0767de038d8918c376f6`.

## Focused evidence

- Focused green (all four cards, 5 family-03 tests including the new Equipment case):
  `test result: ok. 13 passed; 0 failed`. Log: `build/verification-logs/green-q94-scenario.log`.
- Family-03 intended red: all four RON files held out under `build/campaign/queue-v94/held/f3/`,
  `q94_uncounterable_cards_all_resolve_through_a_counter_attempt` fails with
  `MissingCard("skylasher")`, `0 passed; 1 failed`. Log:
  `build/verification-logs/red-q94-f3.log`.
- Registry green on the final bytes: `test result: ok. 7 passed; 0 failed` (4 of them family-03).
  Log: `build/verification-logs/green-q94-registry.log`.
- Clippy green: exit 0. Log: `build/verification-logs/clippy-q94.log`.
- `update-card-data.ps1 -Mode Check` exit 0. Log: `build/verification-logs/carddata-check-q94.log`.

## Metadata refresh

One batch-wide `scripts/update-card-data.ps1 -Mode Refresh`.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData`) ran once for the whole
batch on the final reviewed bytes: gate `verify-d2c1888c-d987-4dbc-bdff-7f3fa872a187`, **Status Pass,
ExitCode 0** (`build/verification-logs/verify-d2c1888c-d987-4dbc-bdff-7f3fa872a187/summary.json`).
It covers the verification environment, `git diff --check`, the CardData check against
`build/campaign/source/cards-validation.xml`, the card-data dependency boundary, Rust formatting for
all five packages, `cargo clippy --all-targets -- -D warnings`, and the full Rust test suite. All 20
queue-v94 test instances are observed passing with zero failures in
`20261129-021634-728-Rust-tests.log`.

This is batch queue-v94 batch A, covering 01-unblockable-creatures, 02-must-attack-creatures and
03-uncounterable-creatures (11 cards).

Delivered as commit `c025c8d66` and pushed to `origin/card-campaign`; the remote SHA was verified by
`git fetch` and `git rev-parse` as `c025c8d66cf723f9dfca402fe27e25d0d900c2fa`.
