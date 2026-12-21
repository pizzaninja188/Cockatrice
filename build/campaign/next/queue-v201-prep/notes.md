# queue-v201 next-session prep (read-only, unverified)

Nothing here is verified, approved or ready to author. This directory was prepared read-only
while the queue-v201 batch was under independent review. Next session must read live state from
disk and revalidate against pinned bulk/rulings, live registry, `CARDS.md`,
`queue-exclusions.txt`, `blocked.tsv`, partial state, review maps and presentation uniqueness
before selecting.

Leads from the fresh scan after queue-v200 and queue-v201:

- **Subtype-anthem lords (remaining same family shape)**: several clean `AnthemPt` /
  `AnthemKeyword` creature lords remain unimplemented — Drogskol Captain, Knight Exemplar,
  Stromkirk Captain, Oathsworn Giant, Faerie Noble, Battleground Geist, Master of the Pearl
  Trident (Landwalk evasion support check), Chief of the Foundry (artifact creature filter),
  plus other Paragon cycle bodies. Revalidate and check printed keyword support.
- **Aura P/T + keyword/restriction modifiers (remaining same shape)**: Cast into Darkness
  (-2/-0 and can't block), Defensive Stance (-1/+1), Call to Serve (+1/+2, flying, Angel type
  addition), Tall as a Beanstalk (+3/+3, reach, Giant type addition), Sinister Strength
  (+3/+1 and is black; set/added color semantics), On Serra's Wings (legendary supertype
  addition support check), Ghoulflesh (color addition support check). Avoid Fear/Tightening
  Coils (loses-flying field) and Vow cycle (can't attack controller/planeswalker scope) until
  checked.
- **Global toughness/static anthems (remaining same shape)**: Lumithread Field (Morph support),
  Parapet (conditional cast/sacrifice), Leyline of Vitality (opening-hand pregame ability),
  Hold the Gates (per-Gate dynamic count + vigilance), Glory of Warfare (two turn-sensitive
  AnthemPt conditions), Legion's Initiative, Mardu Ascendancy. Verify each typed support before
  admission.
- **Attack-trigger targeted pump cohort (not yet admitted)**: Eel-Hounds (`Trample` + attacks,
  another target creature you control +2/+2 and trample), Burrenton Shield-Bearers (attacks,
  target creature +0/+3), Seedpod Squire (`Flying` + attacks, target creature you control
  without flying +1/+1), Marshal of the Lost (`Deathtouch` + whenever you attack, target
  creature +X/+X where X = attacking creatures), Haunted Hellride (Vehicle attack trigger +
  untap + Crew 1). Note Gruul Beastmaster (Riot), Yotian Frontliner (Unearth), Treetop Ambusher
  (Dash), Mayhem Patrol (Blitz) need unsupported keyword contracts.
- **Snow activated simple cohort (potential 3–10)**: verify supported primitives for Adarkar
  Windform (`{1}{S}` target creature loses flying), Frost Raptor (`{S}{S}` shroud), Goblin
  Rimerunner (`{T}` target creature can't block; `{S}` haste), Ohran Yeti (`{2}{S}` target snow
  creature first strike), Phyrexian Ironfoot (`{1}{S}` untap self), Icebind Pillar (`{S},{T}`
  tap target artifact/creature), Phyrexian Snowcrusher (must attack + `{1}{S}` +1/+0),
  Mouth of Ronom (snow land ping creature), Thermopod (`{S}` haste + sac creature for `{R}`),
  Gelid Shackles / Diamond Faerie / Icehide Troll / Zombie Musher (snow landwalk check).
- **Still-singleton leads from queue-v200-prep**: Claws of Wirewood (damage fliers + each player
  + cycling), Decisive Denial (modal fight/soft counter), Magus of the Jar (activated Memory Jar
  program; mirror the shipped Memory Jar program), Rummaging Wizard (`{2}{U}` surveil 1),
  Shivan Gorge (land each-opponent ping), Trespassing Souleater (`{U/P}` unblockable),
  Wild Ride (Harmonize), Wilson Refined Grizzly, Primal Forcemage (another creature enters
  trigger), Fortifying Provisions/Castle shapes now shipped as anchors.
- **Do not fragment**: the remaining two TSR split-mana storage lands (Fungal Reaches,
  Molten Slagheap) still need a coherent supported storage cohort or deferral; the remaining
  Harmonize unimplemented cards are only Wild Ride and Channeled Dragonfire.
