// Fork-owned. See ruled_broadcast_router.h.

#include "ruled_broadcast_router.h"

#include "ruled_batch_synchronizer.h"
#include "ruled_game_driver.h"
#include "ruled_server_diagnostics.h"
#include "ruled_utils.h"
#include "server_abstract_player.h"
#include "server_card.h"
#include "server_cardzone.h"
#include "server_game.h"
#include "server_player.h"

#include <QHash>
#include <algorithm>
#include <libcockatrice/protocol/pb/event_ruled_payload.pb.h>
#include <libcockatrice/protocol/ruled_choice_metadata.h>
#include <libcockatrice/protocol/ruled_private_card_look.h>
#include <libcockatrice/utility/zone_names.h>

RuledBroadcastRouter::RuledBroadcastRouter(Server_Game *_game, RuledBatchSynchronizer *_synchronizer)
    : game(_game), synchronizer(_synchronizer), presentationIdentity(_game)
{
}

void RuledBroadcastRouter::resetForNewGame()
{
    presentationIdentity.reset();
    lastBroadcastHandSlotMap.Clear();
    hasLastBroadcastHandSlotMap = false;
    lastBroadcastHandSlotParticipants.clear();
    pendingResolutionChoice.reset();
    pendingTriggerTarget.reset();
    currentResolutionPromptState.reset();
    pendingResolutionState.Clear();
    pendingAnnouncementState.Clear();
    currentPublicZoneView.reset();
    publicEmblemOrCounterSnapshotRequired = false;
    currentPriority.reset();
    currentStackPresentations.clear();
    faceDownSpellGenerations.clear();
    privateLibraryTopByPlayer.clear();
    privateLibraryTopClearPendingByPlayer.clear();
    currentLegalActionsByPlayer.clear();
    activePublicRevealSnapshot.reset();
    pendingOpeningState.Clear();
}

void RuledBroadcastRouter::broadcast(const ruled::v1::IpcResponse &resp, bool authoritative)
{
    if (!resp.has_batch()) {
        return;
    }
    if (authoritative) {
        updatePendingResolutionChoiceCache(resp);
    }
    ruled::v1::IpcResponse toSend;
    toSend.set_ok(resp.ok());
    toSend.set_error(resp.error());
    toSend.mutable_batch()->CopyFrom(resp.batch());
    appendServerObjectMaps(toSend);
    if (!presentationIdentity.beginBatch(toSend.batch())) {
        qWarning() << "ruled presentation identity boundary is invalid; suppressing batch";
        return;
    }
    if (game->ruled()->diagnostics()) {
        game->ruled()->diagnostics()->projection(toSend);
        game->ruled()->diagnostics()->journal().state("relay", synchronizer->diagnosticSnapshot());
    }
    const ruled::v1::RuledEventBatch &batch = toSend.batch();
    for (auto *participant : game->getParticipants()) {
        GameEventStorage ges;
        const ruled::v1::RuledEventBatch filtered = redactBatchForParticipant(batch, participant);
        Event_RuledPayload ev;
        if (game->ruled()->diagnostics())
            game->ruled()->diagnostics()->decorate(ev);
        std::string bytes;
        filtered.SerializeToString(&bytes);
        ev.set_payload(bytes);
        ges.enqueueGameEvent(ev, -1, GameEventStorageItem::SendToPrivate, participant->getPlayerId());
        ges.sendToGame(game);
    }
}

