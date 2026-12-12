# q140-02-kicked-counter-creatures

Six creatures whose shared typed shape is a printed `Kicker` cast-cost group plus the linked entry
replacement `EntersWithCounters(PlusOnePlusOne, cast_cost_condition: kicker)`, with their printed
keywords and static restrictions. The kicker group and receipt link are Viashino Branchrider's
reviewed shape; Shalai's Acolyte and Gnarlid Colony ship the same contract at other fees.

## Cards

| Card | Oracle ID | Cost | Kicker | Counters | Printed extras |
|---|---|---|---|---|---|
| Aether Figment | `15fee0bd-ede2-4f65-a9a1-2da4623679d5` | `{1}{U}` | `{3}` | 2 | can't be blocked |
| Baloth Gorger | `7f9bc0c9-0333-4c02-bc14-e6affe848b5d` | `{2}{G}{G}` | `{4}` | 3 | none |
| Cragplate Baloth | `3f599e15-cbc5-4170-b6b4-efd16aa222ac` | `{5}{G}{G}` | `{2}{G}` | 4 | can't be countered; hexproof, haste |
| Kavu Primarch | `09537e9f-6c8e-4849-9d35-d4f3950a64d7` | `{3}{G}` | `{4}` | 4 | convoke |
| Llanowar Elite | `9e112393-962b-461e-a605-9f8d6a1ebaa4` | `{G}` | `{8}` | 5 | trample |
| Untamed Kavu | `ce585b28-f22f-41ba-8858-aebc0164922d` | `{1}{G}` | `{3}` | 3 | vigilance, trample |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v140/families/q140-02-kicked-counter-creatures/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**6 / 6 / 7 / 12 / 6 / 6**.

## Rulings

- The six shared 2024-11-08 kicker rulings: paying the kicker cost makes the spell kicked; the
  kicker cost cannot be paid more than once; a permanent put onto the battlefield without being cast
  cannot be kicked; a card or token entering as a copy of a permanent is not kicked even if the
  original was; a copy of a kicked spell on the stack is kicked; the total cost begins with the
  mana or alternative cost, adds increases such as kicker, then applies reductions, while mana value
  stays based on the printed mana cost.
- **Cragplate Baloth** (2020-09-25): a spell or ability that counters spells can still target it;
  when that resolves Cragplate isn't countered, but any additional effects still happen. This is the
  `SpellCannotBeCountered` static plus the ordinary counter-spell targeting path.
- **Kavu Primarch** (2024-01-12): the six shared convoke rulings. Convoke is not an alternative
  cost, applies after total cost is calculated, does not change mana value or color requirements,
  may tap any untapped creature regardless of summoning sickness, may use a multicolored creature
  for `{1}` or one of its colors, and tapping an attacking/blocking creature does not remove it from
  combat.

## The stable typed shape

1. One `cast_cost_groups` entry with a single `Mana` option, `kind: Kicker`, and the printed kicker
   cost; the group and option both map the printed kicker line.
2. One `StaticAbilityDef::EntersWithCounters` with `counter: PlusOnePlusOne`, the printed fixed
   amount and `cast_cost_condition` pointing at that group/option.
3. The printed keywords/statics as existing typed fields: `SelfCombatRestriction(cant_be_blocked)`
   (Aether Figment), `SpellCannotBeCountered` plus hexproof/haste (Cragplate Baloth),
   `Convoke` (Kavu Primarch), trample (Llanowar Elite), vigilance and trample (Untamed Kavu).
4. Presentation: `OracleLines` on the exact printed line of each node.

