# queue-v204 next-session prep (read-only, unverified)

Nothing here is verified, approved or ready to author. This directory was prepared read-only for
the next session. Next session must read live state from disk and revalidate against pinned
bulk/rulings, live registry, `CARDS.md`, `queue-exclusions.txt`, `blocked.tsv`, partial state,
review maps and presentation uniqueness before selecting. No engine changes are authorized.

Leads observed during queue-v204 read-only triage (all require fresh revalidation):

- **Storage lands**: the three shipped split-mana storage lands reuse
  `AbilityCost::RemoveXStorageCountersFromSource` + `ProduceSplitManaFromRemovedStorageCounters`
  (`calciform_pools`, `dreadship_reef`, `saltcrusted_steppe`). `Fungal Reaches` (R/G) and
  `Molten Slagheap` (B/R) are the remaining two cards of that five-card cycle; they appear
  representable with the same primitive shape, but the remaining pair alone would be a two-card
  cycle remnant. Do not fragment into a two-card family; either pair with coherent supported
  storage-counter cards after full clause triage or defer. Other storage-counter lands
  (`Fountain of Cho`, `Mercadian Bazaar`, `Rushwood Grove`, `Saprazzan Cove`, `Sand Silos`,
  `Bottomless Vault`, `Dwarven Hold`, `Hollow Trees`, `Icatian Store`, `Subterranean Hangar`,
  `Mage-Ring Network`, `Crucible of the Spirit Dragon`) have different output/upkeep clauses and
  need individual support checks.
- **Mass flying/player damage**: `Claws of Wirewood` (3 damage + Cycling {2}), `Hurricane`
  ({X}{G} sorcery), `Squall Line` ({X}{G}{G} instant), and `Rockcaster Platoon`
  ({4}{G} activated on a creature) all print the
  `DamageAll(kind: Creature, required_keywords: [Flying])` + `DamagePlayer(who: EachPlayer)` pair.
  Existing analogues: `Corrosive Gale` (DamageAll X with flying filter), `Fire Tempest` /
  `Bloodfire Colossus` (DamageAll + DamagePlayer EachPlayer). Need check X amount support in
  DamagePlayer, cycling, and exact Oracle/rulings (`Claws of Wirewood` 2008-10-01 cycling ruling,
  `Hurricane` 2004-10-04 flying-at-resolution ruling) before selecting.
- **Souleater cycle remnants**: `Insatiable Souleater`, `Immolating Souleater` and
  `Blinding Souleater` are shipped. `Trespassing Souleater` ({U/P}: can't be blocked this turn)
  and `Pestilent Souleater` ({B/P}: gains infect until end of turn; pinned 2011-06-01 redundant
  infect ruling) remain; check `ApplyCombatRestriction`/can't-be-blocked source shape, infect
  keyword support and the cycle-remnant rule before admitting as a trio with another coherent
  Souleater/phyrexian-cost card or deferring.
- **Other loose leads needing full clause/typed triage**: `Dismissive Pyromancer` (loot ability
  with discard-card cost + self-sacrifice 4 damage target creature), `Primal Forcemage`
  ("Whenever another creature you control enters, that creature gets +3/+3 until end of turn";
  check trigger-to-entering-object binding), `Wild Ride` (pump + haste plus Harmonize; check
  remaining Harmonize companions), `Shivan Gorge` (`{2}{R}, {T}` 1 damage to each opponent on a
  land), `Pacification Array` (`{2}, {T}` tap target artifact or creature), `Decisive Denial`
  (choose one modal fight + soft counter), `Trespassing Souleater` (above), `Wilson, Refined
  Grizzly` (uncounterable, reach/vigilance/trample, ward {2}, choose a background),
  `Wandering Eye` / `Revelation` (players play with hands revealed; likely missing typed static),
  `Magus of the Jar` (multi-zone hand/exile/delayed return program; likely unsupported).
- Reminder from queue-v203 prep still worth re-checking live: all remaining Paragon/snow/aura
  leads (landwalk-granting static, supertype addition, color addition, loses-flying, unconditional
  self-doesn't-untap, activated-ability prohibition plus granted defender, snow landwalk,
  activated Surveil remnants, shared conformance fixture resources for color/type-specific target
  legality) require fresh source/rulings and support checks. Do not force partial cards or merge
  merely by normalized text when printed activation costs differ.