void RuledBroadcastRouter::updatePendingResolutionChoiceCache(const ruled::v1::IpcResponse &response)
{
    if (response.has_batch() && response.batch().has_payment_preview() && response.batch().events().empty() &&
        response.batch().legal_by_player().empty()) {
        // PaymentPreview is a private query response, not a new authoritative resolution state.
        return;
    }

    const std::optional<ruled::v1::ResolutionChoiceRequired> previousChoice = pendingResolutionChoice;
    const std::optional<ruled::v1::ResolutionPromptState> previousPrompt = currentResolutionPromptState;
    const ruled::v1::RuledEventBatch previousResolutionState = pendingResolutionState;

    pendingTriggerTarget.reset();
    pendingResolutionChoice.reset();
    pendingResolutionState.Clear();
    pendingAnnouncementState.Clear();
    pendingOpeningState.Clear();
    if (!response.has_batch()) {
        currentResolutionPromptState.reset();
        return;
    }
    currentResolutionPromptState.reset();
    if (response.batch().has_resolution_prompt_state()) {
        currentResolutionPromptState.emplace();
        currentResolutionPromptState->CopyFrom(response.batch().resolution_prompt_state());
    }

    const auto activePromptId = [](const std::optional<ruled::v1::ResolutionPromptState> &prompt) {
        return prompt && prompt->active() && prompt->has_resolution_prompt_id() &&
                       prompt->resolution_prompt_id() != 0
                   ? prompt->resolution_prompt_id()
                   : quint64{0};
    };
    const quint64 currentPromptId = activePromptId(currentResolutionPromptState);
    std::optional<ruled::v1::ResolutionChoiceRequired> matchingChoice;
    if (currentPromptId != 0) {
        for (const auto &event : response.batch().events()) {
            if (!event.has_resolution_choice_required())
                continue;
            const auto &choice = event.resolution_choice_required();
            if (choice.resolution_prompt_id() == currentPromptId &&
                choice.deciding_player_id() == currentResolutionPromptState->deciding_player_id()) {
                matchingChoice.emplace();
                matchingChoice->CopyFrom(choice);
            }
        }
    }
    const bool samePromptRefresh = currentPromptId != 0 && previousChoice && previousPrompt &&
                                  activePromptId(previousPrompt) == currentPromptId &&
                                  previousPrompt->deciding_player_id() ==
                                      currentResolutionPromptState->deciding_player_id() &&
                                  previousChoice->resolution_prompt_id() == currentPromptId &&
                                  previousChoice->deciding_player_id() ==
                                      currentResolutionPromptState->deciding_player_id();
    if (matchingChoice)
        pendingResolutionChoice = matchingChoice;
    else if (samePromptRefresh)
        pendingResolutionChoice = previousChoice;

    const auto &legal = response.batch().legal_by_player();
    currentLegalActionsByPlayer.clear();
    for (const auto &entry : legal) {
        currentLegalActionsByPlayer.insert(entry.first, entry.second);
    }
    if (std::any_of(legal.begin(), legal.end(), [](const auto &entry) { return entry.second.has_opening(); })) {
        *pendingOpeningState.mutable_legal_by_player() = legal;
        for (const auto &event : response.batch().events()) {
            if (event.has_phase_changed() || event.has_priority_changed())
                pendingOpeningState.add_events()->CopyFrom(event);
        }
    }
    QHash<quint32, quint64> identityBreakGenerations;
    for (const auto &event : response.batch().events()) {
        if (event.has_presentation_identity_break())
            identityBreakGenerations.insert(event.presentation_identity_break().object_id(),
                                            event.presentation_identity_break().zone_change_generation());
        if (event.has_trigger_needs_target())
            pendingTriggerTarget = event.trigger_needs_target();
        if (event.has_priority_changed())
            currentPriority = event.priority_changed();
        const auto retireStack = [this](quint32 oid) {
            currentStackPresentations.erase(
                std::remove_if(currentStackPresentations.begin(), currentStackPresentations.end(),
                               [oid](const auto &entry) { return entry.object_id() == oid; }),
                currentStackPresentations.end());
            faceDownSpellGenerations.remove(oid);
        };
        if (event.has_phase_changed()) {
            // An engine phase transition requires the preceding stack to be empty.
            currentStackPresentations.clear();
            faceDownSpellGenerations.clear();
        } else if (event.has_stack_pushed()) {
            const auto &pushed = event.stack_pushed();
            retireStack(pushed.object_id());
            currentStackPresentations.append(pushed);
            // The engine starts a new identity for a spell as it is cast face down.
            if (pushed.face_down() && identityBreakGenerations.contains(pushed.object_id()))
                faceDownSpellGenerations.insert(pushed.object_id(),
                                                identityBreakGenerations.value(pushed.object_id()));
        } else if (event.has_stack_targets_changed()) {
            // A reconnecting client is replayed the push, so it must carry the current targets.
            const auto &changed = event.stack_targets_changed();
            for (auto &entry : currentStackPresentations) {
                if (entry.object_id() == changed.object_id())
                    *entry.mutable_targets() = changed.targets();
            }
        } else if (event.has_stack_resolved()) {
            retireStack(event.stack_resolved().object_id());
        } else if (event.has_stack_object_countered()) {
            retireStack(event.stack_object_countered().object_id());
        } else if (event.has_stack_object_removed()) {
            retireStack(event.stack_object_removed().object_id());
        } else if (event.has_permanent_moved()) {
            // Only a matching physical spell on the stack is removed by such a move.
            retireStack(event.permanent_moved().object_id());
        }
        if (event.has_active_public_reveal_snapshot()) {
            activePublicRevealSnapshot = event.active_public_reveal_snapshot();
        }
        if (event.has_zone_view()) {
            auto view = event.zone_view();
            if (view.battlefields_unchanged() && currentPublicZoneView) {
                for (auto &player : *view.mutable_per_player()) {
                    const auto previous = std::find_if(currentPublicZoneView->per_player().begin(), currentPublicZoneView->per_player().end(),
                                                       [&player](const auto &value) { return value.player_id() == player.player_id(); });
                    if (previous != currentPublicZoneView->per_player().end())
                        *player.mutable_battlefield_objects() = previous->battlefield_objects();
                }
                view.set_battlefields_unchanged(false);
            }
            // The reconnect copy needs public abilities and characteristics. Physical hand
            // identities come from the existing recipient-redacted server maps.
            for (auto &player : *view.mutable_per_player()) {
                if (!player.static_emblems().empty() || !player.player_counters().empty() ||
                    player.has_speed())
                    publicEmblemOrCounterSnapshotRequired = true;
                if (player.has_private_library_top()) {
                    privateLibraryTopByPlayer.insert(player.player_id(), player.private_library_top());
                    privateLibraryTopClearPendingByPlayer.remove(player.player_id());
                } else {
                    if (privateLibraryTopByPlayer.contains(player.player_id()))
                        privateLibraryTopClearPendingByPlayer.insert(player.player_id());
                    privateLibraryTopByPlayer.remove(player.player_id());
                }
                player.clear_hand_cards(); player.clear_library_cards(); player.set_private_zones_unchanged(true);
                player.clear_private_library_top();
            }
            currentPublicZoneView = std::move(view);
        }

    }
    if (pendingResolutionChoice) {
        if (samePromptRefresh && legal.empty())
            *pendingResolutionState.mutable_legal_by_player() = previousResolutionState.legal_by_player();
        else
            *pendingResolutionState.mutable_legal_by_player() = legal;
    }
    if (pendingResolutionChoice) {
        if (currentPublicZoneView)
            pendingResolutionState.add_events()->mutable_zone_view()->CopyFrom(*currentPublicZoneView);
        if (pendingResolutionChoice->choice_kind() == ruled::v1::CHOICE_KIND_SPECIAL_CAST) {
            bool addedManaPool = false;
            for (const auto &event : response.batch().events()) {
                if (event.has_mana_pool_updated()) {
                    pendingResolutionState.add_events()->CopyFrom(event);
                    addedManaPool = true;
                }
            }
            if (samePromptRefresh && !addedManaPool) {
                for (const auto &event : previousResolutionState.events()) {
                    if (event.has_mana_pool_updated())
                        pendingResolutionState.add_events()->CopyFrom(event);
                }
            }
        }
    }
    if (std::any_of(legal.begin(), legal.end(), [](const auto &entry) {
            return entry.second.has_pending_spell_cast() || entry.second.has_pending_ability_activation() ||
                   entry.second.has_pending_attack_declaration();
        })) {
        *pendingAnnouncementState.mutable_legal_by_player() = legal;
        if (currentPublicZoneView)
            pendingAnnouncementState.add_events()->mutable_zone_view()->CopyFrom(*currentPublicZoneView);
        for (const auto &event : response.batch().events()) {
            if (event.has_mana_pool_updated())
                pendingAnnouncementState.add_events()->CopyFrom(event);
        }
        // A begun resolution-time cast has superseded its offer prompt until cancel restores it.
        // Other choices, such as damage replacement during mana payment, remain live alongside
        // the cast transaction and must be restored to a reconnecting participant.
        if (pendingResolutionChoice && pendingResolutionChoice->choice_kind() == ruled::v1::CHOICE_KIND_SPECIAL_CAST &&
            std::any_of(legal.begin(), legal.end(), [](const auto &entry) { return entry.second.has_pending_spell_cast(); })) {
            pendingResolutionChoice.reset();
            pendingResolutionState.Clear();
        }
    }
}

