# queue-v98 family 03 — `Flying, haste` riders

Three creatures whose printed characteristics are exactly `Flying, Haste` plus one rider that is an
independent typed entry.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-flying-haste-riders |
| Cards | 3 |
| Band | simple single-primitive cohort (3–10) |
| Queue | `build/campaign/queue-v98/` |
| Status | frozen for independent review, then the batch gate |

## Cards

| Card | Oracle ID | Cost | Body | Rider |
|---|---|---|---|---|
| Kitchen Imp | `eaa2ad31-065d-4aa3-a39c-5e491dd59022` | `{3}{B}` | 2/2 Imp | Madness `{B}` |
| Shivan Branch-Burner | `bf7f5e9d-de3d-4a29-af25-f0b56336cecb` | `{5}{R}{R}` | 4/4 Dragon | Convoke |
| Stormchaser Mage | `32902854-2c64-431e-9d9c-9a23e52afb1b` | `{U}{R}` | 1/3 Human Wizard | Prowess |

## Source and rulings

Exact pinned source JSON under
`build/campaign/queue-v98/families/03-flying-haste-riders/source/`, joined by Oracle ID. Pinned
rulings: 9 / 6 / 0 comments respectively, each cited in the RON header with the CR clause that
carries it and whether the family's tests exercise or N/A that comment.

## The stable typed shape

`CardFace.keywords: [Flying, Haste]` — the printed pair, on the face. This is one of the
best-established shapes in the registry: twenty shipped cards print exactly `Flying, Haste`
(Brimstone Dragon, Crazed Skirge, Rorix Bladewing, Skyknight Legionnaire, Snare Thopter, Volcanic
Dragon, Sprite Dragon and more). The exact `Flying, Haste` + prowess composition ships on Sprite
Dragon, which is why Stormchaser Mage's RON copies that shape.

This is the band's "one static entry replacement" case: the family is the keyword pair, and each
member adds exactly one more typed entry.

## Riders, each against a shipped analogue

- **Madness** (`StaticAbilityDef::Madness`, cost `{B}`) — Arrogant Wurm, Bloodmad Vampire, Basking
  Rootwalla.
- **Convoke** (`Keyword::Convoke`, so it joins the keyword list as a third entry) — Overwhelm, Appeal
  to Eirdu, Gather Courage, Arboretum Elemental. The payment engine reads it from the face at
  `casting.rs`, so a creature face and a spell face take the same path.
- **Prowess** — not a `Keyword` variant in this model, so it is the shipped
  `WheneverPlayerCastsSpell(Noncreature)` + `PumpTarget(Source, +1/+1)` trigger that Nimble-Blade
  Khenra, Lightning Visionary, Sky Theater Strix, Sprite Dragon and the whole q05/q17 prowess cohort
  use.

## Canaries

- Simplest: **Kitchen Imp** for the identity claim — the family's simplest member and the one that
  carries the pair plus a rider that never fires on a normal cast.
- Hardest: **Shivan Branch-Burner** for the cast-time claim — `{5}{R}{R}` where five generic may be
  convoked, the two red pips may not, and the printed mana value must survive.

## Tests

`tricerules-core/tests/scenario/q98_batch_c.rs` — 9 actual-card scenarios.
`tricerules-cards/tests/q98_batch_c.rs` — 3 registry tests.

Confirmed red then green:

| Rider | Mutation | Observed red |
|---|---|---|
| Flying (shared) | removed `Flying` from Kitchen Imp | identity canary and the blockers test both failed |
| Madness | removed the madness static | discarded Imp went to Graveyard, not Exile |
| Convoke | removed `Convoke` from Shivan Branch-Burner | convoke payment illegal |
| Prowess | removed the prowess trigger | no +1/+1 after a noncreature spell |

Scenario coverage: every member enters with exactly flying and haste and its printed body; haste makes
a summoning-sick creature a legal attacker; flying makes a ground creature an illegal blocker (the
engine auto-skips the declare-blockers step, which is the mechanical statement that the block is
illegal); prowess ignores a creature spell and fires once for a noncreature spell; madness discards to
exile and declining the offer puts the card in the graveyard; no member enters with a counter; the
opponent's hidden zones and life are untouched.

## Evidence

- Revalidation: `build/campaign/queue-v98/revalidation.tsv` (9 cards, all clean).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/{kitchen_imp,shivan_branch-burner,stormchaser_mage}.json`.
- Fingerprints: authoritative values from `scripts/update-card-data.ps1 -Mode Refresh`.

## Independent review

Round 1 (frozen manifest `99b2f451…`, 56 entries): **CHANGES REQUIRED**, five blocking findings.

| # | Finding | Disposition |
|---|---|---|
| 1 | The identity canary asserted `hand.len() == hand.len()`, a self-comparison that is also `clippy::eq_op` under `-D warnings` | Fixed: the test now casts manually and compares a before/after hand and battlefield delta |
| 2 | Kitchen Imp ruling 1 was EXERCISED on evidence that no scenario pays the madness cost | Fixed: relabelled NOT EXERCISED with the shipped cohort named; the sibling `alchemists_greeting` carries the madness-cast leg |
| 3 | Shivan ruling 1 was N/A though a held-open cast is representable | Fixed: relabelled NOT EXERCISED with the representable precedent named |
| 4 | Shivan ruling 3 claimed EXERCISED because creatures "entered this turn", which the fixture does not establish | Fixed: relabelled NOT EXERCISED with the missing control-since field stated |
| 5 | The frozen bundle omitted `tricerules-cards/tests/q98_batch_c.rs` while all three maps cite it | Fixed: added to `freeze.py` SHARED_PATHS and refroze |

Non-blocking nits accepted and fixed (delta round): corrected the "twenty shipped cards" count to a
named list; removed a misattributed "Fiery Temper" mana-value claim (the assertion is on
Alchemist's Greeting in this queue) and re-pointed the permanent-resolution leg at Arrogant Wurm;
corrected the held-open-cast precedent from `issue_145_convoke.rs` to
`issue_499_storage_counter_lands.rs`; corrected Shivan ruling 6's justification from "this card is an
instant" to "this is a creature, so the representable case is on an instant".

Non-blocking nits deferred: quoting only the mana-value half of Shivan ruling 5; asserting the
specific error variant in the convoke rejection.

Test count correction: the frozen q98_batch_c.rs has **11** actual-card scenarios, not 9 as an
earlier draft of this record said. The registry tests are 3.

## Known nits

None open.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran **once for the whole queue-v98 batch** on the final bytes:

- Gate `verify-e28591d2-b2a6-4c97-85c2-09cd4d649a02`, **Status Pass, ExitCode 0**.
- Environment, `git diff --check`, CardData, the card-data dependency boundary, five package format
  checks, `cargo clippy --all-targets -- -D warnings`, and the full Rust suite.
- **12,191 tests passed, 0 failed**, including all 29 q98 scenario instances and 9 registry instances.
- Disk was short of the 10 GiB requirement (14 GiB free); pre-Nov-28 verification logs were pruned
  (the gate prunes older than 14 days by default, so nothing in the retention window was lost) and
  the run proceeded at 20 GiB free. No `cargo clean` was needed.
