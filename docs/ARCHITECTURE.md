# Architecture — ruled mode

For structural or cross-component work, read the sections relevant to the changed contract.
This document owns architecture and structural constraints; [AGENTS.md](../AGENTS.md) owns
workflow. Current work and dependencies live in GitHub Issues, not a historical refactor sequence.

For local structured evidence, privacy boundaries, deterministic reconstruction, and live resume,
see [RULED-DIAGNOSTICS.md](RULED-DIAGNOSTICS.md).

The [composable card execution contract](COMPOSABLE-CARD-EXECUTION.md) owns typed result flow,
operation completion and resolution-prompt identity. The
[active authoring reference](../tricerules/tricerules-cards/authoring/CARD-AUTHORING.md#finite-authored-programs)
defines accepted syntax, owner contexts and finite profiles; architectural constraints do not
expand that admission.

---

## 1. System

This fork offers ruled games only: a Rust engine is the only thing that decides what is legal,
and the client can only ask. Servatrice rejects create requests with `ruled_game` absent or false.
The create dialog and autopilot always request ruled games; the legacy local-game action, saved
local-game startup setting, and launcher freeform switch cannot start freeform play.

Upstream freeform infrastructure remains in the source to keep periodic merges manageable.
Shared card, zone, replay, visual-tap and mana-counter paths still support ruled play. Retain
their mode guards; removing product access does not authorize deleting their implementation.
Unsupported engine cards have no manual-play fallback.

```
┌────────────────────┐   Command_RuledPayload    ┌──────────────────────┐   IpcEnvelope    ┌───────────────────┐
│ Cockatrice client  │ ────────────────────────► │ Servatrice           │ ───────────────► │ tricerules-server │
│ (Qt, untrusted)    │                           │ (C++, trusted)       │  (TCP, loopback) │ (Rust sidecar)    │
│                    │ ◄──────────────────────── │                      │ ◄─────────────── │                   │
└────────────────────┘   Event_RuledPayload      └──────────────────────┘   IpcResponse    └───────────────────┘
        view model                                  relay + redaction                       the rules engine
```

| Process | Owns | Explicitly does not own |
|---|---|---|
| **tricerules** (Rust) | *All* rules state: zones, stack, priority, turn structure, combat, mana pools, continuous effects, legality, targeting, RNG. The single writer. | Anything visual. No Oracle/`cards.xml` data exists in `tricerules/`, by design. |
| **Servatrice** (C++) | Accounts, lobby, rooms, chat, replays; the *physical* Cockatrice card objects and zones; per-player hidden-info redaction; seat↔player identity. | Rules. It never decides legality and never derives engine card ids. |
| **Cockatrice** (Qt) | Rendering, input, and a read-only mirror of what the engine told this seat. | Everything else. It is a display; treat any client-side "rule" as a bug. |

**Determinism.** A ruled session is reproducible from `(seed, command log, card_data_hash)`.
Every shuffle derives its `StdRng` from `seed` (opening deal) or from `seed` + `command_index`
(mulligan, library search), and `command_index` also stamps CR 613.7 continuous-effect
timestamps. It advances **only for accepted commands** (`engine/mod.rs::apply_command`) — a
rejected command must not perturb replay, since replay re-applies only the accepted ones.
Servatrice appends every accepted `RuledCommand`'s bytes to `GameReplay.ruled_command_log` and
stamps `ruled_card_data_hash` from the sidecar's `SessionStart` handshake. Any mid-resolution player decision is itself a logged command
(`SubmitResolutionChoice`), which is why resolution choices use park/resume rather than a
callback — see §6.

**Rust card-data build boundary.** `tricerules-card-model` owns stable typed definitions,
primitives, parsing/validation and the immutable `CardRegistry` interface. `tricerules-cards`
owns the embedded RON corpus, presentation fingerprints, global registry assembly, content hash
and offline authoring tools. The engine's production dependencies include the model, never the
embedded-data crate; the sidecar supplies `tricerules_cards::registry::global()` explicitly to
engine constructors. Engine tests may depend on the corpus as a dev dependency. Thus RON and
presentation-data edits rebuild the data crate and final consumers without recompiling engine
library code. Definition or primitive edits correctly invalidate the engine. The final Rust
verification includes `tests/scripts/card_data_boundary_test.ps1` to guard this graph.
Primitive/engine edits still require recompiling engine code, and actual-card test executables
still depend on the embedded corpus.

### Fork wire compatibility

The upstream integration uses the shared `kRuledProtocolVersion` (10018) on both client and
server. Deploy matching updated fork clients and Servatrice together; protocol 14 peers are
rejected before login. `Command_CreateGame.ruled_game` keeps field 15 and upstream
`shuffle_players` uses field 16. The create-game UI and relay disable player shuffling for ruled
games so the engine and physical seat bindings retain the same player identities.
Command-zone casts carry an exact object and zone-change generation through the ordinary
casting/payment transaction. `CommandZoneObjectMap` publishes the public physical bindings,
including empty replacements; its entries reuse the established public-zone entry type.
Tax counts advance only on committed casts. Commander combat damage is tracked independently
for each physical commander and recipient (CR 903.8, 903.10a; September 25, 2026 rules).

Priority automation is engine-owned seat state. `UpdateAutomation` changes a player's private
preferences without passing priority in that command. Accepted updates and `ContinueAutomation`
decisions use the canonical logged gameplay envelope; policy state participates in replay hashes.
Each authoritative batch may offer one server-only continuation with the exact command index and
policy revision. Servatrice schedules it on a bounded timer, rejects client-supplied continuations,
and invalidates queued work on a newer batch or session reset. Disconnect submits a logged pause;
retained preferences remain paused until an explicit pass or control update.

Trigger rules use the existing `TriggerUseKey` origin and captured controller, with optional source
incarnation matching; display strings have no matching role. `AutomationStackRef` translates the
physical spell's object/generation pair or a virtual ability/copy id through the existing recipient
identity projection. Preferences and stack offers are private, and continuation tokens never leave
the relay. Automatic actions still dispatch ordinary passes or the exact optional-choice answer;
targets, payments, ordering, combat and other required decisions remain interactive. Smart auto-pass
requires a proved absence of structural actions; an empty positive affordability-hint set is not
such proof. These shortcuts preserve CR 117.2e, 117.3b-d, 117.4-5, 603.3b and 603.5 (November 6, 2026).

### Where things live

| Area | Path |
|---|---|
| Rules engine + sidecar | `tricerules/` (`-card-model`, `-cards`, `-core`, `-proto`, `-server`) |
| Shared protobuf | `libcockatrice_protocol/libcockatrice/protocol/pb/ruled_v1.proto` |
| Server ruled integration | `libcockatrice_network/libcockatrice/network/server/remote/game/ruled_*.{h,cpp}`, `rules_relay.{h,cpp}` |
| Client ruled view model | `cockatrice/src/game/ruled/` — see its [README](../cockatrice/src/game/ruled/README.md) |
| Ruled prompt panel | `cockatrice/src/game/prompt/game_prompt_widget.{h,cpp}` |

---

## 2. Life of a command — casting Lightning Bolt

One concrete trace. Every ruled action follows this shape; only the `RuledCommand` variant and
the engine entry point differ.

**1 — Click (client, `cockatrice/src/game/ruled/`).**
`CardItem`'s upstream click handler calls the guard
`if (RuledActions::tryHandle…(this)) return;`. `RuledActions::resolveHandActionIndex(state,
HAND_ACTION_CAST_SPELL, card)` maps the clicked `CardItem` to an **engine hand slot** using the
`RuledHandActionSet` the last batch delivered. `handActionNeedsTarget(kind, slot)` says Bolt
needs a target, so `RuledPlayerActions` delegates entry to `RuledPaymentUi`, with `RuledPendingCast`
owning the transaction. `RuledTargetUi` handles target clicks and checks
`currentRuledSpellTargetGroup` against the latest client state — the legal target set
is engine-supplied (`LegalActions.valid_targets_by_hand_slot`), never re-derived from Oracle text.

**2 — Pay and send (client).** Tapping a land is itself a ruled command (`ActivateAbility` on a
mana ability), relayed and broadcast the same way; the mana pool the client shows is the engine's
`ManaPoolUpdated` snapshot, not a local tally. On confirm, `RuledPaymentUi` builds
`ruled::v1::RuledCommand{ cast_spell: { hand_card_index, targets, x_value, flex_payments,
face_index } }`, and `RuledGameController::sendRuledCommand` wraps the serialized bytes in
`Command_RuledPayload` (a `GameCommand` extension).

**3 — Admit (Servatrice, upstream hook).**
`Server_AbstractParticipant::processGameCommand` runs the **ruled command allowlist**: in a ruled
game only chat/leave/concede/judge/kick, the pregame deck commands, `RULED_PAYLOAD`, and the
still-freeform visual `SET_CARD_ATTR`/`INC_COUNTER`/`SET_COUNTER` are accepted; everything else is
`RespInvalidCommand`. The `playerId` passed on is the participant's own server-side member — a
client cannot act as another seat. Then
`Server_Game::processRuledPayload` → `RuledGameDriver::processRuledPayload`.

**4 — Relay (Servatrice → sidecar).** The two `Preview*` commands are answered locally (they are
UI courtesy, never sent to the engine). Everything else goes to
`RulesRelay::playerCommand`, which writes a length-prefixed `IpcEnvelope{PlayerCommand}` on the
loopback socket and blocks for the `IpcResponse` — synchronously, under `Server_Game::gameMutex`.
That is deliberate: keep synchronous relay request/response under the game mutex.
An open but silent connection means the engine is still computing: a live game waits up to 60 seconds
and logs a warning after 5. A closed socket ends the game at once. Because the wait blocks a server
thread, the engine must stay fast: one affordability report shares a single bounded payment search
(`engine/payment/search.rs`), and `ManaCeiling` proves most unpayable costs without searching.

**5 — Decide (engine).** `GameEngine::player_command_ipc` → `apply_command` → `dispatch_command`,
which rejects previews, routes concede first, gates on a parked resolution, and dispatches to
`cast_spell`. On success `dispatch_command` finishes the batch uniformly: `sweep_life`,
`apply_sbas` (skipped while a resolution is parked), `ev_zone_view_sync`, one
`ev_mana_pool_updated` per player, then `legal_actions::fill_legal`. Illegal input returns
`EngineError::Illegal` — the engine never panics on a bad command.

**6 — Mirror onto physical cards (Servatrice).** Only after the engine accepts does the driver
touch Cockatrice objects. HAND and DECK cast reservations keep the exact physical `Server_Card` in
their source zone while payment is pending, then move to the **canonical Stack zone** on commit.
Graveyard and exile casts move to Stack on accepted begin. The canonical zone is the lowest player-id
Stack zone that currently exists. `PendingRuledCastVisual` binds the current physical card ID to the
next `StackPushed`; HAND/DECK reservations are not Stack-resident pending cards. If that canonical
Stack owner departs, Servatrice rehomes the exact committed and public-pending card pointers, in
source order, to the next lowest existing Stack after `RuledBatchSynchronizer::applyBatch(resp)` and
before zone cleanup, any departure snapshot, or object-map publication. It refreshes physical
server-card IDs from those same pointers while preserving committed ObjectId, pending
transaction/caster, and visual identity; canceled public-source casts therefore still return the
original card to their source zone. The batch then proceeds to its optional snapshot and
participant-redacted broadcast (§5).

**7 — Broadcast (Servatrice).** `RuledBroadcastRouter::broadcast` copies the batch, calls
`appendServerObjectMaps` to inject the server-built identity maps, then for **each participant**
produces a redacted copy via `redactBatchForParticipant` (§5) and sends it as a private
`Event_RuledPayload`. Each seat gets a different byte stream.

**8 — Apply (client).** `GameEventHandler`'s `RULED_PAYLOAD` case is one line into
`RuledEventDispatcher::processPayload`, which resets the per-batch legal-action state and calls one
private method per event kind, mutating `RuledClientState` and accumulating a `BatchContext`.
`finishBatch` emits the state's signals; `TabGame`, `GamePromptWidget`, the board and the message
log re-render. Bolt's effect reaches the player as `LifeChanged` (life counter + log),
`StackPushed`/`StackResolved` (stack window), a fresh `ZoneViewSync`/`BattlefieldObjectMap`, and a
new `LegalActions`.

---

## 3. Identity glossary

The most confusing thing in the codebase: distinct ids for what a player thinks of as "a
card". Nothing here is interchangeable.

| Name | Type | Minted by | Scope / lifetime |
|---|---|---|---|
| **engine `ObjectId`** (`oid`) | `u32` / proto `uint32` / `quint32` | engine (`GameState::next_object_id`) | One game object, from creation until it leaves the game. Allocation starts **above** the highest `PlayerId` so a player target and an object can share the `TargetRef.object_id` field unambiguously. |
| **presentation object handle** | positive `uint32` | Servatrice, per session and incarnation epoch | Client-facing object references in events, maps and offered actions. May initially equal the canonical `ObjectId`; it changes when a card emerges face down from a concealed zone. Client commands return the handle and projected generation. |
| **engine `PlayerId`** | `i32` | Servatrice seat id, mirrored into the engine | The seat. Also travels as `TargetRef.object_id` for player targets. |
| **tricerules `card_id`** (`cardId`) | `String`, `snake_case` slug | `tricerules-cards` registry; `id == slugify(name)` (enforced by a registry test) | Printing-independent identity of a *card definition*. May contain `"` or `:`; RON file names use `portable_file_stem(id)` and never define identity. Tokens live in a separate id namespace and are deliberately absent from the session catalog. |
| **Oracle name** | `QString` / `String` | `cards.xml` (Scryfall) | Display and deck lists. The **only** card identity that crosses IPC in `PlayerDeck`; the engine resolves it with `CardRegistry::id_for_name` (trim + lowercase; every face name of a multi-face card resolves to the one card id). |
| **`Server_Card.id`** (`serverCardId`) | `int` | Servatrice, per physical card | Unique within its owner's zones. This is what a client `CardItem` carries on the wire. |
| **engine hand slot** (`handSlot`) | index into `PlayerState.hand` | engine | Valid **only for the batch that reported it**. Any hand change renumbers it. |
| **face index** | `usize` / proto `uint32` | card definition | Index into `CardDefinition.faces`; 0 = front/primary (CR 709/712/715). |

**Rules from tricerules, display from Oracle — never the other way around.** Any mechanical
decision (is it a creature? can it be targeted? what does this ability cost?) must come from the
engine. `CardDatabaseQuerier` answers "what does it look like", nothing more.

### Oracle presentation storage

Oracle writes normalized per-face text into each `cards.xml` card's `<ruled-oracle>` block.
Every `<face card-name="..." face-name="...">` contains a `<text>` element; these external
identities survive the importer's combined display entries for split and Adventure cards and
its separate entries for transform/MDFC faces. The existing card-level `<text>` remains the
ordinary display text. Source URL/version remain in the database's existing `<info>` block.
Names are not identities: when two Oracle cards share a name (Red Herring and its playtest card),
the block keeps one `<face>` per distinct text, and lookup selects the text whose fingerprint the
engine supplies. The engine fingerprints the record its definition pins with `oracle_id`, and
format legality resolves the shared name through the same pin.

`CardInfo` owns a `RuledOracleText` object, and the XML reader, writer, and card clone preserve it.
`RuledPresentationResolver` queries the currently loaded database through `RuledClientHost`,
checks the exact external card/face identity and normalized text fingerprint supplied by the
engine, and selects the published Oracle spans: whole one-based lines, or Unicode-scalar ranges of
one line for a quoted grant, single sentence or single keyword. Fragment offsets are generated in
Rust at refresh time, so the client never parses quotes, sentences or keywords. It never parses
combined display text to guess face boundaries. Missing, malformed, or incompatible face data, or
any out-of-range span, returns the engine fallback as one unit; explicit `Fallback` mappings and
generated choice labels still bypass external text.

There is no companion `cards.ruled-oracle.json` file or separate file watcher. Reimport with
the fork's Oracle and reload the card database after upgrading an old installation; an old
JSON cache is ignored. Database reloads affect subsequent presentation resolution through the
same loaded-card lookup. RON mappings, engine fingerprints, protobuf, and rules authority are
independent of this storage format.

### Who converts what

| Map | Built by | Direction | Notes |
|---|---|---|---|
| `CardCatalog` | **engine**, once, in the `SessionStart` response | `card_id` ↔ Oracle name (+ types, `is_permanent`, per-face labels and exact display-database names) | `FIELD_VISIBILITY_SERVER_ONLY` — it enumerates deck contents, so it is stripped from every client copy. Servatrice reads it through `RuledGameDriver::ruledCardIdForName` / `ruledCardNameForId` / `ruledFaceDisplayName` and **never derives an engine id from a name itself**. |
| `BattlefieldObjectMap` | **Servatrice**, every batch | `(player_id, handle)` → `Server_Card.id`, plus ordinal, `summoning_sick`, `keywords`, `is_creature` | Covers the battlefield **and** the stack zones. Client-side it fills `ownerCardIdToEngineOid` / `engineOidToCardId` / the keyword and creature maps; those legacy names contain presentation handles. |
| `HandSlotMap` | **Servatrice**, on change | `(player_id, hand_index)` → `Server_Card.id` | Recipient-private: redaction keeps only the recipient's own rows. Fills `ownedCardToEngineHandSlot`. Sent only when the mapping differs from the last broadcast (plus whenever the participant set changes — a joiner/reconnector starts empty — and on `resetForNewGame`). **Absent means unchanged; present is a full replacement**, so `applyHandSlotMap` clears before filling. |
| `GraveyardObjectMap` / `ExileObjectMap` | **Servatrice**, every batch | `(player_id, handle)` → `Server_Card.id` | Public-zone targeting and actions, including generation-bound land plays. |
| `RuledPlayerBinding` | **Servatrice**, per player, from each `ZoneViewSync` | `oid` ↔ `Server_Card.id` (battlefield + hand + stack), separately for the graveyard | The server-side source the three maps above are generated from. |

The relay projects canonical references only after physical synchronization. A server-only,
event-ordered identity boundary starts a fresh handle and generation projection for a card entering
the battlefield or exile face down from a concealed zone; public in-place turn-down keeps its
existing handle. Earlier event and last-known-information references retain their own epoch.
The relay accepts only handles issued to the authenticated participant and rejects retired handles;
it translates them back before previews and engine commands. Reconnects reuse active session handles,
and reset discards them. Snapshot provenance and schema checks fail closed when an identity cannot
be projected safely. Engine state, physical bindings, logged commands and deterministic replay keep
canonical identities. `CardsRevealed` occurrence IDs are also projected to opaque session IDs.

Public graveyard and exile moves record their post-move physical IDs immediately. A zone view
preserves those bindings and reorders the physical pile to the reverse of the engine's
oldest-first vector; it must not reassign known IDs by position. For example, a resolving
Lightning Bolt and its dying target can reach the relay's graveyard in a different order from
the engine because physical moves and stack resolution run in separate passes. A changed
public-pile order requires a full recipient-filtered game-state refresh.

**One trap worth naming.** For the concealed-zone resolution choices (`LIBRARY_SEARCH`,
`REVEALED`, `OPPONENT_HAND`) there is no real `Server_Card.id` to hand out, so the relay emits
**sequential indices 0, 1, 2 …** in `candidate_server_card_ids`. Those collide head-on with the
genuine ids of cards in hand and on the battlefield. Every id-keyed pick query must therefore be
gated on `RuledActions::isResolutionPickZoneCard` first.

### Copies of cards in exile

`GameState.card_copies` records every noncard object in exile that copies a card, with why it
exists. A preparation copy lasts as long as its permanent is prepared. A cast-offer copy
(paradigm, CR 702.192 and 707.12) exists only while a resolving ability offers to cast it; if it is
not cast, the next state-based action check removes it (CR 704.5e). Both are cast from exile as
objects, so their stack items are copies that have a stored object, unlike copies made on the stack.

`ExileCardCopyView` publishes both kinds. Only a preparation copy has `preparation_source`.

#### Preparation copies

CR 722 preparation belongs to the permanent's current battlefield incarnation. The engine links
that designation to a distinct noncard object in exile and snapshots the inset through the copied
definition's immutable provenance. Later ability loss, face-down status, or copy changes do not
rewrite an existing inset copy. Leaving the battlefield or unpreparing retires the linked copy;
casting consumes the designation only after all costs have committed. Copies are excluded from
card-only predicates and graveyard-card history.

`ExileCardCopyView` is a full public replacement on every zone snapshot, even when battlefield
objects are omitted. `BattlefieldObject.preparation` carries the designation; the recipient-private
`LegalZoneCastAction.preparation_source` links the current controller's action to the source's
ObjectId and generation. The permanent menu and exile entry submit that same action through shared
targeting and payment. Servatrice maintains dedicated synthetic exile bindings and never moves
those display objects as physical cards. `StackPushed.is_prepare_spell` preserves inset naming
and classification for both cast copies and subsequent spell copies.

Hand conjures and exile copies use the definition's shared display-database identity. Spell events
carry `StackPushed.card_display_name` separately from the rules-facing `description`, so synthetic
stack cards load the combined preparation card's artwork and details. The inset's short name is
still used for rules, actions, and annotations; it must not select a separately printed namesake
such as Stream of Life from the client database.

Because physical exile snapshots are intentionally skipped by the client, `RuledExileCopyDisplay`
materializes these noncard entries after the dispatcher has joined the full public copy snapshot
to the batch's final exile bindings. It uses the relay's exact player/card IDs, updates open zone
views through ordinary zone insertion/removal, and retires only its tracked copies. Repeated
snapshots are idempotent; an empty snapshot removes copies, while an omitted snapshot retains them.

Physical deck aliases exclude preparation inset names: implementing Infirmary Healer does not
implement the separately printed Stream of Life. The inset name remains in the face definition
for rules and presentation. Striking Palette's next-spell trigger uses the existing one-shot event
observer and APNAP pipeline, captures the triggering spell, and shares ordinary copy/retargeting
execution; this primitive also fits Doublecast. Rejoinder's optional tap/untap choice uses the
existing resolution-branch prompt and preserves its originally chosen target (also needed by Twiddle).

Phasing is not implemented. When added, prepared permanents must lose their exile copy on phasing
out and create a fresh one when phasing in prepared, as specified by CR 722.3c; do not model this as
an ordinary zone change or loss of the prepared designation.

### Naming convention

In new and touched code, name the variable after the id: `oid` (engine `ObjectId`), `cardId`
(tricerules slug), `serverCardId` (`Server_Card::getId()`), `handSlot` (engine hand index),
`faceIndex`, `playerId`/`seatId`. Rename stragglers when you are already editing the line;
do not do sweeping renames in an otherwise-unrelated change.

---

## 4. Ruled server facade and collaborators

`RuledGameDriver` is the fork-owned facade for one `Server_Game`. The upstream class keeps only a
`ruledGame` flag, the owning `unique_ptr`, `friend class RuledGameDriver`, a `ruled()` accessor,
and one-line delegators. The facade coordinates three single-owner collaborators:

- `RuledGameSession` owns the `RulesRelay`, deck admission, command canonicalization, seed,
  engine-loss state, and auto-pass policies;
- `RuledBatchSynchronizer` owns engine-object/physical-card bindings, catalog and stack state,
  accepted-command visuals, and authoritative physical batch projection;
- `RuledBroadcastRouter` owns server-built identity-map injection, fail-closed per-recipient
  redaction, the hand-map change cache, and reconnect resolution-choice state.

`RuledBatchSynchronizer::applyBatch` runs the following **authoritative, load-bearing sequence**.
Never merge or reorder these stages:

0. `indexCardCatalogEvents` — refresh the engine card-id/name index when the batch carries a
   catalog. A dev conjure can introduce a name absent from the session's original deck catalog,
   so the refresh must happen before any physical-card creation or reconciliation resolves it;
1. `applyDevCardConjures` — mint and bind physical cards created by dev commands. This precedes
   the identity snapshot because a conjured battlefield card may also move in the same batch, and
   `PermanentMoved` must be able to recover its newly registered physical identity;
2. capture the pre-batch `oid → Server_Card.id` map per player. The engine has already removed
   dead permanents, so the upcoming zone-view sync would otherwise lose the mapping
   `PermanentMoved` needs;
3. `applyTokenCreations` — mint physical token cards (CR 111) so the zone-view sync can bind them;
4. `applyStackPushBindings` — classify copy/ability pushes and bind each physical spell's exact
   stack ObjectId, consuming its pending cast visual once. This follows catalog and token creation
   and precedes moves and removals so a `StackPushed` and `StackObjectRemoved` in one batch can
   still destroy the just-cast physical card; the later presentation pass must not bind it again;
5. `applyPermanentMoves` — translate `PermanentMoved` into `moveCard`, using the pre-batch map;
6. `applyStackObjectsRemovedEvent` — retire an exact stack ObjectId that left without a zone
   destination, deleting its mapped physical card from the canonical stack zone and clearing its
   stack bindings. This is distinct from both `PermanentMoved` (which projects a real zone change)
   and stack resolution/counter events. Because physical push bindings already exist, it can retire
   a same-batch push/removal before zone-view reconciliation and prevent the card from reappearing;
7. `applyPhaseStackAndZoneViews` — apply phase/priority and stack resolve/counter events, then
   reconcile each player's `ZoneViewSync`, rebuilding the identity maps;
8. `applyFaceDisplays` — apply face and effective-display names only after zone-view
   reconciliation has produced fresh object-to-physical-card mappings;
9. `applyAttachmentRestores` — `AuraAttached` → `Event_AttachCard`, using those refreshed maps;
10. `applyLifeManaAndCombatEvents` — apply life totals, mana-pool counters, combat declarations,
   combat damage, and removal from combat.

`RuledBroadcastRouter::broadcast` then stages: `appendServerObjectMaps` (inject the server-built
identity maps) → per-participant `redactBatchForParticipant` → private `Event_RuledPayload`.

---

## 5. Hidden information and the trust model

**Freeform game creation is rejected.** Upstream freeform implementation remains for merge compatibility, but is not an offered game mode.

| Boundary | Trust | What it checks |
|---|---|---|
| Client → Servatrice | **Untrusted.** | Authenticated session; the acting `playerId` is the participant's server-side member, never a client-supplied field. In ruled games the command allowlist (§2 step 3) rejects every freeform manipulation. Ruled legality itself is checked by the engine, not here. |
| Servatrice → sidecar | **Fully trusted.** | Nothing. The sidecar assumes its peer is Servatrice, so the socket is a full-trust boundary: `tricerules-server` binds `127.0.0.1:$TRICERULES_PORT` (default 17381) only, and the relay dials `$TRICERULES_HOST` (default `127.0.0.1`). Never expose that port to a network. |
| Servatrice → clients | Servatrice is authoritative. | Two-stage redaction, below. |

### Redaction is fail-closed, by classification

Every field reachable from `RuledEventBatch` carries a `(field_visibility)` option in
`ruled_v1.proto`: `PUBLIC`, `PER_PLAYER`, or `SERVER_ONLY`. A reflection test in the ruled batch
tests **fails the build when a broadcast-reachable field is unclassified**, so a new field cannot
leak by omission.

`redactBatchForParticipant` then, for each recipient:

1. keeps only that player's `legal_by_player` entry; drops `LogMessage`s routed elsewhere
   (`visible_to_player_id` / `hidden_from_player_id`); trims `HandSlotMap` to the recipient's rows;
   redacts private resolution candidates and injects the physical card ids the recipient is
   allowed to have;
2. captures those explicitly-authorized values, clears **every** `PER_PLAYER` field recursively by
   reflection, restores only the captured ones, then clears every `SERVER_ONLY` field the same way,
   and drops events left empty.

So the default for anything new is *removed*, and a value survives only because a reviewed line
puts it back.

**Private choice kinds** (`isPrivateChoiceKind` in `ruled_utils`): `CHOICE_KIND_HAND_CARDS`,
`CHOICE_KIND_LIBRARY_SEARCH`, `CHOICE_KIND_OPPONENT_HAND` expose a concealed zone, so their
candidates reach only the deciding player; `REVEALED`, `TARGET_OBJECTS`, `LEGEND_KEEP` and
`CARD_NAME` (a typed name, with no candidates) are public. Unknown values are treated as private.

**Known, accepted exposures:** replays contain both players' hidden information by design (the
full command log). Before public deployment or replay sharing, verify authenticated sender
binding, loopback-only sidecar access and explicit disclosure of full-hidden-information captures.

