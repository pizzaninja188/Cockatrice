# Handoff after run 92 — three families verified and delivered

## Outcome

Queue-v92 batch A: three families, 11 cards, one consolidated full gate exit 0 on the final
reviewed bytes. This reaches the session's three-family cap.

| Family | Cards | Review | Gate |
|---|---|---:|---|
| 01-two-mana-self-pump | 4 | round 2 accepted (evidence-only findings) | `verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567` |
| 02-tap-target-pump | 4 | round 2 accepted (evidence-only findings) | same |
| 03-noncreature-prowess | 3 | round 2 accepted (evidence-only findings) | same |

Cards: Ghostly Changeling, Masked Blackguard, Minotaur Sureshot, Capashen Knight; Scale of
Chiss-Goria, Tooth of Chiss-Goria, Kabuto Moth, Crenellated Wall; Frenzied Devils, Sky Theater
Strix, Cunning Breezedancer.

## Queue expansion

Queue-v91 was fully delivered, so `build/campaign/queue-v92/` was created. Recomputing the cohort
scan against the current tree (`build/campaign/queue-v92/scan.py`) gives 28 keyword-peeled groups at
3+ cards and **zero** exact-clause groups at 3+, and almost every group is a two- or three-card
remnant whose members differ in an unsupported rider. `selection.md` records the three picks and
every rejected cohort with its reason.

## What this run actually had to solve

**A real engine gap, ejected rather than worked around.** Char-Rumbler (`758aeca5…`) was the obvious
fifth member of a `{R}: This creature gets +1/+0` cohort, and its printed power is **-1**.
`CardFace.power` and `CardFace.toughness` are `Option<u32>`, so a negative printed base cannot be
authored at all, and coercing it to 0 would break the 2021-03-19 ruling that -1 or 0 power deals no
combat damage. Only three Commander-legal cards in the pinned bulk print a negative power, so this
is a narrow shared card-model shape rather than a one-card hack. Filed as **#540** and recorded in
`blocked.tsv`; the cohort was split and the three fully-covered members were not admitted as a
partial family.

**Card id vs face id is not cosmetic.** Scale of Chiss-Goria and Tooth of Chiss-Goria print a
hyphen. Engine `slugify` keeps it, so the card `id` and the RON file stem keep it while `face_id`
must be canonical snake_case — mixing them up fails registry load with
`card face id '...' must be canonical snake_case`. The shipped precedent is
`ghor-clan_bloodscale`, and this run hit that red before it found the precedent.

**Review found five material defects in round 1, and every one was in the evidence, not the cards.**

1. A dead `use super::helpers::semantic;` in the scenario test. The focused `cargo test` tolerates
   warnings, but the gate runs `cargo clippy --all-targets -- -D warnings`, so the frozen bytes
   could not have passed their own gate. This is the most valuable finding of the run: the focused
   green evidence was real and still not gate-viable.
2. The family-01 record cited Kessig Wolf / Moorland Inquisitor / Titanium Golem / Unyielding Krumar
   as `PumpTarget` analogues. All four are `GrantKeywords(FirstStrike)` — a keyword grant, not a
   pump. Only Bellows Lizard, Anointed Chorister and Augmenting Automaton are pump analogues.
3. The family-02 record named **Frogmite** and **Myr Enforcer** as shipped affinity carriers. Neither
   is authored; only Qumulox, Somber Hoverguard, Utrom Monitor and Blasphemous Act carry
   `BattlefieldCountGenericReduction`.
4. The family-03 review maps named `PermanentTypeFilter::Noncreature`, which does not exist. The
   filter is `SpellCastFilter.card_type: CardTypeFilter`; the map now uses the
   `SpellCastFilter.card_type` symbol and `.../trigger/WheneverPlayerCastsSpell/filter/card_type`
   path that `kiln_fiend.json` and its four siblings use. (`negate.json` carries
   `CardTypeFilter::Noncreature` but at a *spell-filter* path, so it was the wrong precedent.)
5. The family-03 record cited CR 701.5 for countering. 701.5 is *Cast*; countering is 701.6/701.6a.

**Two scenario tests were vacuous and were made real.**

- Family 03's ordering half of the 2019-05-03 ruling ("resolves before the spell that caused it")
  was unasserted: the test counted two stack objects and then resolved everything, so a trigger
  placed *below* the spell would have passed. It now has both players pass and asserts the pump is
  visible while the Bolt is still in `Zone::Stack`, then that the Bolt only reaches the graveyard
  after full resolution.
