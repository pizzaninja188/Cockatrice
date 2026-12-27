# Ruled game controls

The separate **Game Controls** dock shares its actions with configurable keyboard shortcuts.
Drag its title bar to move it or pop it out independently of the Prompt and Messages docks. Use
**View → Game Controls → Visible / Floating** to reopen or float it. Its position is saved with
the game layout; **View → Reset layout** docks it again. Unavailable game controls are disabled.
Change bindings in shortcut settings; top-row and numpad digits work by default. Shortcuts do not
fire while typing in chat, search, or numeric fields, and holding a key does not repeat it.
Shortcuts work from the battlefield and the floating controls dock.
Spectators and replay viewers have no gameplay controls.

| Key | Action |
| --- | --- |
| 1 | Confirm the current enabled primary action, or pass priority once. Missing selections are never supplied automatically. |
| 2 | Pass until a response or an unconfigured trigger, a required choice, or the end of this turn. |
| 3 / 4 | Answer the current engine-offered Yes / No choice. No is not a general Cancel action. |
| 5 | Clear this game's trigger/answer rules, temporary yields and one-time stop; disable automatic passing. Keep the persistent phase-stop layout. |
| 6 | Pass through the rest of this turn, including new stack items. Required choices still stop you. |
| 8 | Toggle no-action auto-pass (disable bluffing). Ordinary unused mana production does not hold priority. The engine retains priority for usable actions or uncertain availability, and respects phase stops. |
| 0 | Yield toward this turn's end step, stopping for a response or required choice. If already there, stop there. |

The status line shows acknowledged state. “Updating automation” means a request is awaiting its
reply. Clear All and Full Control remain available while another gameplay command is in flight;
they cannot undo a resolution already accepted by the engine.

Auto-pass uses the engine's payment witnesses and conservative negative proofs. Mana sources such
as Forest and Llanowar Elves still count toward paying for a spell or ability, but producing mana
alone is not a reason to stop. Sacrifice costs, damage and tap triggers can matter independently
and preserve priority. This preference does not prohibit manually activating mana abilities.

The status explains phase stops, available land plays/spells/abilities/special actions, required
choices, or uncertain availability. A failed bounded search is not proof that an action is
unavailable. Negative proofs currently cover finite ordinary announcements and stable tap-mana
resources; complex costs, X/modes, state-dependent mana and continuous/static interactions may
retain priority with an uncertainty reason. Full Control and explicit phase stops remain overrides.
Stop reasons are private to the seated player. Matching protocol-10018 clients and server are required.

**Full Control / Hold Priority** stops automatic passing and answers without deleting saved rules.
Manage can pause, resume, inspect or remove rules. A required choice cancels temporary yielding;
answering it leaves automation paused until you explicitly pass or resume it. Disconnect also
cancels temporary yielding and pauses retained preferences. Reconnecting does not resume them.

## Stack menu

Right-click a spell or ability in the stack window:

- **Yield to this item once** passes only when that exact item is on top.
- **Yield to current stack — stop on new items** interrupts when anything new enters the stack.
- **Yield until stack is empty — including new items** includes new responses and triggers.
- For a triggered ability, **This source** remembers that source incarnation and ability.
  It expires when the source changes zones; blinking and reanimating create a new incarnation.
- **All matching sources** explicitly broadens the rule to the same engine-defined ability and
  captured controller. Different abilities with similar wording do not match.
- Eligible optional triggers additionally offer **Always Yes**, **Always No**, and **Ask each time**.
  This preference is separate from yielding priority and covers only that trigger's outer optional
  decision. It does not select targets, make payments, or answer another choice inside its effect.

A trigger rule acts only when its matching trigger is on top. It does not pass over unrelated
objects above it. A resolving optional trigger retains its menu while its Yes/No prompt is open.
When the source incarnation has already left, only the broader matching-sources option is available.

## When a yield ends

A yield that finishes hands control back to your standing settings: phase stops, saved trigger
rules, no-action auto-pass, and Full Control if it was on when you started the yield. It does not
add a stop of its own. This covers a one-item yield whose item left the stack, a stack yield whose
stack emptied, and a turn-long yield whose turn ended. To act in the current phase after the stack
empties, set a phase stop there.

Automation pauses instead, until you pass or resume it, when a yield reaches the phase or end step
you chose, when something interrupts it (a new item during a current-stack yield, or a response
during a yield that stops for one), at a one-time stop, and at a required choice.

## Phase bar

The existing top/bottom boxes retain persistent opponent-turn/own-turn stops. Right-click a phase
for **Stop here once** or **Yield until here**, with an explicit own-turn/opponent-turn scope.
An exclamation mark identifies a one-time stop; an arrow identifies a yield destination. The damage
phase offers separate first-strike and regular combat-damage choices. Untap has no priority stop.

These controls implement ordinary priority and optional-choice decisions under CR 117.2e,
117.3b–d, 117.4–5, 603.3b, 603.5 and 605.3a–b ([November 6, 2026 Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)).
They do not change card definitions, payment legality, state-based actions, or trigger ordering.
