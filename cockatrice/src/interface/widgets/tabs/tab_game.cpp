#include "../../../game/ruled/ruled_automation_ui.h"
#include "../../../game_graphics/player/player_target.h"
#include "../../../game/ruled/ruled_game_controller.h"
#include "../../../game/ruled/ruled_game_menu.h"
#include "tab_game.h"
#include "../../../game/ruled/ruled_diagnostic_viewer.h"

#include "../../../client/settings/cache_settings.h"
#include "../../../game_graphics/board/arrow_item.h"
#include "../../../game_graphics/board/card_item.h"
#include "../../../game_graphics/deckview/deck_view_container.h"
#include "../../../game_graphics/deckview/tabbed_deck_view_container.h"
#include <libcockatrice/game/game.h>
#include "../../../game_graphics/game_scene.h"
#include "../../../game_graphics/game_view.h"
#include "../../../game_graphics/log/message_log_widget.h"
#include "../../../game_graphics/phases_toolbar.h"
#include <libcockatrice/game/player/player_logic.h>
#include "../../../game/ruled/ruled_player_actions.h"
#include "../../../game_graphics/player/player_list_widget.h"
#include "../game/prompt/game_prompt_widget.h"
#include <libcockatrice/game/replay.h>
#include "../../../game/ruled/ruled_actions.h"
#include "../../../game/ruled/ruled_alternative_cost_source_hover.h"
#include "../../../game/ruled/ruled_interaction_ui.h"
#include "../../../game/ruled/ruled_activation_prompt.h"
#include "../../../game/ruled/ruled_auto_pass_policy.h"
#include "../../../game/ruled/ruled_card_display_identity.h"
#include "../../../game/ruled/ruled_card_popup.h"
#include "../../../game/ruled/ruled_client_state.h"
#include "../../../game/ruled/ruled_dev_console.h"
#include "../../../game/ruled/ruled_dev_console_game.h"
#include "../../../game/ruled/ruled_payment_ui.h"
#include "../../../game/ruled/ruled_replacement_picker.h"
#include "../../../game/ruled/ruled_resume_client.h"
#include "../../../game/ruled/ruled_reveal_windows.h"
#include "../../../game/ruled/ruled_token_display.h"
#include "../../../game/ruled/ruled_zone_view_policy.h"
#include "../../../game_graphics/zones/view_zone.h"
#include "../../../game_graphics/zones/view_zone_widget.h"
#include "../../../client/settings/shortcuts_settings.h"
#include "../../../database/interface/settings_card_preference_provider.h"
#include "../../../game_graphics/board/abstract_card_item.h"
#include "../../../game_graphics/board/arrow_item.h"
#include "../../../game_graphics/board/card_item.h"
#include "../../../game_graphics/deckview/deck_view_container.h"
#include "../../../game_graphics/deckview/tabbed_deck_view_container.h"
#include "../../../game_graphics/game_scene.h"
#include "../../../game_graphics/game_view.h"
#include "../../../game_graphics/log/message_log_widget.h"
#include "../../../game_graphics/phases_toolbar.h"
#include "../../../game_graphics/player/menu/card_menu.h"
#include "../../../game_graphics/player/menu/player_menu.h"
#include "../../../game_graphics/player/player_graphics_item.h"
#include "../../../game_graphics/player/player_list_widget.h"
#include "../../card_picture_loader/card_picture_loader.h"
#include "../cards/card_info_frame_widget.h"
#include "../dialogs/dlg_create_game.h"
#include "../dialogs/dlg_invite_to_game.h"
#include "../dialogs/dlg_turn_order.h"
#include "../server/game_link.h"
#include "../server/user/user_list_manager.h"
#include "../utility/completer_utils.h"
#include "../utility/line_edit_completer.h"
#include "../main.h"
#include "../menus/tearoff_menu.h"
#include "../replay/replay_event_sidebar.h"
#include "../replay/replay_widget.h"
#include "../utility/visibility_change_listener.h"
#include "card/card_completer_proxy_model.h"
#include "card/card_search_model.h"
#include "card_database_display_model.h"
#include "card_database_model.h"
#include "libcockatrice/card/database/card_database_querier.h"
#include "libcockatrice/card/printing/exact_card.h"
#include "libcockatrice/deck_list/deck_list.h"
#include "libcockatrice/protocol/pb/serverinfo_game.pb.h"
#include "libcockatrice/protocol/pb/serverinfo_playerproperties.pb.h"
#include "libcockatrice/utility/card_ref.h"
#include "tab_supervisor.h"

#include <QAction>
#include <QApplication>
#include <QClipboard>
#include <QCloseEvent>
#include <QCompleter>
#include <QDataStream>
#include <QDateTime>
#include <QDebug>
#include <QDir>
#include <QDockWidget>
#include <QFile>
#include <QFontMetrics>
#include <QGraphicsSceneMouseEvent>
#include <QFlags>
#include <QHBoxLayout>
#include <QLabel>
#include <QMapIterator>
#include <QMenu>
#include <QMessageBox>
#include <QPoint>
#include <QPushButton>
#include <QRegularExpression>
#include <QSharedPointer>
#include <QStackedWidget>
#include <QTextStream>
#include <QTimer>
#include <algorithm>
#include <limits>
#include <QToolButton>
#include <QWidget>
#include <libcockatrice/protocol/pb/serverinfo_card.pb.h>
#include <libcockatrice/utility/zone_names.h>

// ---------------------------------------------------------------------------
// Diagnostic logger — same log file as game_event_handler.cpp / player_event_handler.cpp.
// Remove after the spell-on-stack visibility bug is resolved.
// ---------------------------------------------------------------------------
static void tgDbgLog(const QString &msg)
{
    static const QString kPath = QDir::homePath() + QStringLiteral("/cockatrice_stack_debug.log");
    QFile f(kPath);
    if (f.open(QIODevice::Append | QIODevice::Text)) {
        QTextStream ts(&f);
        ts << QDateTime::currentDateTime().toString(Qt::ISODateWithMs) << " [TG] " << msg << "\n";
    }
}
#include <libcockatrice/card/database/card_database.h>
#include <QStringListModel>
#include <QSystemTrayIcon>
#include <QTimer>
#include <QVBoxLayout>
#include <QWidget>
#include <QtGlobal>
#include <libcockatrice/card/database/card_database_manager.h>
#include <libcockatrice/game/abstract_game.h>
#include <libcockatrice/game/game.h>
#include <libcockatrice/game/game_event_handler.h>
#include <libcockatrice/game/game_meta_info.h>
#include <libcockatrice/game/game_state.h>
#include <libcockatrice/game/player/player_info.h>
#include <libcockatrice/game/player/player_logic.h>
#include <libcockatrice/game/player/player_manager.h>
#include <libcockatrice/game/replay.h>
#include <libcockatrice/network/client/abstract/abstract_client.h>
#include <libcockatrice/protocol/pb/serverinfo_player.pb.h>
#include <libcockatrice/protocol/pb/serverinfo_user.pb.h>
#include <libcockatrice/settings/chat_settings.h>
#include <libcockatrice/settings/debug_settings.h>
#include <libcockatrice/settings/interface_settings.h>
#include <libcockatrice/settings/layouts_settings.h>
#include <libcockatrice/utility/qt_utils.h>
#include <libcockatrice/utility/string_limits.h>
#include <qnamespace.h>
#include <qobjectdefs.h>
#include <utility>
#include <memory>

class Event_GameJoined;
namespace google
{
namespace protobuf
{
class Message;
} // namespace protobuf
} // namespace google

namespace
{
// QMainWindow's saved state stores each dock's object name as a QDataStream QString — a 32-bit
// length in UTF-16 code units followed by UTF-16 data — so searching the raw bytes for the ASCII
// name never matches. Serializing the name the same way (QMainWindow::saveState uses Qt_5_0)
// yields exactly the bytes the state contains for a dock that was present when it was saved.
QByteArray serializedDockName(const QString &name)
{
    QByteArray encoded;
    QDataStream stream(&encoded, QIODevice::WriteOnly);
    stream.setVersion(QDataStream::Qt_5_0);
    stream << name;
    return encoded;
}

class RuledCombatArrowItem : public ArrowItem
{
public:
    RuledCombatArrowItem(PlayerLogic *player, ArrowTarget *startItem, ArrowTarget *targetItem, const QColor &color)
        : ArrowItem(RuledActions::arrowData(player, -1, color), startItem, targetItem)
    {
    }

protected:
    void mousePressEvent(QGraphicsSceneMouseEvent *event) override
    {
        event->ignore();
    }
};

// Server card ids (Server_Player::nextCardId) are assigned per player starting at 0, so they
// collide across players. Combat arrows are inherently cross-player (attacker vs. blocker), so
// resolving an engine OID to a CardItem must be scoped to that object's owning player — a plain
// id-only search returns whichever player's table happens to hold the same id first.
CardItem *findOwnedTableCard(AbstractGame *game, int ownerPlayerId, int cardId)
{
    if (!game || cardId < 0 || ownerPlayerId < 0) {
        return nullptr;
    }
    PlayerLogic *player = game->getPlayerManager()->getPlayers().value(ownerPlayerId, nullptr);
    if (!player) {
        return nullptr;
    }
    return RuledActions::card(game, ownerPlayerId, QString::fromLatin1(ZoneNames::TABLE), cardId);
}

// Resolve an engine ObjectId to the table CardItem owned by that object's controller.
CardItem *findTableCardForEngineOid(AbstractGame *game, const RuledClientState *handler, quint32 oid)
{
    if (!handler) {
        return nullptr;
    }
    return findOwnedTableCard(game, handler->playerIdForEngineOid(oid), handler->cardIdForEngineOid(oid));
}

ArrowTarget *findPlayerTarget(AbstractGame *game, int playerId)
{
    if (!game) {
        return nullptr;
    }
    PlayerLogic *player = game->getPlayerManager()->getPlayers().value(playerId, nullptr);
    return player ? RuledActions::graphics(player)->getPlayerTarget() : nullptr;
}

ArrowTarget *findAttackAssignmentTarget(AbstractGame *game,
                                        const RuledClientState *handler,
                                        const ruled::v1::AttackAssignment &assignment)
{
    if (!assignment.has_defender()) {
        return nullptr;
    }
    if (assignment.defender().kind() == ruled::v1::TARGET_REF_KIND_PLAYER) {
        return findPlayerTarget(game, static_cast<int>(assignment.defender().object_id()));
    }
    if (assignment.defender().kind() == ruled::v1::TARGET_REF_KIND_PERMANENT) {
        return findTableCardForEngineOid(game, handler, assignment.defender().object_id());
    }
    return nullptr;
}
} // namespace

TabGame::TabGame(TabSupervisor *_tabSupervisor, GameReplay *_replay)
    : Tab(_tabSupervisor), sayLabel(nullptr), sayEdit(nullptr), replayDock(nullptr), historyDock(nullptr)
{
    setObjectName("TabGame");
    // THIS CTOR IS USED ON REPLAY
    game = new Replay(this, _replay, tabSupervisor->getIsLocalGame(), &SettingsCache::instance().userInterface(),
                      new SettingsCardPreferenceProvider(this));
    ruledController = new RuledGameController(game);

    createCardInfoDock(true);
    createPlayerListDock(true);
    createMessageDock(true);
    createPlayAreaWidget(true);
    createDeckViewContainerWidget(true);
    createReplayDock(_replay);

    addDockWidget(Qt::RightDockWidgetArea, cardInfoDock);
    addDockWidget(Qt::RightDockWidgetArea, playerListDock);
    addDockWidget(Qt::RightDockWidgetArea, messageLayoutDock);
    addDockWidget(Qt::LeftDockWidgetArea, historyDock);
    addDockWidget(Qt::BottomDockWidgetArea, replayDock);

    mainWidget = new QStackedWidget(this);
    mainWidget->setObjectName("mainWidget");
    mainWidget->addWidget(deckViewContainerWidget);
    mainWidget->addWidget(gamePlayAreaWidget);
    setCentralWidget(mainWidget);

    createReplayMenuItems();
    createViewMenuItems();

    connectToGameState();
    connectToPlayerManager();
    connectToGameEventHandler();
    connectPlayerListToGameEventHandler();
    connectMessageLogToGameEventHandler();

    retranslateUi();
    connect(&SettingsCache::instance().shortcuts(), &ShortcutsSettings::shortCutChanged, this,
            &TabGame::refreshShortcuts);
    refreshShortcuts();
    messageLog->logReplayStarted(game->getGameMetaInfo()->gameId());

    QTimer::singleShot(0, this, &TabGame::loadLayout);
}

TabGame::TabGame(TabSupervisor *_tabSupervisor,
                 QList<AbstractClient *> &_clients,
                 const Event_GameJoined &event,
                 const QMap<int, QString> &_roomGameTypes)
    : Tab(_tabSupervisor), userListProxy(_tabSupervisor->getUserListManager()), gamePromptWidget(nullptr)
{
    setObjectName("TabGame");
    // THIS CTOR IS USED ON GAMES
    game = new Game(this, tabSupervisor->getIsLocalGame(), _clients, event, _roomGameTypes,
                    &SettingsCache::instance().userInterface(), new SettingsCardPreferenceProvider(this));
    ruledController = new RuledGameController(game);

    createCardInfoDock();
    createPlayerListDock();
    createMessageDock();
    createPlayAreaWidget();
    createDeckViewContainerWidget();
    replayDock = nullptr;
    historyDock = nullptr;

    addDockWidget(Qt::RightDockWidgetArea, cardInfoDock);
    addDockWidget(Qt::RightDockWidgetArea, playerListDock);
    addDockWidget(Qt::RightDockWidgetArea, messageLayoutDock);
    if (promptDock) {
        addDockWidget(Qt::RightDockWidgetArea, promptDock);
        splitDockWidget(promptDock, messageLayoutDock, Qt::Vertical);
    }

    mainWidget = new QStackedWidget(this);
    mainWidget->setObjectName("mainWidget");
    mainWidget->addWidget(deckViewContainerWidget);
    mainWidget->addWidget(gamePlayAreaWidget);
    mainWidget->setContentsMargins(0, 0, 0, 0);
    setCentralWidget(mainWidget);

    createMenuItems();
    createViewMenuItems();

    connectToGameState();
    connectToPlayerManager();
    connectToGameEventHandler();
    connectPlayerListToGameEventHandler();
    connectMessageLogToGameEventHandler();

    retranslateUi();
    connect(&SettingsCache::instance().shortcuts(), &ShortcutsSettings::shortCutChanged, this,
            &TabGame::refreshShortcuts);
    refreshShortcuts();

    // append game to rooms game list for others to see
    for (int i = game->getGameMetaInfo()->gameTypesSize() - 1; i >= 0; i--) {
        gameTypes.append(game->getGameMetaInfo()->findRoomGameType(i));
    }

    QTimer::singleShot(0, this, &TabGame::loadLayout);
}

void TabGame::connectToGameState()
{
    connect(game->getGameState(), &GameState::gameStarted, this, &TabGame::startGame);
    connect(game->getGameState(), &GameState::gameStopped, this, &TabGame::stopGame);
    connect(game->getGameState(), &GameState::hostChanged, this, &TabGame::updateTurnOrderAction);
    connect(game->getGameState(), &GameState::activePhaseChanged, this, &TabGame::setActivePhase);
    connect(game->getGameState(), &GameState::activePlayerChanged, this, &TabGame::setActivePlayer);
    connect(game->getGameState(), &GameState::priorityPlayerChanged, this, &TabGame::setPriorityPlayer);
}

void TabGame::connectToPlayerManager()
{
    connect(game->getPlayerManager(), &PlayerManager::playerAdded, this, &TabGame::addPlayer);
    connect(game->getPlayerManager(), &PlayerManager::playerRemoved, this, &TabGame::processPlayerLeave);
    // update menu text when player concedes so that "concede" gets updated to "unconcede"
    connect(game->getPlayerManager(), &PlayerManager::playerConceded, this, &TabGame::retranslateUi);
    connect(game->getPlayerManager(), &PlayerManager::playerUnconceded, this, &TabGame::retranslateUi);
}

