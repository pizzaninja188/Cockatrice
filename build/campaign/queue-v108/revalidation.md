# queue-v108 revalidation record

Family candidates were revalidated by Oracle ID **and** printed name against the pinned bulk, the live
registry, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv` before any authoring. The machine
record is `build/campaign/queue-v108/revalidation.tsv`; this note records the human checks that the
TSV does not cover.

## Corpus identity

| Input | SHA-256 on disk | Expected | Result |
|---|---|---|---|
| `oracle-cards.jsonl.gz` | `1cee09ee…27524ce6` | `1cee09ee…27524ce6` | match |
| `build/campaign/source/rulings.jsonl.gz` | `84f4c793…4e8a95d` | `84f4c793…4e8a95d` | match |

`prepare.py` asserts both before writing anything, and also asserts the older campaign pin
`a9a2fd3b…` still exists so the `pin_match` column can compare identity between the two pins. All
nine cards report `pin_match = True`, so no printed characteristic drifted between the older pin and
the current one.

`build/campaign/source/cards-validation.xml` contains 36,104 cards; all nine names are present.

## Per-card state

All nine: Commander legal, `layout = normal`, no `card_faces`, uniquely named in the pinned bulk,
absent from the live registry before authoring, absent from review maps, absent from
`partial-cards.tsv`, unchecked (`[ ]`) in `CARDS.md`, absent from `blocked.tsv`, absent from
`queue-exclusions.txt`.

| Slug | Oracle ID | Commander | Layout | Registry (pre) | Blocked | Excluded |
|---|---|---|---|---|---|---|
| `beneath_the_sands` | `27547519-9474-49fa-80e7-e604d61cb3ca` | legal | normal | absent | no | no |
| `floodwaters` | `e89cce0e-4fd7-40fa-8a55-b07d72826956` | legal | normal | absent | no | no |
| `greater_sandwurm` | `d1dfed64-6e88-44c2-b479-9a2d072e4be7` | legal | normal | absent | no | no |
| `deathbellow_raider` | `3b14e7ea-e01c-421d-acd2-0b70436ca6aa` | legal | normal | absent | no | no |
| `impetuous_sunchaser` | `7f240b1f-fb7b-49a3-bcaf-6348956d2a38` | legal | normal | absent | no | no |
| `kuldotha_ringleader` | `dff72513-b67a-4732-a8fc-269cbf21ae99` | legal | normal | absent | no | no |
| `darksteel_relic` | `2bda1fb1-528c-4e66-89f1-bb1a85e9181e` | legal | normal | absent | no | no |
| `darksteel_gargoyle` | `73010421-374f-458e-aa88-248ef8ae4f8b` | legal | normal | absent | no | no |
| `darksteel_sentinel` | `b91c8946-591b-4c0d-a37e-36803df40db7` | legal | normal | absent | no | no |

## Exact text and presentation shape

Each card's pinned `oracle_text` was read verbatim and its normalized line count recorded so the
`OracleLines` indices in the RON could be checked:

| Card | Lines | Shape |
|---|---|---|
| Beneath the Sands | 2 | spell payload line + cycling line |
| Floodwaters | 2 | spell payload line + cycling line |
| Greater Sandwurm | 2 | static restriction line + cycling line |
| Deathbellow Raider | 2 | must-attack line + regenerate line |
| Impetuous Sunchaser | 2 | one comma-joined keyword line + must-attack line |
| Kuldotha Ringleader | 2 | battle-cry line + must-attack line |
| Darksteel Relic | 1 | one keyword line |
| Darksteel Gargoyle | 2 | two keyword lines |
| Darksteel Sentinel | 3 | three keyword lines |

## Rulings inventory

| Card | Pinned rulings | Disposition |
|---|---|---|
| Beneath the Sands | 0 | none to disposition; empty `rulings/*.jsonl` read from the pinned file |
| Floodwaters | 0 | same |
| Greater Sandwurm | 1 (2020-04-17, block persistence) | EXERCISED by the block-persistence scenario |
| Deathbellow Raider | 2 (2013-09-15) | ruling 1 EXERCISED; ruling 2 N/A — two-player fixture |
| Impetuous Sunchaser | 2 (2014-02-01) | ruling 1 N/A — two-player fixture; ruling 2 EXERCISED |
| Kuldotha Ringleader | 0 | none |
| Darksteel Relic | 0 | none |
| Darksteel Gargoyle | 0 | none |
| Darksteel Sentinel | 0 | none |

## Candidates rejected during revalidation

- **Golden Egg** (`25977c02…`) and **Spare Supplies** (`088fb5dc…`) — both were carried in a draft
  indestructible family and both are Commander legal, normal layout, unregistered and unblocked, so
  the TSV would have admitted them. The focused green test caught that neither prints
  `Indestructible`; they are not part of any family in this batch. This is exactly the class of error
  the per-card scenario exists to catch, and it is recorded rather than silently dropped.
- **Red Herring** (`f0ee45b5…`) — Commander legal and a perfect typed match for family 02, but the
  pinned bulk holds **two** cards named "Red Herring" (the other, `0e99efaf…`, is `not_legal` and a
  noncreature Fish). The queue scans flag the name as ambiguous, so it cannot be admitted without a
  name-ambiguity decision this campaign does not own.
- **Drifting Djinn**, **Lay Claim**, **Marshaling Cry** — all print `Cycling {2}` but each adds a
  second composition (an upkeep pay-or-sacrifice program; an Aura control-change static; a pump plus
  vigilance grant plus flashback), so none is a single-payload member.
- **Arcum's Astrolabe** (`ec463bde…`) — Commander legal and unregistered, but it is a Snow artifact
  whose `{S}` cast cost on a nonland artifact is a presentation/shape question outside family 03's
  stable keyword shape. Left for a later queue.
