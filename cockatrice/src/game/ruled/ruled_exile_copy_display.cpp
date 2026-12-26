#include <libcockatrice/game/zones/view_zone_logic.h>
#include "ruled_client_ui.h"
#include "ruled_exile_copy_display.h"
#include "ruled_actions.h"
#include <libcockatrice/game/abstract_game.h>
#include "../../game_graphics/board/card_item.h"
#include <libcockatrice/game/player/player_logic.h>
#include <libcockatrice/game/player/player_manager.h>
#include <libcockatrice/game/zones/card_zone_logic.h>
#include "../../game_graphics/zones/view_zone.h"
#include <QSet>
#include <libcockatrice/utility/zone_names.h>

RuledExileCopyDisplay::RuledExileCopyDisplay(AbstractGame *game, QObject *parent)
    : QObject(parent), game(game)
{
}

void RuledExileCopyDisplay::remove(quint32 oid)
{
    CardItem *card = displayed.take(oid);
    if (!card) {
        return;
    }
    if (auto *zone = card->getZone()) {
        const int position = RuledActions::cardItems(zone->getCards()).indexOf(card);
        if (position >= 0) {
            // Preserve an open view across a full replacement, including an empty snapshot.
            zone->takeCard(position, card->getId(), false);
        }
    }
    card->deleteLater();
}

void RuledExileCopyDisplay::reconcile(const QVector<RuledClientHost::ExileCopy> &copies)
{
    QSet<quint32> desired;
    for (const auto &copy : copies) {
        desired.insert(copy.objectId);
    }
    for (const auto oid : displayed.keys()) {
        if (!desired.contains(oid)) {
            remove(oid);
        }
    }
    if (!RuledActions::isRuledGame(game)) {
        return;
    }
    for (const auto &copy : copies) {
        PlayerLogic *player = game->getPlayerManager()->getPlayers().value(copy.playerId, nullptr);
        CardZoneLogic *zone = player ? player->getZone(QLatin1String(ZoneNames::EXILE)) : nullptr;
        if (!zone) {
            continue;
        }
        CardItem *card = displayed.value(copy.objectId);
        if (card && (card->getZone() != zone || card->getId() != copy.serverCardId ||
                     !RuledActions::cardItems(zone->getCards()).contains(card))) {
            remove(copy.objectId);
            card = nullptr;
        }
        if (!card) {
            // A restored physical snapshot may already have installed this exact binding.
            card = RuledActions::cardItems(zone->getCards()).findCard(copy.serverCardId);
            if (!card) {
                card = new CardItem(player, nullptr, CardRef{copy.displayName}, copy.serverCardId);
                zone->addCard(card->getState(), true, qBound(0, copy.zoneIndex, static_cast<int>(RuledActions::cardItems(zone->getCards()).size())));
            }
            displayed.insert(copy.objectId, card);
        }
        card->setCardRef(CardRef{copy.displayName});
        card->setAnnotation(copy.isPrepareSpell ? QStringLiteral("Prepare spell copy") : QStringLiteral("Copy"));
        card->setDestroyOnZoneChange(true);
        for (auto *view : zone->getViews()) {
            if (CardItem *mirror = RuledActions::cardItems(view->getCards()).findCard(copy.serverCardId)) {
                mirror->setCardRef(card->getCardRef());
                copyViewState(card, mirror);
            }
        }
    }
}

void RuledExileCopyDisplay::copyViewState(const CardItem *source, CardItem *view)
{
    if (RuledActions::isRuledGameForCard(source) && source->getZone() &&
        source->getZone()->getName() == QLatin1String(ZoneNames::EXILE)) {
        view->setAnnotation(source->getAnnotation());
        view->setDestroyOnZoneChange(source->getDestroyOnZoneChange());
    }
}