void TabGame::connectToGameEventHandler()
{
    connect(this, &TabGame::gameLeft, game->getGameEventHandler(), &GameEventHandler::handleGameLeft);
    connect(game->getGameEventHandler(), &GameEventHandler::emitUserEvent, this, &TabGame::emitUserEvent);
    connect(game->getGameEventHandler(), &GameEventHandler::gameStopped, this, &TabGame::stopGame);
    connect(game->getGameEventHandler(), &GameEventHandler::gameStopped, messageLog,
            &MessageLogWidget::prepareForNewGame);
    connect(game->getGameEventHandler()->ruled(), &RuledClientState::sessionReset, this, [this] {
        publishRuledAutoPassPolicy();
        dismissedExilePlayPermissionGroups.clear();
        onRuledExilePlayPermissionGroupsChanged();
        if (gamePromptWidget) {
            gamePromptWidget->setRuledStackHasItems(false);
            gamePromptWidget->setSpellCastPending(false);
            // Re-derive rather than blank: on the game-start transition the view model has
            // deliberately kept the incoming session's opening prompt, and blanking here would
            // strand it (the engine is blocked on ChooseStartingPlayer and never re-sends it).
            refreshRuledPromptState();
        }
    });
    connect(game->getGameEventHandler()->ruled(), &RuledClientState::engineCommandPendingUiChanged, this,
            [this]() { refreshRuledPromptState(); });
    connect(game->getGameEventHandler(), &GameEventHandler::gameClosed, this, &TabGame::closeGame);
    connect(game->getGameEventHandler(), &GameEventHandler::localPlayerReadyStateChanged, this,
            &TabGame::processLocalPlayerReadyStateChanged);
    connect(game->getGameEventHandler(), &GameEventHandler::localPlayerSideboardLocked, this,
            &TabGame::processLocalPlayerSideboardLocked);
    connect(game->getGameEventHandler(), &GameEventHandler::localPlayerDeckSelected, this,
            &TabGame::processLocalPlayerDeckSelect);
    connect(game->getGameEventHandler(), &GameEventHandler::remotePlayerDeckSelected, this,
            &TabGame::processRemotePlayerDeckSelect);
    connect(game->getGameEventHandler(), &GameEventHandler::remotePlayersDecksSelected, this,
            &TabGame::processMultipleRemotePlayerDeckSelect);
    connect(game->getGameEventHandler()->ruled(), &RuledClientState::combatStateChanged, this,
            &TabGame::refreshRuledCombatArrows);
    connect(game->getGameEventHandler()->ruled(), &RuledClientState::battlefieldMapUpdated, this,
            &TabGame::refreshRuledCombatArrows);
    connect(game->getGameEventHandler()->ruled(), &RuledClientState::stackHasItemsChanged, this,
            [this](bool /*hasItems*/) {
                if (RuledActions::isRuledGame(game)) {
                    syncStackWindowVisibility();
                }
            });
    connect(game->getGameEventHandler()->ruled(), &RuledClientState::stackOrderChanged, this,
            [this](const QList<quint32> &) {
                // Re-sort the open stack window. Event_MoveCard (which adds the physical card and
                // fires reorganizeCards) arrives before Event_RuledPayload (which updates
                // ruledStackOidOrder), so the first reorganize runs before the OID is registered.
                // This signal fires after all OID updates and triggers the corrective re-sort.
                if (stackView) {
                    if (ZoneViewZone *zv = stackView->getZone()) {
                        zv->reorganizeCards();
                    }
                }
            });
    // A ruled targeting arrow to a graveyard card points at the card while its pile is open and at
    // the pile itself otherwise, so opening or closing any view has to re-resolve the endpoints.
    // Batch events and the stack window already trigger a refresh; zone views did not.
    connect(scene, &GameScene::zoneViewsChanged, this, [this] {
        if (!game || !RuledActions::isRuledGame(game)) {
            return;
        }
        if (GameEventHandler *geh = game->getGameEventHandler()) {
            geh->refreshRuledSpellTargetArrows();
        }
    });
    if (gamePromptWidget) {
        auto *ruled = game->getGameEventHandler()->ruled();
        connect(ruled, &RuledClientState::targetZoneViewsChanged, this, &TabGame::syncRuledTargetZoneViews,
                Qt::QueuedConnection);
        connect(ruled, &RuledClientState::triggerTargetSelectionChanged, this, &TabGame::syncRuledTargetZoneViews,
                Qt::QueuedConnection);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::blockerRejected, gamePromptWidget, [this]() {
            if (gamePromptWidget) {
                gamePromptWidget->setStickyBlockerError(tr("Illegal blocks."));
            }
        });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::enginePromptFeed, gamePromptWidget,
                [this](const QString & /*lines*/) {
                    // Recompute the whole prompt mode once per batch, then let the local player's
                    // pending cast / activation overwrite the line if nothing else claimed it.
                    if (refreshRuledPromptState() != GamePromptWidget::PromptMode::Normal) {
                        return;
                    }
                    const int localId = game->getPlayerManager()->getLocalPlayerId();
                    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
                    if (localPlayer && RuledActions::actions(localPlayer)) {
                        const QString spellPrompt = RuledActions::actions(localPlayer)->pendingRuledSpellPromptText();
                        if (!spellPrompt.isEmpty()) {
                            gamePromptWidget->setPromptText(spellPrompt);
                            return;
                        }
                        const QString abilityPrompt = RuledActions::actions(localPlayer)->pendingRuledAbilityPromptText();
                        if (!abilityPrompt.isEmpty()) {
                            gamePromptWidget->setPromptText(abilityPrompt);
                            return;
                        }
                    }
                    // Refresh after the full batch has settled (state is complete here).
                    gamePromptWidget->refreshPromptLabel();
                });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::cleanupDiscardUiChanged, this,
                [this](int required, int selected) {
                    if (!gamePromptWidget) {
                        return;
                    }
                    refreshRuledPromptState();
                    if (required > 0 && selected == required) {
                        const int localId = game->getPlayerManager()->getLocalPlayerId();
                        PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
                        if (localPlayer && RuledActions::actions(localPlayer)) {
                            RuledActions::actions(localPlayer)->sendRuledCleanupDiscardBatchIfComplete();
                        }
                    }
                });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::openingUiChanged, this,
                [this]() { refreshRuledPromptState(); });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::triggerTargetSelectionChanged, this,
                [this]() { refreshRuledPromptState(); });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::activationTargetSelectionChanged, this,
                [this]() { refreshRuledPromptState(); });
        connect(gamePromptWidget, &GamePromptWidget::ruledOpeningPickSeatRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::openingPickFirstSeat);
        connect(gamePromptWidget, &GamePromptWidget::ruledOpeningMulliganKeepRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::openingMulliganKeep);
        connect(gamePromptWidget, &GamePromptWidget::ruledOpeningMulliganRedrawRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::openingMulliganRedraw);
        connect(gamePromptWidget, &GamePromptWidget::ruledOpeningBottomCancelRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::openingBottomCancel);
        connect(gamePromptWidget, &GamePromptWidget::ruledOpeningBottomDoneRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::openingBottomDone);
        connect(gamePromptWidget, &GamePromptWidget::ruledOpeningHandCancelRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::openingHandCancel);
        connect(gamePromptWidget, &GamePromptWidget::ruledOpeningHandDoneRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::openingHandDone);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::openingBottomUiChanged, this,
                [this](int, int) { refreshRuledPromptState(); });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::resolutionHandPickUiChanged, this,
                [this](int required, int /*selected*/) {
                    refreshRuledPromptState();
                    // When library-search pick ends (required < 0 = cleared), close the deck zone view.
                    if (required < 0 && librarySearchView) {
                        librarySearchView->close();
                        librarySearchView = nullptr;
                    }
                });
        connect(gamePromptWidget, &GamePromptWidget::ruledResolutionHandPickConfirmRequested,
                game->getGameEventHandler()->ruled(), &RuledClientState::submitResolutionHandPick);
        connect(gamePromptWidget, &GamePromptWidget::ruledActivationPaymentRetryRequested, this,
                [this](quint64 transactionId, quint64 revision) {
                    if (!game) {
                        return;
                    }
                    const int localId = game->getPlayerManager()->getLocalPlayerId();
                    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
                    if (localPlayer && RuledActions::actions(localPlayer)) {
                        RuledActions::actions(localPlayer)->retryRuledCounterGroupPayment(transactionId, revision);
                    }
                });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::resolutionCostSelectionChanged,
                this, [this]() { refreshRuledPromptState(); });
        connect(gamePromptWidget, &GamePromptWidget::ruledCostSelectionConfirmRequested, this, [this]() {
            RuledClientState *const ruled = game->getGameEventHandler()->ruled();
            if (ruled && ruled->hasPermanentChoiceCohort()) {
                ruled->submitPermanentChoiceObjects();
                return;
            }
            if (ruled && ruled->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CostObjects)) {
                ruled->submitResolutionCostObjects();
                return;
            }
            if (ruled && ruled->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::Proliferate)) {
                ruled->submitProliferateChoice();
                return;
            }
            const int localId = game->getPlayerManager()->getLocalPlayerId();
            if (PlayerLogic *local = game->getPlayerManager()->getPlayers().value(localId, nullptr)) {
                if (RuledActions::actions(local)->isAwaitingRuledCounterGroupSelection()) {
                    RuledActions::actions(local)->confirmRuledCounterGroupSelection();
                    return;
                }
                RuledActions::actions(local)->confirmRuledGraveyardCostSelection();
            }
        });
        connect(gamePromptWidget, &GamePromptWidget::ruledCostSelectionCancelRequested, this, [this]() {
            RuledClientState *const ruled = game->getGameEventHandler()->ruled();
            if (ruled && (ruled->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::CostObjects) ||
                          ruled->hasPendingChoiceOfKind(RuledClientState::ChoiceKind::Proliferate))) {
                ruled->declinePendingClickChoice();
                return;
            }
            const int localId = game->getPlayerManager()->getLocalPlayerId();
            if (PlayerLogic *local = game->getPlayerManager()->getPlayers().value(localId, nullptr)) {
                if (RuledActions::actions(local)->isAwaitingRuledCounterGroupSelection()) {
                    RuledActions::actions(local)->cancelRuledCounterGroupSelection();
                    return;
                }
                RuledActions::actions(local)->cancelRuledGraveyardCostSelection();
            }
        });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::resolutionPaymentUiChanged, this,
                [this](bool active) {
                    const int localId = game->getPlayerManager()->getLocalPlayerId();
                    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
                    if (localPlayer && RuledActions::actions(localPlayer)) {
                        RuledActions::actions(localPlayer)->syncRuledResolutionPayment(
                            active, game->getGameEventHandler()->ruled()->resolutionPaymentGenericCost());
                    }
                    refreshRuledPromptState();
                });
        connect(gamePromptWidget, &GamePromptWidget::ruledResolutionPaymentDeclineRequested, this, [this]() {
            const int localId = game->getPlayerManager()->getLocalPlayerId();
            PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
            if (localPlayer && RuledActions::actions(localPlayer)) {
                RuledActions::actions(localPlayer)->declineRuledResolutionPayment();
            }
        });
        connect(gamePromptWidget, &GamePromptWidget::ruledResolutionPaymentConfirmRequested, this, [this]() {
            if (auto *ruled = game->getGameEventHandler()->ruled()) {
                ruled->payResolutionMana();
            }
        });
        connect(gamePromptWidget, &GamePromptWidget::ruledAttackPaymentCancelRequested, this, [this]() {
            const int localId = game->getPlayerManager()->getLocalPlayerId();
            PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
            if (localPlayer && RuledActions::actions(localPlayer))
                RuledActions::actions(localPlayer)->cancelRuledAttackDeclaration();
        });
        connect(gamePromptWidget, &GamePromptWidget::ruledResolutionPaymentClearRequested, this, [this]() {
            const int localId = game->getPlayerManager()->getLocalPlayerId();
            if (PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr)) {
                if (RuledActions::actions(localPlayer)) {
                    RuledActions::actions(localPlayer)->clearVariableManaContributionSelection();
                }
            }
        });
        connect(gamePromptWidget, &GamePromptWidget::ruledChoiceOptionRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::submitPendingChoiceOption);
        connect(gamePromptWidget, &GamePromptWidget::ruledCardNameRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::submitCardName);
        connect(gamePromptWidget, &GamePromptWidget::ruledActivationChoiceRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::submitAbilityActivationPromptChoice);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::resolutionPaymentSubmissionFinished, this,
                [this](bool accepted) {
                    const int localId = game->getPlayerManager()->getLocalPlayerId();
                    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
                    if (localPlayer && RuledActions::actions(localPlayer)) {
                        RuledActions::actions(localPlayer)->finishRuledResolutionPaymentSubmission(accepted);
                    }
                });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::librarySearchPickStarted, this,
                &TabGame::onRuledLibrarySearchPickStarted);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::revealedPickChanged, this,
                &TabGame::onRuledRevealedPickChanged);
        ruledRevealWindows = new RuledRevealWindows(game, scene, game->getGameEventHandler()->ruled(), this);
        new RuledReplacementPicker(game, scene, game->getGameEventHandler()->ruled(), this);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::replacementEffectUiChanged, this,
                &TabGame::refreshRuledPromptState);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::exilePlayPermissionGroupsChanged, this,
                &TabGame::onRuledExilePlayPermissionGroupsChanged);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::privateLibraryTopChanged, this,
                &TabGame::refreshRuledLibraryTopUi);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::legalActionsChanged, this,
                &TabGame::refreshRuledLibraryTopUi);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::triggerOrderUiChanged, this,
                &TabGame::onRuledTriggerOrderUiChanged);
        connect(game->getGameState(), &GameState::activePhaseChanged, gamePromptWidget,
                &GamePromptWidget::setActivePhase);
        connect(game->getGameEventHandler(), &GameEventHandler::logActivePlayer, gamePromptWidget,
                [this](PlayerLogic *player) {
                    if (player) {
                        gamePromptWidget->setActivePlayerName(player->getPlayerInfo()->getName());
                    }
                });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::combatStateChanged, gamePromptWidget,
                [this]() {
                    auto *handler = game->getGameEventHandler()->ruled();
                    if (!handler || !gamePromptWidget) {
                        return;
                    }
                    const auto phase = handler->getCombatPhase();
                    using Phase = RuledClientState::RuledCombatPhase;
                    GamePromptWidget::CombatMode mode = GamePromptWidget::CombatMode::None;
                    bool localHasButtons = false;
                    if (phase == Phase::DeclareAttackers) {
                        mode = GamePromptWidget::CombatMode::DeclareAttackers;
                        localHasButtons = handler->localPlayerIsActive();
                    } else if (phase == Phase::DeclareBlockers) {
                        mode = GamePromptWidget::CombatMode::DeclareBlockers;
                        localHasButtons = handler->localPlayerIsDefender();
                    } else if (phase == Phase::AssignCombatDamage) {
                        mode = GamePromptWidget::CombatMode::AssignCombatDamage;
                        localHasButtons = handler->isAssigningCombatDamage();
                    }
                    // CR 508.1d / 509.1c: disable the confirm (OK) button while a required
                    // attacker/blocker is still unstaged, so an illegal declaration can't be sent.
                    const bool declarationSatisfied = handler->combatDeclarationSatisfied();
                    gamePromptWidget->setBandForming(handler->canFormBand(), handler->isFormingBand());
                    gamePromptWidget->setCombatMode(mode, localHasButtons, declarationSatisfied,
                                                    handler->isChoosingAttackDefender(),
                                                    handler->attackDeclarationExplanation([this](int playerId) {
                                                        const auto *player = game->getPlayerManager()->getPlayer(playerId);
                                                        return player ? player->getPlayerInfo()->getName() : tr("that player");
                                                    }));
                    if (!RuledActions::isRuledGame(game)) {
                        return;
                    }
                    if (phase == Phase::AssignCombatDamage) {
                        if (handler->isAssigningCombatDamage()) {
                            gamePromptWidget->setCombatDamageStatus(
                                handler->currentCombatDamageSourceDisplayName(),
                                handler->localCombatDamageAssignedTotal(), handler->currentCombatDamageTotal(),
                                handler->localCombatDamagePlayerDamage(), handler->localCombatDamageAssignmentLegal());
                        } else {
                            gamePromptWidget->setPromptText(tr("Wait — your opponent is assigning combat damage."));
                        }
                    }
                });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::combatDamageUiChanged, this, [this]() {
            auto *handler = game->getGameEventHandler()->ruled();
            if (!handler || !gamePromptWidget || !RuledActions::isRuledGame(game)) {
                return;
            }
            if (handler->getCombatPhase() != RuledClientState::RuledCombatPhase::AssignCombatDamage ||
                !handler->isAssigningCombatDamage()) {
                return;
            }
            gamePromptWidget->setCombatDamageStatus(
                handler->currentCombatDamageSourceDisplayName(), handler->localCombatDamageAssignedTotal(),
                handler->currentCombatDamageTotal(), handler->localCombatDamagePlayerDamage(),
                handler->localCombatDamageAssignmentLegal());
        });
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::spellDamageAllocationUiChanged, this,
                [this]() {
                    if (!gamePromptWidget || !RuledActions::isRuledGame(game))
                        return;
                    const int localId = game->getPlayerManager()->getLocalPlayerId();
                    PlayerLogic *local = game->getPlayerManager()->getPlayers().value(localId, nullptr);
                    auto *actions = local ? RuledActions::actions(local) : nullptr;
                    if (!actions)
                        return;
                    const bool active = actions->isInSpellDamageAllocationMode();
                    gamePromptWidget->setSpellDamageAllocationStatus(
                        active, active ? actions->spellDamageAllocationAssignedTotal() : 0,
                        active ? actions->spellDamageAllocationMaxTotal() : 0,
                        actions->spellAllocationDividesCounters());
                });
        connect(gamePromptWidget, &GamePromptWidget::confirmAttackersRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::confirmAttackers);
        connect(gamePromptWidget, &GamePromptWidget::bandAttackersRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::toggleBandForming);
        connect(gamePromptWidget, &GamePromptWidget::confirmBlockersRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::confirmBlockers);
        connect(gamePromptWidget, &GamePromptWidget::resetBlockersRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::clearPendingBlocks);
        connect(gamePromptWidget, &GamePromptWidget::confirmCombatDamageRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::confirmCombatDamage);
        connect(gamePromptWidget, &GamePromptWidget::cancelTargetingRequested, this, [this]() {
            if (!game) {
                return;
            }
            const int localPlayerId = game->getPlayerManager()->getLocalPlayerId();
            PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localPlayerId, nullptr);
            if (!localPlayer || !RuledActions::actions(localPlayer)) {
                return;
            }
            RuledActions::actions(localPlayer)->cancelPendingRuledSpellCast();
            RuledActions::actions(localPlayer)->cancelPendingActivatedAbility();
        });
        connect(gamePromptWidget, &GamePromptWidget::declineClickChoiceRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::declinePendingClickChoice);
        connect(gamePromptWidget, &GamePromptWidget::confirmTargetsRequested, game->getGameEventHandler()->ruled(),
                &RuledClientState::confirmPendingTriggerTargets);
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::stackHasItemsChanged, gamePromptWidget,
                &GamePromptWidget::setRuledStackHasItems);
        gamePromptWidget->setRuledStackHasItems(game->getGameEventHandler()->ruled()->hasStackItems());
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::firstStrikeStepPendingChanged,
                gamePromptWidget, &GamePromptWidget::setFirstStrikeStepPending);
        gamePromptWidget->setFirstStrikeStepPending(game->getGameEventHandler()->ruled()->isFirstStrikeStepPending());
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::firstStrikeDamageStepActiveChanged,
                gamePromptWidget, &GamePromptWidget::setFirstStrikeDamageStepActive);
        gamePromptWidget->setFirstStrikeDamageStepActive(
            game->getGameEventHandler()->ruled()->inFirstStrikeDamageStep());
    }
    refreshRuledLibraryTopUi();
}

void TabGame::connectMessageLogToGameEventHandler()
{
    connect(game->getGameEventHandler(), &GameEventHandler::gameFlooded, messageLog, &MessageLogWidget::logGameFlooded);
    connect(game->getGameEventHandler(), &GameEventHandler::containerProcessingStarted, messageLog,
            &MessageLogWidget::containerProcessingStarted);
    connect(game->getGameEventHandler(), &GameEventHandler::containerProcessingDone, messageLog,
            &MessageLogWidget::containerProcessingDone);
    connect(game->getGameEventHandler(), &GameEventHandler::setContextJudgeName, messageLog,
            &MessageLogWidget::setContextJudgeName);
    connect(game->getGameEventHandler(), &GameEventHandler::logSpectatorSay, messageLog,
            &MessageLogWidget::logSpectatorSay);

    connect(game->getGameEventHandler(), &GameEventHandler::logJoinPlayer, messageLog, &MessageLogWidget::logJoin);
    connect(game->getGameEventHandler(), &GameEventHandler::logJoinSpectator, messageLog,
            &MessageLogWidget::logJoinSpectator);
    connect(game->getGameEventHandler(), &GameEventHandler::logLeave, messageLog, &MessageLogWidget::logLeave);
    connect(game->getGameEventHandler(), &GameEventHandler::logKicked, messageLog, &MessageLogWidget::logKicked);
    connect(game->getGameEventHandler(), &GameEventHandler::logConnectionStateChanged, messageLog,
            &MessageLogWidget::logConnectionStateChanged);

    connect(game->getGameEventHandler(), &GameEventHandler::logDeckSelect, messageLog,
            &MessageLogWidget::logDeckSelect);
    connect(game->getGameEventHandler(), &GameEventHandler::logSideboardLockSet, messageLog,
            &MessageLogWidget::logSetSideboardLock);
    connect(game->getGameEventHandler(), &GameEventHandler::logReadyStart, messageLog,
            &MessageLogWidget::logReadyStart);
    connect(game->getGameEventHandler(), &GameEventHandler::logNotReadyStart, messageLog,
            &MessageLogWidget::logNotReadyStart);
    connect(game->getGameEventHandler(), &GameEventHandler::logGameStart, messageLog, &MessageLogWidget::logGameStart);

    connect(game->getGameEventHandler(), &GameEventHandler::logActivePlayer, messageLog,
            &MessageLogWidget::logSetActivePlayer);
    connect(game->getGameEventHandler(), &GameEventHandler::logActivePhaseChanged, messageLog,
            &MessageLogWidget::logSetActivePhase);

    connect(game->getGameEventHandler(), &GameEventHandler::logTurnReversed, messageLog,
            &MessageLogWidget::logReverseTurn);
    connect(game->getGameEventHandler(), &GameEventHandler::logTurnOrderChanged, messageLog,
            &MessageLogWidget::logTurnOrderChanged);

    connect(game->getGameEventHandler(), &GameEventHandler::logConcede, messageLog, &MessageLogWidget::logConcede);
    connect(game->getGameEventHandler(), &GameEventHandler::logUnconcede, messageLog, &MessageLogWidget::logUnconcede);

    connect(game->getGameEventHandler()->ruled(), &RuledClientState::engineTimeline, messageLog,
            &MessageLogWidget::logRuledGameplay);
    connect(game->getGameEventHandler()->ruled(), &RuledClientState::privateCardLookReceived, messageLog,
            &MessageLogWidget::logRuledPrivateCardLook);
    connect(game->getGameEventHandler(), &GameEventHandler::logGameClosed, messageLog,
            &MessageLogWidget::logGameClosed);
}