void RuledBroadcastRouter::enqueuePendingResolutionChoiceForParticipant(Server_AbstractParticipant *participant,
                                                                        ResponseContainer &rc)
{
    if (!participant) {
        return;
    }
    const bool opening = !pendingOpeningState.legal_by_player().empty();
    const bool casting = !pendingAnnouncementState.legal_by_player().empty();
    const bool hasPublicHand = currentPublicZoneView &&
                               std::any_of(currentPublicZoneView->per_player().begin(),
                                           currentPublicZoneView->per_player().end(),
                                           [](const auto &player) { return player.has_public_hand(); });
    const bool hasActiveReveal = activePublicRevealSnapshot && activePublicRevealSnapshot->reveals_size() > 0;
    const bool hasPrivateLibraryTop = privateLibraryTopByPlayer.contains(participant->getPlayerId());
    const bool hasPrivateLibraryTopClear = privateLibraryTopClearPendingByPlayer.contains(participant->getPlayerId());
    const bool hasPublicSnapshot = hasPublicHand || hasActiveReveal || hasPrivateLibraryTop ||
                                   hasPrivateLibraryTopClear || !currentStackPresentations.isEmpty() ||
                                   pendingTriggerTarget || publicEmblemOrCounterSnapshotRequired;
    ruled::v1::IpcResponse snapshot;
    auto *batch = snapshot.mutable_batch();
    if (opening) {
        batch->CopyFrom(pendingOpeningState);
        // CR 103.6 actions can park on entry/counter replacements before the first turn.
        // Restore the opening cursor and the still-active choice together.
        if (pendingResolutionChoice)
            batch->add_events()->mutable_resolution_choice_required()->CopyFrom(*pendingResolutionChoice);
    } else if (casting) {
        batch->CopyFrom(pendingAnnouncementState);
        if (pendingResolutionChoice && pendingResolutionChoice->choice_kind() != ruled::v1::CHOICE_KIND_SPECIAL_CAST) {
            batch->add_events()->mutable_resolution_choice_required()->CopyFrom(*pendingResolutionChoice);
        }
    } else if (pendingResolutionChoice) {
        batch->add_events()->mutable_resolution_choice_required()->CopyFrom(*pendingResolutionChoice);
        *batch->mutable_legal_by_player() = pendingResolutionState.legal_by_player();
        for (const auto &event : pendingResolutionState.events())
            batch->add_events()->CopyFrom(event);
    } else if (currentPublicZoneView && hasPublicSnapshot) {
        batch->add_events()->mutable_zone_view()->CopyFrom(*currentPublicZoneView);
        if (hasPrivateLibraryTop || hasPrivateLibraryTopClear) {
            const auto legal = currentLegalActionsByPlayer.constFind(participant->getPlayerId());
            if (legal != currentLegalActionsByPlayer.cend()) {
                (*batch->mutable_legal_by_player())[participant->getPlayerId()].CopyFrom(legal.value());
            } else {
                // An empty entry authoritatively clears per-batch UI state if no action was
                // offered at the snapshot point (for example because priority was elsewhere).
                (*batch->mutable_legal_by_player())[participant->getPlayerId()].Clear();
            }
        }
    }
    if (hasPrivateLibraryTopClear && currentPublicZoneView) {
        const bool hasZoneView = std::any_of(batch->events().begin(), batch->events().end(),
                                             [](const auto &event) { return event.has_zone_view(); });
        if (!hasZoneView)
            batch->add_events()->mutable_zone_view()->CopyFrom(*currentPublicZoneView);
        if (!batch->legal_by_player().contains(participant->getPlayerId()))
            (*batch->mutable_legal_by_player())[participant->getPlayerId()].Clear();
    }
    if (!currentStackPresentations.isEmpty()) {
        const auto legal = currentLegalActionsByPlayer.constFind(participant->getPlayerId());
        if (legal != currentLegalActionsByPlayer.cend() &&
            !batch->legal_by_player().contains(participant->getPlayerId()))
            (*batch->mutable_legal_by_player())[participant->getPlayerId()].CopyFrom(legal.value());
        const bool hasPriority = std::any_of(batch->events().begin(), batch->events().end(),
                                             [](const auto &event) { return event.has_priority_changed(); });
        // Terminal batches publish no legal entries and no priority; never revive a departed seat.
        if (!hasPriority && currentPriority && currentLegalActionsByPlayer.contains(currentPriority->player_id()))
            batch->add_events()->mutable_priority_changed()->CopyFrom(*currentPriority);
    }
    if (currentResolutionPromptState)
        batch->mutable_resolution_prompt_state()->CopyFrom(*currentResolutionPromptState);
    if (activePublicRevealSnapshot)
        batch->add_events()->mutable_active_public_reveal_snapshot()->CopyFrom(*activePublicRevealSnapshot);
    // Every join/reconnect needs a complete identity-map replacement, including an idle seat.
    // Public battlefield status (such as phasing) lives in BattlefieldObjectMap, while the
    // recipient redactor keeps face-down identities private. appendServerObjectMaps also emits
    // the complete face-down map, replacing stale private lookups on the joining client.
    appendServerObjectMaps(snapshot);
    // Reconnecting an existing seat does not change the broadcast participant set. Still restore
    // its hand identities if the ordinary delta map was elided.
    const bool hasHandMap = std::any_of(batch->events().begin(), batch->events().end(),
                                        [](const auto &event) { return event.has_hand_slot_map(); });
    if (!hasHandMap && hasLastBroadcastHandSlotMap)
        batch->add_events()->mutable_hand_slot_map()->CopyFrom(lastBroadcastHandSlotMap);
    // Maps and the latest zone view precede the complete stack replay. Any pending resolution
    // choice follows it: a replayed copy must not clear a newer copy-target prompt.
    const ruled::v1::RuledEventBatch prior = *batch;
    batch->clear_events();
    for (const auto &event : prior.events()) {
        if (!event.has_resolution_choice_required())
            batch->add_events()->CopyFrom(event);
    }
    for (const auto &pushed : currentStackPresentations)
        batch->add_events()->mutable_stack_pushed()->CopyFrom(pushed);
    if (pendingTriggerTarget)
        batch->add_events()->mutable_trigger_needs_target()->CopyFrom(*pendingTriggerTarget);
    for (const auto &event : prior.events()) {
        if (event.has_resolution_choice_required())
            batch->add_events()->CopyFrom(event);
    }
    batch->set_replace_stack_presentation(true);
    const ruled::v1::RuledEventBatch filtered = redactBatchForParticipant(*batch, participant);
    if (hasPrivateLibraryTopClear &&
        std::any_of(filtered.events().begin(), filtered.events().end(),
                    [](const auto &event) { return event.has_zone_view(); })) {
        privateLibraryTopClearPendingByPlayer.remove(participant->getPlayerId());
    }

    Event_RuledPayload event;
    if (game->ruled()->diagnostics())
        game->ruled()->diagnostics()->decorate(event);
    std::string bytes;
    filtered.SerializeToString(&bytes);
    event.set_payload(bytes);
    rc.enqueuePostResponseItem(ServerMessage::GAME_EVENT_CONTAINER, game->prepareGameEvent(event, -1));
}

void RuledBroadcastRouter::appendFaceDownObjectMap(ruled::v1::IpcResponse &toSend)
{
    ruled::v1::RuledEvent faceDownEvent;
    auto *faceDownMap = faceDownEvent.mutable_face_down_object_map();
    for (Server_AbstractPlayer *ab : game->getPlayers().values()) {
        if (!ab) {
            continue;
        }
        auto *player = static_cast<Server_Player *>(ab);
        const int playerId = player->getPlayerId();
        const RuledPlayerBinding &binding = synchronizer->playerBinding(playerId);
        for (auto it = binding.engineOidToServerCardId.constBegin();
             it != binding.engineOidToServerCardId.constEnd(); ++it) {
            const quint32 oid = it.key();
            if (!binding.isEngineOidFaceDown(oid)) {
                continue;
            }
            Server_Card *card = binding.findCardByEngineOid(player, oid);
            if (!card || !card->getZone() || card->getZone()->getName() != ZoneNames::TABLE) {
                continue;
            }
            auto *entry = faceDownMap->add_entries();
            entry->set_viewer_player_id(playerId);
            entry->set_engine_object_id(oid);
            entry->set_zone_change_generation(binding.engineOidZoneChangeGeneration(oid));
            entry->set_server_card_id(card->getId());
            if (card->getZone()->getPlayer()) {
                entry->set_zone_player_id(card->getZone()->getPlayer()->getPlayerId());
            }
            const QString cardId = binding.engineOidUnderlyingCardId(oid);
            const QString cardName = synchronizer->faceDisplayName(cardId, 0);
            entry->set_card_name((cardName.isEmpty() ? card->getName() : cardName).toStdString());
        }
    }
    const auto addEntry = [&](int viewerId, quint32 oid, quint64 generation, const Server_Card *card,
                              const QString &cardId) {
        auto *entry = faceDownMap->add_entries();
        entry->set_viewer_player_id(viewerId);
        entry->set_engine_object_id(oid);
        entry->set_zone_change_generation(generation);
        entry->set_server_card_id(card->getId());
        if (card->getZone()->getPlayer())
            entry->set_zone_player_id(card->getZone()->getPlayer()->getPlayerId());
        const QString cardName = synchronizer->faceDisplayName(cardId, 0);
        entry->set_card_name((cardName.isEmpty() ? card->getName() : cardName).toStdString());
    };
    // CR 708.5: a player may look at a face-down spell they control.
    for (auto it = faceDownSpellGenerations.constBegin(); it != faceDownSpellGenerations.constEnd(); ++it) {
        const auto cardId = synchronizer->ruledStackObjectIdToServerCardId.constFind(it.key());
        const auto caster = synchronizer->ruledStackObjectIdToCasterPlayerId.constFind(it.key());
        if (cardId == synchronizer->ruledStackObjectIdToServerCardId.constEnd() ||
            caster == synchronizer->ruledStackObjectIdToCasterPlayerId.constEnd())
            continue;
        for (Server_AbstractPlayer *holder : game->getPlayers().values()) {
            Server_CardZone *stack = holder ? holder->getZones().value(ZoneNames::STACK) : nullptr;
            if (Server_Card *card = stack ? stack->getCard(*cardId, nullptr, false) : nullptr) {
                addEntry(*caster, it.key(), it.value(), card, synchronizer->cardIdForName(card->getName()));
                break;
            }
        }
    }
    if (currentPublicZoneView) {
        for (const auto &viewer : currentPublicZoneView->per_player()) {
            const int viewerId = viewer.player_id();
            // Face-down creatures of other players that an effect lets this player look at.
            for (const auto &hidden : viewer.private_face_down_creatures()) {
                for (Server_AbstractPlayer *ab : game->getPlayers().values()) {
                    auto *holder = static_cast<Server_Player *>(ab);
                    const Server_Card *card =
                        holder ? synchronizer->playerBinding(holder->getPlayerId())
                                     .findCardByEngineOid(holder, hidden.object_id())
                               : nullptr;
                    if (card && card->getZone() && card->getZone()->getName() == ZoneNames::TABLE) {
                        addEntry(viewerId, hidden.object_id(), hidden.zone_change_generation(), card,
                                 QString::fromStdString(hidden.card_id()));
                        break;
                    }
                }
            }
            for (const auto &hidden : viewer.hideaway_exile_cards()) {
                auto *owner = static_cast<Server_Player *>(game->getPlayer(hidden.owner_player_id()));
                if (!owner) {
                    continue;
                }
                const RuledPlayerBinding &binding = synchronizer->playerBinding(hidden.owner_player_id());
                const int serverCardId = binding.exileEngineOidToServerCardId.value(hidden.object_id(), -1);
                Server_CardZone *exile = owner->getZones().value(ZoneNames::EXILE);
                Server_Card *card = exile && serverCardId >= 0 ? exile->getCard(serverCardId, nullptr, false) : nullptr;
                if (!card) {
                    continue;
                }
                addEntry(viewerId, hidden.object_id(), hidden.zone_change_generation(), card,
                         QString::fromStdString(hidden.card_id()));
            }
        }
    }
    *toSend.mutable_batch()->add_events() = faceDownEvent;
}