---

### Public reveal contract

`CardsRevealed` is the single public payload: occurrence ID, source effect identity/description,
zone owner, source zone, and immutable card identities (ObjectId, zone-change generation,
definition ID and display name). It is used directly for an instant event, nested in
`ResolutionChoiceRequired.public_reveal`, or in `ActivePublicRevealSnapshot`.

1. An instant reveal calls `engine::reveals::reveal_cards` **before** moving/reordering its cards.
   The helper supports multiple source-owner/zone groups in deterministic encounter order.
2. A public choice over one source cohort uses `reveal_choice`; a custom resolution interrupt
   sets `public_reveal`. The engine's existing candidate list, eligibility and deciding player
   still govern selection. Private looks leave public metadata absent.
3. Active-duration reveal producers publish the same payload with a stable source-occurrence
   ID through the active snapshot. New durations belong in the engine, not in the widget.
4. Instant/choice occurrence IDs are assigned once at the accepted command boundary, after
   automatic settlement. Repeated publication retains the ID; revealing the same physical card
   again gets another ID. Intermediate active snapshots retain their occurrences when replaced.
5. Servatrice routes public snapshot data without trying to recover it from the card's later
   physical zone. Choice click IDs remain temporary and recipient-appropriate. The old ordinary
   `Event_RevealCards` projection is removed from ruled reveals, so it cannot create duplicates
   or invoke the library-top popup exception.