void TabGame::connectPlayerListToGameEventHandler()
{
    connect(game->getGameEventHandler(), &GameEventHandler::playerJoined, playerListWidget,
            &PlayerListWidget::addPlayer);
    connect(game->getGameEventHandler(), &GameEventHandler::playerLeft, playerListWidget,
            &PlayerListWidget::removePlayer);
    connect(game->getGameEventHandler(), &GameEventHandler::spectatorJoined, playerListWidget,
            &PlayerListWidget::addPlayer);
    connect(game->getGameEventHandler(), &GameEventHandler::spectatorLeft, playerListWidget,
            &PlayerListWidget::removePlayer);
    connect(game->getGameEventHandler(), &GameEventHandler::playerPropertiesChanged, playerListWidget,
            &PlayerListWidget::updatePlayerProperties);
}

void TabGame::addMentionTag(const QString &value)
{
    sayEdit->insert(value + " ");
    sayEdit->setFocus();
}

void TabGame::linkCardToChat(const QString &cardName)
{
    sayEdit->insert("[[" + cardName + "]] ");
    sayEdit->setFocus();
}

void TabGame::resetForRewind()
{
    // reset chat log
    messageLog->clearChat();

    // reset phase markers
    game->getGameState()->setCurrentPhase(-1);

    // reset view zones
    static_cast<GameScene *>(gameView->scene())->emptyActiveViews();

    // reset spectator state so the replay can rebuild it from the start
    game->getPlayerManager()->clearSpectators();
    playerListWidget->clearSpectators();
}

void TabGame::emitUserEvent()
{
    bool globalEvent = !game->getPlayerManager()->isSpectator() ||
                       SettingsCache::instance().userInterface().getSpectatorNotificationsEnabled();
    emit userEvent(globalEvent);
    updatePlayerListDockTitle();
}

TabGame::~TabGame()
{
    delete ruledController;
    ruledController = nullptr;
    clearRuledCombatArrows();
    for (const auto &cards : std::as_const(exilePlayPermissionCards)) {
        qDeleteAll(cards);
    }
    for (auto &player : game->getPlayerManager()->getPlayers()) {
        player->clear();
    }
}

void TabGame::offerCardNameSuggestions()
{
    if (cardNamesSuggested) {
        return;
    }
    QStringList names;
    for (const auto &card : CardDatabaseManager::getInstance()->getCardList()) {
        // CR 201.4b: a split card has two names, and either one can be chosen.
        names.append(card->getName().split(QStringLiteral(" // ")));
    }
    names.removeDuplicates();
    names.sort(Qt::CaseInsensitive);
    cardNamesSuggested = !names.isEmpty();
    gamePromptWidget->setCardNameSuggestions(names);
}

GamePromptWidget::PromptMode TabGame::refreshRuledPromptState()
{
    using PromptMode = GamePromptWidget::PromptMode;
    GamePromptWidget::RuledPromptState state;
    if (!gamePromptWidget || !game) {
        return state.mode;
    }
    RuledClientState *h = game->getGameEventHandler()->ruled();
    if (!h) {
        gamePromptWidget->setRuledPromptState(state);
        RuledAutomationUi::refresh(*this);
        return state.mode;
    }
    const int localPlayerId = game->getPlayerManager()->getLocalPlayerId();
    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localPlayerId, nullptr);
    RuledPlayerActions *localActions = localPlayer ? RuledActions::actions(localPlayer) : nullptr;
    const auto waitingForPlayer = [&](int playerId) {
        if (PlayerLogic *decider = game->getPlayerManager()->getPlayer(playerId))
            return tr("Waiting for %1...").arg(decider->getPlayerInfo()->getName());
        return tr("Waiting for opponent...");
    };
    const auto setCounterGroupCostSelectionPrompt = [&]() {
        if (!localActions || !localActions->isAwaitingRuledCounterGroupSelection()) {
            return false;
        }
        state.mode = PromptMode::CostSelection;
        state.canCancel = true;
        state.costSelectionConfirmable = localActions->ruledCounterGroupSelectionConfirmable();
        state.text = localActions->pendingRuledAbilityCostPromptText();
        quint64 required = 0;
        quint64 selected = 0;
        if (localActions->getRuledCounterGroupSelectionProgress(required, selected)) {
            constexpr quint64 displayMaximum = static_cast<quint64>(std::numeric_limits<int>::max());
            state.required = static_cast<int>(std::min(required, displayMaximum));
            state.selected = static_cast<int>(std::min(selected, displayMaximum));
        } else {
            state.required = 1;
            state.selected = 0;
        }
        return true;
    };
    const auto setAcceptedCounterGroupPaymentRetryPrompt = [&]() {
        if (!localActions || !h->pendingAbilityActivation ||
            !localActions->isRuledCounterGroupPaymentRetryable()) {
            return false;
        }
        const auto &activation = *h->pendingAbilityActivation;
        state.mode = PromptMode::AbilityAnnouncement;
        state.required = 0;
        state.selected = 0;
        state.canCancel = activation.can_cancel();
        state.activationTransactionId = activation.transaction_id();
        state.activationRevision = activation.revision();
        state.activationPayment = true;
        state.activationPaymentRetryable = true;
        state.text = localActions->pendingRuledAbilityPromptText();
        if (state.text.isEmpty()) {
            state.text = tr("Payment did not complete. Retry or cancel this activation.");
        }
        return true;
    };

    // Priority order, highest first. An in-flight command owns the prompt because all gameplay
    // input is locked immediately, even during the short interval before its status text appears.
    // A parked resolution pick otherwise outranks everything (the engine is
    // blocked on it), then the pre-game opening sequence, then the cleanup discard, then a parked
    // click-a-permanent choice. Anything below that is the ordinary priority prompt.
    using ChoiceKind = RuledClientState::ChoiceKind;
    using OpeningKind = RuledClientState::RuledOpeningUiKind;
    const OpeningKind opening = h->getOpeningUiKind();
    if (h->isEngineCommandPending()) {
        state.mode = h->isEngineCommandIndicatorVisible() ? PromptMode::UpdatingGame : PromptMode::CommandPending;
    } else if (h->hasPendingReplacementEffect()) {
        state.mode = PromptMode::ReplacementEffect;
        state.text = h->pendingChoice->promptText + tr(" Click an effect's image to apply it next.");
    } else if (h->hasPendingTriggerOrder()) {
        // Above the resolution pick, mirroring the engine's own blocking_choice() precedence: a
        // parked resolution defers staged triggers, so the two are never outstanding together.
        state.mode = PromptMode::TriggerOrder;
        state.required = static_cast<int>(h->triggerOrderCandidates().size());
        state.selected = 0;
        state.text = tr("Click the trigger to put on the stack next (%1 left) — what you pick first "
                        "resolves last.")
                         .arg(state.required);
    } else if (h->isResolutionPaymentActive() && setCounterGroupCostSelectionPrompt()) {
        // The mana ability's explicit group confirmation temporarily owns the prompt.
    } else if (h->isResolutionPaymentActive() && localActions && localActions->isAwaitingRuledAbilityCostSelection()) {
        // A mana ability with an interactive cost temporarily owns the prompt. Once that cost is
        // submitted or cancelled, the still-parked payment prompt resumes.
        state.mode = PromptMode::ClickChoice;
        state.text = localActions->pendingRuledAbilityCostPromptText();
    } else if (h->isResolutionPaymentActive()) {
        state.mode = PromptMode::ResolutionPayment;
        state.variableManaContribution = h->isVariableManaContribution();
        const QString remainingCost = h->resolutionPaymentRemainingCost();
        state.canDecline = h->resolutionPaymentMayDecline();
        if (state.variableManaContribution && state.canDecline) {
            state.text = tr("Choose any amount of mana to pay for {X} (click mana counters or activate mana abilities), then confirm, or decline. Zero is allowed.");
        } else if (state.variableManaContribution) {
            state.text = tr("Choose any amount of mana to contribute (click mana counters or activate mana abilities), then confirm. Zero is allowed.");
        } else {
            state.text = tr("Pay %1 remaining (click mana counters or activate mana abilities).").arg(remainingCost);
        }
        if (h->isWaterbendResolutionPayment() && localActions)
            state.text = localActions->pendingRuledSpellPromptText();
        state.genericManaCost = h->resolutionPaymentGenericCost();
        state.paymentCurrentlyLegal = h->resolutionPaymentCurrentlyLegal();
    } else if (h->pendingAttackDeclaration) {
        state.mode = PromptMode::AttackPayment;
        state.text = tr("Pay %1 to declare attackers (click mana counters or activate mana abilities), or cancel.")
                         .arg(QString::fromStdString(h->pendingAttackDeclaration->payment_preview().remaining_cost()));
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::CardName)) {
        state.mode = PromptMode::CardNameEntry;
        state.text = h->pendingChoicePromptText(ChoiceKind::CardName);
        offerCardNameSuggestions();
    } else if (h->hasPendingZoneScopeChoice()) {
        state.mode = PromptMode::ZoneSelection;
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.text = h->pendingChoicePromptText(ChoiceKind::ResolutionBranch);
        for (const auto &option : h->pendingChoiceOptions()) {
            QVector<int> zones(option.searchZones.cbegin(), option.searchZones.cend());
            std::sort(zones.begin(), zones.end());
            state.choiceOptions.append({option.index, option.label, option.enabled, zones});
        }
    } else if (h->hasPendingChoiceOptions() &&
               !(localActions && localActions->isStagingRuledSpecialCast(*h))) {
        state.mode = PromptMode::ChoiceOptions;
        state.text = h->pendingChoiceOptionsText();
        state.canDecline = h->pendingClickChoiceMayDecline();
        for (const auto &option : h->pendingChoiceOptions()) {
            state.choiceOptions.append({option.index, option.label, option.enabled});
        }
    } else if (h->hasPermanentChoiceCohort()) {
        state.mode = h->pendingChoice->permanentChoiceSubmitting ? PromptMode::CommandPending : PromptMode::CostSelection;
        state.required = h->pendingChoice->min;
        state.selected = h->pendingChoice->selectedObjectOids.size();
        state.max = h->pendingChoice->max;
        state.text = h->pendingChoice->promptText +
                     tr("\nSelected: %1 (%2–%3). Click cards to toggle; click again to deselect, then confirm.")
                         .arg(state.selected).arg(state.required).arg(state.max);
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::CostObjects) ||
               h->hasPendingChoiceOfKind(ChoiceKind::Proliferate)) {
        state.mode = PromptMode::CostSelection;
        const bool proliferating = h->hasPendingChoiceOfKind(ChoiceKind::Proliferate);
        state.required = proliferating ? h->proliferateSelectionRequired() : h->resolutionCostObjectRequired();
        state.selected = proliferating ? h->proliferateSelectionSelectedCount()
                                       : h->resolutionCostObjectSelectedCount();
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.text = h->pendingChoicePromptText(proliferating ? ChoiceKind::Proliferate : ChoiceKind::CostObjects);
        if (proliferating) {
            state.max = h->proliferateSelectionMaximum();
            state.text += tr("\nClick any number of the highlighted permanents and players, then confirm.");
        }
    } else if (h->isWaitingForChoice()) {
        state.mode = PromptMode::WaitingForChoice;
        state.text = waitingForPlayer(h->choiceWaitingPlayer());
    } else if (h->isResolutionHandPickActive()) {
        state.mode = PromptMode::ResolutionPick;
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.required = h->resolutionHandPickRequired();
        state.selected = h->resolutionHandPickSelected();
        state.resolutionPickConfirmable = h->resolutionHandPickConfirmable();
        state.text = h->resolutionHandPickPromptText();
    } else if (h->pendingAbilityActivation && setAcceptedCounterGroupPaymentRetryPrompt()) {
        // The accepted payment remains engine-owned. Confirm explicitly retries its current Preview.
    } else if (h->pendingAbilityActivation && setCounterGroupCostSelectionPrompt()) {
        // Route counter groups through the shared CostSelection buttons before generic ability prompts.
    } else if (h->pendingAbilityActivation && localActions && localActions->isAwaitingRuledAbilityCostSelection()) {
        state.mode = PromptMode::ClickChoice;
        state.text = localActions->pendingRuledAbilityCostPromptText();
    } else if (const auto activation = ruledActivationPrompt(*h, localPlayerId,
                     localActions ? localActions->pendingRuledAbilityPromptText() : QString{})) {
        state = *activation;
        if (state.mode == PromptMode::WaitingForChoice)
            state.text = waitingForPlayer(h->pendingAbilityActivation->deciding_player_id());
    } else if (opening == OpeningKind::ChooseFirst) {
        state.mode = PromptMode::OpeningChooseFirst;
        state.openingPickSeatIds = h->getOpeningPickSeatIds();
        for (const int seatId : state.openingPickSeatIds) {
            const PlayerLogic *seat = game->getPlayerManager()->getPlayer(seatId);
            state.openingPickSeatNames.append(seat ? seat->getPlayerInfo()->getName() : tr("Player %1").arg(seatId));
        }
    } else if (opening == OpeningKind::MulliganChoice) {
        state.mode = PromptMode::OpeningMulligan;
        state.openingCanKeep = h->canKeepOpeningHand();
        state.openingCanRedraw = h->canRedrawOpeningHand();
        state.openingKeepHandSize = h->getOpeningKeepHandSize();
        state.openingRedrawHandSize = h->getOpeningRedrawHandSize();
    } else if (opening == OpeningKind::BottomLibrary) {
        state.mode = PromptMode::OpeningBottom;
        state.required = h->openingBottomRequiredCount();
        state.selected = h->openingBottomSelectedCount();
    } else if (opening == OpeningKind::HandActions) {
        state.mode = PromptMode::OpeningHandActions;
        state.selected = h->openingEntrySelected >= 0 ? 1 : 0;
        state.openingHandConfirmable = h->openingHandConfirmable();
        state.text = h->openingHandPromptText();
    } else if (h->localPlayerMustCleanupDiscard()) {
        state.mode = PromptMode::CleanupDiscard;
        state.required = h->cleanupDiscardRequiredCount();
        state.selected = h->cleanupDiscardSelectedCount();
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::AttackingTokenDefender)) {
        state.mode = PromptMode::ClickChoice;
        state.text = h->pendingChoicePromptText(ChoiceKind::AttackingTokenDefender) +
                     tr("\nClick the opponent, planeswalker, or Battle the token should attack.");
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::CopyTarget)) {
        // CR 707.10c / CR 115.7a: a copy may get a new target, or an object's target must change.
        state.mode = PromptMode::ClickChoice;
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.clickChoiceDeclineLabel = h->pendingChoice->emptyChoiceActionLabel;
        state.text = h->pendingChoicePromptText(ChoiceKind::CopyTarget) +
                     (state.canDecline ? tr("\nClick a legal new target, or choose Keep original target.")
                                       : tr("\nClick a legal new target."));
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::PermanentChoice)) {
        state.mode = PromptMode::ClickChoice;
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.text = formatRuledPermanentChoicePrompt(h->pendingChoicePromptText(ChoiceKind::PermanentChoice));
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::CopySource)) {
        state.mode = PromptMode::ClickChoice;
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.text = h->pendingChoicePromptText(ChoiceKind::CopySource);
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::LegendKeep)) {
        // CR 704.5j: which duplicate legend to keep, chosen on the battlefield.
        state.mode = PromptMode::ClickChoice;
        state.text = h->pendingChoicePromptText(ChoiceKind::LegendKeep) +
                     tr("\nClick the permanent to keep on the battlefield.");
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::AuraPermanent)) {
        state.mode = PromptMode::ClickChoice;
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.text = h->pendingChoicePromptText(ChoiceKind::AuraPermanent) +
                     tr("\nClick a legal permanent for the Aura to enchant.");
    } else if (h->hasPendingChoiceOfKind(ChoiceKind::AuraPlayer)) {
        state.mode = PromptMode::ClickChoice;
        state.canDecline = h->pendingClickChoiceMayDecline();
        state.text = h->pendingChoicePromptText(ChoiceKind::AuraPlayer) +
                     tr("\nClick a legal player for the Aura to enchant.");
    } else if (h->hasPendingTriggerTarget()) {
        state.mode = PromptMode::ClickChoice;
        state.canDecline = h->pendingTriggerMayDecline();
        state.required = h->pendingTriggerMinTargets();
        state.selected = h->pendingTriggerSelectedCount();
        const int maximum = h->pendingTriggerMaxTargets();
        state.max = state.required == 1 && maximum == 1 ? -1 : maximum;
        state.text = h->pendingTriggerTargetDisplayText();
    } else if (localActions && localActions->isAwaitingRuledCastCostObject()) {
        state.mode = PromptMode::CastCostObject;
        state.canDecline = localActions->pendingRuledCastCostGroupIsOptional();
        state.castCostSkipLabel = localActions->pendingRuledCastCostSkipLabel();
        state.text = localActions->pendingRuledSpellPromptText();
        state.required = localActions->pendingRuledCastCostMinimum();
        state.selected = localActions->pendingRuledCastCostSelectedCount();
        state.max = localActions->pendingRuledCastCostMaximum();
        state.castCostSelectionConfirmable = localActions->pendingRuledCastCostObjectCanConfirm();
        state.castCostSelectionRequiresConfirmation =
            localActions->pendingRuledCastCostObjectUsesExplicitConfirmation();
    } else if (localActions && localActions->isAwaitingRuledCastCostOption()) {
        state.mode = PromptMode::CastCostOptions;
        state.canDecline = localActions->pendingRuledCastCostGroupIsOptional();
        state.castCostSkipLabel = localActions->pendingRuledCastCostSkipLabel();
        state.text = localActions->pendingRuledSpellPromptText();
        state.required = localActions->pendingRuledCastCostMinimum();
        state.selected = localActions->pendingRuledCastCostSelectedCount();
        state.max = localActions->pendingRuledCastCostMaximum();
        for (const auto &option : localActions->pendingRuledCastCostOptions()) {
            state.choiceOptions.append({option.optionIndex, option.label, option.selectable});
        }
    } else if (localActions && localActions->isAwaitingRuledSpellCostSelection()) {
        state.text = localActions->pendingRuledSpellPromptText();
        if (localActions->isAwaitingRuledGraveyardCostSelection()) {
            state.mode = PromptMode::CostSelection;
            state.canCancel = true; // Cancel the unsubmitted local cast.
            state.required = 1;
            state.selected = 0;
            (void)localActions->getRuledGraveyardCostSelectionProgress(state.required, state.selected);
        } else {
            state.mode = PromptMode::ClickChoice;
        }
    } else if (setCounterGroupCostSelectionPrompt()) {
        // Counter group choices are globally confirmed before the local activation can begin.
    } else if (localActions && localActions->isAwaitingRuledGraveyardCostSelection()) {
        state.mode = PromptMode::CostSelection;
        state.canCancel = true; // Cancel the unsubmitted local activation.
        state.text = localActions->pendingRuledAbilityCostPromptText();
        // Reconstruct from the pending engine-authored choice on every refresh. A rejected click,
        // mana action, or unrelated UI refresh must not reset this to 0/0 and enable Confirm.
        state.required = 1;
        state.selected = 0;
        (void)localActions->getRuledGraveyardCostSelectionProgress(state.required, state.selected);
    } else if (localActions && localActions->isAwaitingRuledAbilityCostSelection()) {
        state.mode = PromptMode::ClickChoice;
        state.text = localActions->pendingRuledAbilityCostPromptText();
    } else if (h->engineOpeningPhaseActive()) {
        // Opening phase with nothing for us to do — say who we are waiting for. Runs
        // unconditionally: activePlayerName may already be set from a prior logActivePlayer
        // signal, so checking isEmpty() would miss later rounds.
        const int localId = game->getPlayerManager()->getLocalPlayerId();
        for (auto *player : game->getPlayerManager()->getPlayers()) {
            if (player->getPlayerInfo()->getId() != localId) {
                state.text = tr("Waiting for %1...").arg(player->getPlayerInfo()->getName());
                break;
            }
        }
    }
    gamePromptWidget->setRuledPromptState(state);
    RuledAutomationUi::refresh(*this);
    return state.mode;
}