// Appends the server-built identity-map events to the outgoing batch: a
// BattlefieldObjectMap so clients can map their visible CardItem (Server_Card.id)
// back to the engine ObjectId that DeclareAttackers / DeclareBlockers expects, a
// HandSlotMap (zone_view hand/lib fields are cleared before broadcast), and a
// GraveyardObjectMap for graveyard spell targets. Rebuilt every batch from the latest sync.
void RuledBroadcastRouter::appendServerObjectMaps(ruled::v1::IpcResponse &toSend)
{
    {
        ruled::v1::RuledEvent mapEvent;
        auto *map = mapEvent.mutable_battlefield_object_map();
        for (Server_AbstractPlayer *ab : game->getPlayers().values()) {
            if (!ab) {
                continue;
            }
            auto *pl = static_cast<Server_Player *>(ab);
            const RuledPlayerBinding &binding = synchronizer->playerBinding(pl->getPlayerId());
            const QHash<quint32, int> oidMap = binding.engineOidToServerCardId;
            Server_CardZone *tableZone = pl->getZones().value(ZoneNames::TABLE);
            int ordinal = 0;
            // Iterate the table zone in current order so `ordinal` matches the
            // controller-order seen in RuledPerPlayerView.battlefield.
            if (tableZone) {
                for (Server_Card *card : tableZone->getCards()) {
                    if (!card) {
                        continue;
                    }
                    QString tr = synchronizer->cardIdForName(card->getName());
                    quint32 engineOid = 0;
                    bool found = false;
                    for (auto it = oidMap.constBegin(); it != oidMap.constEnd(); ++it) {
                        if (it.value() == card->getId()) {
                            engineOid = it.key();
                            found = true;
                            break;
                        }
                    }
                    if (!found) {
                        ++ordinal;
                        continue;
                    }
                    auto *entry = map->add_entries();
                    entry->set_player_id(pl->getPlayerId());
                    entry->set_engine_object_id(engineOid);
                    entry->set_card_id(tr.toStdString());
                    entry->set_ordinal(static_cast<uint32_t>(ordinal));
                    entry->set_server_card_id(card->getId());
                    entry->set_summoning_sick(binding.isEngineOidSummoningSick(engineOid));
                    if (binding.isEngineOidHaste(engineOid)) {
                        entry->add_keywords("Haste");
                    }
                    if (binding.isEngineOidTrample(engineOid)) {
                        entry->add_keywords("Trample");
                    }
                    entry->set_is_creature(binding.isEngineOidCreature(engineOid));
                    entry->set_phased_out(binding.isEngineOidPhasedOut(engineOid));
                    ++ordinal;
                }
            }
            Server_CardZone *stackZone = pl->getZones().value(ZoneNames::STACK);
            if (stackZone) {
                int stackOrdinal = 0;
                for (Server_Card *stackCard : stackZone->getCards()) {
                    if (!stackCard) {
                        continue;
                    }
                    quint32 stackOid = 0;
                    bool foundStackOid = false;
                    for (auto it = synchronizer->ruledStackObjectIdToServerCardId.constBegin();
                         it != synchronizer->ruledStackObjectIdToServerCardId.constEnd(); ++it) {
                        if (it.value() == stackCard->getId()) {
                            stackOid = it.key();
                            foundStackOid = true;
                            break;
                        }
                    }
                    if (!foundStackOid) {
                        const auto pending = std::find_if(
                            synchronizer->ruledPendingCastVisualQueue.cbegin(),
                            synchronizer->ruledPendingCastVisualQueue.cend(), [&stackCard](const auto &entry) {
                                return !entry.moveOnCommit && entry.serverCardId == stackCard->getId() &&
                                       entry.reservedObjectId != 0;
                            });
                        if (pending != synchronizer->ruledPendingCastVisualQueue.cend()) {
                            stackOid = pending->reservedObjectId;
                            foundStackOid = true;
                        }
                    }
                    if (!foundStackOid) {
                        ++stackOrdinal;
                        continue;
                    }
                    QString tr = synchronizer->cardIdForName(stackCard->getName());
                    auto *entry = map->add_entries();
                    entry->set_player_id(pl->getPlayerId());
                    entry->set_engine_object_id(stackOid);
                    entry->set_card_id(tr.toStdString());
                    entry->set_ordinal(static_cast<uint32_t>(stackOrdinal));
                    entry->set_server_card_id(stackCard->getId());
                    entry->set_summoning_sick(false);
                    ++stackOrdinal;
                }
            }
        }
        // Only inject when we have something useful so trivial batches stay small.
        if (map->entries_size() > 0) {
            *toSend.mutable_batch()->add_events() = mapEvent;
        }
    }
    appendFaceDownObjectMap(toSend);
    // zone_view hand/lib fields are cleared before broadcast; publish hand index <-> Server_Card.id separately for
    // ruled UI intents. Injected only when the mapping actually changed since the last broadcast:
    // the client keeps the previous map when the event is absent and replaces it wholesale when it
    // is present, so re-sending an identical map on every priority pass and mana tap is pure waste.
    {
        ruled::v1::RuledEvent handEv;
        auto *hm = handEv.mutable_hand_slot_map();
        // Player order (QMap by id) and hand index order are both deterministic, which is what lets
        // the change check below compare serialized bytes instead of diffing entries.
        for (Server_AbstractPlayer *ab : game->getPlayers().values()) {
            if (!ab) {
                continue;
            }
            auto *pl = static_cast<Server_Player *>(ab);
            Server_CardZone *handZone = pl->getZones().value(ZoneNames::HAND);
            if (!handZone) {
                continue;
            }
            const int pid = pl->getPlayerId();
            const int reservedCardId = synchronizer->pendingHandCardId(pid);
            int handIndex = 0;
            for (int i = 0; i < handZone->getCards().size(); ++i) {
                Server_Card *c = handZone->getCards().at(i);
                if (!c || c->getId() == reservedCardId) {
                    continue;
                }
                auto *ent = hm->add_entries();
                ent->set_player_id(pid);
                ent->set_hand_index(static_cast<uint32_t>(handIndex++));
                ent->set_server_card_id(c->getId());
            }
        }
        // A joiner or reconnector starts with an empty client-side map, so a changed participant
        // set forces a re-send even when no hand moved.
        QSet<int> participantIds;
        for (auto it = game->getParticipants().constBegin(); it != game->getParticipants().constEnd(); ++it) {
            participantIds.insert(it.key());
        }
        const bool participantsChanged = participantIds != lastBroadcastHandSlotParticipants;
        const bool mapChanged =
            !hasLastBroadcastHandSlotMap || hm->SerializeAsString() != lastBroadcastHandSlotMap.SerializeAsString();
        if (participantsChanged || mapChanged) {
            lastBroadcastHandSlotMap.CopyFrom(*hm);
            hasLastBroadcastHandSlotMap = true;
            lastBroadcastHandSlotParticipants = participantIds;
            *toSend.mutable_batch()->add_events() = handEv;
        }
    }
    {
        ruled::v1::RuledEvent event;
        auto *map = event.mutable_command_zone_object_map();
        for (auto *player : game->getPlayers().values()) {
            if (!player) {
                continue;
            }
            const auto &bindings =
                synchronizer->playerBinding(player->getPlayerId()).commandZoneEngineOidToServerCardId;
            for (auto it = bindings.constBegin(); it != bindings.constEnd(); ++it) {
                auto *entry = map->add_entries();
                entry->set_player_id(player->getPlayerId());
                entry->set_engine_object_id(it.key());
                entry->set_server_card_id(it.value());
            }
        }
        *toSend.mutable_batch()->add_events() = event;
    }
    // Graveyard OID map: lets the client map engine OIDs in valid_graveyard_ids to
    // server card ids so graveyard cards can be clicked as spell targets.
    {
        ruled::v1::RuledEvent graveyardEv;
        auto *gm = graveyardEv.mutable_graveyard_object_map();
        for (Server_AbstractPlayer *ab : game->getPlayers().values()) {
            if (!ab) {
                continue;
            }
            auto *pl = static_cast<Server_Player *>(ab);
            const QHash<quint32, int> gravOidMap =
                synchronizer->playerBinding(pl->getPlayerId()).graveyardEngineOidToServerCardId;
            for (auto it = gravOidMap.constBegin(); it != gravOidMap.constEnd(); ++it) {
                auto *entry = gm->add_entries();
                entry->set_player_id(pl->getPlayerId());
                entry->set_engine_object_id(it.key());
                entry->set_server_card_id(it.value());
            }
        }
        // This is a full replacement, including when empty. Omitting the event after the last
        // graveyard card leaves would retain the client's old Server_Card.id -> engine OID binding;
        // that stale identity can later make a repeated public-zone cast appear on the wrong pile.
        *toSend.mutable_batch()->add_events() = graveyardEv;
    }
    // Exile OID map: Adventure legal actions name an engine object, while clicks carry a
    // Server_Card id. Publish the binding for every public exile pile.
    {
        ruled::v1::RuledEvent exileEv;
        auto *map = exileEv.mutable_exile_object_map();
        for (Server_AbstractPlayer *ab : game->getPlayers().values()) {
            if (!ab) {
                continue;
            }
            auto *player = static_cast<Server_Player *>(ab);
            const auto &oidMap = synchronizer->playerBinding(player->getPlayerId()).exileEngineOidToServerCardId;
            Server_CardZone *exile = player->getZones().value(ZoneNames::EXILE);
            for (auto it = oidMap.constBegin(); it != oidMap.constEnd(); ++it) {
                auto *entry = map->add_entries();
                entry->set_player_id(player->getPlayerId());
                entry->set_engine_object_id(it.key());
                entry->set_server_card_id(it.value());
                Server_Card *card = exile ? exile->getCard(it.value(), nullptr, false) : nullptr;
                if (card)
                    entry->set_face_down(card->getFaceDown());
            }
        }
        // An empty map is meaningful: it clears client-side identity after the last exiled card
        // leaves. Unlike an omitted retained snapshot, this server-built map is a full replacement.
        *toSend.mutable_batch()->add_events() = exileEv;
    }
}