6. `RuledRevealState` owns occurrence history, active-choice association and local dismissal.
   `RuledRevealWindows` is the only public window owner. New reveal mechanics need no Qt popup
   branch. A window title identifies the revealing zone's owner, zone and source effect.

Completed cards use inert synthetic display IDs. Only the current public choice window is tagged
with its occurrence ID and may map a click to an engine candidate. A later choice cannot reuse
an older window's transient candidate indices. Historical snapshots never follow a card into
another hidden zone. The existing replay-seek suppression flag skips historical popup creation;
normal playback restores still-active reveals. Reconnect restores active public state, not a
newly reconstructed history of completed reveals.


## 6. Effect ordering — where ordering is decided

Do not re-derive this per card.

- **Owner vs controller.** A permanent carries both at once and they can differ (reanimation).
  `GameObject::owner` is fixed for the object's life and decides which zone a card returns to
  (CR 400.3), zone membership everywhere off the battlefield, and hidden-info redaction.
  `GameObject::base_controller` is the CR 613 layer-2 base value; `GameObject::controller` is the
  materialized CR 110.2 current controller after continuous effects and decides untap and
  summoning sickness, attack/block legality, ability control and APNAP order, and anthem scoping.
  The per-player `battlefield` list is the **control index** — `oid ∈ players[i].battlefield` iff
  `objects[oid].controller == players[i].id` (asserted in `apply_sbas`). Continuous
  control-change effects are evaluated in layer 2, then the SBA boundary rebuilds that index,
  applies summoning sickness, and removes transitioned permanents from combat. Servatrice mirrors
  the same authoritative membership by moving the existing physical card between player TABLE zones.