void TabGame::clearRuledCombatArrows()
{
    const QList<QPointer<ArrowItem>> arrows = ruledCombatArrows;
    ruledCombatArrows.clear();
    for (const QPointer<ArrowItem> &arrow : arrows) {
        if (arrow) {
            arrow->delArrow();
        }
    }
}

void TabGame::refreshRuledCombatArrows()
{
    clearRuledCombatArrows();

    if (!game || !RuledActions::isRuledGame(game)) {
        return;
    }

    const RuledClientState *handler = game->getGameEventHandler()->ruled();
    if (!handler) {
        return;
    }

    const auto phase = handler->getCombatPhase();
    if (phase == RuledClientState::RuledCombatPhase::None) {
        return;
    }

    const int localPlayerId = game->getPlayerManager()->getLocalPlayerId();
    PlayerLogic *arrowOwner = game->getPlayerManager()->getPlayers().value(localPlayerId, nullptr);
    if (!arrowOwner) {
        return;
    }

    QMultiHash<quint32, quint32> blocksToDraw = handler->getCommittedBlocks();
    const QHash<quint32, quint32> &pendingBlocks = handler->getPendingBlocks();
    for (auto it = pendingBlocks.constBegin(); it != pendingBlocks.constEnd(); ++it) {
        blocksToDraw.replace(it.key(), it.value());
    }
    const QHash<quint32, quint32> &remotePreview = handler->getRemoteBlockPreviewPairs();
    for (auto it = remotePreview.constBegin(); it != remotePreview.constEnd(); ++it) {
        blocksToDraw.replace(it.key(), it.value());
    }

    for (auto it = blocksToDraw.constBegin(); it != blocksToDraw.constEnd(); ++it) {
        CardItem *blockerCard = findTableCardForEngineOid(game, handler, it.key());
        CardItem *attackerCard = findTableCardForEngineOid(game, handler, it.value());
        if (!blockerCard || !attackerCard) {
            continue;
        }

        auto *arrow = new RuledCombatArrowItem(arrowOwner, blockerCard, attackerCard, QColor(Qt::blue));
        ruledCombatArrows.append(arrow);
        scene->addItem(arrow);
    }

    QHash<quint32, ruled::v1::AttackAssignment> attackersToDraw = handler->getCurrentAttackAssignments();
    const auto &pendingAttackers = handler->getPendingAttackAssignments();
    for (auto it = pendingAttackers.constBegin(); it != pendingAttackers.constEnd(); ++it) {
        attackersToDraw.insert(it.key(), it.value());
    }
    const auto &remoteAtk = handler->getRemoteAttackPreviewAssignments();
    for (auto it = remoteAtk.constBegin(); it != remoteAtk.constEnd(); ++it) {
        attackersToDraw.insert(it.key(), it.value());
    }

    for (auto it = attackersToDraw.constBegin(); it != attackersToDraw.constEnd(); ++it) {
        const quint32 attackerOid = it.key();
        CardItem *attackerCard = findTableCardForEngineOid(game, handler, attackerOid);
        ArrowTarget *defenderTarget = findAttackAssignmentTarget(game, handler, it.value());
        if (!attackerCard || !defenderTarget) {
            continue;
        }

        auto *arrow = new RuledCombatArrowItem(arrowOwner, attackerCard, defenderTarget, QColor(Qt::red));
        ruledCombatArrows.append(arrow);
        scene->addItem(arrow);
    }
}

void TabGame::updatePlayerListDockTitle()
{
    QString type = replayDock ? tr("Replay") : tr("Game");
    QString tabText = " | " + type + " #" + QString::number(game->getGameMetaInfo()->gameId());
    QString userCountInfo =
        QString(" %1/%2").arg(game->getPlayerManager()->getPlayerCount()).arg(game->getGameMetaInfo()->maxPlayers());
    playerListDock->setWindowTitle(tr("Player List") + userCountInfo +
                                   (playerListDock->isWindow() ? tabText : QString()));
}

void TabGame::retranslateUi()
{
    QString type = replayDock ? tr("Replay") : tr("Game");
    QString tabText = " | " + type + " #" + QString::number(game->getGameMetaInfo()->gameId());

    updatePlayerListDockTitle();
    if (inviteButton) {
        inviteButton->setText(tr("Invite"));
    }
    cardInfoDock->setWindowTitle(tr("Card Info") + (cardInfoDock->isWindow() ? tabText : QString()));
    messageLayoutDock->setWindowTitle(tr("Messages") + (messageLayoutDock->isWindow() ? tabText : QString()));
    if (promptDock) {
        promptDock->setWindowTitle(tr("Prompt") + (promptDock->isWindow() ? tabText : QString()));
    }
    if (historyDock) {
        historyDock->setWindowTitle(tr("Game History") + (historyDock->isWindow() ? tabText : QString()));
    }
    if (replayDock) {
        replayDock->setWindowTitle(tr("Replay Timeline") + (replayDock->isWindow() ? tabText : QString()));
    }

    if (phasesMenu) {
        for (int i = 0; i < phaseActions.size(); ++i) {
            phaseActions[i]->setText(phasesToolbar->getLongPhaseName(i));
        }
        phasesMenu->setTitle(tr("&Phases"));
    }

    gameMenu->setTitle(tr("&Game"));
    if (aNextPhase) {
        aNextPhase->setText(tr("Next &phase"));
    }
    if (aNextPhaseAction) {
        aNextPhaseAction->setText(tr("Next phase with &action"));
    }
    if (aNextTurn) {
        aNextTurn->setText(tr("Next &turn"));
    }
    if (aReverseTurn) {
        aReverseTurn->setText(tr("Reverse turn order"));
    }
    if (aTurnOrder) {
        aTurnOrder->setText(tr("&Set turn order..."));
    }
    if (aRemoveLocalArrows) {
        aRemoveLocalArrows->setText(tr("&Remove all local arrows"));
    }
    if (aRotateViewCW) {
        aRotateViewCW->setText(tr("Rotate View Cl&ockwise"));
    }
    if (aRotateViewCCW) {
        aRotateViewCCW->setText(tr("Rotate View Co&unterclockwise"));
    }
    if (aGameInfo) {
        aGameInfo->setText(tr("Game &information"));
    }
    if (aCopyGameLink) {
        aCopyGameLink->setText(tr("Cop&y game link"));
    }
    if (aInviteToGame) {
        aInviteToGame->setText(tr("Invite to Game..."));
    }
    if (aConcede) {
        if (game->getPlayerManager()->isMainPlayerConceded()) {
            if (RuledActions::isRuledGame(game)) {
                aConcede->setText(tr("Conceded"));
                aConcede->setEnabled(false);
            } else {
                aConcede->setText(tr("Un&concede"));
            }
        } else {
            aConcede->setText(tr("&Concede"));
        }
    }
    if (aLeaveGame) {
        if (replayDock) {
            aLeaveGame->setText(tr("C&lose replay"));
        } else {
            aLeaveGame->setText(tr("&Leave game"));
        }
    }
    if (aFocusChat) {
        aFocusChat->setText(tr("&Focus Chat"));
    }
    if (sayLabel) {
        sayLabel->setText(tr("&Say:"));
    }

    if (aCardMenu) {
        aCardMenu->setText(tr("Selected cards"));
    }

    viewMenu->setTitle(tr("&View"));
    if (aToggleStackWindow) {
        aToggleStackWindow->setText(tr("Stack &window"));
    }

    dockToActions[cardInfoDock].menu->setTitle(tr("Card Info"));
    dockToActions[messageLayoutDock].menu->setTitle(tr("Messages"));
    dockToActions[playerListDock].menu->setTitle(tr("Player List"));
    if (promptDock) {
        dockToActions[promptDock].menu->setTitle(tr("Prompt"));
    }
    RuledAutomationUi::retranslateUi(*this);

    if (historyDock) {
        dockToActions[historyDock].menu->setTitle(tr("Game History"));
    }
    if (replayDock) {
        dockToActions[replayDock].menu->setTitle(tr("Replay Timeline"));
    }

    for (auto &actions : dockToActions.values()) {
        actions.aVisible->setText(tr("Visible"));
        actions.aFloating->setText(tr("Floating"));
    }

    aResetLayout->setText(tr("Reset layout"));

    cardInfoFrameWidget->retranslateUi();
    if (gamePromptWidget) {
        gamePromptWidget->retranslateUi();
    }

    for (auto playerView : scene->getPlayers().values()) {
        playerView->retranslateUi();
    }

    QMapIterator<int, TabbedDeckViewContainer *> j(deckViewContainers);
    while (j.hasNext()) {
        j.next().value()->playerDeckView->retranslateUi();
    }

    scene->retranslateUi();
}

void TabGame::refreshShortcuts()
{
    ShortcutsSettings &shortcuts = SettingsCache::instance().shortcuts();
    for (int i = 0; i < phaseActions.size(); ++i) {
        QAction *temp = phaseActions.at(i);
        switch (i) {
            case 0:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase0"));
                break;
            case 1:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase1"));
                break;
            case 2:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase2"));
                break;
            case 3:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase3"));
                break;
            case 4:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase4"));
                break;
            case 5:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase5"));
                break;
            case 6:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase6"));
                break;
            case 7:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase7"));
                break;
            case 8:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase8"));
                break;
            case 9:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase9"));
                break;
            case 10:
                temp->setShortcuts(shortcuts.getShortcut("Player/phase10"));
                break;
            default:;
        }
    }

    if (aNextPhase) {
        aNextPhase->setShortcuts(shortcuts.getShortcut("Player/aNextPhase"));
    }
    if (aNextPhaseAction) {
        aNextPhaseAction->setShortcuts(shortcuts.getShortcut("Player/aNextPhaseAction"));
    }
    if (aNextTurn) {
        aNextTurn->setShortcuts(shortcuts.getShortcut("Player/aNextTurn"));
    }
    if (aReverseTurn) {
        aReverseTurn->setShortcuts(shortcuts.getShortcut("Player/aReverseTurn"));
    }
    if (aRemoveLocalArrows) {
        aRemoveLocalArrows->setShortcuts(shortcuts.getShortcut("Player/aRemoveLocalArrows"));
    }
    if (aRotateViewCW) {
        aRotateViewCW->setShortcuts(shortcuts.getShortcut("Player/aRotateViewCW"));
    }
    if (aRotateViewCCW) {
        aRotateViewCCW->setShortcuts(shortcuts.getShortcut("Player/aRotateViewCCW"));
    }
    if (aConcede) {
        aConcede->setShortcuts(shortcuts.getShortcut("Player/aConcede"));
    }
    if (aLeaveGame) {
        aLeaveGame->setShortcuts(shortcuts.getShortcut("Player/aLeaveGame"));
    }
    if (aResetLayout) {
        aResetLayout->setShortcuts(shortcuts.getShortcut("Player/aResetLayout"));
    }
    if (aFocusChat) {
        aFocusChat->setShortcuts(shortcuts.getShortcut("Player/aFocusChat"));
    }
}

bool TabGame::closeRequest()
{
    if (!leaveGame()) {
        return false;
    }

    return close();
}

void TabGame::closeEvent(QCloseEvent *event)
{
    emit gameClosing(this);
    event->accept();
}

void TabGame::updateTimeElapsedLabel(const QString newTime)
{
    timeElapsedLabel->setText(newTime);
}

void TabGame::adminLockChanged(bool lock)
{
    bool v = !(game->getPlayerManager()->isSpectator() && !game->getGameMetaInfo()->spectatorsCanChat() && lock);
    sayLabel->setVisible(v);
    sayEdit->setVisible(v);
}

void TabGame::actGameInfo()
{
    DlgCreateGame dlg(game->getGameMetaInfo()->proto(), game->getGameMetaInfo()->getRoomGameTypes(), this);
    dlg.exec();
}

void TabGame::actCopyGameLink()
{
    const QString link =
        makeGameJoinLink(tabSupervisor->getClient()->serverName(), tabSupervisor->getClient()->serverPort(),
                         game->getGameMetaInfo()->proto().room_id(), game->getGameMetaInfo()->gameId(),
                         QString::fromStdString(game->getGameMetaInfo()->proto().description()));
    QApplication::clipboard()->setText(link);
}

void TabGame::updateInviteButtonState()
{
    // The dock button stays conservative (pre-start, not full); the menu action
    // additionally covers started/full games, which are legitimate spectate
    // invites, so it only needs the server-linked + not-closed conditions.
    const bool canInvite = !tabSupervisor->getIsLocalGame() && !game->getGameState()->isGameClosed() &&
                           !game->getGameMetaInfo()->started() &&
                           game->getPlayerManager()->getPlayerCount() < game->getGameMetaInfo()->maxPlayers();
    if (inviteButton) {
        inviteButton->setVisible(canInvite);
    }
    if (aInviteToGame) {
        aInviteToGame->setEnabled(!tabSupervisor->getIsLocalGame() && !game->getGameState()->isGameClosed());
    }
}

void TabGame::actInviteToGame()
{
    if (!tabSupervisor || tabSupervisor->getIsLocalGame()) {
        return;
    }

    GameMetaInfo *metaInfo = game->getGameMetaInfo();
    const QString inviteUrl = makeGameJoinLink(
        tabSupervisor->getClient()->serverName(), tabSupervisor->getClient()->serverPort(), metaInfo->proto().room_id(),
        metaInfo->gameId(), QString::fromStdString(metaInfo->proto().description()));

    QStringList excludeUserNames;
    excludeUserNames << tabSupervisor->getUserListManager()->getOwnUsername();
    for (auto player : game->getPlayerManager()->getPlayers()) {
        excludeUserNames << player->getPlayerInfo()->getName();
    }
    for (auto it = game->getPlayerManager()->getSpectators().cbegin();
         it != game->getPlayerManager()->getSpectators().cend(); ++it) {
        excludeUserNames << QString::fromStdString(it.value().name());
    }

    DlgInviteToGame dlg(tabSupervisor, inviteUrl, metaInfo->proto().only_buddies(), excludeUserNames, this);
    dlg.exec();
}

void TabGame::actConcede()
{
    PlayerLogic *player = game->getPlayerManager()->getActiveLocalPlayer(game->getGameState()->getActivePlayer());
    if (player == nullptr) {
        return;
    }
    if (!player->getConceded()) {
        if (!QtUtils::confirm(this, tr("Concede"), tr("Are you sure you want to concede this game?"),
                              QMessageBox::No)) {
            return;
        }
        emit game->getPlayerManager()->activeLocalPlayerConceded();
    } else {
        if (RuledActions::isRuledGame(game)) return;
        if (!QtUtils::confirm(this, tr("Unconcede"),
                              tr("You have already conceded.  Do you want to return to this game?"), QMessageBox::No)) {
            return;
        }
        emit game->getPlayerManager()->activeLocalPlayerUnconceded();
    }
}

void TabGame::actTurnOrder()
{
    if (!canSetTurnOrder()) {
        return;
    }

    QStringList playerNames;
    const QList<int> seatOrder = game->getGameState()->getSeatOrder();
    const auto &players = game->getPlayerManager()->getPlayers();
    if (!seatOrder.isEmpty()) {
        for (int playerId : seatOrder) {
            if (PlayerLogic *player = players.value(playerId, nullptr)) {
                playerNames.append(player->getPlayerInfo()->getName());
            }
        }
        // Include any players missing from the tracked order rather than dropping them.
        for (auto it = players.constBegin(); it != players.constEnd(); ++it) {
            const QString name = it.value()->getPlayerInfo()->getName();
            if (!playerNames.contains(name)) {
                playerNames.append(name);
            }
        }
    } else {
        for (PlayerLogic *player : players) {
            playerNames.append(player->getPlayerInfo()->getName());
        }
    }

    DlgTurnOrder dlg(playerNames, this);
    if (dlg.exec() != QDialog::Accepted) {
        return;
    }

    game->getGameEventHandler()->handleSetPlayerOrder(dlg.order(), dlg.isRandomizeRequested());
}

/**
 * Whether the local user may change the seating order: only while the game has
 * not started, and only as the host or a moderator - the server allows both
 * (Server_AbstractParticipant::cmdSetPlayerOrder).
 */
bool TabGame::canSetTurnOrder() const
{
    if (game->getGameMetaInfo()->started()) {
        return false;
    }
    if (game->isHost()) {
        return true;
    }
    const ServerInfo_User *userInfo = tabSupervisor->getUserInfo();
    return userInfo != nullptr && (userInfo->user_level() & ServerInfo_User::IsModerator);
}

/**
 * Shows the turn order action only when it can actually change anything: the
 * player must be allowed to set the order and the game must not have started.
 * Called whenever either condition may have changed (game start/stop, host
 * change).
 */
void TabGame::updateTurnOrderAction()
{
    if (aTurnOrder == nullptr) {
        return;
    }
    aTurnOrder->setVisible(canSetTurnOrder());
}

/**
 * Confirms the leave game and sends the leave game command, if applicable.
 *
 * @return True if the leave game is confirmed
 */
bool TabGame::leaveGame()
{
    if (!game->getGameState()->isGameClosed()) {
        if (!game->getPlayerManager()->isSpectator()) {
            tabSupervisor->setCurrentWidget(this);
            if (!QtUtils::confirm(this, tr("Leave game"), tr("Are you sure you want to leave this game?"),
                                  QMessageBox::No)) {
                return false;
            }
        }

        if (!replayDock) {
            emit gameLeft();
        }
    }
    return true;
}

void TabGame::actSay()
{
    if (sayEdit->hasVisibleCompleterPopup()) {
        sayEdit->hideCompleterPopups();
        return;
    }

    if (sayEdit->text().startsWith("/card ")) {
        cardInfoFrameWidget->setCard(sayEdit->text().mid(6));
        sayEdit->clear();
        return;
    }

    if (!sayEdit->text().isEmpty()) {
        emit chatMessageSent(sayEdit->text());
        sayEdit->clear();
    }
}

void TabGame::addPlayerToAutoCompleteList(QString playerName)
{
    if (sayEdit && !autocompleteUserList.contains(playerName)) {
        autocompleteUserList << playerName;
        mentionModel->setStringList(autocompleteUserList);
    }
}

void TabGame::removePlayerFromAutoCompleteList(QString playerName)
{
    if (sayEdit && autocompleteUserList.removeOne(playerName)) {
        mentionModel->setStringList(autocompleteUserList);
    }
}

void TabGame::removeSpectator(int spectatorId, ServerInfo_User spectator)
{
    Q_UNUSED(spectator);
    QString playerName = "@" + game->getPlayerManager()->getSpectatorName(spectatorId);
    removePlayerFromAutoCompleteList(playerName);
}

void TabGame::actPhaseAction()
{
    int phase = phaseActions.indexOf(static_cast<QAction *>(sender()));
    emit phaseChanged(phase);
}