// Per-participant hidden-info redaction: keeps only the participant's own legal actions,
// drops LogMessage events not meant for them, and redacts/augments tier-3 resolution
// choice candidates by choice kind.
ruled::v1::RuledEventBatch RuledBroadcastRouter::redactBatchForParticipant(const ruled::v1::RuledEventBatch &batch,
                                                                           Server_AbstractParticipant *participant)
{
    ruled::v1::RuledEventBatch filtered;
    filtered.CopyFrom(batch);
    filtered.clear_legal_by_player();
    const auto it = batch.legal_by_player().find(participant->getPlayerId());
    if (it != batch.legal_by_player().end()) {
        (*filtered.mutable_legal_by_player())[participant->getPlayerId()] = it->second;
    }
    // Drop LogMessage events directed at a different player or explicitly hidden from this one.
    for (int ei = filtered.events_size() - 1; ei >= 0; --ei) {
        const auto &ev = filtered.events(ei);
        if (!ev.has_log()) {
            continue;
        }
        const auto &log = ev.log();
        if (log.has_private_card_look() && (participant->isSpectator() || !ruledPrivateCardLookRouteValid(log))) {
            filtered.mutable_events()->DeleteSubrange(ei, 1);
            continue;
        }
        if (log.has_visible_to_player_id() && log.visible_to_player_id() != participant->getPlayerId()) {
            filtered.mutable_events()->DeleteSubrange(ei, 1);
        } else if (log.has_hidden_from_player_id() && log.hidden_from_player_id() == participant->getPlayerId()) {
            filtered.mutable_events()->DeleteSubrange(ei, 1);
        }
    }
    QHash<quint32, QSet<int>> faceDownViewersByObjectId;
    for (int ei = batch.events_size() - 1; ei >= 0; --ei) {
        const auto &event = batch.events(ei);
        if (!event.has_face_down_object_map()) {
            continue;
        }
        for (const auto &entry : event.face_down_object_map().entries()) {
            faceDownViewersByObjectId[entry.engine_object_id()].insert(entry.viewer_player_id());
        }
        break;
    }
    {
        // Redact private candidates of a tier-3 resolution choice (CR 608) from everyone but the
        // deciding player, unless the engine explicitly authorizes a public reveal. Some private
        // kinds expose a concealed zone (see isPrivateChoiceKind):
        // HAND_CARDS reveals a player's hand, LIBRARY_SEARCH their library, LIBRARY_TOP the top of
        // their library, MANIFEST_DREAD the top two, OPPONENT_HAND another player's hand, so only
        // the decider sees the candidate object ids / names by default. The simultaneous-entry
        // order is also private because the candidates have not entered yet, even when their
        // source zones are public. A choice carrying
        // ALL_PARTICIPANTS publishes those identities to every recipient, but the prompt and
        // eligibility mask remain exclusive to the decider.
        // For HAND_CARDS, inject candidate_server_card_ids for the deciding player
        // so the client can map engine OIDs to physical hand CardItems for the hand-click UI.
        // For library-image choices, inject by name-matching from the decider's deck zone
        // so the client can open the deck zone view and use deck-card click-to-pick (like Gifts Ungiven
        // search step). For REVEALED, inject from the non-deciding player's deck
        // so the client can render the revealed cards in a zone popup for the opponent's pick step.
        for (int ei = 0; ei < filtered.events_size(); ++ei) {
            if (!filtered.events(ei).has_resolution_choice_required()) {
                continue;
            }
            auto *rcr = filtered.mutable_events(ei)->mutable_resolution_choice_required();
            if (!ruledTokenChoiceMetadataValid(*rcr)) {
                rcr->clear_candidate_object_ids();
                rcr->clear_candidate_card_ids();
                rcr->clear_candidate_names();
                rcr->clear_candidate_server_card_ids();
                rcr->clear_candidate_token_identities();
                rcr->clear_public_reveal();
                rcr->set_min(1);
                rcr->set_max(0);
                rcr->set_prompt_text("Resolution choice metadata is unavailable.");
            }
            if (rcr->deciding_player_id() != participant->getPlayerId())
                rcr->clear_candidate_token_identities();
            bool malformedAlternatives =
                rcr->selection_alternatives_size() > 0 &&
                rcr->choice_kind() != ruled::v1::CHOICE_KIND_HAND_CARDS &&
                rcr->choice_kind() != ruled::v1::CHOICE_KIND_LIBRARY_SEARCH &&
                rcr->choice_kind() != ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS;
            for (const auto &alternative : rcr->selection_alternatives()) {
                QSet<quint32> indices;
                if (alternative.count() == 0 || alternative.count() < rcr->min() || alternative.count() > rcr->max()) {
                    malformedAlternatives = true;
                }
                for (const auto index : alternative.candidate_indices()) {
                    if (index >= static_cast<uint32_t>(rcr->candidate_object_ids_size()) || indices.contains(index)) {
                        malformedAlternatives = true;
                    }
                    indices.insert(index);
                }
                if (alternative.count() > static_cast<uint32_t>(indices.size())) {
                    malformedAlternatives = true;
                }
            }
            if (malformedAlternatives) {
                rcr->clear_candidate_object_ids();
                rcr->clear_candidate_card_ids();
                rcr->clear_candidate_names();
                rcr->clear_candidate_server_card_ids();
                rcr->clear_candidate_selectable();
                rcr->clear_selection_alternatives();
                rcr->set_min(1);
                rcr->set_max(0);
                rcr->set_prompt_text("Resolution choice metadata is unavailable.");
            }
            // A total ("collect evidence 4") counts one contribution per offered graveyard card.
            const bool malformedTotal =
                rcr->has_aggregate_minimum()
                    ? rcr->choice_kind() != ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS ||
                          rcr->candidate_contributions_size() != rcr->candidate_object_ids_size()
                    : rcr->candidate_contributions_size() != 0;
            if (malformedTotal) {
                rcr->clear_candidate_object_ids();
                rcr->clear_candidate_card_ids();
                rcr->clear_candidate_names();
                rcr->clear_candidate_server_card_ids();
                rcr->clear_candidate_selectable();
                rcr->clear_candidate_source_zones();
                rcr->set_min(1);
                rcr->set_max(0);
                rcr->set_prompt_text("Resolution choice metadata is unavailable.");
            }
            if (malformedTotal || rcr->deciding_player_id() != participant->getPlayerId()) {
                rcr->clear_aggregate_minimum();
                rcr->clear_candidate_contributions();
            }
            if (rcr->deciding_player_id() != participant->getPlayerId()) {
                rcr->clear_selection_alternatives();
            }
            bool malformedSelectionSlots = false;
            for (const auto &slot : rcr->selection_slots()) {
                if (slot.label().empty()) {
                    malformedSelectionSlots = true;
                    break;
                }
                for (const auto candidateIndex : slot.candidate_indices()) {
                    if (candidateIndex >= static_cast<uint32_t>(rcr->candidate_object_ids_size())) {
                        malformedSelectionSlots = true;
                        break;
                    }
                }
                if (malformedSelectionSlots) {
                    break;
                }
            }
            if (malformedSelectionSlots) {
                rcr->clear_selection_slots();
            }
            const bool requiresSourceZones = rcr->choice_kind() == ruled::v1::CHOICE_KIND_ZONE_SEARCH ||
                                             rcr->choice_kind() == ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS ||
                                             rcr->choice_kind() == ruled::v1::CHOICE_KIND_BEHOLD ||
                                             (rcr->choice_kind() == ruled::v1::CHOICE_KIND_SPECIAL_CAST &&
                                              rcr->candidate_source_zones_size() != 0);
            if (requiresSourceZones && (rcr->candidate_source_zones_size() != rcr->candidate_object_ids_size() ||
                                        rcr->candidate_card_ids_size() != rcr->candidate_object_ids_size() ||
                                        rcr->candidate_names_size() != rcr->candidate_object_ids_size())) {
                rcr->clear_candidate_object_ids();
                rcr->clear_candidate_card_ids();
                rcr->clear_candidate_names();
                rcr->clear_candidate_server_card_ids();
                rcr->clear_candidate_selectable();
                rcr->clear_candidate_source_zones();
                rcr->clear_candidate_holder_player_ids();
                rcr->clear_selection_slots();
                rcr->set_prompt_text("Resolution choice metadata is unavailable.");
            }
            const bool isDecider = rcr->deciding_player_id() == participant->getPlayerId();
            // A private look's bounds may encode the hidden card's eligibility. Waiting seats
            // never use those bounds; normalize them in the shared live/reconnect projection.
            if (rcr->choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_LOOK && !isDecider) {
                rcr->set_min(0);
                rcr->set_max(0);
            }
            const bool isPublicReveal = rcr->has_public_reveal();
            if (isPrivateChoiceKind(rcr->choice_kind()) && !isDecider && !isPublicReveal) {
                rcr->clear_candidate_object_ids();
                rcr->clear_candidate_card_ids();
                rcr->clear_candidate_names();
                rcr->clear_candidate_server_card_ids();
                rcr->clear_candidate_selectable();
                rcr->clear_candidate_source_zones();
                rcr->clear_candidate_holder_player_ids();
                rcr->clear_selection_slots();
                rcr->set_prompt_text("Opponent is making a resolution choice.");
            } else {
                if (!isDecider) {
                    rcr->clear_selection_slots();
                }
                if (isPublicReveal && !isDecider) {
                    rcr->clear_candidate_selectable();
                    rcr->set_prompt_text("Opponent is making a resolution choice.");
                }
                const bool mixedSpecialCast = rcr->choice_kind() == ruled::v1::CHOICE_KIND_SPECIAL_CAST &&
                                              rcr->candidate_source_zones_size() != 0;
                if (rcr->choice_kind() == ruled::v1::CHOICE_KIND_HAND_CARDS ||
                    rcr->choice_kind() == ruled::v1::CHOICE_KIND_COST_OBJECTS || mixedSpecialCast) {
                    // HandCards and CostObjects: populate physical ids so client card-click UI can
                    // match engine OIDs without inferring candidates from the visible battlefield.
                    const int deciderId = rcr->deciding_player_id();
                    auto *deciderPlayer = static_cast<Server_Player *>(game->getPlayers().value(deciderId));
                    if (deciderPlayer) {
                        if (mixedSpecialCast)
                            rcr->clear_candidate_server_card_ids();
                        for (int ci = 0; ci < rcr->candidate_object_ids_size(); ++ci) {
                            const quint32 oid = static_cast<quint32>(rcr->candidate_object_ids(ci));
                            Server_Card *sc =
                                synchronizer->playerBinding(deciderId).findCardByEngineOid(deciderPlayer, oid);
                            if (mixedSpecialCast &&
                                rcr->candidate_source_zones(ci) == ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD) {
                                // The offered graveyard may be an opponent's (Jetsam).
                                sc = nullptr;
                                for (Server_AbstractPlayer *candidate : game->getPlayers()) {
                                    auto *holder = dynamic_cast<Server_Player *>(candidate);
                                    if (holder)
                                        sc = synchronizer->playerBinding(holder->getPlayerId())
                                                 .findGraveyardCardByEngineOid(holder, oid);
                                    if (sc)
                                        break;
                                }
                            }
                            if (mixedSpecialCast &&
                                rcr->candidate_source_zones(ci) == ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND &&
                                sc && (!sc->getZone() || sc->getZone()->getName() != ZoneNames::HAND))
                                sc = nullptr;
                            // Owned exile can physically live in another seat's zone. Hand
                            // candidates remain exclusive to the decider's current private map.
                            if (!sc && mixedSpecialCast &&
                                rcr->candidate_source_zones(ci) == ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_EXILE) {
                                for (Server_AbstractPlayer *candidate : game->getPlayers()) {
                                    auto *holder = dynamic_cast<Server_Player *>(candidate);
                                    if (holder)
                                        sc = synchronizer->playerBinding(holder->getPlayerId())
                                                 .findExileCardByEngineOid(holder, oid);
                                    if (sc)
                                        break;
                                }
                            }
                            rcr->add_candidate_server_card_ids(sc ? sc->getId() : -1);
                        }
                    }
                } else if (rcr->choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_SEARCH ||
                           rcr->choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_TOP ||
                           rcr->choice_kind() == ruled::v1::CHOICE_KIND_LIBRARY_LOOK ||
                           rcr->choice_kind() == ruled::v1::CHOICE_KIND_MANIFEST_DREAD ||
                           rcr->choice_kind() == ruled::v1::CHOICE_KIND_ZONE_SEARCH ||
                           rcr->choice_kind() == ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS ||
                           rcr->choice_kind() == ruled::v1::CHOICE_KIND_BEHOLD ||
                           rcr->choice_kind() == ruled::v1::CHOICE_KIND_SIMULTANEOUS_ENTRY_ORDER ||
                           (rcr->choice_kind() == ruled::v1::CHOICE_KIND_PRIVATE_REPLACEMENT && rcr->ordered())) {
                    // Image-based concealed/mixed-zone choices assign each candidate a sequential index as its
                    // server card ID.
                    // Deck cards are not in engineOidToServerCardId (only battlefield/hand/stack are),
                    // so there is no server-side lookup available. Sequential indices give every
                    // physical card (including duplicate-named ones) a unique client-side ID.
                    // The client maps index i → engine OID via candidate_object_ids[i].
                    // NB: unique *within this candidate list only* — 0, 1, 2 … collide head-on with
                    // the real Server_Card ids of cards in hand and on the battlefield. Any client
                    // lookup keyed on these must first confirm the card is in the pick's own zone
                    // (RuledActions::isResolutionPickZoneCard).
                    rcr->clear_candidate_server_card_ids();
                    for (int ci = 0; ci < rcr->candidate_names_size(); ++ci) {
                        rcr->add_candidate_server_card_ids(ci);
                    }
                } else if (rcr->choice_kind() == ruled::v1::CHOICE_KIND_REVEALED &&
                           rcr->candidate_server_card_ids_size() == 0) {
                    // RevealedCards: same sequential-index scheme for the same reason.
                    for (int ci = 0; ci < rcr->candidate_names_size(); ++ci) {
                        rcr->add_candidate_server_card_ids(ci);
                    }
                } else if (rcr->choice_kind() == ruled::v1::CHOICE_KIND_OPPONENT_HAND &&
                           rcr->candidate_server_card_ids_size() == 0) {
                    // OpponentHand candidates live in another player's hidden hand. Public reveal
                    // recipients receive only transient sequential popup ids; the persistent
                    // HandSlotMap and the hand's real Server_Card ids remain private.
                    for (int ci = 0; ci < rcr->candidate_names_size(); ++ci) {
                        rcr->add_candidate_server_card_ids(ci);
                    }
                }

                // Public permanent choices keep candidate OIDs visible so every client can
                // render the pending selection. Face-down identity belongs only to viewers who
                // have rules-granted access, which can include former Hideaway controllers.
                for (int ci = 0; ci < rcr->candidate_object_ids_size(); ++ci) {
                    const auto faceDown = faceDownViewersByObjectId.constFind(rcr->candidate_object_ids(ci));
                    if (faceDown == faceDownViewersByObjectId.constEnd() ||
                        faceDown.value().contains(participant->getPlayerId())) {
                        continue;
                    }
                    if (ci < rcr->candidate_card_ids_size())
                        rcr->set_candidate_card_ids(ci, "");
                    if (ci < rcr->candidate_names_size())
                        rcr->set_candidate_names(ci, "Face-down permanent");
                    if (ci < rcr->candidate_server_card_ids_size())
                        rcr->set_candidate_server_card_ids(ci, -1);
                    if (ci < rcr->candidate_token_identities_size())
                        rcr->mutable_candidate_token_identities(ci)->Clear();
                }
            }
        }
    }

    // HandSlotMap is recipient-private: retain only the recipient's physical hand ids.
    for (int ei = 0; ei < filtered.events_size(); ++ei) {
        if (filtered.events(ei).has_hand_slot_map()) {
            auto *entries = filtered.mutable_events(ei)->mutable_hand_slot_map()->mutable_entries();
            for (int i = entries->size() - 1; i >= 0; --i) {
                if (entries->Get(i).player_id() != participant->getPlayerId()) {
                    entries->DeleteSubrange(i, 1);
                }
            }
        }
        if (filtered.events(ei).has_face_down_object_map()) {
            auto *entries = filtered.mutable_events(ei)->mutable_face_down_object_map()->mutable_entries();
            for (int i = entries->size() - 1; i >= 0; --i) {
                if (entries->Get(i).viewer_player_id() != participant->getPlayerId()) {
                    entries->DeleteSubrange(i, 1);
                }
            }
        }
    }

    // The Prototype choice is public for a face-up permanent. A face-down permanent's current
    // characteristics are anonymous, so do not expose its retained Prototype designation while
    // the face-down replacement is active.
    for (int ei = 0; ei < filtered.events_size(); ++ei) {
        if (!filtered.events(ei).has_zone_view()) {
            continue;
        }
        auto *view = filtered.mutable_events(ei)->mutable_zone_view();
        for (int playerIndex = 0; playerIndex < view->per_player_size(); ++playerIndex) {
            auto *playerView = view->mutable_per_player(playerIndex);
            for (int objectIndex = 0; objectIndex < playerView->battlefield_objects_size(); ++objectIndex) {
                auto *object = playerView->mutable_battlefield_objects(objectIndex);
                if (object->face_down()) {
                    object->set_prototyped(false);
                }
            }
        }
    }
    // Capture the explicitly authorized per-player values, clear every PER_PLAYER field
    // recursively by reflection (future classified fields therefore fail closed), then restore
    // only these reviewed cases.
    bool hasOwnLegalActions = false;
    ruled::v1::LegalActions ownLegalActions;
    std::optional<quint64> ownResolutionPromptId;
    const auto ownLegalIt = filtered.legal_by_player().find(participant->getPlayerId());
    if (ownLegalIt != filtered.legal_by_player().end()) {
        ownLegalActions.CopyFrom(ownLegalIt->second);
        hasOwnLegalActions = true;
    }
    QHash<int, ruled::v1::LogMessage> routedLogs;
    QHash<int, ruled::v1::ResolutionChoiceRequired> routedChoices;
    QHash<int, ruled::v1::TriggerNeedsTarget> routedTriggerChoices;
    QHash<int, ruled::v1::HandSlotMap> ownHandSlotMaps;
    QHash<int, ruled::v1::FaceDownObjectMap> ownFaceDownMaps;
    QHash<int, quint32> publicMovedObjectIds;
    if (batch.has_resolution_prompt_state()) {
        const auto &prompt = batch.resolution_prompt_state();
        if (prompt.active() && prompt.deciding_player_id() == participant->getPlayerId() &&
            prompt.has_resolution_prompt_id() && prompt.resolution_prompt_id() != 0) {
            ownResolutionPromptId = prompt.resolution_prompt_id();
        }
    }
    for (int ei = 0; ei < filtered.events_size(); ++ei) {
        const auto &event = filtered.events(ei);
        if (event.has_log()) {
            routedLogs.insert(ei, event.log());
        } else if (event.has_resolution_choice_required()) {
            routedChoices.insert(ei, event.resolution_choice_required());
        } else if (event.has_trigger_needs_target() &&
                   event.trigger_needs_target().controller_player_id() == participant->getPlayerId()) {
            routedTriggerChoices.insert(ei, event.trigger_needs_target());
        } else if (event.has_hand_slot_map()) {
            ownHandSlotMaps.insert(ei, event.hand_slot_map());
        } else if (event.has_face_down_object_map()) {
            ownFaceDownMaps.insert(ei, event.face_down_object_map());
        } else if (event.has_permanent_moved() && event.permanent_moved().object_id_publicly_observable()) {
            publicMovedObjectIds.insert(ei, event.permanent_moved().object_id());
        }
    }

    clearRuledFieldsByVisibility(&filtered, ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    if (hasOwnLegalActions) {
        (*filtered.mutable_legal_by_player())[participant->getPlayerId()] = ownLegalActions;
    }
    if (ownResolutionPromptId && filtered.has_resolution_prompt_state())
        filtered.mutable_resolution_prompt_state()->set_resolution_prompt_id(*ownResolutionPromptId);
    // The current top is private to its engine-authorized viewer. Restore it after recursive
    // fail-closed clearing, including on idle reconnect snapshots sourced from the public cache.
    const auto privateTop = privateLibraryTopByPlayer.constFind(participant->getPlayerId());
    if (privateTop != privateLibraryTopByPlayer.cend()) {
        for (int ei = 0; ei < filtered.events_size(); ++ei) {
            if (!filtered.events(ei).has_zone_view()) {
                continue;
            }
            auto *view = filtered.mutable_events(ei)->mutable_zone_view();
            for (int pi = 0; pi < view->per_player_size(); ++pi) {
                auto *playerView = view->mutable_per_player(pi);
                if (playerView->player_id() == participant->getPlayerId()) {
                    playerView->mutable_private_library_top()->CopyFrom(privateTop.value());
                }
            }
        }
    }
    for (auto logIt = routedLogs.constBegin(); logIt != routedLogs.constEnd(); ++logIt) {
        auto *log = filtered.mutable_events(logIt.key())->mutable_log();
        log->set_text(logIt.value().text());
        if (logIt.value().has_ability_presentation()) {
            log->mutable_ability_presentation()->CopyFrom(logIt.value().ability_presentation());
        }
        if (logIt.value().has_private_card_look() && !participant->isSpectator() &&
            ruledPrivateCardLookRouteValid(logIt.value()) &&
            logIt.value().private_card_look().viewer_player_id() == participant->getPlayerId()) {
            log->mutable_private_card_look()->CopyFrom(logIt.value().private_card_look());
        }
    }
    for (auto choiceIt = routedChoices.constBegin(); choiceIt != routedChoices.constEnd(); ++choiceIt) {
        auto *choice = filtered.mutable_events(choiceIt.key())->mutable_resolution_choice_required();
        choice->set_prompt_text(choiceIt.value().prompt_text());
        choice->mutable_candidate_object_ids()->CopyFrom(choiceIt.value().candidate_object_ids());
        choice->mutable_candidate_card_ids()->CopyFrom(choiceIt.value().candidate_card_ids());
        choice->mutable_candidate_names()->CopyFrom(choiceIt.value().candidate_names());
        choice->mutable_candidate_server_card_ids()->CopyFrom(choiceIt.value().candidate_server_card_ids());
        choice->mutable_candidate_selectable()->CopyFrom(choiceIt.value().candidate_selectable());
        choice->mutable_selection_alternatives()->CopyFrom(choiceIt.value().selection_alternatives());
        choice->mutable_candidate_source_zones()->CopyFrom(choiceIt.value().candidate_source_zones());
        choice->mutable_candidate_holder_player_ids()->CopyFrom(choiceIt.value().candidate_holder_player_ids());
        if (choiceIt.value().choice_kind() == ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT)
            choice->mutable_replacement_options()->CopyFrom(choiceIt.value().replacement_options());
        if (choiceIt.value().deciding_player_id() == participant->getPlayerId()) {
            choice->set_resolution_prompt_id(choiceIt.value().resolution_prompt_id());
            choice->mutable_candidate_token_identities()->CopyFrom(choiceIt.value().candidate_token_identities());
            choice->mutable_candidate_player_ids()->CopyFrom(choiceIt.value().candidate_player_ids());
            choice->set_waterbend(choiceIt.value().waterbend());
            if (choiceIt.value().has_aggregate_minimum())
                choice->mutable_aggregate_minimum()->CopyFrom(choiceIt.value().aggregate_minimum());
            choice->mutable_candidate_contributions()->CopyFrom(choiceIt.value().candidate_contributions());
            choice->mutable_resolution_branches()->CopyFrom(choiceIt.value().resolution_branches());
            choice->mutable_combat_defender_options()->CopyFrom(choiceIt.value().combat_defender_options());
            choice->mutable_selection_slots()->CopyFrom(choiceIt.value().selection_slots());
        }
    }
    for (auto triggerIt = routedTriggerChoices.constBegin(); triggerIt != routedTriggerChoices.constEnd();
         ++triggerIt) {
        auto *trigger = filtered.mutable_events(triggerIt.key())->mutable_trigger_needs_target();
        trigger->mutable_targets()->CopyFrom(triggerIt.value().targets());
        trigger->mutable_modes()->CopyFrom(triggerIt.value().modes());
    }
    for (auto handMapIt = ownHandSlotMaps.constBegin(); handMapIt != ownHandSlotMaps.constEnd(); ++handMapIt) {
        filtered.mutable_events(handMapIt.key())->mutable_hand_slot_map()->CopyFrom(handMapIt.value());
    }
    for (auto faceDownIt = ownFaceDownMaps.constBegin(); faceDownIt != ownFaceDownMaps.constEnd(); ++faceDownIt) {
        filtered.mutable_events(faceDownIt.key())->mutable_face_down_object_map()->CopyFrom(faceDownIt.value());
    }
    // An unknown or private movement never restores its stable engine identity. In particular,
    // a library-to-hand move cannot be linked to an earlier public incarnation after a shuffle.
    for (auto moveIt = publicMovedObjectIds.constBegin(); moveIt != publicMovedObjectIds.constEnd(); ++moveIt) {
        filtered.mutable_events(moveIt.key())->mutable_permanent_moved()->set_object_id(moveIt.value());
    }

    if (!presentationIdentity.project(filtered, participant->getPlayerId())) {
        qWarning() << "ruled presentation identity projection failed; suppressing batch";
        filtered.Clear();
        return filtered;
    }
    clearRuledFieldsByVisibility(&filtered, ruled::v1::FIELD_VISIBILITY_SERVER_ONLY);
    for (int ei = filtered.events_size() - 1; ei >= 0; --ei) {
        if (filtered.events(ei).ev_case() == ruled::v1::RuledEvent::EV_NOT_SET) {
            filtered.mutable_events()->DeleteSubrange(ei, 1);
        }
    }
    return filtered;
}

bool RuledBroadcastRouter::canonicalizeClientCommand(int playerId, ruled::v1::RuledCommand &command)
{
    const auto *choice = pendingResolutionChoice && pendingResolutionChoice->deciding_player_id() == playerId
                             ? &*pendingResolutionChoice : nullptr;
    return presentationIdentity.canonicalize(command, playerId, choice);
}

bool RuledBroadcastRouter::sendPaymentPreview(int playerId, const ruled::v1::PaymentPreview &preview)
{
    // Reviewed private-query boundary. Do not inject maps, retain reconnect state, or broadcast.
    ruled::v1::RuledEventBatch batch;
    *batch.mutable_payment_preview() = preview;
    if (!presentationIdentity.projectPayment(*batch.mutable_payment_preview(), playerId))
        return false;
    Event_RuledPayload event;
    if (game->ruled()->diagnostics())
        game->ruled()->diagnostics()->decorate(event);
    event.set_payload(batch.SerializeAsString());
    GameEventStorage storage;
    storage.enqueueGameEvent(event, -1, GameEventStorageItem::SendToPrivate, playerId);
    storage.sendToGame(game);
    return true;
}