- **Characteristics.** `GameEngine::characteristics(oid)` (`engine/characteristics.rs`) is the
  **single** entry point for derived names, controller, types, supertypes, colors, keywords, and P/T. It
  walks the CR 613 layers explicitly: 1 copy → 2 control → 3 text → 4 type → 5 color → 6
  ability adding/removing → 7 P/T (CDA, setters, modifiers, counters, switches). Layers 1–5 and
  the unused layer subparts are explicit stages. Layers 3–5 currently support name, type-line,
  and color replacement effects; implementing another effect in a layer means filling its slot,
  not adding another characteristics path. The calculation is pure
  (state + registry + oid). Inside a read-only scope (`engine/read_memo.rs`) it is memoized,
  with static-source availability and active static abilities, without touching callers.
- **Timestamps.** Continuous effects carry CR 613.7 timestamps stamped from `command_index`;
  `ordered_effects` sorts by timestamp with the vector index as a deterministic tiebreak. That
  function is also the documented insertion point for CR 613.8 dependency ordering, which is
  assessed when a concrete Humility-class card needs it; check current code and tracker first.
- **State-based actions.** `engine/state_based.rs` runs the CR 704.4 fixed point: `apply_sbas`
  loops `apply_sbas_once` until nothing changes, with per-rule passes (704.5f/g/h/j/m/p, plus
  CR 122.3 counter annihilation). SBAs are **not** checked while a resolution is parked; they run
  when it completes.