void TabGame::actNextPhase()
{
    int phase = game->getGameState()->getCurrentPhase();
    if (++phase >= phasesToolbar->phaseCount()) {
        phase = 0;
    }

    emit phaseChanged(phase);
}

void TabGame::actNextPhaseAction()
{
    int phase = game->getGameState()->getCurrentPhase() + 1;
    if (phase >= phasesToolbar->phaseCount()) {
        phase = 0;
    }

    if (phase == 0) {
        emit turnAdvanced();
        // Only the untap step runs the toolbar "untap all" side effect; do not fire draw/other phase actions here.
        phasesToolbar->triggerPhaseAction(0);
    } else {
        emit phaseChanged(phase);
    }
}

void TabGame::actRemoveLocalArrows()
{
    auto *local = game->getPlayerManager()->getActiveLocalPlayer(game->getGameState()->getActivePlayer());
    if (local) {
        scene->clearArrowsForPlayer(local->getPlayerInfo()->getId());
    }
}

void TabGame::actRotateViewCW()
{
    scene->adjustPlayerRotation(-1);
}

void TabGame::actRotateViewCCW()
{
    scene->adjustPlayerRotation(1);
}

void TabGame::actToggleStackWindow()
{
    if (!aToggleStackWindow) {
        return;
    }

    if (RuledActions::isRuledGame(game) || aToggleStackWindow->isChecked()) {
        syncStackWindowVisibility();
    } else if (stackView) {
        stackView->close();
    }
}

CardZoneLogic *TabGame::findVisibleStackZone() const
{
    if (!game) {
        return nullptr;
    }
    PlayerManager *pm = game->getPlayerManager();
    const QMap<int, PlayerLogic *> &players = pm->getPlayers();
    // Prefer the non-empty stack with the most objects (the zone that is actually accumulating spells in 1v1 ruled
    // play). QMap iteration alone can pick another player's stale single card while the active stack grows elsewhere.
    CardZoneLogic *best = nullptr;
    int bestCount = -1;
    PlayerLogic *localPlayer = pm->isSpectator() ? nullptr : pm->getPlayer(pm->getLocalPlayerId());
    const RuledClientState *ruledState =
        RuledActions::isRuledGame(game) ? game->getGameEventHandler()->ruled() : nullptr;
    // --- DIAG H2/H3: log all zones and their sizes to see which one gets picked. ---
    {
        QString zoneInfo;
        for (PlayerLogic *p : players) {
            if (!p || !p->getStackZone())
                continue;
            if (!zoneInfo.isEmpty())
                zoneInfo += QLatin1Char(';');
            zoneInfo += QStringLiteral("pid=%1 n=%2 isLocal=%3")
                            .arg(p->getPlayerInfo()->getId())
                            .arg(RuledActions::cardItems(p->getStackZone()->getCards()).size())
                            .arg(localPlayer == p);
        }
        tgDbgLog(
            QStringLiteral("findVisibleStackZone localPid=%1 zones=[%2]").arg(pm->getLocalPlayerId()).arg(zoneInfo));
    }
    for (PlayerLogic *player : players) {
        if (!player || !player->getStackZone()) {
            continue;
        }
        CardZoneLogic *zs = player->getStackZone();
        int n = 0;
        if (ruledState) {
            const int stackOwnerId = player->getPlayerInfo()->getId();
            for (CardItem *card : RuledActions::cardItems(zs->getCards())) {
                if (card && ruledState->isPublishedStackCard(stackOwnerId, card->getId())) {
                    ++n;
                }
            }
        } else {
            n = RuledActions::cardItems(zs->getCards()).size();
        }
        if (n == 0) {
            continue;
        }
        if (n > bestCount) {
            bestCount = n;
            best = zs;
        } else if (n == bestCount && localPlayer && player == localPlayer) {
            best = zs;
        }
    }
    // Ruled mode: activated/triggered abilities use virtual engine stack items with no physical card.
    // Show the local player's stack zone even when empty so the window stays visible while the
    // ability is on the stack and the player can pass priority.
    if (!best && RuledActions::isRuledGame(game)) {
        const auto *handler = game->getGameEventHandler()->ruled();
        if (handler && handler->hasStackItems()) {
            if (localPlayer && localPlayer->getStackZone()) {
                return localPlayer->getStackZone();
            }
        }
    }
    // --- DIAG H2/H3: log which zone was chosen. ---
    {
        const int chosenPid = (best && best->getPlayer()) ? best->getPlayer()->getPlayerInfo()->getId() : -1;
        tgDbgLog(QStringLiteral("findVisibleStackZone → chosenPid=%1 count=%2").arg(chosenPid).arg(bestCount));
    }
    return best;
}

CardItem *TabGame::findVisibleStackSpellCardItem(int serverCardId) const
{
    if (serverCardId < 0 || !stackView) {
        // --- DIAG H4: log when the stack window is absent or ID is invalid. ---
        tgDbgLog(QStringLiteral("findVisibleStackSpellCardItem sid=%1 stackViewNull=%2 MISS (no window)")
                     .arg(serverCardId)
                     .arg(stackView == nullptr));
        return nullptr;
    }
    ZoneViewZone *zv = stackView->getZone();
    if (!zv) {
        return nullptr;
    }
    CardZoneLogic *logic = zv->getLogic();
    if (!logic || logic->getName().compare(QStringLiteral("stack"), Qt::CaseInsensitive) != 0) {
        return nullptr;
    }
    // --- DIAG H4: log which zone the stack window is showing and whether the card is found. ---
    const int windowPid = logic->getPlayer() ? logic->getPlayer()->getPlayerInfo()->getId() : -1;
    for (CardItem *c : RuledActions::cardItems(logic->getCards())) {
        if (c && c->getId() == serverCardId) {
            tgDbgLog(QStringLiteral("findVisibleStackSpellCardItem sid=%1 windowPid=%2 HIT scenePos=(%3,%4)")
                         .arg(serverCardId)
                         .arg(windowPid)
                         .arg(c->scenePos().x())
                         .arg(c->scenePos().y()));
            return c;
        }
    }
    tgDbgLog(QStringLiteral("findVisibleStackSpellCardItem sid=%1 windowPid=%2 MISS (not in window zone)")
                 .arg(serverCardId)
                 .arg(windowPid));
    return nullptr;
}

CardItem *TabGame::findVisiblePileCardItem(const QString &zone, int playerId, int serverCardId) const
{
    // A graveyard or exile pile renders only its front card, so a targeting arrow can only point *at the
    // targeted card* when the pile is open in a zone view. That view holds its own CardItems with
    // the same server ids — the same relationship the stack window has to the stack zone.
    if (serverCardId < 0 || !game || !scene) {
        return nullptr;
    }
    PlayerLogic *owner = game->getPlayerManager()->getPlayer(playerId);
    if (!owner) {
        return nullptr;
    }
    ZoneViewWidget *view = scene->zoneViewWidgetFor(owner, zone);
    if (!view || !view->getZone()) {
        return nullptr;
    }
    CardZoneLogic *logic = view->getZone()->getLogic();
    if (!logic) {
        return nullptr;
    }
    for (CardItem *c : RuledActions::cardItems(logic->getCards())) {
        if (c && c->getId() == serverCardId) {
            return c;
        }
    }
    return nullptr;
}

void TabGame::syncRuledTargetZoneViews()
{
    const auto *state = RuledActions::stateFor(game);
    if (!state || !scene) {
        return;
    }
    auto *players = game->getPlayerManager();
    auto *localPlayer = players->getPlayers().value(players->getLocalPlayerId());
    auto *actions = localPlayer ? RuledActions::actions(localPlayer) : nullptr;
    auto owners = state->pendingTargetZoneOwners(actions ? actions->pendingPublicZoneTargetOids() : QSet<quint32>{});
    owners.graveyards.unite(ruledGraveyardCostViewPlayers);

    const auto sync = [&](const QString &zone, const QSet<int> &needed, auto &opened) {
        for (auto it = opened.begin(); it != opened.end();) {
            if (needed.contains(it.key())) {
                ++it;
                continue;
            }
            auto *owner = players->getPlayer(it.key());
            // The player may have closed our window and opened a new one during the prompt.
            if (owner && it.value() && scene->zoneViewWidgetFor(owner, zone) == it.value()) {
                it.value()->close();
            }
            it = opened.erase(it);
        }
        auto playerIds = needed.values();
        std::sort(playerIds.begin(), playerIds.end());
        for (int id : playerIds) {
            auto *owner = players->getPlayer(id);
            if (owner && !opened.contains(id) && !scene->isZoneViewOpen(owner, zone)) {
                scene->toggleZoneView(owner, zone, -1);
                opened.insert(id, scene->zoneViewWidgetFor(owner, zone));
            }
        }
    };
    sync(ZoneNames::GRAVE, owners.graveyards, ruledAutoOpenedGraveyardViews);
    sync(ZoneNames::EXILE, owners.exiles, ruledAutoOpenedExileViews);
}

void TabGame::syncStackWindowVisibility()
{
    if (!aToggleStackWindow) {
        return;
    }

    if (!findVisibleStackZone()) {
        if (stackView) {
            stackView->close();
        }
        aToggleStackWindow->setChecked(false);
        aToggleStackWindow->setEnabled(true);
        return;
    }

    ensureStackWindow();
}

void TabGame::ensureStackWindow()
{
    if (!scene || !game || !aToggleStackWindow) {
        return;
    }
    if (!RuledActions::isRuledGame(game)) {
        return;
    }
    if (!game->getGameMetaInfo()->started()) {
        return;
    }
    CardZoneLogic *visibleStackZone = findVisibleStackZone();
    if (!visibleStackZone) {
        return;
    }

    // --- DIAG H3: log whether we're reusing an existing window or creating a new one. ---
    {
        const int newPid = visibleStackZone->getPlayer() ? visibleStackZone->getPlayer()->getPlayerInfo()->getId() : -1;
        const int oldPid =
            (stackViewZone && stackViewZone->getPlayer()) ? stackViewZone->getPlayer()->getPlayerInfo()->getId() : -1;
        const bool reusing = stackView && stackViewZone == visibleStackZone;
        tgDbgLog(QStringLiteral("ensureStackWindow reusing=%1 oldPid=%2 newPid=%3 stackViewNull=%4")
                     .arg(reusing)
                     .arg(oldPid)
                     .arg(newPid)
                     .arg(stackView == nullptr));
    }

    if (stackView && stackViewZone == visibleStackZone) {
        stackView->show();
        stackView->refreshContentLayout();
        if (GameEventHandler *geh = game->getGameEventHandler()) {
            geh->refreshRuledSpellTargetArrows();
        }
        aToggleStackWindow->setChecked(true);
        aToggleStackWindow->setEnabled(false);
        return;
    }

    if (stackView) {
        stackView->close();
    }

    PlayerLogic *stackOwner = visibleStackZone->getPlayer();
    if (!stackOwner) {
        return;
    }

    stackView = new ZoneViewWidget(stackOwner, visibleStackZone, -1, true, true, {}, false, false, true, false);
    stackViewZone = visibleStackZone;
    stackView->setWindowFlags(stackView->windowFlags() | Qt::WindowStaysOnTopHint);
    scene->addItem(stackView);
    stackView->setPos(stackWindowPos);
    if (stackWindowSize.isValid()) {
        stackView->resize(stackWindowSize);
    }
    // Saved geometry can be narrower than a fanned stack; widen from optimum so all objects stay visible.
    stackView->refreshContentLayout();
    if (GameEventHandler *geh = game->getGameEventHandler()) {
        geh->refreshRuledSpellTargetArrows();
    }
    connect(stackView, &ZoneViewWidget::closePressed, this, [this](ZoneViewWidget *) {
        saveStackWindowLayout();
        stackView = nullptr;
        stackViewZone = nullptr;
        if (aToggleStackWindow) {
            aToggleStackWindow->setChecked(false);
            aToggleStackWindow->setEnabled(true);
        }
    });
    aToggleStackWindow->setChecked(true);
    aToggleStackWindow->setEnabled(false);
}

void TabGame::saveStackWindowLayout()
{
    if (!stackView) {
        return;
    }
    stackWindowPos = stackView->pos();
    stackWindowSize = stackView->size();
}

void TabGame::actCompleterChanged()
{
    SettingsCache::instance().chat().getChatMentionCompleter() ? mentionCompleter->setCompletionRole(2)
                                                               : mentionCompleter->setCompletionRole(1);
}

void TabGame::notifyPlayerJoin(QString playerName)
{
    if (trayIcon) {
        QString gameId(QString::number(game->getGameMetaInfo()->gameId()));
        trayIcon->showMessage(tr("A player has joined game #%1").arg(gameId),
                              tr("%1 has joined the game").arg(playerName));
    }
}

void TabGame::notifyPlayerKicked()
{
    tabSupervisor->setCurrentIndex(tabSupervisor->indexOf(this));
    QMessageBox msgBox(this);
    msgBox.setWindowTitle(getTabText());
    msgBox.setText(tr("You have been kicked out of the game."));
    msgBox.setIcon(QMessageBox::Information);
    msgBox.exec();
}

PlayerLogic *TabGame::addPlayer(PlayerLogic *newPlayer)
{
    QString newPlayerName = "@" + newPlayer->getPlayerInfo()->getName();
    addPlayerToAutoCompleteList(newPlayerName);

    scene->addPlayer(newPlayer);

    auto *view = scene->viewForPlayer(newPlayer->getPlayerInfo()->getId());

    connect(newPlayer, &PlayerLogic::newCardAdded, this, &TabGame::newCardAdded);
    connect(newPlayer, &PlayerLogic::openDeckEditor, this, &TabGame::openDeckEditor);
    connect(view->getPlayerMenu(), &PlayerMenu::cardMenuUpdated, this, &TabGame::setCardMenu);
    connect(view, &PlayerGraphicsItem::cardInfoRequested, this, &TabGame::viewCardInfo);
    connect(newPlayer->getStackZone(), &StackZoneLogic::cardCountChanged, this, &TabGame::syncStackWindowVisibility);

    messageLog->connectToPlayerEventHandler(newPlayer->getPlayerEventHandler());

    if (game->getGameState()->getIsLocalGame() ||
        (game->getPlayerManager()->isLocalPlayer(newPlayer->getPlayerInfo()->getId()) &&
         !game->getPlayerManager()->isSpectator())) {
        if (game->getGameState()->getIsLocalGame()) {
            newPlayer->getPlayerInfo()->setLocal(true);
        }
        addLocalPlayer(newPlayer, newPlayer->getPlayerInfo()->getId());
        syncStackWindowVisibility();
        if (game->getGameMetaInfo()->started()) {
            syncStackWindowVisibility();
        }
    }

    gameMenu->insertMenu(playersSeparator, view->getPlayerMenu()->getPlayerMenu());

    createZoneForPlayer(newPlayer, newPlayer->getPlayerInfo()->getId());

    return newPlayer;
}

void TabGame::addLocalPlayer(PlayerLogic *newPlayer, int playerId)
{
    if (RuledDiagnosticViewer::isPlayback(game)) {
        return;
    }
    if (game->getGameState()->getClients().size() == 1) {
        scene->viewForPlayer(playerId)->getPlayerMenu()->setShortcutsActive();
    }

    auto *deckView = new TabbedDeckViewContainer(playerId, this);
    connect(deckView->playerDeckView, &DeckViewContainer::newCardAdded, this, &TabGame::newCardAdded);
    deckViewContainers.insert(playerId, deckView);
    deckViewContainerLayout->addWidget(deckView);

    if (gamePromptWidget && RuledActions::actions(newPlayer)) {
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledSpellTargetingChanged, this,
                &TabGame::syncRuledTargetZoneViews, Qt::QueuedConnection);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledActivatedAbilityTargetPendingChanged, this,
                &TabGame::syncRuledTargetZoneViews, Qt::QueuedConnection);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledSpellTargetingChanged, gamePromptWidget,
                &GamePromptWidget::setTargetingMode);
        connect(gamePromptWidget, &GamePromptWidget::confirmSpellDamageRequested, RuledActions::actions(newPlayer),
                &RuledPlayerActions::confirmSpellDamageAllocation);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledMultiTargetSelectionUpdated, gamePromptWidget,
                &GamePromptWidget::setMultiTargetSelectionCount);
        connect(gamePromptWidget, &GamePromptWidget::confirmTargetsRequested, RuledActions::actions(newPlayer),
                &RuledPlayerActions::confirmMultiTargetSelection);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::landTapUndoAvailableChanged, gamePromptWidget,
                &GamePromptWidget::setLandTapUndoAvailable);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledSpellCastPendingChanged, gamePromptWidget,
                &GamePromptWidget::setSpellCastPending);
        // `pending` remains true while a cast advances from a cast-cost option to its object
        // picker (for example, Behold -> click a Dragon). Re-derive the prompt on every emission;
        // GamePromptWidget's targeting-source setter intentionally ignores repeated bool values.
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledSpellCastPendingChanged, this,
                [this](bool /*pending*/) { refreshRuledPromptState(); });
        connect(gamePromptWidget, &GamePromptWidget::ruledCastCostOptionRequested, RuledActions::actions(newPlayer),
                &RuledPlayerActions::selectPendingRuledCastCostOption);
        connect(gamePromptWidget, &GamePromptWidget::ruledCastCostConfirmRequested, RuledActions::actions(newPlayer),
                &RuledPlayerActions::confirmPendingRuledCastCostGroup);
        connect(gamePromptWidget, &GamePromptWidget::ruledCastCostBackRequested, RuledActions::actions(newPlayer),
                &RuledPlayerActions::backPendingRuledCastCostObject);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledSpellManaPromptChanged, this, [this, newPlayer]() {
            if (!gamePromptWidget || !newPlayer->getPlayerInfo()->getLocal()) {
                return;
            }
            const QString t = RuledActions::actions(newPlayer)->pendingRuledSpellPromptText();
            if (!t.isEmpty()) {
                gamePromptWidget->setPromptText(t);
            }
        });
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledAbilityActivationPendingChanged, gamePromptWidget,
                &GamePromptWidget::setSpellCastPending);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledActivatedAbilityTargetPendingChanged,
                gamePromptWidget, &GamePromptWidget::setActivatedAbilityTargetPending);
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledAbilityManaPromptChanged, this,
                [this, newPlayer]() {
                    if (!gamePromptWidget || !newPlayer->getPlayerInfo()->getLocal()) {
                        return;
                    }
                    const QString t = RuledActions::actions(newPlayer)->pendingRuledAbilityPromptText();
                    if (!t.isEmpty()) {
                        gamePromptWidget->setPromptText(t);
                    }
                });
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledAbilityCostPromptChanged, this,
                [this]() { refreshRuledPromptState(); });
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledGraveyardCostSelectionChanged, this,
                [this, newPlayer](bool active, int required, int selected) {
                    if (!newPlayer->getPlayerInfo()->getLocal() || !game || !scene) {
                        return;
                    }
                    const int playerId = newPlayer->getPlayerInfo()->getId();
                    if (active) {
                        ruledGraveyardCostViewPlayers.insert(playerId);
                        GamePromptWidget::RuledPromptState prompt;
                        prompt.mode = GamePromptWidget::PromptMode::CostSelection;
                        prompt.canDecline = true;
                        prompt.required = required;
                        prompt.selected = selected;
                        prompt.text = RuledActions::actions(newPlayer)->pendingRuledAbilityCostPromptText();
                        gamePromptWidget->setRuledPromptState(prompt);
                    } else {
                        ruledGraveyardCostViewPlayers.remove(playerId);
                        refreshRuledPromptState();
                    }
                    QMetaObject::invokeMethod(this, &TabGame::syncRuledTargetZoneViews, Qt::QueuedConnection);
                    scene->update();
                });
        connect(RuledActions::actions(newPlayer), &RuledPlayerActions::ruledResolutionManaPromptChanged, this,
                [this]() { refreshRuledPromptState(); });
        connect(gamePromptWidget, &GamePromptWidget::undoLandTapRequested, RuledActions::actions(newPlayer),
                &RuledPlayerActions::undoLastLandTap);
        // CR 605 float courtesy: in ruled mode the Undo button reflects the engine's authoritative
        // undoable-mana count (per local player), which re-emits landTapUndoAvailableChanged.
        connect(game->getGameEventHandler()->ruled(), &RuledClientState::undoableManaAbilitiesChanged,
                RuledActions::actions(newPlayer), &RuledPlayerActions::setRuledUndoableManaCount);
    }

    // auto load deck for player if that debug setting is enabled
    QString deckPath = SettingsCache::instance().debug().getDeckPathForPlayer(newPlayer->getPlayerInfo()->getName());
    if (!deckPath.isEmpty()) {
        QTimer::singleShot(0, this, [deckView, deckPath] {
            deckView->playerDeckView->loadDeckFromFile(deckPath);
            deckView->playerDeckView->readyAndUpdate();
        });
    }
}