- Family 03's countered-spell probe could not distinguish "countered" from "resolved": a resolved
  Bolt also lands in its owner's graveyard, and a counterspell whose target is gone is swept by
  CR 608.2b. It now asserts `players[1].life == 20` first, so a Bolt that actually dealt 3 fails.

Both were genuine defects in test *strength*, not in the card data, which the round-2 reviewers
confirmed was semantically unchanged throughout.

**Round 2 was evidence-only, so no round 3.** Round 2 returned CHANGES REQUIRED on all three
families, but every finding was an evidence, wording or attribution problem: stale log citations
that predated the last source edit, a "batch gate recorded" sentence that contradicted the
"gate pending" status, and two wrong analogue attributions. Per the review policy those are accepted
nits: fixed directly, recorded here, and no third round requested. The corrected evidence now pins
logs written *after* the final edit (13:53–13:57), and the frozen manifest
`0ca473313a3bdc060576267dfbd9b3322acbc245d78e510966093a57baadd5e8` carries them.

## Review

Two independent read-only rounds, three reviewers per round dispatched together. Round 1 against
manifest `34cf3a885049d2f6e26d6dcf6f7905e8b64e1eff36af2696ac4e9bd374f1c010`; round 2 against
manifest `69d49c3d59fa5b8d5886605433bcbb7e04129c406372165a73d37620274a412c`. Every reviewer
independently re-verified the bundle hash and all manifest entries against disk.

## Delivery

Product commit `b48166a88`; remote `b48166a88ea3acdc3ef4bbfce969558649c35c9b` on
`origin/card-campaign`, verified by `git fetch` and `git rev-parse`. Only the three tracked
`family.md` records, `status.tsv`, `blocked.tsv` and the product files are staged; the queue
directory stays ignored, matching the v88-v91 precedent.

## Evidence

- Red captured on all eleven RONs held out (`build/campaign/queue-v92/held/`):
  `20261128-091714-162-red-q92-scenario.log` — `FAILED. 0 passed; 11 failed` with a
  `MissingCard(...)` panic per card.
- Green on the final bytes: `20261128-135359-325-green-q92-scenario.log` (11 passed),
  `20261128-135740-746-green-q92-registry.log` (5 passed),
  `20261128-135741-571-clippy-q92.log` (clean).
- Preflight: `cargo fmt --all -- --check` 0, `git diff --check` 0, and
  `check-card-evidence.ps1 -Preparation` PASS over all 3587 maps.
- Batch gate `verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567`, Status Pass, ExitCode 0 —
  environment, diff check, CardData, dependency boundary, five package format checks, Clippy
  (`--all-targets -- -D warnings`) and the full Rust suite. All 16 q92 test instances are observed
  passing in `20261128-141318-843-Rust-tests.log`.

## Disk

Roughly 18 GiB free after the gate; `cargo clean --profile dev` remains the documented recovery.

## Next

Queue-v92 is exhausted. Remaining leads are all thin, and the campaign has now reached the
three-family cap for this session:

- `{M}{M}: This creature gains first strike until end of turn` (3 fully covered: Pestilent Kathari,
  Emerald Dragonfly, Volcano Imp). A clean three-card cohort; Pestilent Kathari's `{2}{R}` on a
  `{2}{B}` deathtouch flier makes it the hard canary. Best next pick.
- `{M}: This creature gains shroud until end of turn` (2 fully covered: Advanced Hoverguard,
  Glimmering Angel). The third, Sighted-Caste Sorcerer, rides Exalted, which has **no typed support**
  anywhere in the card model.
- `{M}: This creature gets +N/+M` (5 fully covered but four different activation symbols and four
  different keywords) and `{M}{M}` (5 fully covered but Havoc Sower prints `{C}` and **no card in
  the corpus authors `{C}` in an activation cost**). Both need splitting, leaving 2-card remnants.
- `this creature attacks each combat if able` (6 cards): two are that line alone and four ride
  cycling / flying / haste / madness, so grouping on `must_attack_if_able` alone would merge
  unrelated typed shapes.
- Echo, Exalted, Bushido, Freerunning, Unearth, Foretell, Flashback, Megamorph, Split second and
  Affinity-as-a-keyword each have **zero typed support** in the card model; cohorts riding them are
  not ready.
- Blockers `#515`-`#540` stay excluded. No row was retried; no new blocker appeared after #540.

No GUI acceptance surface (data-only change). No context compaction occurred. Three families
delivered, reaching the family cap.