- **Continuous-effect lifecycle** (creation on ETB, expiry, LTB drain) lives in
  `engine/continuous.rs` — separate from evaluation on purpose.
- **Replacement effects.** `engine/replacement.rs` owns the shared proposed-event choice channel:
  applicable replacement/prevention applications use opaque ids, the CR 616 affected
  controller/owner chooses, and the engine applies one effect then re-evaluates. Damage prevention
  and battlefield entry use that channel today. Entry state is committed before CR 603 triggers,
  so "enters tapped" is never emitted as a later tap event. Regeneration remains a specialized
  destruction-replacement path until it first overlaps another applicable effect.
  Life gains, mills and exile-instead-of-graveyard moves happen inside many commands, so
  `engine/replacement_order.rs` suspends the whole command instead: an undecided order raises
  `EngineError::ReplacementOrderRequired` before anything of that event is committed, the command
  boundary restores the state from before the command and shows the prompt, and the answer runs the
  original command again with every order chosen so far. Code on those paths must therefore
  propagate errors, never swallow or `expect` them, and prepare a whole simultaneous batch before
  its first commit.
- **Resolution.** `engine/resolution/mod.rs` owns stack setup and the target fizzle, routing
  compiled programs to `engine/resolution/program.rs` and legacy effect lists to
  their flat cursor driver. Both lower leaves to `instruction.rs`'s `ResolvedInstruction`, using
  one target-role projection and `EffectCx` construction. Its shared `execute_leaf` path executes
  the primitive, retains actual partial operation facts on suspension and refreshes look permissions.
  The drivers supply their own parked cursor and result context to the shared observer boundary;
  Program output publication, list retries and control-instruction boundaries retain their ordering.
  Ordinary `Perform` leaves reuse effect dispatch; program-only
  result-producing leaves run in the program path. `dispatch.rs` delegates ordinary effects to
  domain submodules (`damage`, `life`, `zones`, `pump_counters`, `mass`, `tokens`, `stack_ops`,
  `misc`) and owns the exhaustive `SpellEffectKind` match, so a new ordinary effect variant needs
  an arm there; the compiler checks that match for exhaustiveness.