void TabGame::processPlayerLeave(PlayerLogic *leavingPlayer)
{
    removePlayerFromAutoCompleteList("@" + leavingPlayer->getPlayerInfo()->getName());

    // When we inserted the playerMenu into the gameMenu earlier, Qt wrapped the playerMenu into a QAction*, which lives
    // independently and does not get cleaned up when the source menu gets destroyed. We have to manually clean here.
    auto *view = scene->viewForPlayer(leavingPlayer->getPlayerInfo()->getId());
    if (view) {
        // Find and remove the QAction pointing to this menu
        QMenu *menu = view->getPlayerMenu()->getPlayerMenu();
        for (QAction *act : gameMenu->actions()) {
            if (act->menu() == menu) {
                gameMenu->removeAction(act);
                delete act;
                break;
            }
        }
    }

    // A shuffled local player has their seat changed, so the deck view container
    // keyed by their previous id must be cleaned up alongside the leaving player.
    int leavingPlayerId = leavingPlayer->getPlayerInfo()->getId();
    ruledGraveyardCostViewPlayers.remove(leavingPlayerId);
    if (deckViewContainers.contains(leavingPlayerId)) {
        TabbedDeckViewContainer *deckView = deckViewContainers.take(leavingPlayerId);
        deckViewContainerLayout->removeWidget(deckView);
        deckView->deleteLater();
    }

    scene->removePlayer(leavingPlayer);
}

void TabGame::processRemotePlayerDeckSelect(QString deckList, int playerId, QString playerName)
{
    DeckList loader;
    loader.loadFromString_Native(deckList);
    QMapIterator<int, TabbedDeckViewContainer *> i(deckViewContainers);
    while (i.hasNext()) {
        i.next();
        i.value()->addOpponentDeckView(loader, playerId, playerName);
    }
}

void TabGame::processMultipleRemotePlayerDeckSelect(QVector<QPair<int, QPair<QString, QString>>> playerIdDeckMap)
{
    for (const auto &entry : playerIdDeckMap) {
        int playerId = entry.first;
        QString playerName = entry.second.first;
        QString deckList = entry.second.second;

        processRemotePlayerDeckSelect(deckList, playerId, playerName);
    }
}

void TabGame::processLocalPlayerDeckSelect(PlayerLogic *localPlayer, int playerId, ServerInfo_Player playerInfo)
{
    loadDeckForLocalPlayer(localPlayer, playerId, playerInfo);
    processLocalPlayerReady(playerId, playerInfo);
}

void TabGame::loadDeckForLocalPlayer(PlayerLogic *localPlayer, int playerId, ServerInfo_Player playerInfo)
{
    TabbedDeckViewContainer *deckViewContainer = deckViewContainers.value(playerId);
    if (playerInfo.has_deck_list()) {
        DeckList deckList = DeckList(QString::fromStdString(playerInfo.deck_list()));
        CardPictureLoader::cacheCardPixmaps(CardDatabaseManager::query()->getCards(deckList.getCardRefList()));
        deckViewContainer->playerDeckView->setDeck(deckList);
        localPlayer->setDeck(deckList);
    }
}

void TabGame::processLocalPlayerReady(int playerId, ServerInfo_Player playerInfo)
{
    processLocalPlayerReadyStateChanged(playerId, playerInfo.properties().ready_start());
    processLocalPlayerSideboardLocked(playerId, playerInfo.properties().sideboard_locked());
}

void TabGame::processLocalPlayerSideboardLocked(int playerId, bool sideboardLocked)
{
    deckViewContainers.value(playerId)->playerDeckView->setSideboardLocked(sideboardLocked);
}

void TabGame::processLocalPlayerReadyStateChanged(int playerId, bool ready)
{
    deckViewContainers.value(playerId)->playerDeckView->setReadyStart(ready);
}

void TabGame::createZoneForPlayer(PlayerLogic *newPlayer, int playerId)
{
    if (!game->getPlayerManager()->getSpectators().contains(playerId)) {

        // Loop for each player, the idea is to have one assigned zone for each non-spectator player
        for (int i = 1; i <= game->getPlayerManager()->getPlayerCount(); ++i) {
            bool aPlayerHasThisZone = false;
            for (auto &player : game->getPlayerManager()->getPlayers()) {
                if (player->getZoneId() == i) {
                    aPlayerHasThisZone = true;
                    break;
                }
            }
            if (!aPlayerHasThisZone) {
                newPlayer->setZoneId(i);
                break;
            }
        }
    }
}

void TabGame::startGame(bool _resuming)
{
    game->getGameState()->setCurrentPhase(-1);

    QMapIterator<int, TabbedDeckViewContainer *> i(deckViewContainers);
    while (i.hasNext()) {
        i.next();
        i.value()->playerDeckView->setReadyStart(false);
        i.value()->playerDeckView->setVisualDeckStorageExists(false);
        i.value()->hide();
    }

    mainWidget->setCurrentWidget(gamePlayAreaWidget);

    if (!_resuming) {
        QMapIterator<int, PlayerLogic *> playerIterator(game->getPlayerManager()->getPlayers());
        while (playerIterator.hasNext()) {
            playerIterator.next().value()->setGameStarted();
        }
    }

    playerListWidget->setGameStarted(true, game->getGameState()->isResuming());
    game->getGameMetaInfo()->setStarted(true);
    static_cast<GameScene *>(gameView->scene())->rearrange();
    syncStackWindowVisibility();

    if (aConcede != nullptr) {
        aConcede->setText(tr("&Concede"));
        aConcede->setEnabled(true);
    }
    updateTurnOrderAction();
}

void TabGame::stopGame()
{
    clearRuledCombatArrows();
    QMapIterator<int, TabbedDeckViewContainer *> i(deckViewContainers);
    while (i.hasNext()) {
        i.next();
        i.value()->playerDeckView->advancePlaymatRotation();
        i.value()->show();
    }

    if (!RuledDiagnosticViewer::isPlayback(game)) {
        mainWidget->setCurrentWidget(deckViewContainerWidget);
    }

    playerListWidget->setActivePlayer(-1);
    playerListWidget->setGameStarted(false, false);

    scene->clearViews();
    ruledAutoOpenedGraveyardViews.clear();
    ruledAutoOpenedExileViews.clear();
    ruledGraveyardCostViewPlayers.clear();
    if (stackView) {
        saveStackWindowLayout();
        stackView->close();
    }
    stackViewZone = nullptr;
    if (aToggleStackWindow) {
        aToggleStackWindow->setChecked(false);
    }

    if (aConcede != nullptr) {
        aConcede->setText(tr("&Concede"));
        aConcede->setEnabled(false);
    }
    updateTurnOrderAction();
}

void TabGame::closeGame()
{
    gameMenu->clear();
    gameMenu->addAction(aLeaveGame);
}

PlayerLogic *TabGame::setActivePlayer(int id)
{
    PlayerLogic *player = game->getPlayerManager()->getPlayer(id);
    QMapIterator<int, PlayerLogic *> i(game->getPlayerManager()->getPlayers());
    while (i.hasNext()) {
        i.next();
        i.value()->setActive(i.value() == player);
    }
    if (gamePromptWidget && player) {
        gamePromptWidget->setActivePlayerName(player->getPlayerInfo()->getName());
        gamePromptWidget->setLocalPlayerIsActive(id == game->getPlayerManager()->getLocalPlayerId());
    }
    game->getGameState()->setCurrentPhase(-1);
    emitUserEvent();
    setPriorityPlayer(id);
    return player;
}

PlayerLogic *TabGame::setPriorityPlayer(int id)
{
    PlayerLogic *priorityPlayer = game->getPlayerManager()->getPlayer(id);
    const int localPlayerId = game->getPlayerManager()->getLocalPlayerId();
    if (gamePromptWidget && RuledActions::isRuledGame(game)) {
        const bool localHasPriority = (id == localPlayerId);
        gamePromptWidget->setLocalPlayerHasPriority(localHasPriority);
        if (priorityPlayer) {
            gamePromptWidget->setPriorityPlayerName(priorityPlayer->getPlayerInfo()->getName());
        }
        if (!localHasPriority) {
            PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localPlayerId, nullptr);
            if (localPlayer && RuledActions::actions(localPlayer)) {
                RuledActions::actions(localPlayer)->clearLandTapUndoStack();
            }
        }
    }
    playerListWidget->setActivePlayer(id);
    QMapIterator<int, PlayerLogic *> i(game->getPlayerManager()->getPlayers());
    while (i.hasNext()) {
        i.next();
        const bool isPriorityPlayer = (i.value() == priorityPlayer);
        RuledActions::graphics(i.value())->setPriorityHighlighted(isPriorityPlayer);
        if (game->getGameState()->getClients().size() > 1) {
            if (isPriorityPlayer) {
                RuledActions::graphics(i.value())->getPlayerMenu()->setShortcutsActive();
            } else {
                RuledActions::graphics(i.value())->getPlayerMenu()->setShortcutsInactive();
            }
        }
    }
    return priorityPlayer;
}

void TabGame::setActivePhase(int phase)
{
    phasesToolbar->setActivePhase(phase);
}

void TabGame::newCardAdded(AbstractCardItem *card)
{
    connect(card, &AbstractCardItem::hovered, this, [this](AbstractCardItem *hovered) {
        auto *cardItem = dynamic_cast<CardItem *>(hovered);
        if (cardItem && cardItem->getFaceDown() && RuledActions::isRuledGame(game)) {
            RuledClientState *state = game->getGameEventHandler()->ruled();
            PlayerLogic *const zonePlayer = cardItem->getZone() ? cardItem->getZone()->getPlayer() : nullptr;
            const int zonePlayerId = zonePlayer ? zonePlayer->getPlayerInfo()->getId() : -1;
            const QString privateName =
                state ? state->privateFaceDownNameForCard(zonePlayerId, cardItem->getId()) : QString{};
            if (!privateName.isEmpty()) {
                cardInfoFrameWidget->setCard(privateName);
                return;
            }
        }
        cardInfoFrameWidget->setCard(hovered);
    });
    connectRuledCardPopup(game, card, this, [this](const QPoint &pos, const CardRef &ref) {
        showCardInfoPopup(pos, ref);
    }, [this](const QString &name) { deleteCardInfoPopup(name); });
    connect(card, &AbstractCardItem::rightClicked, scene, &GameScene::onCardRightClicked);
    connect(card, &AbstractCardItem::playSelected, scene, &GameScene::playSelected);
    connect(card, &AbstractCardItem::playSelectedFaceDown, scene, &GameScene::playSelectedFaceDown);
    connect(card, &AbstractCardItem::hideSelected, scene, &GameScene::hideSelected);
    connect(card, &AbstractCardItem::selectionChanged, scene, &GameScene::onCardSelectionChanged);
    connect(card, &AbstractCardItem::cardShiftClicked, this, &TabGame::linkCardToChat);
}

QString TabGame::getTabText() const
{
    QString gameTypeInfo;
    if (!gameTypes.empty()) {
        gameTypeInfo = gameTypes.at(0);
        if (gameTypes.size() > 1) {
            gameTypeInfo.append("...");
        }
    }

    QString gameDesc(game->getGameMetaInfo()->description());
    QString gameId(QString::number(game->getGameMetaInfo()->gameId()));

    QString tabText;
    if (replayDock) {
        tabText.append(tr("Replay") + " ");
    }
    if (!gameTypeInfo.isEmpty()) {
        tabText.append(gameTypeInfo + " ");
    }
    if (!gameDesc.isEmpty()) {
        if (gameDesc.length() >= 15) {
            tabText.append("| " + gameDesc.left(15) + "... ");
        } else {
            tabText.append("| " + gameDesc + " ");
        }
    }
    if (!tabText.isEmpty()) {
        tabText.append("| ");
    }
    tabText.append("#" + gameId);

    return tabText;
}

/**
 * @param menu The menu to set. Pass in nullptr to set the menu to empty.
 */
void TabGame::setCardMenu(CardMenu *menu)
{
    if (!aCardMenu) {
        return;
    }

    if (aCardMenu->menu() && aCardMenu->menu()->isVisible()) {
        aCardMenu->menu()->hide();
        if (gameView && gameView->viewport()) {
            gameView->viewport()->update();
        }
    }
    if (menu) {
        aCardMenu->setMenu(menu);
    } else {
        aCardMenu->setMenu(new QMenu);
    }
}

void TabGame::createMenuItems()
{
    aNextPhase = new QAction(this);
    connect(aNextPhase, &QAction::triggered, this, &TabGame::actNextPhase);
    connect(this, &TabGame::phaseChanged, game->getGameEventHandler(), &GameEventHandler::handleActivePhaseChanged);
    aNextPhaseAction = new QAction(this);
    connect(aNextPhaseAction, &QAction::triggered, this, &TabGame::actNextPhaseAction);
    connect(this, &TabGame::turnAdvanced, game->getGameEventHandler(), &GameEventHandler::handleNextTurn);
    aNextTurn = new QAction(this);
    connect(aNextTurn, &QAction::triggered, game->getGameEventHandler(), &GameEventHandler::handleNextTurn);
    aReverseTurn = new QAction(this);
    connect(aReverseTurn, &QAction::triggered, game->getGameEventHandler(), &GameEventHandler::handleReverseTurn);
    aTurnOrder = new QAction(this);
    connect(aTurnOrder, &QAction::triggered, this, &TabGame::actTurnOrder);
    updateTurnOrderAction();
    aRemoveLocalArrows = new QAction(this);
    connect(aRemoveLocalArrows, &QAction::triggered, this, &TabGame::actRemoveLocalArrows);
    aRotateViewCW = new QAction(this);
    connect(aRotateViewCW, &QAction::triggered, this, &TabGame::actRotateViewCW);
    aRotateViewCCW = new QAction(this);
    connect(aRotateViewCCW, &QAction::triggered, this, &TabGame::actRotateViewCCW);
    aToggleStackWindow = new QAction(this);
    aToggleStackWindow->setCheckable(true);
    connect(aToggleStackWindow, &QAction::triggered, this, &TabGame::actToggleStackWindow);
    aGameInfo = new QAction(this);
    connect(aGameInfo, &QAction::triggered, this, &TabGame::actGameInfo);
    aCopyGameLink = new QAction(this);
    aCopyGameLink->setEnabled(!tabSupervisor->getIsLocalGame() && !tabSupervisor->getClient()->serverName().isEmpty());
    connect(aCopyGameLink, &QAction::triggered, this, &TabGame::actCopyGameLink);
    aInviteToGame = new QAction(this);
    connect(aInviteToGame, &QAction::triggered, this, &TabGame::actInviteToGame);
    aConcede = new QAction(this);
    connect(aConcede, &QAction::triggered, this, &TabGame::actConcede);
    if (!game->getGameMetaInfo()->started()) {
        aConcede->setEnabled(false);
    }
    connect(game->getPlayerManager(), &PlayerManager::activeLocalPlayerConceded, game->getGameEventHandler(),
            &GameEventHandler::handleActiveLocalPlayerConceded);
    connect(game->getPlayerManager(), &PlayerManager::activeLocalPlayerUnconceded, game->getGameEventHandler(),
            &GameEventHandler::handleActiveLocalPlayerUnconceded);
    aLeaveGame = new QAction(this);
    connect(aLeaveGame, &QAction::triggered, this, &TabGame::closeRequest);
    aFocusChat = new QAction(this);
    connect(aFocusChat, &QAction::triggered, sayEdit, qOverload<>(&LineEditCompleter::setFocus));

    phasesMenu = new TearOffMenu(this);
    phasesMenu->setObjectName("phasesMenu");

    for (int i = 0; i < phasesToolbar->phaseCount(); ++i) {
        auto *temp = new QAction(QString(), this);
        connect(temp, &QAction::triggered, this, &TabGame::actPhaseAction);
        phasesMenu->addAction(temp);
        phaseActions.append(temp);
    }

    phasesMenu->addSeparator();
    phasesMenu->addAction(aNextPhase);
    aNextPhase->setObjectName("aNextPhase");
    phasesMenu->addAction(aNextPhaseAction);
    aNextPhaseAction->setObjectName("aNextPhaseAction");

    gameMenu = new QMenu(this);
    gameMenu->setObjectName("gameMenu");
    playersSeparator = gameMenu->addSeparator();
    gameMenu->addMenu(phasesMenu);
    gameMenu->addAction(aNextTurn);
    aNextTurn->setObjectName("aNextTurn");
    gameMenu->addAction(aReverseTurn);
    gameMenu->addAction(aTurnOrder);
    gameMenu->addSeparator();
    gameMenu->addAction(aRemoveLocalArrows);
    gameMenu->addAction(aRotateViewCW);
    gameMenu->addAction(aRotateViewCCW);
    gameMenu->addSeparator();
    gameMenu->addAction(aGameInfo);
    gameMenu->addAction(aCopyGameLink);
    gameMenu->addAction(aInviteToGame);
    gameMenu->addAction(aConcede);
    gameMenu->addAction(aFocusChat);
    gameMenu->addAction(aLeaveGame);

    gameMenu->addSeparator();

    aCardMenu = gameMenu->addMenu(new QMenu(this));

    // Sync the new action with the same state the dock button already shows.
    updateInviteButtonState();

    RuledGameMenu::configure(*this);
    addTabMenu(gameMenu);
}

void TabGame::createReplayMenuItems()
{
    aNextPhase = nullptr;
    aNextPhaseAction = nullptr;
    aNextTurn = nullptr;
    aReverseTurn = nullptr;
    aTurnOrder = nullptr;
    aRemoveLocalArrows = nullptr;
    aRotateViewCW = nullptr;
    aRotateViewCCW = nullptr;
    aResetLayout = nullptr;
    aGameInfo = nullptr;
    aCopyGameLink = nullptr;
    aInviteToGame = nullptr;
    aConcede = nullptr;
    aFocusChat = nullptr;
    aToggleStackWindow = nullptr;
    if (RuledActions::isRuledGame(game)) {
        aToggleStackWindow = new QAction(this);
        aToggleStackWindow->setCheckable(true);
        connect(aToggleStackWindow, &QAction::triggered, this, &TabGame::actToggleStackWindow);
    }
    aLeaveGame = new QAction(this);
    connect(aLeaveGame, &QAction::triggered, this, &TabGame::closeRequest);

    phasesMenu = nullptr;
    gameMenu = new QMenu(this);
    gameMenu->addAction(aLeaveGame);

    aCardMenu = nullptr;

    addTabMenu(gameMenu);
}

