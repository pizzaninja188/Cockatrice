#include "ruled_client_host.h"
#include "ruled_client_state.h"

// CR 103.6: these are engine-offered pregame actions, before any player gets priority.
// Keep physical hand bindings separate from the generation-bound engine command receipts.
void RuledClientState::resetOpeningHandActionState()
{
    openingEntryCards.clear();
    openingEntryExilesCard.clear();
    openingExileCards.clear();
    openingEntrySelected = -1;
    openingExileSelected = -1;
    openingCanFinishHandActions = false;
    openingHandSubmitted = false;
    ++openingHandOfferEpoch;
}

// The engine says per offer whether the action also exiles another hand card (Gemstone
// Caverns); a plain Leyline needs only its own card.
bool RuledClientState::openingSelectedEntryExilesCard() const
{
    return openingEntrySelected >= 0 && openingEntryExilesCard.contains(openingEntrySelected);
}

void RuledClientState::selectOpeningHandCard(int ownerPlayerId, int serverCardId)
{
    if (openingUiKind != RuledOpeningUiKind::HandActions || openingHandSubmitted ||
        ownerPlayerId != host->localPlayerId())
        return;
    const int slot = engineHandSlotForServerCard(ownerPlayerId, serverCardId);
    if (slot < 0)
        return;
    if (slot == openingEntrySelected) {
        openingEntrySelected = -1;
        openingExileSelected = -1;
    } else if (openingSelectedEntryExilesCard()) {
        if (!openingExileCards.contains(slot) ||
            openingExileCards[slot].object_id() == openingEntryCards[openingEntrySelected].object_id())
            return;
        openingExileSelected = openingExileSelected == slot ? -1 : slot;
    } else if (openingEntryCards.contains(slot)) {
        // With nothing selected, or a selection that needs no second card, a click chooses
        // the card to put onto the battlefield.
        openingEntrySelected = slot;
        openingExileSelected = -1;
    } else {
        return;
    }
    emit openingUiChanged();
    emit combatStateChanged(); // redraw hand selection annotations
}

int RuledClientState::openingHandSelectionOrder(int ownerPlayerId, int serverCardId) const
{
    if (openingUiKind != RuledOpeningUiKind::HandActions || ownerPlayerId != host->localPlayerId())
        return 0;
    const int slot = engineHandSlotForServerCard(ownerPlayerId, serverCardId);
    if (slot < 0)
        return 0;
    return slot == openingEntrySelected ? 1 : slot == openingExileSelected ? 2 : 0;
}

bool RuledClientState::openingHandConfirmable() const
{
    if (openingUiKind != RuledOpeningUiKind::HandActions || !openingCanFinishHandActions || openingHandSubmitted)
        return false;
    if (openingEntrySelected < 0)
        return true;
    if (!openingEntryCards.contains(openingEntrySelected))
        return false;
    if (!openingSelectedEntryExilesCard())
        return true;
    const auto sourceId = openingEntryCards[openingEntrySelected].object_id();
    bool hasOther = false;
    for (const auto &card : openingExileCards)
        hasOther |= card.object_id() != sourceId;
    return !hasOther || (openingExileCards.contains(openingExileSelected) &&
                         openingExileCards[openingExileSelected].object_id() != sourceId);
}

QString RuledClientState::openingHandPromptText() const
{
    if (openingEntrySelected < 0)
        return tr("You may begin the game with cards from your opening hand on the battlefield. Click one in your "
                  "hand, or choose Finish.");
    if (!openingHandConfirmable())
        return tr("Click another card in your hand to exile. Click the selected card again to clear your selection.");
    return openingExileSelected >= 0
               ? tr("The card to put onto the battlefield is marked 1; the card to exile is marked 2. Choose Begin to "
                    "confirm.")
               : tr("Choose Begin to put the card marked 1 onto the battlefield.");
}

void RuledClientState::openingHandCancel()
{
    if (openingUiKind != RuledOpeningUiKind::HandActions || openingHandSubmitted)
        return;
    openingEntrySelected = -1;
    openingExileSelected = -1;
    emit openingUiChanged();
    emit combatStateChanged();
}

void RuledClientState::openingHandDone()
{
    if (!openingHandConfirmable())
        return;
    ruled::v1::RuledCommand command;
    if (openingEntrySelected < 0) {
        command.mutable_finish_opening_hand_actions();
    } else {
        auto *entry = command.mutable_begin_game_on_battlefield();
        entry->mutable_source()->CopyFrom(openingEntryCards[openingEntrySelected]);
        if (openingExileSelected >= 0)
            entry->mutable_exile()->CopyFrom(openingExileCards[openingExileSelected]);
    }
    openingHandSubmitted = true;
    const quint64 epoch = openingHandOfferEpoch;
    host->sendRuledCommandExpectingAck(command, [this, epoch](bool accepted) {
        if (!accepted && openingHandOfferEpoch == epoch) {
            openingHandSubmitted = false;
            emit openingUiChanged();
        }
    });
    emit openingUiChanged();
}