- **Operation results.** `state/operation_results.rs` owns explicit typed `OperationInput` values
  and private tagged `OperationResults`. Multiple facts can belong to one operation; an absent
  tag is distinct from a completed empty result. Shared amount/condition readers borrow a
  `ResolutionFacts` view without projecting Program inputs into generic fields. Suspended
  operations retain partial facts separately from the parent's saved run context. Output capture
  checks actual producer tags, cardinality and receipt provenance before publishing typed slots.
- **Finite spell programs.** The model compiles lexical bindings and explicit branch yields into
  an immutable registry program. Each operation family has one compiler path returning its
  lowered effect, validated input, output types and captured context requirements; input producer
  proofs and operation-local target binding checks live in that path. Whole-program target-schema
  and branch checks still run after compilation. Admission restrictions for optional opponent Scry,
  exile-and-copy snapshots and fixed token-copy exceptions remain separate capability checks.
  `engine/resolution/program.rs` sequences its supported leaves,
  retains entered branch paths/cursors and private typed result slots, and reuses draw, discard
  and permanent-choice transactions. `ParkedStackResolution.program` carries that frame through
  suspension; it never reconstructs an entered branch from changed live state. Brainstorm's
  former card-specific draw/put-back continuation is retired. Other effect lists remain legacy
  owners until their families migrate.
