# q140-01-fetch-lands

Ten lands whose shared typed shape is one activated ability:
`[Tap, PayLife(1), SacrificeSelf]` → a filtered `SearchLibrary` with an `any_of` pair of basic land
subtypes → `SearchDestination::Battlefield { tapped: false }`. The search is Flood Plain's reviewed
subtype-pair search; the exact life-payment cost vector is Elven Passage's.

## Cards

| Card | Oracle ID | Printed pair |
|---|---|---|
| Arid Mesa | `c5acf2a5-40f4-433d-a74d-1cb56c521464` | Mountain or Plains |
| Bloodstained Mire | `fc0707c7-d504-4ccf-a0d2-3eb6e26e7a57` | Swamp or Mountain |
| Flooded Strand | `f3c7af78-a77d-4134-82a2-a5ce84285a84` | Plains or Island |
| Marsh Flats | `dab520d0-20b4-4273-ba6b-eb07f85ea433` | Plains or Swamp |
| Misty Rainforest | `09dd85aa-47bc-4713-a9b9-8b52ff2285ed` | Forest or Island |
| Polluted Delta | `ef86989d-ce80-4e55-aece-7d11710eeffa` | Island or Swamp |
| Scalding Tarn | `cb027150-848c-4a66-88ad-e20222304dd8` | Island or Mountain |
| Verdant Catacombs | `67d60b24-d429-4ded-90d9-06e49f28c396` | Swamp or Forest |
| Windswept Heath | `29737a60-3ebd-40d9-b935-c4f54b90d45d` | Forest or Plains |
| Wooded Foothills | `6587a463-a108-4854-b6d1-944e89b8c8a4` | Mountain or Forest |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v140/families/q140-01-fetch-lands/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts: **0** for each
card; no pinned ruling changes the printed behavior.

## Rulings

There are no card-specific pinned rulings. The printed instruction is self-contained:
`{T}, Pay 1 life, Sacrifice this land: Search your library for a <type> or <type> card, put it onto
the battlefield, then shuffle.` Tapping, paying life and sacrificing are costs paid on activation
(CR 118.3/119.4, 701.21a); the search is a hidden-zone search that may fail to find and still
shuffles (CR 701.23b/e, 701.24a); the found card enters untapped unless its own replacement says
otherwise (CR 614.1d/614.12). The ability has no targets, so CR 608.2b's stale-target path is N/A.

## The stable typed shape

1. One battlefield activated ability, no mana cost.
2. Costs: `[Tap, PayLife(amount: 1), SacrificeSelf]`.
3. Effect: one `SearchLibrary` with `filter.any_of` exactly the two printed `required_subtypes`
   filters, default `count: 1`, default `shuffle: true`, `destination: Battlefield { tapped:
   false }`.
4. Presentation: `OracleLines([1])`.

The search is by subtype, not by the basic supertype: a nonbasic land with the named basic land
type (for example Taiga for Arid Mesa) is a legal find, while a basic land of another type is not.
The found card enters under the searching player's control. The search choice is private; only the
resulting battlefield entry is public.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Arid Mesa | Flood Plain's `any_of` search + Elven Passage's cost vector | adds `PayLife(1)`, no entered-tapped static, pair Mountain/Plains |
| Bloodstained Mire | same | pair Swamp/Mountain |
| Flooded Strand | same | pair Plains/Island |
| Marsh Flats | same | pair Plains/Swamp |
| Misty Rainforest | same | pair Forest/Island |
| Polluted Delta | same | pair Island/Swamp |
| Scalding Tarn | same | pair Island/Mountain |
| Verdant Catacombs | same | pair Swamp/Forest |
| Windswept Heath | same | pair Forest/Plains |
| Wooded Foothills | same | pair Mountain/Forest |

## Canaries and tests

- Simplest canary: **Arid Mesa** — pays exactly one life, sacrifices itself, offers exactly its
  printed pair, and puts the chosen Plains onto the battlefield untapped.
- Hardest coverage: the ten-card loop checks every printed pair against a library containing one of
  each basic land plus Taiga (a nonbasic with Mountain and Forest); the same loop proves the search
  is by subtype, not supertype for every pair that includes Mountain or Forest (Taiga); the other
  printed pairs are likewise filtered by the named basic land subtypes, and the engine has no
  basic-supertype requirement in the search predicate.
- Fail-to-find: only an Island and a Swamp are available, the offer is empty, the life and sacrifice
  are still paid, and the library is shuffled with no battlefield change.
- Tests: `tricerules-core/tests/scenario/q140_batch_a.rs` (three fetch scenarios) and
  `tricerules-cards/tests/q140_batch_a.rs` (identity, exact shape and fingerprint).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`; preparation check
  `card-evidence-e40da17e-88aa-4b8b-a365-a4fd9a32b386` (and the earlier `card-evidence-9e36d0c1-56a0-4e84-981a-f9e8bf3ba199`).

## Evidence

- Red with the family RONs absent: `q140_fetch_canary_arid_mesa_pays_life_sacrifices_and_searches_untapped`
  fails at `engine: MissingCard("arid_mesa")`, exit 101 (`q140-red.log`).
- Green: **14/14** batch scenarios (`q140-scenario-green.log`) and **5/5** registry tests
  (`q140-registry-green.log`).
- Preparation: formatting, focused Clippy, review-map/test-reference check, metadata Refresh
  (`q140-fmt.log`, `q140-clippy.log`, `q140-evidence-check.log`, `q140-refresh.log`).
- Metadata Refresh added exactly twenty fingerprint rows and twenty checklist flips
  (`build/verification-logs/card-data-9ecd25b3-42c6-4df4-bc7b-d8776d508f3e/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q140-01-fetch-lands`
(bundle SHA-256 `8ffdef2c36042c6b5b8dea6f7b7e3098625389d51412b8b8cc275654c8cd8f75`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Accepted
non-blocking nits fixed without another review: the family record now cites the current preparation
run and CR 614.1d/614.12, and narrows the Taiga subtype claim to the pairs it directly covers; the
format and diff logs now record their exit status. The suggested relay-projection assertion and a
per-pair nonbasic extra are deferred optional coverage; the RONs, tests, maps and fingerprints did
not change after the freeze.

## Batch

Queue-v140 consolidated full gate `verify-7558447e-705f-4538-a7b8-e2f1ef1beeff`, exit 0:
**13,388 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v140 families
(20 cards; `q140-01-fetch-lands`..`q140-03-mill-spells`). Product commit `e5d35ba5c`; remote
`e5d35ba5c963cfa6882442f42eb40af819bc1579`. The gate ran on the committed reviewed tree.

## MTG applicability

All ten cards are Commander-legal. CR 118.3/119.4 (paying life as a cost), 701.21a (sacrifice as a
cost), 701.23b/e (hidden-zone search and failing to find), 701.24a (shuffle), 614.1d/614.12 (the
found land enters untapped) and 110.5b (permanents enter untapped by default). Manual/GUI acceptance is **N/A**; the cards reuse the shipped
hidden-search, life-payment and battlefield-entry prompts.