A non-cast entry has no cast-cost receipt, so the entry replacement adds no counters. A kicked cast
has exactly one receipt and adds exactly the printed amount. The counter amount is a typed fixed
value, so each card's test asserts its own number rather than the family minimum.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Aether Figment | Viashino Branchrider's kicker/receipt | `{3}` fee, two counters, printed unblockability, no activated pump |
| Baloth Gorger | Viashino Branchrider's kicker/receipt | `{4}` fee, three counters, no other ability |
| Cragplate Baloth | Viashino Branchrider + Surrak, Elusive Hunter's uncounterable static | `{2}{G}` fee, four counters, hexproof/haste |
| Kavu Primarch | Viashino Branchrider + Meditation Puzzle's Convoke | `{4}` fee, four counters |
| Llanowar Elite | Viashino Branchrider's kicker/receipt | `{8}` fee, five counters, trample |
| Untamed Kavu | Viashino Branchrider's kicker/receipt | `{3}` fee, three counters, vigilance/trample |

## Canaries and tests

- Simplest canary: **Baloth Gorger** — kicked and unkicked casts, one receipt only when the fee was
  paid, exactly three counters and a 7/7 kicked body.
- Hardest canary: **Cragplate Baloth** — kicked cast, opponent's Counterspell resolves but fails,
  and the permanent enters with four counters plus hexproof and haste.
- The six-card body/keyword loop covers every printed counter amount, body and keyword at both
  kicked and unkicked costs. Aether Figment's static unblockability is exercised through the combat
  block offer; the non-cast ruling is exercised with a ready battlefield entry.
- Tests: `tricerules-core/tests/scenario/q140_batch_a.rs` (five kicked-creature scenario functions;
  the six-card body/keyword loop covers every member) and
  `tricerules-cards/tests/q140_batch_a.rs` (identity, kicker/counter shape and fingerprint).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`; preparation check
  `card-evidence-e40da17e-88aa-4b8b-a365-a4fd9a32b386` (and the earlier `card-evidence-9e36d0c1-56a0-4e84-981a-f9e8bf3ba199`).

## Evidence

- Red with the family RONs absent: `q140_kicked_canary_baloth_gorger_adds_three_only_when_kicked`
  fails at `kicked=false: MissingCard("baloth_gorger")`, exit 101 (`q140-red.log`).
- Green: **14/14** batch scenarios (`q140-scenario-green.log`) and **5/5** registry tests
  (`q140-registry-green.log`).
- Preparation: formatting, focused Clippy, review-map/test-reference check, metadata Refresh
  (`q140-fmt.log`, `q140-clippy.log`, `q140-evidence-check.log`, `q140-refresh.log`).
- Metadata Refresh added exactly twenty fingerprint rows and twenty checklist flips
  (`build/verification-logs/card-data-9ecd25b3-42c6-4df4-bc7b-d8776d508f3e/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q140-02-kicked-counter-creatures`
(bundle SHA-256 `7e77184fc1db02f6bf754fa20e47c22db58db0b10aab9dc6ddb45441bb17c307`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Accepted
non-blocking nit fixed without another review: the family record now says five kicked-creature
scenario functions (the six-card body/keyword loop covers every member) rather than six scenarios.
The suggested per-card presentation-line assertion and counter-with-rider case are deferred
optional coverage; the RONs, tests, maps and fingerprints did not change after the freeze.

## Batch

Queue-v140 consolidated full gate `verify-7558447e-705f-4538-a7b8-e2f1ef1beeff`, exit 0:
**13,388 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v140 families
(20 cards; `q140-01-fetch-lands`..`q140-03-mill-spells`). Product commit `e5d35ba5c`; remote
`e5d35ba5c963cfa6882442f42eb40af819bc1579`. The gate ran on the committed reviewed tree.

## MTG applicability

All six cards are Commander-legal. CR 702.33a-e (kicker and the kicked condition), 614.1c/614.12
(the entry replacement), 122.1 (counters), 702.16 (hexproof), 702.10 (haste), 702.19 (trample),
702.20 (vigilance), 702.51a-c (convoke) and 701.6/113.6g (a spell that can't be countered while on
the stack). Manual/GUI acceptance is **N/A**; the cards reuse the shipped kicker payment, counter
display, combat restriction and counter-spell prompts.