- **Mid-resolution choices** never block. Domain transactions and custom `ResolutionInterrupt`s
  park in `GameState::pending_resolution`, emit `resolution_choice_required`, refuse
  every command but `SubmitResolutionChoice`/`Concede`, and resumes on the answer. Because the
  answer is a logged command, determinism holds.

---

## 7. Runtime performance posture

**Card-base size does not affect per-game runtime.** The registry is parsed once per process into
`HashMap`s (`tricerules_cards::registry::global()`); lookups are O(1), and a game touches ~120 cards regardless
of whether the registry holds 800 or 35,000.

What grows is **board complexity**. The hot paths, in the order they are likely to matter:

1. legal-action enumeration, once per priority window (`engine/legal_actions.rs`);
2. triggered-ability scans, once per internal `GameEvent` (`engine/triggers.rs`);
3. the SBA fixed-point loop, which re-queries characteristics per permanent per pass;
4. characteristics recomputation — memoized only inside a read scope (§6), so per-permanent
   loops outside one (SBA passes, mutable command paths, payment probes) still pay for it;
5. zone-view serialization + per-participant redaction, once per batch.

Per-permanent consumers that rescan every permanent are the usual way a command becomes
O(board²). Legal-action generation, trigger collection and zone views open a
`GameEngine::read_memo_scope`, whose shared borrow guarantees the state cannot change while its
cache lives; engine clones start with an empty memo.

**Measure before optimizing.** The paired stress scenario in
`tricerules-core/tests/scenario/performance.rs` drives a large board through a full turn under
`--release` with a wall-time assertion, so growth shows up as a failing test.
`engine/board_scaling_tests.rs` counts derived-query evaluations for one command on boards of
two sizes and fails when that count grows faster than the board, in every test profile. Determinism makes
any profile exactly reproducible. Consider binary card-data embedding only after measured
registry startup exceeds roughly one second or CI regresses; preserve embedded data and replay
hashing rather than runtime file loading. Consider two-letter generated-data sharding only when
a directory exceeds roughly 2,000 files. These are triggers for assessment, not scheduled work.

---

## 8. Fork ownership

The merge manual. Upstream Cockatrice is still a live source of features, so the fork delta
inside upstream files must stay small enough to rebase.

| Tier | What | Rule |
|---|---|---|
| **Fork-owned** | `tricerules/`; `ruled_v1.proto`, `command_ruled_payload.proto`, `event_ruled_payload.proto`; `libcockatrice_network/.../game/ruled_game_driver.*`, `ruled_player_binding.*`, `ruled_utils.*`, `rules_relay.*`; `cockatrice/src/game/ruled/`; `cockatrice/src/game/prompt/game_prompt_widget.*`; `tests/ruled_batch_tests/`, `tests/ruled_client_tests/`, `tests/ruled_e2e_smoke/`, `tests/game_prompt/`, `tests/ruled_utils_test.cpp`; `docs/`; the ruled `scripts/`. | Restructure freely. |
| **Upstream with hooks** | `server_game.{h,cpp}`, `server_abstract_participant.cpp`, `server_abstract_player.h`, `server_player.cpp`; `game_event_handler.{h,cpp}`, `player_actions.{h,cpp}`, `card_item.cpp`, `tab_game.{h,cpp}`, the `zones/` and `player/` files. | **Extraction only.** The delta converges toward a member pointer, one friend declaration, and 1–3-line call-site guards. Never rename, reorder, or rewrite upstream code in place. |
| **Pristine upstream** | Everything else, including `webclient/` and `doc/carddatabase_v3` / `_v4`. | Leave alone — deleting them buys nothing and costs permanent conflicts. |

Conventions that make this greppable:

- Every fork-owned C++ file is prefixed `ruled_` (`rules_relay` predates the convention).
  `grep -rl ruled_` shows fork territory.
- New client fork files go in `cockatrice/src/game/ruled/`.
- `RuledActions::isRuledGame(game)` is the **only** place that reads the `ruled_game` proto flag.
  Never re-inline `game->getGameMetaInfo()->proto().ruled_game()`.
- Keep ruled-mode guards on shared UI paths. Product entry points are ruled-only; do not restore freeform creation or local-game access.

Representative residual hooks, so you know what "small" looks like: `Server_Game` keeps the flag +
`unique_ptr` + friend + accessor + two delegators; `Server_AbstractPlayer` keeps one
`friend struct RuledPlayerBinding`; `GameEventHandler` keeps a `RuledGameHooks` pointer and short delegators. The tab-owned
`RuledGameController` implements those hooks and `RuledClientHost`, owns the dispatcher and
view state, and bridges upstream model objects to graphics through `ruled_client_ui`.
`RuledPlayerActions` extends the single upstream `PlayerActions` instance.

---

### Structural constraints and extension triggers

