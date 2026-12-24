#ifndef RULED_ALTERNATIVE_COST_SOURCE_HOVER_H
#define RULED_ALTERNATIVE_COST_SOURCE_HOVER_H

#include "../../game_graphics/board/card_item.h"
#include "ruled_actions.h"
#include "ruled_client_state.h"

#include <QPointer>
#include <libcockatrice/game/abstract_game.h>
#include <libcockatrice/game/game_event_handler.h>
#include <optional>

/// Highlights the battlefield source of an alternative cost while its cast menu entry is hovered.
class AlternativeCostSourceHover
{
    QPointer<AbstractGame> game;
    QPointer<CardItem> hovered;

public:
    explicit AlternativeCostSourceHover(AbstractGame *value) : game(value) {}
    ~AlternativeCostSourceHover() { show(std::nullopt); }
    void show(std::optional<RuledAlternativeCostSource> source)
    {
        if (hovered)
            hovered->setHovered(false);
        hovered = nullptr;
        if (source && game) {
            const auto *state = game->getGameEventHandler()->ruled();
            if (state && state->battlefieldGenerationByOid.contains(source->objectId) &&
                state->battlefieldGenerationByOid.value(source->objectId) == source->zoneChangeGeneration)
                hovered = RuledActions::findBattlefieldCardItemByEngineOid(game, source->objectId);
        }
        if (hovered)
            hovered->setHovered(true);
    }
};

#endif // RULED_ALTERNATIVE_COST_SOURCE_HOVER_H