void TabGame::createViewMenuItems()
{
    viewMenu = new QMenu(this);

    registerDockWidget(viewMenu, cardInfoDock, {250, 360});
    if (promptDock) {
        registerDockWidget(viewMenu, promptDock, {250, 180});
    }
    registerDockWidget(viewMenu, messageLayoutDock, {250, 200});
    registerDockWidget(viewMenu, playerListDock, {250, 50});
    RuledAutomationUi::registerDock(*this);

    if (historyDock) {
        registerDockWidget(viewMenu, historyDock, {280, 400});
    }

    if (replayDock) {
        registerDockWidget(viewMenu, replayDock, {900, 100});
    }

    viewMenu->addSeparator();
    if (aToggleStackWindow && RuledActions::isRuledGame(game)) {
        viewMenu->addAction(aToggleStackWindow);
    }
    viewMenu->addSeparator();

    aResetLayout = viewMenu->addAction(QString());
    connect(aResetLayout, &QAction::triggered, this, &TabGame::actResetLayout);
    viewMenu->addAction(aResetLayout);

    addTabMenu(viewMenu);
}

void TabGame::registerDockWidget(QMenu *_viewMenu, QDockWidget *widget, const QSize &defaultSize)
{
    QMenu *menu = _viewMenu->addMenu(QString());

    QAction *aVisible = menu->addAction(QString());
    aVisible->setCheckable(true);

    QAction *aFloating = menu->addAction(QString());
    aFloating->setCheckable(true);
    aFloating->setEnabled(false);

    // user interaction
    connect(aVisible, &QAction::triggered, widget, [widget](bool checked) { widget->setVisible(checked); });
    connect(aFloating, &QAction::triggered, this, [widget](bool checked) { widget->setFloating(checked); });

    // sync aFloating's enabled state with aVisible's checked state
    connect(aVisible, &QAction::toggled, aFloating, [aFloating](bool checked) { aFloating->setEnabled(checked); });

    // sync aFloating with dockWidget's floating state
    connect(widget, &QDockWidget::topLevelChanged, aFloating,
            [aFloating](bool topLevel) { aFloating->setChecked(topLevel); });

    // sync aVisible with dockWidget's visible state
    auto filter = new VisibilityChangeListener(widget);
    connect(filter, &VisibilityChangeListener::visibilityChanged, aVisible,
            [aVisible](bool visible) { aVisible->setChecked(visible); });

    dockToActions.insert(widget, {menu, aVisible, aFloating, defaultSize});
}

void TabGame::loadLayout()
{
    if (RuledDiagnosticViewer::isPlayback(game)) {
        return;
    }
    LayoutsSettings &layouts = SettingsCache::instance().layouts();
    if (replayDock) {
        restoreGeometry(layouts.getReplayPlayAreaGeometry());
        restoreState(layouts.getReplayPlayAreaLayoutState());
    } else {
        const QByteArray savedState = layouts.getGamePlayAreaLayoutState();
        restoreGeometry(layouts.getGamePlayAreaGeometry());
        restoreState(savedState);
        // Fork: a layout saved before the Prompt dock existed does not mention it, and Qt only
        // re-adds an unmentioned dock when the path it held before the restore still exists in the
        // restored layout. Place the new dock itself in that case — never re-dock or split another
        // dock, which would pull it out of the area the saved layout gave it. Every dock the state
        // does mention, including a hidden or floating Prompt dock, keeps its restored state.
        if (promptDock && !savedState.contains(serializedDockName(promptDock->objectName()))) {
            promptDock->setFloating(false);
            addDockWidget(Qt::RightDockWidgetArea, promptDock);
            promptDock->show();
        }
    }
}

void TabGame::actResetLayout()
{
    cardInfoDock->setVisible(true);
    playerListDock->setVisible(true);
    messageLayoutDock->setVisible(true);

    cardInfoDock->setFloating(false);
    playerListDock->setFloating(false);
    messageLayoutDock->setFloating(false);

    addDockWidget(Qt::RightDockWidgetArea, cardInfoDock);
    addDockWidget(Qt::RightDockWidgetArea, playerListDock);
    addDockWidget(Qt::RightDockWidgetArea, messageLayoutDock);
    if (promptDock) {
        promptDock->setVisible(true);
        promptDock->setFloating(false);
        addDockWidget(Qt::RightDockWidgetArea, promptDock);
        splitDockWidget(promptDock, messageLayoutDock, Qt::Vertical);
    }

    if (historyDock) {
        historyDock->setVisible(true);
        historyDock->setFloating(false);
        addDockWidget(Qt::LeftDockWidgetArea, historyDock);
    }

    if (replayDock) {
        replayDock->setVisible(true);
        replayDock->setFloating(false);
        addDockWidget(Qt::BottomDockWidgetArea, replayDock);

        cardInfoDock->resize(250, 360);
        messageLayoutDock->resize(250, 200);
        playerListDock->resize(250, 50);
        if (historyDock) {
            historyDock->resize(280, 400);
        }
        replayDock->resize(900, 100);
    } else {
        cardInfoDock->resize(250, 360);
        messageLayoutDock->resize(250, 250);
        playerListDock->resize(250, 50);
    }
    if (promptDock) {
        promptDock->resize(250, 180);
    }
    RuledAutomationUi::resetLayout(*this);
}

void TabGame::createPlayAreaWidget(bool bReplay)
{
    phasesToolbar = new PhasesToolbar;
    if (!bReplay && RuledActions::isRuledGame(game)) {
        RuledResumeClient::restoreToolbar(phasesToolbar, game->getPlayerManager()->getLocalPlayerId());
    }
    if (!bReplay) {
        connect(phasesToolbar, &PhasesToolbar::setActivePhaseRequested, game->getGameEventHandler(),
                &GameEventHandler::handleActivePhaseChanged);
        connect(phasesToolbar, &PhasesToolbar::nextTurnRequested, game->getGameEventHandler(),
                &GameEventHandler::handleNextTurn);
        connect(phasesToolbar, &PhasesToolbar::untapAllRequested, game->getGameEventHandler(),
                &GameEventHandler::handleUntapAll);
        connect(phasesToolbar, &PhasesToolbar::drawCardRequested, game->getGameEventHandler(),
                &GameEventHandler::handleDrawCard);
        connect(phasesToolbar, &PhasesToolbar::phaseStopsChanged, this, &TabGame::publishRuledAutoPassPolicy);
        QTimer::singleShot(0, this, &TabGame::publishRuledAutoPassPolicy);
    }
    scene = new GameScene(phasesToolbar, this);
    connect(game->getPlayerManager(), &PlayerManager::playerConceded, scene, &GameScene::rearrange);
    connect(game->getPlayerManager(), &PlayerManager::playerCountChanged, scene, &GameScene::rearrange);
    connect(game->getGameState(), &GameState::seatOrderChanged, scene, &GameScene::rearrange);
    connect(scene, &GameScene::arrowDeletionRequested, game->getGameEventHandler(),
            &GameEventHandler::handleArrowDeletion);
    connect(game->getGameEventHandler(), &GameEventHandler::arrowDeleted, scene, &GameScene::deleteArrow);
    gameView = new GameView(scene);

    auto gamePlayAreaVBox = QtUtils::makeLayout<QVBoxLayout>();
    gamePlayAreaVBox->addWidget(gameView);

    gamePlayAreaWidget = new QWidget;
    gamePlayAreaWidget->setObjectName("gamePlayAreaWidget");
    gamePlayAreaWidget->setLayout(gamePlayAreaVBox);
}

void TabGame::publishRuledAutoPassPolicy()
{
    if (!phasesToolbar || !RuledActions::isRuledGame(game)) {
        return;
    }
    ruled::v1::RuledCommand command;
    command.mutable_set_auto_pass_policy()->CopyFrom(
        RuledAutoPassPolicy::fromToolbarStops(phasesToolbar->stopsOnMyTurn(), phasesToolbar->stopsOnOpponentTurn()));
    RuledActions::sendRuledCommand(game, command);
}

void TabGame::createReplayDock(GameReplay *replay)
{
    replayWidget = new ReplayWidget(this, replay);

    replayDock = new QDockWidget(this);
    replayDock->setObjectName("replayDock");
    replayDock->setFeatures(QDockWidget::DockWidgetClosable | QDockWidget::DockWidgetFloatable |
                            QDockWidget::DockWidgetMovable);
    replayDock->setWidget(replayWidget);
    replayDock->setFloating(false);

    connect(replayWidget, &ReplayWidget::rewound, this, &TabGame::resetForRewind);
    connect(replayWidget, &ReplayWidget::eventReplayed, game->getGameEventHandler(),
            [this](const auto &event, auto options) {
                game->getGameEventHandler()->processGameEventContainer(event, nullptr, options);
            });

    auto *historySidebar = new ReplayEventSidebar(nullptr, replay, replayWidget->getReplayTimeline());
    historyDock = new QDockWidget(this);
    historyDock->setObjectName("historyDock");
    historyDock->setFeatures(QDockWidget::DockWidgetClosable | QDockWidget::DockWidgetFloatable |
                             QDockWidget::DockWidgetMovable);
    historyDock->setWidget(historySidebar);
    historyDock->setFloating(false);

    connect(historySidebar, &ReplayEventSidebar::eventSelected, replayWidget, &ReplayWidget::seekToEvent);
    // The sidebar highlights events rather than times, so ask the manager which event the game state has reached.
    connect(replayWidget, &ReplayWidget::timeChanged, historySidebar,
            [this, historySidebar] { historySidebar->setCurrentEvent(replayWidget->getLastProcessedEventIndex()); });

    // No event has been replayed yet when the sidebar is connected, so apply the initial state explicitly.
    historySidebar->setCurrentEvent(replayWidget->getLastProcessedEventIndex());
}

void TabGame::createDeckViewContainerWidget(bool bReplay)
{
    Q_UNUSED(bReplay);

    deckViewContainerWidget = new QWidget();
    deckViewContainerWidget->setObjectName("deckViewContainerWidget");
    deckViewContainerLayout = QtUtils::makeLayout<QVBoxLayout>();
    deckViewContainerWidget->setLayout(deckViewContainerLayout);
}

void TabGame::viewCardInfo(const CardRef &cardRef) const
{
    cardInfoFrameWidget->setCard(cardRef);
}

void TabGame::createCardInfoDock(bool bReplay)
{
    Q_UNUSED(bReplay);

    cardInfoFrameWidget = new CardInfoFrameWidget();
    auto cardHInfoLayout = new QHBoxLayout;
    auto cardVInfoLayout = QtUtils::makeLayout<QVBoxLayout>();
    cardVInfoLayout->addWidget(cardInfoFrameWidget);
    cardVInfoLayout->addLayout(cardHInfoLayout);

    auto cardBoxLayoutWidget = new QWidget;
    cardBoxLayoutWidget->setLayout(cardVInfoLayout);

    cardInfoDock = new QDockWidget(this);
    cardInfoDock->setObjectName("cardInfoDock");
    cardInfoDock->setFeatures(QDockWidget::DockWidgetClosable | QDockWidget::DockWidgetFloatable |
                              QDockWidget::DockWidgetMovable);
    cardInfoDock->setWidget(cardBoxLayoutWidget);
    cardInfoDock->setFloating(false);
}

void TabGame::createPlayerListDock(bool bReplay)
{
    if (bReplay) {
        playerListWidget = new PlayerListWidget(nullptr, nullptr, game);
    } else {
        playerListWidget = new PlayerListWidget(tabSupervisor, game->getGameState()->getClients().first(), game);
        connect(playerListWidget, SIGNAL(openMessageDialog(QString, bool)), this,
                SIGNAL(openMessageDialog(QString, bool)));
    }
    playerListWidget->setFocusPolicy(Qt::NoFocus);

    auto *playerListBox = new QWidget(this);
    auto *vbox = QtUtils::makeLayout<QVBoxLayout>(playerListBox, 0);

    vbox->addWidget(playerListWidget);

    if (!bReplay) {
        inviteButton = new QPushButton(tr("Invite"), playerListBox);
        inviteButton->setVisible(false);
        connect(inviteButton, &QPushButton::clicked, this, &TabGame::actInviteToGame);
        vbox->addWidget(inviteButton);

        connect(game->getGameMetaInfo(), &GameMetaInfo::startedChanged, this, &TabGame::updateInviteButtonState);
        connect(game->getPlayerManager(), &PlayerManager::playerCountChanged, this, &TabGame::updateInviteButtonState);
        updateInviteButtonState();
    }

    playerListDock = new QDockWidget(this);
    playerListDock->setObjectName("playerListDock");
    playerListDock->setFeatures(QDockWidget::DockWidgetClosable | QDockWidget::DockWidgetFloatable |
                                QDockWidget::DockWidgetMovable);
    playerListDock->setWidget(playerListBox);
    playerListDock->setFloating(false);
}

void TabGame::createMessageDock(bool bReplay)
{
    auto messageLogLayout = QtUtils::makeLayout<QVBoxLayout>();

    // clock
    if (!bReplay) {
        timeElapsedLabel = new QLabel;
        timeElapsedLabel->setAlignment(Qt::AlignCenter);
        connect(game->getGameState(), &GameState::updateTimeElapsedLabel, this, &TabGame::updateTimeElapsedLabel);

        messageLogLayout->addWidget(timeElapsedLabel);
    }

    if (!bReplay && RuledActions::isRuledGame(game)) {
        gamePromptWidget = new GamePromptWidget(this);
        gamePromptWidget->setPassPriorityEnabled(true);
        gamePromptWidget->setActivePhase(game->getGameState()->getCurrentPhase());
        {
            const int localId = game->getPlayerManager()->getLocalPlayerId();
            const int priorityId = game->getGameState()->getPriorityPlayer();
            const int activeId = game->getGameState()->getActivePlayer();
            gamePromptWidget->setLocalPlayerHasPriority(priorityId == localId);
            gamePromptWidget->setLocalPlayerIsActive(activeId == localId);
            if (PlayerLogic *ap = game->getPlayerManager()->getPlayer(activeId)) {
                gamePromptWidget->setActivePlayerName(ap->getPlayerInfo()->getName());
            }
            if (PlayerLogic *pp = game->getPlayerManager()->getPlayer(priorityId)) {
                gamePromptWidget->setPriorityPlayerName(pp->getPlayerInfo()->getName());
            }
        }
        connect(gamePromptWidget, &GamePromptWidget::passPriorityRequested, game->getGameEventHandler(),
                &GameEventHandler::handleNextTurn);

        // Fork: the prompt gets its own dock so it can be floated or closed independently of the
        // message log. Placement happens with the other docks in the constructor.
        promptDock = new QDockWidget(this);
        promptDock->setObjectName("promptDock");
        promptDock->setFeatures(QDockWidget::DockWidgetClosable | QDockWidget::DockWidgetFloatable |
                                QDockWidget::DockWidgetMovable);
        promptDock->setWidget(gamePromptWidget);
        promptDock->setFloating(false);

        ruledLibraryTopWidget = new QWidget(this);
        auto *libraryTopLayout = new QHBoxLayout(ruledLibraryTopWidget);
        libraryTopLayout->setContentsMargins(6, 2, 6, 2);
        ruledLibraryTopLabel = new QLabel(ruledLibraryTopWidget);
        ruledLibraryTopInspect = new QToolButton(ruledLibraryTopWidget);
        ruledLibraryTopInspect->setText(tr("Inspect"));
        ruledLibraryTopInspect->setObjectName(QStringLiteral("ruledLibraryTopInspect"));
        ruledLibraryTopActions = new QToolButton(ruledLibraryTopWidget);
        ruledLibraryTopActions->setPopupMode(QToolButton::InstantPopup);
        ruledLibraryTopActions->setText(tr("Choose action"));
        libraryTopLayout->addWidget(ruledLibraryTopLabel, 1);
        libraryTopLayout->addWidget(ruledLibraryTopInspect);
        libraryTopLayout->addWidget(ruledLibraryTopActions);
        messageLogLayout->addWidget(ruledLibraryTopWidget);
        ruledLibraryTopWidget->hide();
        connect(ruledLibraryTopInspect, &QToolButton::clicked, this, [this]() {
            auto *state = game && game->getGameEventHandler() ? game->getGameEventHandler()->ruled() : nullptr;
            if (!state || !state->privateLibraryTop || !cardInfoFrameWidget || !cardInfoDock) {
                return;
            }
            cardInfoFrameWidget->setCard(state->privateLibraryTop->cardName);
            cardInfoDock->show();
            cardInfoDock->raise();
        });
    } else {
        gamePromptWidget = nullptr;
        ruledLibraryTopWidget = nullptr;
        ruledLibraryTopLabel = nullptr;
        ruledLibraryTopInspect = nullptr;
        ruledLibraryTopActions = nullptr;
    }

    // Fork: dev-loop console, under the library-top bar in the Messages dock. Hidden unless
    // explicitly asked for; the enforcing gate is engine-side, this only keeps it out of a normal
    // session.
    if (!bReplay && RuledActions::isRuledGame(game) && RuledDevConsoleWidget::isEnabled()) {
        devConsoleWidget = new RuledDevConsoleWidget(this);
        connectRuledDevConsole(devConsoleWidget, game);
        messageLogLayout->addWidget(devConsoleWidget);
    } else {
        devConsoleWidget = nullptr;
    }

    // message log
    messageLog = new MessageLogWidget(tabSupervisor, game);
    connect(messageLog, &MessageLogWidget::cardNameHovered, cardInfoFrameWidget,
            qOverload<const QString &>(&CardInfoFrameWidget::setCard));
    connect(messageLog, &MessageLogWidget::showCardInfoPopup, this, &TabGame::showCardInfoPopup);
    connect(messageLog, &MessageLogWidget::deleteCardInfoPopup, this, &TabGame::deleteCardInfoPopup);
    connect(messageLog, &MessageLogWidget::cockatriceLinkActivated, this, &TabGame::cockatriceLinkActivated);

    if (!bReplay) {
        connect(messageLog, &MessageLogWidget::openMessageDialog, this, &TabGame::openMessageDialog);
        connect(messageLog, &MessageLogWidget::addMentionTag, this, &TabGame::addMentionTag);
        connect(&SettingsCache::instance().chat(), &ChatSettings::chatMentionCompleterChanged, this,
                &TabGame::actCompleterChanged);
    }

    messageLogLayout->addWidget(messageLog);

    // chat entry
    if (!bReplay) {
        sayLabel = new QLabel;
        sayEdit = new LineEditCompleter;
        sayEdit->setMaxLength(MAX_TEXT_LENGTH);
        sayLabel->setBuddy(sayEdit);
        connect(this, &TabGame::chatMessageSent, game->getGameEventHandler(), &GameEventHandler::handleChatMessageSent);
        mentionModel = new QStringListModel(autocompleteUserList, sayEdit);
        mentionCompleter = createMentionCompleter(mentionModel, sayEdit);
        sayEdit->addCompleter(mentionCompleter, CompleterTrigger::Mention);

        auto *cardDatabaseModel = new CardDatabaseModel(CardDatabaseManager::getInstance(), false, sayEdit);
        auto *displayModel = new CardDatabaseDisplayModel(sayEdit);
        displayModel->setSourceModel(cardDatabaseModel);
        const CardCompleterSetup cardSetup = createCardCompleter(displayModel, sayEdit);
        sayEdit->addCompleter(cardSetup.completer, CompleterTrigger::Card);

        connect(sayEdit, &LineEditCompleter::cardPartialChanged, this, [this, cardSetup](const QString &text) {
            cardSetup.searchModel->updateSearchResults(text);
            cardSetup.proxyModel->setFilterRegularExpression(
                QRegularExpression(QRegularExpression::escape(text), QRegularExpression::CaseInsensitiveOption));
            if (sayEdit->hasFocus()) {
                cardSetup.completer->complete();
            }
        });

        actCompleterChanged();

        if (game->getPlayerManager()->isSpectator()) {
            /* Spectators can only talk if:
             * (a) the game creator allows it
             * (b) the spectator is a moderator/administrator
             * (c) the spectator is a judge
             */
            bool isModOrJudge = !tabSupervisor->getAdminLocked() || game->getPlayerManager()->isJudge();
            if (!isModOrJudge && !game->getGameMetaInfo()->spectatorsCanChat()) {
                sayLabel->hide();
                sayEdit->hide();
            }
        }

        connect(tabSupervisor, &TabSupervisor::adminLockChanged, this, &TabGame::adminLockChanged);
        connect(sayEdit, &LineEditCompleter::returnPressed, this, &TabGame::actSay);

        auto sayHLayout = new QHBoxLayout;
        sayHLayout->addWidget(sayLabel);
        sayHLayout->addWidget(sayEdit);

        messageLogLayout->addLayout(sayHLayout);
    }

    // dock
    auto messageLogLayoutWidget = new QWidget;
    messageLogLayoutWidget->setLayout(messageLogLayout);

    messageLayoutDock = new QDockWidget(this);
    messageLayoutDock->setObjectName("messageLayoutDock");
    messageLayoutDock->setFeatures(QDockWidget::DockWidgetClosable | QDockWidget::DockWidgetFloatable |
                                   QDockWidget::DockWidgetMovable);
    messageLayoutDock->setWidget(messageLogLayoutWidget);
    messageLayoutDock->setFloating(false);
}