- Separate pure code motion from behavior changes; characterize unprotected behavior before moving it.
- Keep player sets generic and rules-semantic opponent tests on `GameState::are_opponents`.
- Keep typed RON keyed by card identity, without set metadata or a separate scripting language.
- Preserve the upstream/fork layering and ruled-only product boundary, synchronous relay request/response under the game mutex,
  and one prompt-mode enum. Removed protobuf tags remain reserved; avoid speculative compatibility
  layers in this single-repository fork.
- Keep scenario tests in a shared executable; split large helpers by setup/assertion concern,
  not per-card theme. Use `TurnHistory` for new turn-memory facts, not scattered `GameState` fields.
- Choices use logged park/resume commands, never blocking mid-resolution callbacks. Future AI or
  what-if work must assess replay-based approaches before deep-copying whole game states.
- Extend layer dependency ordering when a concrete card needs it; inspect current implementation
  and interactions first. Historical plans do not prove a capability missing or delivered.
- Scenario save/load and crash recovery are feature requests, not prerequisite refactors. The
  current reconstruction/resume path is documented in [RULED-DIAGNOSTICS.md](RULED-DIAGNOSTICS.md).
- Prioritize extraction when a new mechanic would otherwise grow upstream hooks. Choose unresolved
  work from the live tracker; do not resurrect a completed roadmap step or pre-build trigger-gated work.

## 9. Extension recipes

These recipes summarize ownership and affected files. Card-specific procedure lives in the
canonical card authoring guide; build and test every change according to `AGENTS.md` and
`docs/AGENT-VERIFICATION.md`.

### Add a data-tier card

Use the canonical [card authoring guide](../tricerules/tricerules-cards/authoring/CARD-AUTHORING.md)
for source research, tier selection, RON identity and presentation, generation, partial tracking,
scenario coverage, and completion gates. Architecturally, data-tier cards live anywhere under
`tricerules-cards/data/`; `build.rs` discovers them without a registry-list edit. Rust-only card
data needs no C++ build only when no protocol, relay, client, presentation-transport, or physical
identity contract changed.

### Add a primitive (`SpellEffectKind`, `TriggerCondition`, `AbilityCost`, …)

1. Compare the closest existing primitive and name two real cards or distinct mechanics.
   If only one use fits, justify necessary specialized behavior; do not widen speculatively.
2. Variant in the right `tricerules-card-model/src/primitives/` submodule (`effects`, `targeting`,
   `costs`, `abilities`, `keywords`) — the re-exports keep `primitives::X` paths and RON serde
   names stable.
3. One arm in the exhaustive match in `engine/resolution/mod.rs` (a one-liner) plus the
   implementation in the matching domain submodule.
4. Registry validation in `tricerules-card-model/src/registry.rs` if the primitive has authoring
   constraints; scenario tests; the RON card that motivated it.

### Add a keyword

`Keyword` variant in `primitives/keywords.rs` with its CR citation, the behaviour where it belongs
(`engine/combat.rs`, `state_based.rs`, `targeting.rs`, …), and scenario coverage. **No proto
change**: battlefield keywords cross the wire as `repeated string keywords` (serde variant names)
on `BattlefieldObject` / `BattlefieldObjectMap.Entry`, and the client reads them generically.

### Add an engine event (new mechanic visible to clients)

1. Message + `RuledEvent` oneof field in `ruled_v1.proto` — **with a `(field_visibility)` option on
   every field**, or the reflection test fails.
2. Emit it from the engine (`engine/events.rs` helpers).
3. Servatrice: translate it inside the correct `RuledBatchSynchronizer::applyBatch` pass (§4);
   add redaction handling only if it carries per-player data.
4. Client: **one new private method in `RuledEventDispatcher` plus one `has_*()` line** — never an
   inline block. State it needs lives on `RuledClientState`; anything it needs from the Qt UI goes
   on `RuledClientHost`, never as a direct `AbstractGame`/`Player`/`CardItem` include.
5. Tests: `ruled_batch_test` (server translation), `ruled_client_test` (client translation), and
   `ruled_e2e_smoke_test` if it is on a path that test drives.

A proto change means rebuilding **both** C++ and Rust and running the full suites.

### Add a UI prompt mode

`GamePromptWidget::PromptMode` value + a case in `effectiveMode()`, `updateCombatButtonsVisibility()`
and `applyPromptStateText()`; push it through the single `setRuledPromptState()` entry point from
`TabGame::refreshRuledPromptState()`. Coverage in `tests/game_prompt/`. Combat, priority and sticky
errors stay orthogonal inputs — they legitimately coexist with the modes.

### Add an engine capability

Use this tier only when existing typed primitives and finite Programs cannot express the required
rules. Add reusable typed engine semantics; do not add card-specific resolution handlers. Follow
the [card authoring guide](../tricerules/tricerules-cards/authoring/CARD-AUTHORING.md) for
card-level source review, definition authoring, and coverage.

---

## 10. Test stack

| Layer | Where | Runs |
|---|---|---|
| Rules | `tricerules-core/tests/scenario/` (+ `conformance.rs` checking explicit execution coverage and zone integrity) | `cargo test` |
| Server translation | `tests/ruled_batch_tests/` | `ctest -R ruled_batch_test` |
| Server helpers | `tests/ruled_utils_test.cpp` | `ctest -R ruled_utils_test` |
| Client translation | `tests/ruled_client_tests/` (headless: dispatcher + state + a `FakeHost`) | `ctest -R ruled_client_test` |
| Presentation | `tests/game_prompt/` (offscreen widget) | `ctest -R game_prompt_widget_test` |
| Everything wired | `tests/ruled_e2e_smoke/` — real servatrice + sidecar processes, two protobuf-level clients, one seeded game (~1 s) | in the default `ctest` run |

There is deliberately **no full-GUI click automation**; real-GUI verification stays manual.
Run the E2E smoke after any change to the relay, `ruled_v1.proto`, or ruled `server_game` paths.

Format construction admission and catalogue/replay boundaries are described in [FORMATS.md](FORMATS.md).