void TabGame::hideEvent(QHideEvent *event)
{
    if (RuledDiagnosticViewer::isPlayback(game)) {
        Tab::hideEvent(event);
        return;
    }
    LayoutsSettings &layouts = SettingsCache::instance().layouts();
    if (replayDock) {
        layouts.setReplayPlayAreaState(saveState());
        layouts.setReplayPlayAreaGeometry(saveGeometry());
    } else {
        layouts.setGamePlayAreaState(saveState());
        layouts.setGamePlayAreaGeometry(saveGeometry());
    }

    Tab::hideEvent(event);
}

void TabGame::onRuledLibrarySearchPickStarted(QStringList candidateNames, QVector<int> serverCardIds)
{
    if (!game || !scene) {
        return;
    }
    const int localId = game->getPlayerManager()->getLocalPlayerId();
    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
    if (!localPlayer) {
        return;
    }
    CardZoneLogic *deckZone = localPlayer->getZones().value(ZoneNames::DECK);
    if (!deckZone) {
        return;
    }
    // Close any stale library search view from a prior step.
    if (librarySearchView) {
        librarySearchView->close();
    }
    // Build synthetic cards from the engine's candidate list so the view shows named cards.
    // These are stored alongside the view; cleared when the view closes.
    qDeleteAll(librarySearchCards);
    librarySearchCards.clear();
    QList<const ServerInfo_Card *> cardList;
    for (int i = 0; i < candidateNames.size(); ++i) {
        auto *sic = new ServerInfo_Card;
        sic->set_name(candidateNames.at(i).toStdString());
        sic->set_id(i < serverCardIds.size() ? serverCardIds.at(i) : -1);
        sic->set_face_down(false);
        const auto *ruledState = game->getGameEventHandler()->ruled();
        if (ruledState && i < ruledState->resolutionHandPickCandidateAnnotations().size()) {
            sic->set_annotation(ruledState->resolutionHandPickCandidateAnnotations().at(i).toStdString());
        }
        if (ruledState && i < ruledState->resolutionHandPickCandidateTokenIdentities().size()) {
            RuledTokenDisplay::applyProposal(*sic, ruledState->resolutionHandPickCandidateTokenIdentities().at(i),
                                             CardDatabaseManager::query());
        }
        librarySearchCards.append(sic);
        cardList.append(sic);
    }
    // Open revealed, not closeable (resolution is mandatory per CR 608).
    const bool showControls = game->getGameEventHandler()->ruled()->resolutionHandPickShowViewControls();
    librarySearchView =
        new ZoneViewWidget(localPlayer, deckZone, -1, true, false, cardList, false, showControls, false, false);
    if (!game->getGameEventHandler()->ruled()->resolutionHandPickCandidateTokenIdentities().isEmpty()) {
        // Same-named proposed tokens differ only by the label painted on each card.
        librarySearchView->getZone()->setWholeCardLayout(true);
    }
    markRuledChoiceLocalIds(*librarySearchView->getZone()->getLogic());
    // The deck zone is only a scaffold for the widget; title the window for what it actually shows.
    librarySearchView->setWindowTitle(game->getGameEventHandler()->ruled()->resolutionHandPickViewTitle());
    scene->addItem(librarySearchView);
    const QPointF preferredPosition(340.0, 80.0);
    librarySearchView->setPos(preferredPosition);
    const QRectF viewportSceneRect =
        gameView ? gameView->mapToScene(gameView->viewport()->rect()).boundingRect() : QRectF();
    const QRectF visibleStackSceneRect =
        stackView && stackView->isVisible() ? stackView->sceneBoundingRect() : QRectF();
    librarySearchView->setPos(ruledLibrarySearchPickerPosition(
        visibleStackSceneRect, librarySearchView->sceneBoundingRect().size(), preferredPosition, viewportSceneRect));
    connect(librarySearchView, &ZoneViewWidget::closePressed, this, [this](ZoneViewWidget *) {
        librarySearchView = nullptr;
        qDeleteAll(librarySearchCards);
        librarySearchCards.clear();
    });
}

void TabGame::onRuledTriggerOrderUiChanged(bool active, QVector<RuledTriggerOrderCandidate> candidates)
{
    const bool keepOpen = active && !candidates.isEmpty() && game && scene;
    // Closing is the only case that destroys the widget. While the block is still being ordered the
    // popup is refilled in place, so it keeps whatever position and size the player gave it instead
    // of snapping back to the default corner between every pick.
    if (!keepOpen) {
        if (triggerOrderView) {
            triggerOrderView->close();
            triggerOrderView = nullptr;
        }
        qDeleteAll(triggerOrderCards);
        triggerOrderCards.clear();
        refreshRuledPromptState();
        return;
    }
    const int localId = game->getPlayerManager()->getLocalPlayerId();
    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
    if (!localPlayer) {
        refreshRuledPromptState();
        return;
    }
    // The deck zone is a scaffold only — the cards shown come from cardList below.
    CardZoneLogic *deckZone = localPlayer->getZones().value(ZoneNames::DECK);
    if (!deckZone) {
        refreshRuledPromptState();
        return;
    }
    // One synthetic card per waiting trigger: the source's Oracle name gives the image, and the
    // ability text rides in `annotation`, which CardItem already paints over the card. Ids are the
    // candidate's index, matching the map the dispatcher built.
    // The previous set's ServerInfo_Cards are only safe to drop once the zone has stopped
    // referencing them, so they are replaced together with the zone's contents below.
    QList<ServerInfo_Card *> previousCards = triggerOrderCards;
    triggerOrderCards.clear();

    // One synthetic card per waiting trigger: the source's Oracle name gives the image, and the
    // ability text rides in `annotation`, which CardItem paints over the card. Ids are the
    // candidate's index, matching the map the dispatcher built.
    QList<const ServerInfo_Card *> cardList;
    for (int i = 0; i < candidates.size(); ++i) {
        auto *sic = new ServerInfo_Card;
        sic->set_name(candidates.at(i).cardName.toStdString());
        sic->set_id(i);
        sic->set_face_down(false);
        sic->set_annotation(candidates.at(i).abilityText.toStdString());
        triggerOrderCards.append(sic);
        cardList.append(sic);
    }

    if (triggerOrderView) {
        // Refill the existing popup: same widget, same geometry, new cards.
        triggerOrderView->getZone()->getLogic()->clearContents();
        triggerOrderView->getZone()->initializeCards(cardList);
    } else {
        // Not closeable: the engine is hard-blocked on this pick (CR 603.3b), so a dismissable
        // popup would strand the game with no way back to it.
        triggerOrderView =
            new ZoneViewWidget(localPlayer, deckZone, -1, true, false, cardList, false, false, true, false);
        markRuledChoiceLocalIds(*triggerOrderView->getZone()->getLogic());
        scene->addItem(triggerOrderView);
        // Deliberately offset from the stack window's default corner (stackWindowPos): the two are
        // open at the same time during ordering, and stacking them exactly would hide the stack the
        // player is trying to read while deciding.
        triggerOrderView->setPos(stackWindowPos + QPointF(60, 220));
        connect(triggerOrderView, &ZoneViewWidget::closePressed, this, [this](ZoneViewWidget *) {
            triggerOrderView = nullptr;
            qDeleteAll(triggerOrderCards);
            triggerOrderCards.clear();
        });
    }
    triggerOrderView->setWindowTitle(tr("Put a trigger on the stack (%1 left)").arg(candidates.size()));
    qDeleteAll(previousCards);
    refreshRuledPromptState();
}

void TabGame::onRuledRevealedPickChanged(bool started,
                                         QStringList cardNames,
                                         QVector<int> serverCardIds,
                                         int /*min*/,
                                         int /*max*/)
{
    // Clean up any prior revealed pick view and synthetic card objects.
    if (revealedPickView) {
        revealedPickView->close();
        revealedPickView = nullptr;
    }
    qDeleteAll(revealedPickCards);
    revealedPickCards.clear();

    if (!started || cardNames.isEmpty() || !game || !scene) {
        return;
    }
    const int localId = game->getPlayerManager()->getLocalPlayerId();
    PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
    if (!localPlayer) {
        return;
    }
    // Use the local player's deck zone as the "origin" zone for the view widget.
    // The actual cards shown are overridden by the cardList parameter below.
    CardZoneLogic *deckZone = localPlayer->getZones().value(ZoneNames::DECK);
    if (!deckZone) {
        return;
    }
    // Build synthetic ServerInfo_Card objects from the candidate names + server card IDs.
    QList<const ServerInfo_Card *> cardList;
    for (int i = 0; i < cardNames.size(); ++i) {
        auto *sic = new ServerInfo_Card;
        sic->set_name(cardNames.at(i).toStdString());
        sic->set_id(i < serverCardIds.size() ? serverCardIds.at(i) : -1);
        sic->set_face_down(false);
        revealedPickCards.append(sic);
        cardList.append(sic);
    }
    // Create a revealed zone view (stack-window style: fan layout, no sort controls).
    // revealZone = true shows cards face-up; _showControls = false omits search/sort.
    // Not closeable: resolution is mandatory per CR 608.
    revealedPickView = new ZoneViewWidget(localPlayer, deckZone, -1, true, false, cardList, false, false, true, false);
    markRuledChoiceLocalIds(*revealedPickView->getZone()->getLogic());
    // The deck zone is only a scaffold for the widget: without this the window would announce
    // itself as somebody's library while showing a hand (Thoughtseize) or a revealed set (Gifts).
    revealedPickView->setWindowTitle(game->getGameEventHandler()->ruled()->resolutionHandPickViewTitle());
    scene->addItem(revealedPickView);
    revealedPickView->setPos(340, 80);
    connect(revealedPickView, &ZoneViewWidget::closePressed, this, [this](ZoneViewWidget *) {
        revealedPickView = nullptr;
        qDeleteAll(revealedPickCards);
        revealedPickCards.clear();
    });
}

void TabGame::onRuledExilePlayPermissionGroupsChanged()
{
    if (!game || !scene || !RuledActions::isRuledGame(game)) {
        return;
    }
    RuledClientState *state = game->getGameEventHandler()->ruled();
    if (!state) {
        return;
    }

    const QSet<quint64> activeGroups(state->exilePlayPermissionGroups.keyBegin(),
                                     state->exilePlayPermissionGroups.keyEnd());
    const auto openGroupIds = exilePlayPermissionViews.keys();
    for (const quint64 groupId : openGroupIds) {
        if (!activeGroups.contains(groupId)) {
            if (exilePlayPermissionViews.value(groupId)) {
                exilePlayPermissionViews.value(groupId)->close();
            }
            exilePlayPermissionViews.remove(groupId);
            qDeleteAll(exilePlayPermissionCards.take(groupId));
        }
    }
    for (auto it = dismissedExilePlayPermissionGroups.begin(); it != dismissedExilePlayPermissionGroups.end();) {
        if (!activeGroups.contains(*it)) {
            it = dismissedExilePlayPermissionGroups.erase(it);
        } else {
            ++it;
        }
    }

    for (const auto &group : state->exilePlayPermissionGroups) {
        if (dismissedExilePlayPermissionGroups.contains(group.groupId)) {
            continue;
        }
        QList<const ServerInfo_Card *> cardList;
        QList<ServerInfo_Card *> newCards;
        PlayerLogic *scaffoldPlayer = nullptr;
        CardZoneLogic *exileZone = nullptr;
        for (const quint32 objectId : group.objectIds) {
            const int ownerId = state->exileOidToPlayerId.value(objectId, -1);
            const int serverCardId = state->exileOidToServerCardId.value(objectId, -1);
            PlayerLogic *owner = game->getPlayerManager()->getPlayers().value(ownerId, nullptr);
            CardItem *physical = ownerId >= 0 && serverCardId >= 0
                                     ? RuledActions::card(game, ownerId, QString::fromLatin1(ZoneNames::EXILE), serverCardId)
                                     : nullptr;
            if (!owner || !physical) {
                continue;
            }
            if (!scaffoldPlayer) {
                scaffoldPlayer = owner;
                exileZone = owner->getZones().value(ZoneNames::EXILE);
            }
            auto *card = new ServerInfo_Card;
            card->set_name(physical->getName().toStdString());
            card->set_id(serverCardId);
            card->set_face_down(false);
            newCards.append(card);
            cardList.append(card);
        }
        if (!scaffoldPlayer || !exileZone || cardList.isEmpty()) {
            qDeleteAll(newCards);
            continue;
        }

        QList<ServerInfo_Card *> previousCards = exilePlayPermissionCards.take(group.groupId);
        exilePlayPermissionCards.insert(group.groupId, newCards);
        QPointer<ZoneViewWidget> view = exilePlayPermissionViews.value(group.groupId);
        if (view) {
            view->getZone()->getLogic()->clearContents();
            view->getZone()->initializeCards(cardList);
        } else {
            // Writable reveal keeps ruled clicks on the engine-authored cast path; the engine's
            // permission group, not generic Exile updates, owns this view's membership.
            view = new ZoneViewWidget(scaffoldPlayer, exileZone, -1, true, true, cardList, false, false, false, true);
            view->getZone()->removeFromViews();
            exilePlayPermissionViews.insert(group.groupId, view);
            scene->addItem(view);
            view->setPos(scene->cascadedZoneViewPos(QPointF(680, 80), view));
            connect(view, &ZoneViewWidget::closePressed, this, [this, groupId = group.groupId](ZoneViewWidget *) {
                dismissedExilePlayPermissionGroups.insert(groupId);
                exilePlayPermissionViews.remove(groupId);
                qDeleteAll(exilePlayPermissionCards.take(groupId));
            });
        }
        const QString title = tr("May play from exile — %1").arg(group.sourceLabel);
        view->setWindowTitle(title);
        view->setContentMinimumWidth(QFontMetricsF(view->font()).horizontalAdvance(title) + 80);
        qDeleteAll(previousCards);
    }
}

void TabGame::refreshRuledLibraryTopUi()
{
    if (!ruledLibraryTopWidget || !ruledLibraryTopLabel || !ruledLibraryTopInspect || !ruledLibraryTopActions) {
        return;
    }
    auto *state = game && game->getGameEventHandler() ? game->getGameEventHandler()->ruled() : nullptr;
    if (!state || !state->privateLibraryTop) {
        ruledLibraryTopWidget->hide();
        if (QMenu *const oldMenu = ruledLibraryTopActions->menu()) {
            ruledLibraryTopActions->setMenu(nullptr);
            oldMenu->deleteLater();
        }
        return;
    }

    const RuledPrivateLibraryTop top = *state->privateLibraryTop;
    RuledInteractionUi::refreshLibraryTop(ruledLibraryTopWidget, *state);
    ruledLibraryTopLabel->setText(tr("Top of your library: %1").arg(top.cardName));
    ruledLibraryTopWidget->show();

    QMenu *const previousMenu = ruledLibraryTopActions->menu();
    auto *menu = new QMenu(ruledLibraryTopActions);
    if (previousMenu) {
        previousMenu->deleteLater();
    }
    bool hasAction = false;
    const auto castOffers = state->zoneActionFaceOptions(top.objectId, RuledCastSource::Library);
    const auto sourceHover = std::make_shared<AlternativeCostSourceHover>(game);
    QHash<QAction *, std::optional<RuledAlternativeCostSource>> alternativeCostSources;
    for (const RuledFaceOption &offer : castOffers) {
        QAction *const action = menu->addAction(RuledPendingCast::castMenuLabel(offer, castOffers));
        alternativeCostSources.insert(action, offer.alternativeCostSource);
        hasAction = true;
        connect(action, &QAction::triggered, this, [this, top, offer]() {
            if (!game || RuledActions::gameplayInputLocked(game)) {
                return;
            }
            const int localId = game->getPlayerManager()->getLocalPlayerId();
            PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(localId, nullptr);
            if (!localPlayer || !RuledActions::actions(localPlayer)) {
                return;
            }
            RuledActions::actions(localPlayer)->tryRuledLibraryTopCast(top, offer);
        });
    }
    for (const RuledFaceOption &offer : state->zoneLandFaceOptions(top.objectId, RuledCastSource::Library)) {
        QAction *const action = menu->addAction(tr("Play %1").arg(offer.faceName));
        hasAction = true;
        connect(action, &QAction::triggered, this, [this, top, offer]() {
            if (!game || RuledActions::gameplayInputLocked(game)) {
                return;
            }
            if (PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(
                    game->getPlayerManager()->getLocalPlayerId(), nullptr)) {
                if (RuledActions::actions(localPlayer)) {
                    RuledActions::actions(localPlayer)->tryRuledLibraryTopLand(top, offer);
                }
            }
        });
    }
    for (const RuledPermanentAction &offer : state->permanentActionsForOid(top.objectId)) {
        QAction *const action = menu->addAction(offer.label);
        hasAction = true;
        connect(action, &QAction::triggered, this, [this, top, offer]() {
            if (!game || RuledActions::gameplayInputLocked(game)) {
                return;
            }
            if (PlayerLogic *localPlayer = game->getPlayerManager()->getPlayers().value(
                    game->getPlayerManager()->getLocalPlayerId(), nullptr)) {
                if (RuledActions::actions(localPlayer)) {
                    RuledActions::actions(localPlayer)->tryRuledLibraryTopPlot(top, offer);
                }
            }
        });
    }
    connect(menu, &QMenu::hovered, menu, [sourceHover, alternativeCostSources](QAction *action) {
        sourceHover->show(alternativeCostSources.value(action));
    });
    connect(menu, &QMenu::aboutToHide, menu, [sourceHover]() { sourceHover->show(std::nullopt); });
    if (!hasAction) {
        QAction *const unavailable = menu->addAction(tr("No legal action is available"));
        unavailable->setEnabled(false);
    }
    ruledLibraryTopActions->setText(tr("Choose action"));
    ruledLibraryTopActions->setEnabled(hasAction);
    ruledLibraryTopActions->setMenu(menu);
}
