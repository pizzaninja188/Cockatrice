#include "game/game_config.h"
// Unit tests for RuledPlayerBinding, RuledBatchSynchronizer, and RuledBroadcastRouter.
//
// These tests feed synthetic ruled::v1::IpcResponse batches to the server and assert that
// the engine -> Cockatrice translation produces the expected state changes:
//   * battlefield engine_oid <-> Server_Card.id mapping is built from RuledPerPlayerView
//   * tap state propagates from `BattlefieldObject.tapped`; forced untaps only in untap-step batches
//   * PermanentMoved -> Server_Card moveCard from TABLE/HAND/STACK to destination zone
//   * LifeChanged    -> per-player life counter updated
//   * AttackersDeclared -> Server_Card::attacking flag flipped
//
// The collaborators' state and pipeline stages are private; the fixture reaches them through
// their `friend class RuledBatchTest` declarations. Friend privileges are not
// inherited by TEST_F's auto-generated subclasses, so the fixture exposes its
// privileged operations as protected helpers (callBatchApply / insertParticipant /
// peekBatchResult) which the test bodies invoke.

#include "game/ruled_batch_synchronizer.h"
#include "game/ruled_broadcast_router.h"
#include "game/ruled_game_driver.h"
#include "game/ruled_game_resume.h"
#include "game/ruled_game_session.h"
#include "game/ruled_server_diagnostics.h"
#include "game/ruled_utils.h"
#include "game/server_abstract_player.h"
#include "game/server_card.h"
#include "game/server_cardzone.h"
#include "game/server_counter.h"
#include "game/server_game.h"
#include "game/server_player.h"
#include "game/server_spectator.h"
#include "server_abstractuserinterface.h"
#include "server_response_containers.h"
#include "server_room.h"
#include "server_test_helpers.h"

#include <QJsonArray>
#include <QJsonDocument>
#include <QString>
#include <QTemporaryDir>
#include <algorithm>
#include <array>
#include <google/protobuf/dynamic_message.h>
#include <gtest/gtest.h>
#include <libcockatrice/protocol/pb/event_game_state_changed.pb.h>
#include <libcockatrice/protocol/pb/event_move_card.pb.h>
#include <libcockatrice/protocol/pb/event_reveal_cards.pb.h>
#include <libcockatrice/protocol/pb/event_ruled_payload.pb.h>
#include <libcockatrice/protocol/pb/game_event_container.pb.h>
#include <libcockatrice/protocol/pb/ruled_v1.pb.h>
#include <libcockatrice/protocol/pb/serverinfo_user.pb.h>
#include <libcockatrice/rng/rng_abstract.h>
#include <libcockatrice/utility/color.h>
#include <libcockatrice/utility/zone_names.h>
#include <memory>
#include <string_view>

RNG_Abstract *rng = nullptr; // required by other server code

namespace
{
class CapturingTestUserInterface final : public Server_AbstractUserInterface
{
public:
    explicit CapturingTestUserInterface(Server *server) : Server_AbstractUserInterface(server)
    {
    }

    int getLastCommandTime() const override
    {
        return 0;
    }

    bool addSaidMessageSize(int) override
    {
        return true;
    }

    void sendProtocolItem(const Response &) override
    {
    }

    void sendProtocolItem(const SessionEvent &) override
    {
    }

    void sendProtocolItem(const GameEventContainer &item) override
    {
        gameEvents.append(item);
    }

    void sendProtocolItem(const RoomEvent &) override
    {
    }

    QList<GameEventContainer> gameEvents;
};

// Reconnect batches can contain stack and snapshot events before their one active choice.
// A missing or duplicate choice is a test failure, never a default protobuf value.
const ruled::v1::ResolutionChoiceRequired *onlyResolutionChoice(const ruled::v1::RuledEventBatch &batch)
{
    const ruled::v1::ResolutionChoiceRequired *choice = nullptr;
    for (const auto &event : batch.events()) {
        if (!event.has_resolution_choice_required())
            continue;
        if (choice)
            return nullptr;
        choice = &event.resolution_choice_required();
    }
    return choice;
}
} // namespace

TEST(RuledServerDiagnostics, CorrelatesAuthenticatedActorAndRejectedEngineRequestWithoutLeakingSnapshot)
{
    QTemporaryDir root;
    RuledServerDiagnostics diagnostics(7, root.path());
    Command_RuledPayload client;
    client.set_diagnostic_request_id("click-1");
    ruled::v1::RuledCommand command;
    command.mutable_pass_priority();
    client.set_payload(command.SerializeAsString());
    diagnostics.clientRequest(29, client);
    ruled::v1::IpcEnvelope envelope;
    envelope.mutable_player_command()->set_player_id(29);
    envelope.mutable_player_command()->set_ruled_command(command.SerializeAsString());
    diagnostics.engineRequest(envelope);
    ruled::v1::IpcResponse response;
    response.set_ok(false);
    response.set_error("not your priority");
    response.set_diagnostic_command_index(17);
    response.set_diagnostic_state_json("{\"hidden\":\"secret library\"}");
    diagnostics.engineResponse(response);
    Event_RuledPayload outgoing;
    diagnostics.decorate(outgoing);
    ASSERT_TRUE(outgoing.has_diagnostic_context());
    EXPECT_EQ(outgoing.diagnostic_context().capture_id(), diagnostics.journal().id().toStdString());
    EXPECT_EQ(outgoing.diagnostic_context().client_request_id(), "click-1");
    EXPECT_EQ(outgoing.diagnostic_context().command_index(), 17U);
    EXPECT_EQ(outgoing.SerializeAsString().find("secret library"), std::string::npos);
    QFile file(diagnostics.journal().directory() + "/timeline.jsonl");
    ASSERT_TRUE(file.open(QIODevice::ReadOnly));
    const auto first = QJsonDocument::fromJson(file.readLine()).object();
    EXPECT_EQ(first.value("context").toObject().value("authenticated_player_id").toInt(), 29);
    const auto request = QJsonDocument::fromJson(file.readLine()).object();
    const auto result = QJsonDocument::fromJson(file.readLine()).object();
    EXPECT_EQ(request.value("kind").toString(), QStringLiteral("engine_request"));
    EXPECT_EQ(result.value("kind").toString(), QStringLiteral("engine_response"));
    EXPECT_EQ(request.value("correlation_id"), result.value("correlation_id"));
    EXPECT_FALSE(result.value("data").toObject().value("ok").toBool(true));
}

namespace
{

void collectBroadcastFields(const google::protobuf::Descriptor *message,
                            QSet<const google::protobuf::Descriptor *> &visited,
                            QList<const google::protobuf::FieldDescriptor *> &fields)
{
    if (!message || visited.contains(message)) {
        return;
    }
    visited.insert(message);
    for (int i = 0; i < message->field_count(); ++i) {
        const auto *field = message->field(i);
        fields.append(field);
        if (field->cpp_type() != google::protobuf::FieldDescriptor::CPPTYPE_MESSAGE) {
            continue;
        }
        const auto *nested = field->message_type();
        if (nested->options().map_entry()) {
            const auto *value = nested->FindFieldByName("value");
            if (value && value->cpp_type() == google::protobuf::FieldDescriptor::CPPTYPE_MESSAGE) {
                collectBroadcastFields(value->message_type(), visited, fields);
            }
        } else {
            collectBroadcastFields(nested, visited, fields);
        }
    }
}

void setFieldToNonDefault(google::protobuf::Message *message, const google::protobuf::FieldDescriptor *field)
{
    const auto *reflection = message->GetReflection();
    const bool repeated = field->is_repeated();
    switch (field->cpp_type()) {
        case google::protobuf::FieldDescriptor::CPPTYPE_INT32:
            repeated ? reflection->AddInt32(message, field, 1) : reflection->SetInt32(message, field, 1);
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_INT64:
            repeated ? reflection->AddInt64(message, field, 1) : reflection->SetInt64(message, field, 1);
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_UINT32:
            repeated ? reflection->AddUInt32(message, field, 1) : reflection->SetUInt32(message, field, 1);
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_UINT64:
            repeated ? reflection->AddUInt64(message, field, 1) : reflection->SetUInt64(message, field, 1);
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_DOUBLE:
            repeated ? reflection->AddDouble(message, field, 1.0) : reflection->SetDouble(message, field, 1.0);
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_FLOAT:
            repeated ? reflection->AddFloat(message, field, 1.0f) : reflection->SetFloat(message, field, 1.0f);
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_BOOL:
            repeated ? reflection->AddBool(message, field, true) : reflection->SetBool(message, field, true);
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_ENUM: {
            const auto *value = field->enum_type()->value(field->enum_type()->value_count() > 1 ? 1 : 0);
            repeated ? reflection->AddEnum(message, field, value) : reflection->SetEnum(message, field, value);
            break;
        }
        case google::protobuf::FieldDescriptor::CPPTYPE_STRING:
            repeated ? reflection->AddString(message, field, "classified")
                     : reflection->SetString(message, field, "classified");
            break;
        case google::protobuf::FieldDescriptor::CPPTYPE_MESSAGE:
            if (repeated) {
                reflection->AddMessage(message, field);
            } else {
                reflection->MutableMessage(message, field);
            }
            break;
    }
}

bool fieldIsPresent(const google::protobuf::Message &message, const google::protobuf::FieldDescriptor *field)
{
    const auto *reflection = message.GetReflection();
    return field->is_repeated() ? reflection->FieldSize(message, field) > 0 : reflection->HasField(message, field);
}

} // namespace

class RuledBatchTest : public ::testing::Test
{
protected:
    FakeServer server;
    Server_Room *room = nullptr;
    Server_Game *game = nullptr;
    Server_Player *p1 = nullptr;
    Server_Player *p2 = nullptr;
    ServerInfo_User userA;
    ServerInfo_User userB;
    std::unique_ptr<CapturingTestUserInterface> p1Capture;
    std::unique_ptr<CapturingTestUserInterface> p2Capture;

    // Test-facing projection of the synchronizer's batch result.
    struct BatchOutcome
    {
        bool zoneViewApplied = false;
        bool handOrLibraryChanged = false;
        bool battlefieldDisplayChanged = false;
        bool tapStateEventsQueued = false;
        bool phaseChanged = false;
    };

    void expectReconnectRestoresFaceDownMap(ResponseContainer &response, int viewerId)
    {
        ASSERT_FALSE(response.getPostResponseQueue().isEmpty());
        const auto *container = dynamic_cast<const GameEventContainer *>(response.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        bool foundMap = false;
        for (const auto &payload : container->event_list()) {
            ASSERT_TRUE(payload.HasExtension(Event_RuledPayload::ext));
            ruled::v1::RuledEventBatch restored;
            ASSERT_TRUE(restored.ParseFromString(payload.GetExtension(Event_RuledPayload::ext).payload()));
            for (const auto &event : restored.events()) {
                if (!event.has_face_down_object_map()) {
                    continue;
                }
                foundMap = true;
                for (const auto &entry : event.face_down_object_map().entries()) {
                    EXPECT_EQ(entry.viewer_player_id(), viewerId);
                }
            }
        }
        EXPECT_TRUE(foundMap) << "every reconnect restores a complete, recipient-private face-down identity map";
    }

    void SetUp() override
    {
        userA.set_name("alice");
        userB.set_name("bob");
        room = new Server_Room(0, 0, "", "", "", "", false, "", {}, &server);
        game = new Server_Game(GameConfig{.creatorInfo = userA, .gameId = 1, .maxPlayers = 2,
                                           .spectatorsAllowed = false, .spectatorsCanTalk = false,
                                           .spectatorsSeeEverything = false, .shareDecklistsOnLoad = false,
                                           .ruledGame = true}, room);

        p1 = new Server_Player(game, 1, userA, false, nullptr);
        p2 = new Server_Player(game, 2, userB, false, nullptr);

        // Bypass addPlayer (which wants a Server_AbstractUserInterface for the
        // network round-trip); the driver's test hook reaches the participant map.
        insertParticipant(1, p1);
        insertParticipant(2, p2);

        setupPlayerZonesAndCounters(p1);
        setupPlayerZonesAndCounters(p2);

        // Mid-game batches assume the session card catalog (parsed from the SessionStart
        // CardCatalog event in production) is already populated; seed it for the names
        // these tests use.
        seedCardCatalog({"Grizzly Bears", "Timber Wolves", "Hill Giant"});
    }

    void TearDown() override
    {
        if (p1) {
            p1->setUserInterface(nullptr);
        }
        if (p2) {
            p2->setUserInterface(nullptr);
        }
        delete game;
        delete room;
    }

    // Privileged helpers (only callable here via the friend declaration).
    QJsonObject diagnosticEmblemState()
    {
        game->ruled()->synchronizer->playerBinding(p1->getPlayerId()).staticEmblemServerCardIds.insert(42u, 7);
        return game->ruled()->synchronizer->diagnosticSnapshot();
    }
    void insertParticipant(int id, Server_AbstractParticipant *p)
    {
        game->ruled()->insertParticipantForTest(id, p);
    }

    // Fills the per-game catalog maps the way applyRuledStartupBatch would from a
    // CardCatalog event. Ids mirror the engine's slug convention for these names.
    void seedCardCatalog(const QStringList &names)
    {
        for (const QString &name : names) {
            QString id = name.toLower();
            id.remove(QLatin1Char('\''));
            id.replace(QLatin1Char(' '), QLatin1Char('_'));
            ruled::v1::CardCatalog_Entry entry;
            entry.set_card_id(id.toStdString());
            entry.set_name(name.toStdString());
            game->ruled()->synchronizer->ruledCardCatalogById.insert(id, entry);
            game->ruled()->synchronizer->ruledCardIdByLowerName.insert(name.trimmed().toLower(), id);
        }
    }

    void seedMultifaceCatalog(const QString &cardId,
                              const QString &combinedName,
                              const QStringList &faceNames,
                              const QStringList &faceDisplayNames)
    {
        ruled::v1::CardCatalog_Entry entry;
        entry.set_card_id(cardId.toStdString());
        entry.set_name(combinedName.toStdString());
        for (const QString &faceName : faceNames) {
            entry.add_face_names(faceName.toStdString());
            game->ruled()->synchronizer->ruledCardIdByLowerName.insert(faceName.trimmed().toLower(), cardId);
        }
        for (const QString &displayName : faceDisplayNames) {
            entry.add_face_display_names(displayName.toStdString());
        }
        game->ruled()->synchronizer->ruledCardCatalogById.insert(cardId, entry);
        game->ruled()->synchronizer->ruledCardIdByLowerName.insert(combinedName.trimmed().toLower(), cardId);
    }

    // Per-player binding access (the maps moved off Server_Player onto the driver).
    RuledPlayerBinding::RuledZoneSyncResult applyZoneView(Server_Player *p,
                                                          const ruled::v1::RuledPerPlayerView &v,
                                                          GameEventStorage *tapGes,
                                                          bool allowUntapReset = true,
                                                          const QSet<quint32> *engineUntappedOids = nullptr,
                                                          bool battlefieldsUnchanged = false)
    {
        return game->ruled()
            ->synchronizer->playerBinding(p->getPlayerId())
            .applyRuledEngineZoneView(p, v, tapGes, allowUntapReset, engineUntappedOids, battlefieldsUnchanged);
    }

    Server_Card *findCardByEngineOid(Server_Player *p, quint32 engineOid)
    {
        return game->ruled()->synchronizer->playerBinding(p->getPlayerId()).findCardByEngineOid(p, engineOid);
    }

    void bindStackObject(quint32 engineOid,
                         Server_Card *card,
                         int casterPlayerId,
                         const QString &description,
                         const QVector<quint32> &targets = {})
    {
        game->ruled()->synchronizer->ruledStackObjectIdToServerCardId.insert(engineOid, card->getId());
        game->ruled()->synchronizer->ruledStackObjectIdToCasterPlayerId.insert(engineOid, casterPlayerId);
        game->ruled()->synchronizer->ruledEngineStackPushDescriptionsByObjectId.insert(engineOid, description);
        if (!targets.isEmpty()) {
            game->ruled()->synchronizer->ruledStackTargetsByObjectId.insert(engineOid, targets);
        }
    }

    Server_CardZone *canonicalStackZoneForTest(int excludedPlayerId = -1) const
    {
        return game->ruled()->synchronizer->canonicalStackZone(excludedPlayerId);
    }

    void rehomeCanonicalStackForTest(int departingPlayerId)
    {
        game->ruled()->synchronizer->rehomeCanonicalStackForDeparture(departingPlayerId);
    }

    void seedPendingCastVisualForTest(int transactionId,
                                      quint32 reservedObjectId,
                                      Server_Card *card,
                                      int casterPlayerId,
                                      int sourcePlayerId,
                                      const QString &sourceZoneName,
                                      int sourcePosition,
                                      int faceIndex,
                                      const QVector<quint32> &targets)
    {
        RuledBatchSynchronizer::PendingRuledCastVisual pending;
        pending.transactionId = static_cast<quint64>(transactionId);
        pending.reservedObjectId = reservedObjectId;
        pending.cardName = card->getName();
        pending.serverCardId = card->getId();
        pending.casterPlayerId = casterPlayerId;
        pending.sourcePlayerId = sourcePlayerId;
        pending.sourceZoneName = sourceZoneName;
        pending.sourcePosition = sourcePosition;
        pending.moveOnCommit = card->getZone()->getName() == sourceZoneName;
        pending.sourceCardRef = card->getCardRef();
        pending.faceIndex = faceIndex;
        pending.targetOids = targets;
        game->ruled()->synchronizer->ruledPendingCastVisualQueue.append(pending);
    }

    int pendingCastServerCardId(int transactionId, int casterPlayerId) const
    {
        const auto &queue = game->ruled()->synchronizer->ruledPendingCastVisualQueue;
        const auto it = std::find_if(queue.cbegin(), queue.cend(), [transactionId, casterPlayerId](const auto &pending) {
            return pending.transactionId == static_cast<quint64>(transactionId) &&
                   pending.casterPlayerId == casterPlayerId;
        });
        return it == queue.cend() ? -1 : it->serverCardId;
    }

    QString pendingCastSourceZone(int transactionId, int casterPlayerId) const
    {
        const auto &queue = game->ruled()->synchronizer->ruledPendingCastVisualQueue;
        const auto it = std::find_if(queue.cbegin(), queue.cend(), [transactionId, casterPlayerId](const auto &pending) {
            return pending.transactionId == static_cast<quint64>(transactionId) &&
                   pending.casterPlayerId == casterPlayerId;
        });
        return it == queue.cend() ? QString{} : it->sourceZoneName;
    }

    int pendingCastSourcePlayer(int transactionId, int casterPlayerId) const
    {
        const auto &queue = game->ruled()->synchronizer->ruledPendingCastVisualQueue;
        const auto it = std::find_if(queue.cbegin(), queue.cend(), [transactionId, casterPlayerId](const auto &pending) {
            return pending.transactionId == static_cast<quint64>(transactionId) &&
                   pending.casterPlayerId == casterPlayerId;
        });
        return it == queue.cend() ? -1 : it->sourcePlayerId;
    }

    int pendingCastSourcePosition(int transactionId, int casterPlayerId) const
    {
        const auto &queue = game->ruled()->synchronizer->ruledPendingCastVisualQueue;
        const auto it = std::find_if(queue.cbegin(), queue.cend(), [transactionId, casterPlayerId](const auto &pending) {
            return pending.transactionId == static_cast<quint64>(transactionId) &&
                   pending.casterPlayerId == casterPlayerId;
        });
        return it == queue.cend() ? -1 : it->sourcePosition;
    }

    int pendingCastFaceIndex(int transactionId, int casterPlayerId) const
    {
        const auto &queue = game->ruled()->synchronizer->ruledPendingCastVisualQueue;
        const auto it = std::find_if(queue.cbegin(), queue.cend(), [transactionId, casterPlayerId](const auto &pending) {
            return pending.transactionId == static_cast<quint64>(transactionId) &&
                   pending.casterPlayerId == casterPlayerId;
        });
        return it == queue.cend() ? -1 : it->faceIndex;
    }

    void removeEmptyZoneForTest(Server_Player *player, const QString &zoneName)
    {
        auto &zones = const_cast<QMap<QString, Server_CardZone *> &>(player->getZones());
        delete zones.take(zoneName);
    }

    int boundStackCaster(quint32 engineOid) const
    {
        return game->ruled()->synchronizer->ruledStackObjectIdToCasterPlayerId.value(engineOid, -1);
    }

    void seedSyntheticStackBookkeeping(quint32 engineOid,
                                       quint32 targetOid,
                                       bool isCopy,
                                       bool isAbility = false)
    {
        game->ruled()->synchronizer->ruledStackTargetsByObjectId.insert(engineOid, {targetOid});
        game->ruled()->synchronizer->ruledStackObjectIdToCasterPlayerId.insert(engineOid, p1->getPlayerId());
        game->ruled()->synchronizer->ruledEngineStackPushDescriptionsByObjectId.insert(engineOid,
                                                                                       QStringLiteral("Synthetic"));
        if (isCopy) {
            game->ruled()->synchronizer->ruledStackCopyObjectIds.insert(engineOid);
        }
        if (isAbility) {
            game->ruled()->synchronizer->ruledStackAbilityObjectIds.insert(engineOid);
        }
    }

    void applyAcceptedCommandVisuals(int playerId,
                                     const ruled::v1::RuledCommand &command,
                                     const ruled::v1::IpcResponse &response = {})
    {
        game->ruled()->synchronizer->applyAcceptedCommandVisuals(playerId, command, response);
    }

    bool hasSyntheticStackBookkeeping(quint32 engineOid) const
    {
        return game->ruled()->synchronizer->ruledStackTargetsByObjectId.contains(engineOid) ||
               game->ruled()->synchronizer->ruledStackObjectIdToCasterPlayerId.contains(engineOid) ||
               game->ruled()->synchronizer->ruledEngineStackPushDescriptionsByObjectId.contains(engineOid) ||
               game->ruled()->synchronizer->ruledStackCopyObjectIds.contains(engineOid) ||
               game->ruled()->synchronizer->ruledStackAbilityObjectIds.contains(engineOid);
    }

    int boundStackServerCardId(quint32 engineOid) const
    {
        return game->ruled()->synchronizer->ruledStackObjectIdToServerCardId.value(engineOid, -1);
    }

    int pendingCastVisualCount() const
    {
        return game->ruled()->synchronizer->ruledPendingCastVisualQueue.size();
    }

    QVector<quint32> boundStackTargets(quint32 engineOid) const
    {
        return game->ruled()->synchronizer->ruledStackTargetsByObjectId.value(engineOid);
    }

    const RuledPlayerBinding &bindingFor(Server_Player *p)
    {
        return game->ruled()->synchronizer->playerBinding(p->getPlayerId());
    }

    void bindLibraryObject(Server_Player *p, quint32 engineOid, Server_Card *card)
    {
        game->ruled()->synchronizer->playerBinding(p->getPlayerId()).registerLibraryEngineOid(engineOid,
                                                                                               card->getId());
    }

    void unbindLibraryObject(Server_Player *p, quint32 engineOid)
    {
        game->ruled()->synchronizer->playerBinding(p->getPlayerId()).libraryEngineOidToServerCardId.remove(engineOid);
    }

    void bindPublicObject(Server_Player *p, quint32 engineOid, Server_Card *card)
    {
        game->ruled()->synchronizer->playerBinding(p->getPlayerId()).registerEngineOid(engineOid, card->getId());
    }

    void bindGraveyardObject(Server_Player *p, quint32 engineOid, Server_Card *card)
    {
        game->ruled()->synchronizer->playerBinding(p->getPlayerId())
            .graveyardEngineOidToServerCardId.insert(engineOid, card->getId());
    }

    void bindExileObject(Server_Player *p, quint32 engineOid, Server_Card *card)
    {
        game->ruled()->synchronizer->playerBinding(p->getPlayerId())
            .exileEngineOidToServerCardId.insert(engineOid, card->getId());
    }

    BatchOutcome callBatchApply(const ruled::v1::IpcResponse &resp)
    {
        const auto r = game->ruled()->synchronizer->applyBatch(resp);
        BatchOutcome out;
        out.zoneViewApplied = r.zoneViewApplied;
        out.handOrLibraryChanged = r.handOrLibraryChanged;
        out.battlefieldDisplayChanged = r.battlefieldDisplayChanged;
        out.tapStateEventsQueued = r.tapStateEventsQueued;
        out.phaseChanged = r.phaseChanged;
        return out;
    }

    void callPlayerCounterProjection(const ruled::v1::RuledPerPlayerView &view)
    {
        ruled::v1::RuledEventBatch batch;
        *batch.add_events()->mutable_zone_view()->add_per_player() = view;
        game->ruled()->synchronizer->applyLifeManaAndCombatEvents(batch);
    }

    ruled::v1::RuledEventBatch redactFor(const ruled::v1::RuledEventBatch &batch,
                                         Server_AbstractParticipant *participant)
    {
        return game->ruled()->broadcaster->redactBatchForParticipant(batch, participant);
    }

    bool prepareIdentityBatch(const ruled::v1::RuledEventBatch &batch)
    {
        return game->ruled()->broadcaster->presentationIdentity.beginBatch(batch);
    }

    void resetPresentationIdentity()
    {
        game->ruled()->broadcaster->presentationIdentity.reset();
    }

    bool canonicalizeClientCommand(int playerId, ruled::v1::RuledCommand &command)
    {
        return game->ruled()->broadcaster->canonicalizeClientCommand(playerId, command);
    }

    void updatePendingResolutionChoiceCache(const ruled::v1::IpcResponse &response)
    {
        ruled::v1::IpcResponse fixture = response;
        if (fixture.has_batch() && !fixture.batch().has_resolution_prompt_state()) {
            int lastChoiceIndex = -1;
            bool allChoiceIdsAreUnset = true;
            for (int i = 0; i < fixture.batch().events_size(); ++i) {
                const auto &event = fixture.batch().events(i);
                if (!event.has_resolution_choice_required())
                    continue;
                lastChoiceIndex = i;
                allChoiceIdsAreUnset &= event.resolution_choice_required().resolution_prompt_id() == 0;
            }
            if (lastChoiceIndex >= 0 && allChoiceIdsAreUnset) {
                auto *choice = fixture.mutable_batch()->mutable_events(lastChoiceIndex)->mutable_resolution_choice_required();
                const quint64 promptId = nextSyntheticResolutionPromptId++;
                choice->set_resolution_prompt_id(promptId);
                auto *prompt = fixture.mutable_batch()->mutable_resolution_prompt_state();
                prompt->set_active(true);
                prompt->set_deciding_player_id(choice->deciding_player_id());
                prompt->set_resolution_prompt_id(promptId);
                for (int i = 0; i < lastChoiceIndex; ++i) {
                    auto *event = fixture.mutable_batch()->mutable_events(i);
                    if (event->has_resolution_choice_required())
                        event->mutable_resolution_choice_required()->set_resolution_prompt_id(0);
                }
            }
        }
        updatePendingResolutionChoiceCacheRaw(fixture);
    }

    void updatePendingResolutionChoiceCacheRaw(const ruled::v1::IpcResponse &response)
    {
        game->ruled()->broadcaster->updatePendingResolutionChoiceCache(response);
    }

    bool hasCachedResolutionChoice() const
    {
        return game->ruled()->broadcaster->pendingResolutionChoice.has_value();
    }

    quint64 cachedResolutionChoiceId() const
    {
        return hasCachedResolutionChoice() ? game->ruled()->broadcaster->pendingResolutionChoice->resolution_prompt_id()
                                           : 0;
    }

    const std::optional<ruled::v1::ResolutionPromptState> &cachedResolutionPromptState() const
    {
        return game->ruled()->broadcaster->currentResolutionPromptState;
    }

    bool hasCachedPublicReveal() const
    {
        return game->ruled()->broadcaster->activePublicRevealSnapshot.has_value();
    }

    QString cachedPublicRevealId() const
    {
        return hasCachedPublicReveal()
                   ? QString::fromStdString(game->ruled()->broadcaster->activePublicRevealSnapshot->reveals(0).reveal_id())
                   : QString{};
    }

    quint64 nextSyntheticResolutionPromptId = 30000;

    bool sharedReconnectViewHasNoPrivateLibraryTop() const
    {
        const auto &view = game->ruled()->broadcaster->currentPublicZoneView;
        return view.has_value() &&
               std::none_of(view->per_player().begin(), view->per_player().end(),
                            [](const auto &playerView) { return playerView.has_private_library_top(); });
    }

    bool cacheAutoPassPolicy(int playerId, const ruled::v1::SetAutoPassPolicy &policy)
    {
        return game->ruled()->cacheAutoPassPolicy(playerId, policy);
    }

    QByteArray canonicalGameplayCommand(int playerId, const ruled::v1::RuledCommand &command)
    {
        return game->ruled()->canonicalGameplayCommand(playerId, command);
    }

    void seedPerGameStateForReset()
    {
        game->ruled()->synchronizer->playerBinding(p1->getPlayerId()).engineOidToServerCardId.insert(101, 7);
        seedSyntheticStackBookkeeping(501, 101, true);
        game->ruled()->broadcaster->lastBroadcastHandSlotMap.add_entries()->set_player_id(p1->getPlayerId());
        game->ruled()->broadcaster->hasLastBroadcastHandSlotMap = true;
        game->ruled()->broadcaster->lastBroadcastHandSlotParticipants.insert(p1->getPlayerId());
        game->ruled()->broadcaster->pendingResolutionChoice.emplace();
        game->ruled()->broadcaster->pendingResolutionChoice->set_deciding_player_id(p1->getPlayerId());
        game->ruled()->session->engineConnectionLost = true;
    }

    bool perGameStateIsReset() const
    {
        const auto *driver = game->ruled();
        return driver->synchronizer->playerBindings.isEmpty() && !hasSyntheticStackBookkeeping(501) &&
               driver->session->autoPassPolicies.isEmpty() &&
               driver->broadcaster->lastBroadcastHandSlotMap.entries_size() == 0 &&
               !driver->broadcaster->hasLastBroadcastHandSlotMap &&
               driver->broadcaster->lastBroadcastHandSlotParticipants.isEmpty() &&
               !driver->broadcaster->pendingResolutionChoice.has_value() && !driver->session->engineConnectionLost;
    }

    // Runs the identity-map injection stage of broadcastRuledResponse on an otherwise empty
    // response, and reports whether it decided to carry a HandSlotMap this time.
    bool appendedHandSlotMap()
    {
        ruled::v1::IpcResponse resp;
        game->ruled()->broadcaster->appendServerObjectMaps(resp);
        return std::any_of(resp.batch().events().begin(), resp.batch().events().end(),
                           [](const auto &event) { return event.has_hand_slot_map(); });
    }

    ruled::v1::RuledEventBatch appendedServerMaps()
    {
        ruled::v1::IpcResponse resp;
        game->ruled()->broadcaster->appendServerObjectMaps(resp);
        return resp.batch();
    }

    // Broadcasts `response` through the router's caches and identity check, and returns what
    // each recipient may know about face-down cards. Empty when the identity check refuses it.
    std::optional<QHash<int, QStringList>> privateFaceDownNamesAfter(const ruled::v1::IpcResponse &response)
    {
        updatePendingResolutionChoiceCache(response);
        ruled::v1::IpcResponse outgoing = response;
        game->ruled()->broadcaster->appendServerObjectMaps(outgoing);
        if (!prepareIdentityBatch(outgoing.batch()))
            return std::nullopt;
        QHash<int, QStringList> names;
        for (Server_Player *viewer : {p1, p2}) {
            QStringList seen;
            const auto received = redactFor(outgoing.batch(), viewer);
            for (const auto &event : received.events())
                for (const auto &entry : event.face_down_object_map().entries())
                    seen.append(QString::fromStdString(entry.card_name()) + "@" +
                                QString::number(entry.server_card_id()));
            seen.sort();
            names.insert(viewer->getPlayerId(), seen);
        }
        return names;
    }

    static Server_Card *addCardToHand(Server_Player *p, const QString &name)
    {
        Server_CardZone *hand = p->getZones().value(ZoneNames::HAND);
        const QString id = name.toLower().replace(' ', '_');
        auto *card = new Server_Card({name, id}, p->newCardId(), 0, 0);
        hand->insertCard(card, -1, 0);
        return card;
    }

    static Server_Card *addCardToStack(Server_Player *p, const QString &name)
    {
        Server_CardZone *stack = p->getZones().value(ZoneNames::STACK);
        const QString id = name.toLower().replace(' ', '_');
        auto *card = new Server_Card({name, id}, p->newCardId(), 0, 0);
        stack->insertCard(card, -1, 0);
        return card;
    }

    static Server_Card *addCardToDeck(Server_Player *p, const QString &name)
    {
        Server_CardZone *deck = p->getZones().value(ZoneNames::DECK);
        const QString id = name.toLower().replace(' ', '_');
        auto *card = new Server_Card({name, id}, p->newCardId(), 0, 0);
        deck->insertCard(card, -1, 0);
        return card;
    }

    static void setupPlayerZonesAndCounters(Server_Player *p)
    {
        auto *deck = new Server_CardZone(p, ZoneNames::DECK, false, ServerInfo_Zone::HiddenZone);
        auto *hand = new Server_CardZone(p, ZoneNames::HAND, false, ServerInfo_Zone::PrivateZone);
        auto *table = new Server_CardZone(p, ZoneNames::TABLE, true, ServerInfo_Zone::PublicZone);
        auto *grave = new Server_CardZone(p, ZoneNames::GRAVE, false, ServerInfo_Zone::PublicZone);
        auto *exile = new Server_CardZone(p, ZoneNames::EXILE, false, ServerInfo_Zone::PublicZone);
        auto *stack = new Server_CardZone(p, ZoneNames::STACK, false, ServerInfo_Zone::PublicZone);
        p->addZone(deck);
        p->addZone(hand);
        p->addZone(table);
        p->addZone(grave);
        p->addZone(exile);
        p->addZone(stack);

        p->addCounter(new Server_Counter(0, "life", makeColor(255, 255, 255), 25, 20));
    }

    static Server_Card *addCardToTable(Server_Player *p, const QString &name)
    {
        Server_CardZone *table = p->getZones().value(ZoneNames::TABLE);
        const QString id = name.toLower().replace(' ', '_');
        auto *card = new Server_Card({name, id}, p->newCardId(), 0, 0);
        table->insertCard(card, -1, 0);
        return card;
    }

    static Server_Card *addCardToExile(Server_Player *p, const QString &name)
    {
        Server_CardZone *exile = p->getZones().value(ZoneNames::EXILE);
        const QString id = name.toLower().replace(' ', '_');
        auto *card = new Server_Card({name, id}, p->newCardId(), 0, 0);
        exile->insertCard(card, 0, 0); // public piles render newest first
        return card;
    }

    static const Event_MoveCard *lastMoveCard(const CapturingTestUserInterface &capture)
    {
        for (int containerIndex = capture.gameEvents.size() - 1; containerIndex >= 0; --containerIndex) {
            const auto &container = capture.gameEvents.at(containerIndex);
            for (int eventIndex = container.event_list_size() - 1; eventIndex >= 0; --eventIndex) {
                const auto &event = container.event_list(eventIndex);
                if (event.HasExtension(Event_MoveCard::ext)) {
                    return &event.GetExtension(Event_MoveCard::ext);
                }
            }
        }
        return nullptr;
    }

    static Server_Card *addCardToGraveyard(Server_Player *p, const QString &name)
    {
        Server_CardZone *graveyard = p->getZones().value(ZoneNames::GRAVE);
        const QString id = name.toLower().replace(' ', '_');
        auto *card = new Server_Card({name, id}, p->newCardId(), 0, 0);
        graveyard->insertCard(card, 0, 0);
        return card;
    }

    // Builds a RuledPerPlayerView consistent with the player's current TABLE zone
    // and the supplied tap state. Hand / library counts must already be zero on
    // the server side for this synthetic batch (we don't seed hand/library cards,
    // and applyRuledEngineZoneView refuses to apply a sync where counts disagree).
    static ruled::v1::RuledPerPlayerView buildPerPlayerView(Server_Player *p,
                                                            const QList<quint32> &engineOids,
                                                            const QList<bool> &tapped,
                                                            const QList<int> &ownerIds = {})
    {
        ruled::v1::RuledPerPlayerView v;
        v.set_player_id(p->getPlayerId());
        // Empty library: leave library_cards empty.
        Server_CardZone *table = p->getZones().value(ZoneNames::TABLE);
        const auto &cards = table->getCards();
        for (int i = 0; i < cards.size(); ++i) {
            Server_Card *c = cards[i];
            QString id = c->getName().toLower().replace(' ', '_');
            auto *object = v.add_battlefield_objects();
            object->set_card_id(id.toStdString());
            object->set_tapped(i < tapped.size() ? tapped[i] : false);
            object->set_object_id(i < engineOids.size() ? engineOids[i] : 0);
            // The view a permanent appears in identifies its controller; owner defaults to the
            // same seat, which is every permanent that has not changed hands. `ownerIds` names a
            // different owner to build the reanimated shape.
            object->set_owner_player_id(i < ownerIds.size() ? ownerIds[i] : p->getPlayerId());
        }
        return v;
    }

    using TestPrivateCard = QPair<quint32, QString>;

    void appendP1ZoneViewWithPrivateCards(ruled::v1::IpcResponse &response,
                                          const QVector<TestPrivateCard> &handCards,
                                          const QVector<TestPrivateCard> &libraryCards)
    {
        auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
        auto p1View = buildPerPlayerView(p1, {}, {});
        for (const auto &[oid, cardId] : handCards) {
            auto *card = p1View.add_hand_cards();
            card->set_object_id(oid);
            card->set_card_id(cardId.toStdString());
        }
        for (const auto &[oid, cardId] : libraryCards) {
            auto *card = p1View.add_library_cards();
            card->set_object_id(oid);
            card->set_card_id(cardId.toStdString());
        }
        *zoneView->add_per_player() = p1View;
        *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    }

    int commitHandSpellForTest(quint32 handIndex,
                               quint32 reservedOid,
                               quint32 stackOid,
                               quint64 transactionId,
                               const QString &cardId,
                               const QString &displayName,
                               const QVector<TestPrivateCard> &handAfterBegin,
                               const QVector<TestPrivateCard> &libraryAfterBegin)
    {
        ruled::v1::RuledCommand begin;
        auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
        announcement->mutable_source()->set_hand_index(handIndex);

        ruled::v1::IpcResponse begun;
        begun.set_ok(true);
        auto *pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
        pending->set_transaction_id(transactionId);
        pending->set_reserved_object_id(reservedOid);
        pending->mutable_announcement()->CopyFrom(*announcement);
        applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
        appendP1ZoneViewWithPrivateCards(begun, handAfterBegin, libraryAfterBegin);
        callBatchApply(begun);

        ruled::v1::RuledCommand commit;
        commit.mutable_commit_spell_cast()->set_transaction_id(transactionId);
        ruled::v1::IpcResponse committed;
        committed.set_ok(true);
        auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
        pushed->set_object_id(stackOid);
        pushed->set_card_id(cardId.toStdString());
        pushed->set_description(displayName.toStdString());
        applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
        callBatchApply(committed);
        return boundStackServerCardId(stackOid);
    }

    void expectCommandEntryAndImmediateDeparture(Server_Player *entryController)
    {
        auto *command = new Server_CardZone(p1, ZoneNames::COMMAND, false, ServerInfo_Zone::PublicZone);
        p1->addZone(command);
        auto *selected = new Server_Card({QStringLiteral("Grizzly Bears")}, p1->newCardId(), 0, 0, command);
        auto *otherCommander = new Server_Card({QStringLiteral("Grizzly Bears")}, p1->newCardId(), 0, 0, command);
        command->insertCard(selected, -1, 0);
        command->insertCard(otherCommander, -1, 0);
        auto *libraryDuplicate = addCardToDeck(p1, "Grizzly Bears");
        auto initial = buildPerPlayerView(p1, {}, {});
        initial.add_command_zone_object_ids(601u);
        initial.add_command_zone_object_ids(602u);
        auto *libraryCard = initial.add_library_cards();
        libraryCard->set_object_id(701u);
        libraryCard->set_card_id("grizzly_bears");
        applyZoneView(p1, initial, nullptr);
        ASSERT_EQ(findCardByEngineOid(p1, 601u), selected);

        ruled::v1::IpcResponse response;
        response.set_ok(true);
        for (const auto destination : {ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD,
                                       ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD}) {
            auto *move = response.mutable_batch()->add_events()->mutable_permanent_moved();
            move->set_object_id(601u);
            move->set_owner_player_id(p1->getPlayerId());
            move->set_controller_player_id(entryController->getPlayerId());
            move->set_card_id("grizzly_bears");
            move->set_destination(destination);
        }
        // An entry and immediate SBA departure precede the batch's final zone snapshot.
        // Observe the physical result before a snapshot can hide a name-based substitution.
        callBatchApply(response);
        EXPECT_EQ(p1->getZones().value(ZoneNames::GRAVE)->getCards(), QList<Server_Card *>({selected}));
        EXPECT_TRUE(p1->getZones().value(ZoneNames::TABLE)->getCards().isEmpty());
        EXPECT_TRUE(p2->getZones().value(ZoneNames::TABLE)->getCards().isEmpty());
        EXPECT_EQ(command->getCards(), QList<Server_Card *>({otherCommander}));
        EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), QList<Server_Card *>({libraryDuplicate}));
        EXPECT_EQ(bindingFor(p1).findGraveyardCardByEngineOid(p1, 601u), selected);
        EXPECT_EQ(bindingFor(p1).findCardByEngineOid(p1, 602u), otherCommander);
        EXPECT_EQ(bindingFor(p1).findCardByEngineOid(p1, 701u), libraryDuplicate);
    }
};

TEST_F(RuledBatchTest, RevealSnapshotsReachBothSeatsWithoutDependingOnCurrentPhysicalZone)
{
    for (const auto zone :
         {ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_LIBRARY, ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND,
          ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD}) {
        ruled::v1::RuledEventBatch batch;
        auto *reveal = batch.add_events()->mutable_cards_revealed();
        reveal->set_reveal_id("event:42:0");
        reveal->set_zone_owner_player_id(p1->getPlayerId());
        reveal->set_source_zone(zone);
        reveal->set_source_description("Explore");
        auto *card = reveal->add_cards();
        card->set_object_id(213);
        card->set_zone_change_generation(7);
        card->set_card_id("grizzly_bears");
        card->set_card_name("Grizzly Bears");
        // No physical binding is necessary: this is a historical engine-authored snapshot,
        // so moves or a shuffle in the same command cannot erase or substitute its identity.
        std::string presentedId;
        for (auto *recipient : {p1, p2}) {
            auto received = redactFor(batch, recipient);
            ASSERT_EQ(received.events_size(), 1);
            auto presented = received.events(0).cards_revealed();
            EXPECT_FALSE(presented.reveal_id().empty());
            EXPECT_NE(presented.reveal_id(), reveal->reveal_id());
            if (presentedId.empty()) presentedId = presented.reveal_id();
            EXPECT_EQ(presented.reveal_id(), presentedId);
            presented.set_reveal_id(reveal->reveal_id());
            EXPECT_EQ(presented.SerializeAsString(), reveal->SerializeAsString());
        }
    }
}

TEST_F(RuledBatchTest, TransformedReturnPreservesPhysicalIdentityAcrossStackExileAndBattlefield)
{
    const QString cardId = QStringLiteral("esper_origins_summon:_esper_maduin");
    const QString combinedName = QStringLiteral("Esper Origins // Summon: Esper Maduin");
    seedMultifaceCatalog(cardId, combinedName, {"Esper Origins", "Summon: Esper Maduin"},
                         {combinedName, "Summon: Esper Maduin"});
    Server_Card *physical = addCardToHand(p1, combinedName);
    const int physicalId = physical->getId();
    Server_CardZone *hand = p1->getZones().value(ZoneNames::HAND);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *exile = p1->getZones().value(ZoneNames::EXILE);
    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    hand->removeCard(physical);
    stack->insertCard(physical, -1, 0);
    bindStackObject(213u, physical, p1->getPlayerId(), QStringLiteral("Esper Origins"));

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *toExile = response.mutable_batch()->add_events()->mutable_permanent_moved();
    toExile->set_object_id(213u);
    toExile->set_card_id(cardId.toStdString());
    toExile->set_owner_player_id(p1->getPlayerId());
    toExile->set_controller_player_id(p1->getPlayerId());
    toExile->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
    auto *toBattlefield = response.mutable_batch()->add_events()->mutable_permanent_moved();
    toBattlefield->set_object_id(213u);
    toBattlefield->set_card_id(cardId.toStdString());
    toBattlefield->set_owner_player_id(p1->getPlayerId());
    toBattlefield->set_controller_player_id(p1->getPlayerId());
    toBattlefield->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    auto *resolved = response.mutable_batch()->add_events()->mutable_stack_resolved();
    resolved->set_object_id(213u);
    resolved->set_owner_player_id(p1->getPlayerId());
    resolved->set_destination(ruled::v1::STACK_RESOLVE_DESTINATION_EXILE);
    auto *zone = response.mutable_batch()->add_events()->mutable_zone_view();
    auto *view = zone->add_per_player();
    view->set_player_id(p1->getPlayerId());
    auto *object = view->add_battlefield_objects();
    object->set_object_id(213u);
    object->set_card_id(cardId.toStdString());
    object->set_face_up_index(1);
    object->set_effective_display_name("Summon: Esper Maduin");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_controller_player_id(p1->getPlayerId());
    object->set_is_creature(true);
    *zone->add_per_player() = buildPerPlayerView(p2, {}, {});

    callBatchApply(response);

    ASSERT_EQ(table->getCards().size(), 1);
    EXPECT_EQ(table->getCards().first(), physical);
    EXPECT_EQ(physical->getId(), physicalId);
    EXPECT_EQ(physical->getName(), QStringLiteral("Summon: Esper Maduin"));
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_TRUE(exile->getCards().isEmpty());
    EXPECT_EQ(findCardByEngineOid(p1, 213u), physical);
}

TEST_F(RuledBatchTest, AutoPassPoliciesAreAuthenticatedSortedAndDefaultMissingPlayersToStop)
{
    ruled::v1::SetAutoPassPolicy alicePolicy;
    alicePolicy.add_stop_on_own_turn(ruled::v1::PHASE_ID_MAIN1);
    alicePolicy.add_stop_on_opponent_turn(ruled::v1::PHASE_ID_BEGIN_COMBAT);
    ASSERT_TRUE(cacheAutoPassPolicy(1, alicePolicy));

    ruled::v1::RuledCommand pass;
    pass.mutable_pass_priority();
    const QByteArray bytes = canonicalGameplayCommand(1, pass);
    ASSERT_FALSE(bytes.isEmpty());

    ruled::v1::RuledCommand outer;
    ASSERT_TRUE(outer.ParseFromArray(bytes.constData(), bytes.size()));
    ASSERT_TRUE(outer.has_canonical_gameplay());
    const auto &canonical = outer.canonical_gameplay();
    ASSERT_EQ(canonical.auto_pass_policies_size(), 2);
    EXPECT_EQ(canonical.auto_pass_policies(0).player_id(), 1);
    EXPECT_EQ(canonical.auto_pass_policies(1).player_id(), 2);
    EXPECT_EQ(canonical.auto_pass_policies(0).stop_on_own_turn_size(), 1);
    EXPECT_EQ(canonical.auto_pass_policies(0).stop_on_own_turn(0), ruled::v1::PHASE_ID_MAIN1);
    EXPECT_EQ(canonical.auto_pass_policies(0).stop_on_opponent_turn_size(), 1);
    EXPECT_EQ(canonical.auto_pass_policies(0).stop_on_opponent_turn(0), ruled::v1::PHASE_ID_BEGIN_COMBAT);

    const auto &bob = canonical.auto_pass_policies(1);
    EXPECT_GT(bob.stop_on_own_turn_size(), 0);
    EXPECT_GT(bob.stop_on_opponent_turn_size(), 0);
    EXPECT_NE(std::find(bob.stop_on_own_turn().begin(), bob.stop_on_own_turn().end(), ruled::v1::PHASE_ID_DRAW),
              bob.stop_on_own_turn().end());

    ruled::v1::RuledCommand inner;
    ASSERT_TRUE(inner.ParseFromString(canonical.command()));
    EXPECT_TRUE(inner.has_pass_priority());
}

TEST_F(RuledBatchTest, AutoPassPolicyRejectsUnknownAndNonStoppablePhases)
{
    ruled::v1::SetAutoPassPolicy policy;
    policy.add_stop_on_own_turn(ruled::v1::PHASE_ID_OPENING_MULLIGAN);
    EXPECT_FALSE(cacheAutoPassPolicy(1, policy));

    policy.Clear();
    policy.add_stop_on_own_turn(ruled::v1::PHASE_ID_DRAW);
    EXPECT_FALSE(cacheAutoPassPolicy(99, policy));
}

TEST_F(RuledBatchTest, ClientCannotSupplyCanonicalPolicyRows)
{
    ruled::v1::RuledCommand spoofed;
    auto *canonical = spoofed.mutable_canonical_gameplay();
    canonical->mutable_auto_pass_policies()->Add()->set_player_id(2);
    EXPECT_TRUE(canonicalGameplayCommand(1, spoofed).isEmpty());
}

TEST_F(RuledBatchTest, BlockerPreviewRequiresDeclareBlockersAndTheNonactivePlayer)
{
    ruled::v1::RuledEventBatch offers;
    for (auto *recipient : {p1, p2}) {
        auto *pair = (*offers.mutable_legal_by_player())[recipient->getPlayerId()].add_legal_block_pairs();
        pair->set_attacker_id(101);
        pair->set_blocker_id(202);
        redactFor(offers, recipient);
    }
    ruled::v1::RuledCommand preview;
    auto *pair = preview.mutable_preview_declare_blockers()->add_block_pairs();
    pair->set_attacker_id(101);
    pair->set_blocker_id(202);
    std::string bytes;
    ASSERT_TRUE(preview.SerializeToString(&bytes));
    Command_RuledPayload payload;
    payload.set_payload(bytes);
    GameEventStorage ges;

    game->setActivePlayer(p1->getPlayerId());
    game->setActivePhase(5);
    EXPECT_EQ(game->ruled()->processRuledPayload(p2->getPlayerId(), payload, ges), Response::RespContextError);

    game->setActivePhase(6);
    EXPECT_EQ(game->ruled()->processRuledPayload(p1->getPlayerId(), payload, ges), Response::RespContextError);
    EXPECT_EQ(game->ruled()->processRuledPayload(p2->getPlayerId(), payload, ges), Response::RespOk);
}

TEST_F(RuledBatchTest, ResetForNewGameClearsAllPerGameDriverState)
{
    ruled::v1::SetAutoPassPolicy policy;
    policy.add_stop_on_own_turn(ruled::v1::PHASE_ID_MAIN1);
    ASSERT_TRUE(cacheAutoPassPolicy(p1->getPlayerId(), policy));

    seedPerGameStateForReset();

    game->ruled()->resetForNewGame();

    EXPECT_TRUE(perGameStateIsReset());
}

TEST(RuledProtocolVisibilityTest, EveryBroadcastReachableFieldIsClassifiedAndClearable)
{
    QSet<const google::protobuf::Descriptor *> visited;
    QList<const google::protobuf::FieldDescriptor *> fields;
    collectBroadcastFields(ruled::v1::RuledEventBatch::descriptor(), visited, fields);
    ASSERT_FALSE(fields.isEmpty());

    google::protobuf::DynamicMessageFactory factory;
    for (const auto *field : fields) {
        EXPECT_TRUE(field->options().HasExtension(ruled::v1::field_visibility))
            << field->full_name() << " is broadcast-reachable but unclassified";
        if (!field->options().HasExtension(ruled::v1::field_visibility)) {
            continue;
        }
        const auto visibility = field->options().GetExtension(ruled::v1::field_visibility);
        EXPECT_NE(visibility, ruled::v1::FIELD_VISIBILITY_UNSPECIFIED) << field->full_name();
        if (visibility == ruled::v1::FIELD_VISIBILITY_PUBLIC) {
            continue;
        }

        const auto *prototype = factory.GetPrototype(field->containing_type());
        ASSERT_NE(prototype, nullptr) << field->containing_type()->full_name();
        std::unique_ptr<google::protobuf::Message> message(prototype->New());
        setFieldToNonDefault(message.get(), field);
        ASSERT_TRUE(fieldIsPresent(*message, field)) << field->full_name();
        clearRuledFieldsByVisibility(message.get(), visibility);
        EXPECT_FALSE(fieldIsPresent(*message, field))
            << field->full_name() << " was classified private but survived the reflection clear";
    }
}

TEST_F(RuledBatchTest, AggregateCounterSchemaDescriptorsAndAbsentWireRemainCompatible)
{
    const auto *kind = ruled::v1::CostChoiceKind_descriptor()->FindValueByName(
        "COST_CHOICE_KIND_REMOVE_COUNTERS_FROM_PERMANENTS");
    ASSERT_NE(kind, nullptr);
    EXPECT_EQ(kind->number(), 9);

    const auto expectField = [](const google::protobuf::Descriptor *message, const char *name, int number,
                                google::protobuf::FieldDescriptor::Type type, bool repeated, bool hasPresence,
                                const char *oneofName, const char *messageTypeName) {
        const auto *field = message->FindFieldByName(name);
        EXPECT_NE(field, nullptr) << message->full_name() << "." << name;
        if (!field)
            return false;
        EXPECT_EQ(field->number(), number) << field->full_name();
        EXPECT_EQ(field->type(), type) << field->full_name();
        EXPECT_EQ(field->is_repeated(), repeated) << field->full_name();
        EXPECT_EQ(field->has_presence(), hasPresence) << field->full_name();
        const std::string_view actualOneof =
            field->containing_oneof() ? field->containing_oneof()->name() : std::string_view{};
        EXPECT_EQ(actualOneof, oneofName ? std::string_view(oneofName) : std::string_view{}) << field->full_name();
        const std::string_view actualMessageType =
            field->message_type() ? field->message_type()->full_name() : std::string_view{};
        EXPECT_EQ(actualMessageType, messageTypeName ? std::string_view(messageTypeName) : std::string_view{})
            << field->full_name();
        const bool hasVisibility = field->options().HasExtension(ruled::v1::field_visibility);
        EXPECT_TRUE(hasVisibility) << field->full_name() << " must declare field visibility";
        if (hasVisibility) {
            EXPECT_EQ(field->options().GetExtension(ruled::v1::field_visibility),
                      ruled::v1::FIELD_VISIBILITY_PER_PLAYER)
                << field->full_name();
        }
        return true;
    };

    using Field = google::protobuf::FieldDescriptor;
    const auto *legalCostChoice = ruled::v1::LegalCostChoice::descriptor();
    const auto *groupCandidate = ruled::v1::CounterRemovalGroupCandidate::descriptor();
    const auto *groupChoices = ruled::v1::CounterRemovalGroupChoices::descriptor();
    const auto *contribution = ruled::v1::CounterRemovalContribution::descriptor();
    const auto *groupSelection = ruled::v1::CounterRemovalGroupSelection::descriptor();
    const auto *counterOption = ruled::v1::CounterRemovalOption::descriptor();
    const auto *costSelection = ruled::v1::CostSelection::descriptor();
    const auto *beginActivation = ruled::v1::BeginAbilityActivation::descriptor();
    const auto *pendingActivation = ruled::v1::PendingAbilityActivation::descriptor();

    ASSERT_TRUE(expectField(legalCostChoice, "counter_removal_group", 11, Field::TYPE_MESSAGE, false, true,
                            nullptr, "ruled.v1.CounterRemovalGroupChoices"));
    ASSERT_TRUE(expectField(groupCandidate, "object", 1, Field::TYPE_MESSAGE, false, true, nullptr,
                            "ruled.v1.CostObjectRef"));
    ASSERT_TRUE(expectField(groupCandidate, "options", 2, Field::TYPE_MESSAGE, true, false, nullptr,
                            "ruled.v1.CounterRemovalOption"));
    ASSERT_TRUE(expectField(groupChoices, "required_count", 1, Field::TYPE_UINT32, false, false, nullptr, nullptr));
    ASSERT_TRUE(expectField(groupChoices, "candidates", 2, Field::TYPE_MESSAGE, true, false, nullptr,
                            "ruled.v1.CounterRemovalGroupCandidate"));
    ASSERT_TRUE(expectField(contribution, "object", 1, Field::TYPE_MESSAGE, false, true, nullptr,
                            "ruled.v1.CostObjectRef"));
    ASSERT_TRUE(expectField(contribution, "option_id", 2, Field::TYPE_UINT32, false, false, nullptr, nullptr));
    ASSERT_TRUE(expectField(contribution, "count", 3, Field::TYPE_UINT32, false, false, nullptr, nullptr));
    ASSERT_TRUE(expectField(groupSelection, "contributions", 1, Field::TYPE_MESSAGE, true, false, nullptr,
                            "ruled.v1.CounterRemovalContribution"));
    ASSERT_TRUE(expectField(counterOption, "option_id", 1, Field::TYPE_UINT32, false, false, nullptr, nullptr));
    ASSERT_TRUE(expectField(counterOption, "label", 2, Field::TYPE_STRING, false, false, nullptr, nullptr));
    ASSERT_TRUE(expectField(counterOption, "available_count", 3, Field::TYPE_UINT32, false, false, nullptr, nullptr));
    ASSERT_TRUE(expectField(costSelection, "counter_removal_group", 7, Field::TYPE_MESSAGE, false, true,
                            "selection", "ruled.v1.CounterRemovalGroupSelection"));
    ASSERT_TRUE(expectField(beginActivation, "cost_selections", 7, Field::TYPE_MESSAGE, true, false, nullptr,
                            "ruled.v1.CostSelection"));
    ASSERT_TRUE(expectField(beginActivation, "flex_payments", 8, Field::TYPE_MESSAGE, true, false, nullptr,
                            "ruled.v1.FlexPipPayment"));
    ASSERT_TRUE(expectField(pendingActivation, "cost_selections", 22, Field::TYPE_MESSAGE, true, false, nullptr,
                            "ruled.v1.CostSelection"));
    ASSERT_TRUE(expectField(pendingActivation, "flex_payments", 23, Field::TYPE_MESSAGE, true, false, nullptr,
                            "ruled.v1.FlexPipPayment"));
    ASSERT_TRUE(expectField(pendingActivation, "can_cancel", 24, Field::TYPE_BOOL, false, false, nullptr, nullptr));

    google::protobuf::DynamicMessageFactory factory;
    const auto *beginPrototype = factory.GetPrototype(beginActivation);
    ASSERT_NE(beginPrototype, nullptr);
    for (const char *name : std::array<const char *, 2>{"cost_selections", "flex_payments"}) {
        const auto *field = beginActivation->FindFieldByName(name);
        ASSERT_NE(field, nullptr) << name;
        std::unique_ptr<google::protobuf::Message> command(beginPrototype->New());
        setFieldToNonDefault(command.get(), field);
        ASSERT_TRUE(fieldIsPresent(*command, field)) << field->full_name();
        clearRuledFieldsByVisibility(command.get(), ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
        EXPECT_FALSE(fieldIsPresent(*command, field)) << field->full_name() << " survived per-player clearing";
    }

    const auto wireBytes = [](const auto &bytes) {
        return std::string(reinterpret_cast<const char *>(bytes.data()), bytes.size());
    };
    const std::string legalCostChoiceBytes = wireBytes(std::array<unsigned char, 4>{0x08, 0x02, 0x30, 0x06});
    ruled::v1::LegalCostChoice legalCostChoiceMessage;
    ASSERT_TRUE(legalCostChoiceMessage.ParseFromString(legalCostChoiceBytes));
    EXPECT_EQ(legalCostChoiceMessage.cost_index(), 2u);
    EXPECT_EQ(legalCostChoiceMessage.kind(), ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS);
    EXPECT_FALSE(legalCostChoiceMessage.has_counter_removal_group());
    EXPECT_EQ(legalCostChoiceMessage.SerializeAsString(), legalCostChoiceBytes);

    const std::string costSelectionBytes = wireBytes(std::array<unsigned char, 4>{0x08, 0x02, 0x10, 0x03});
    ruled::v1::CostSelection costSelectionMessage;
    ASSERT_TRUE(costSelectionMessage.ParseFromString(costSelectionBytes));
    EXPECT_EQ(costSelectionMessage.cost_index(), 2u);
    EXPECT_EQ(costSelectionMessage.selection_case(), ruled::v1::CostSelection::kHandIndex);
    EXPECT_FALSE(costSelectionMessage.has_counter_removal_group());
    EXPECT_EQ(costSelectionMessage.SerializeAsString(), costSelectionBytes);

    const std::string beginActivationBytes =
        wireBytes(std::array<unsigned char, 8>{0x08, 0x29, 0x10, 0x04, 0x18, 0x01, 0x30, 0x01});
    ruled::v1::BeginAbilityActivation beginActivationMessage;
    ASSERT_TRUE(beginActivationMessage.ParseFromString(beginActivationBytes));
    EXPECT_EQ(beginActivationMessage.source_object_id(), 41u);
    EXPECT_EQ(beginActivationMessage.expected_zone_change_generation(), 4u);
    EXPECT_EQ(beginActivationMessage.ability_index(), 1u);
    EXPECT_EQ(beginActivationMessage.source_zone(), ruled::v1::ABILITY_SOURCE_ZONE_HAND);
    EXPECT_EQ(beginActivationMessage.cost_selections_size(), 0);
    EXPECT_EQ(beginActivationMessage.flex_payments_size(), 0);
    EXPECT_EQ(beginActivationMessage.SerializeAsString(), beginActivationBytes);

    const std::string pendingActivationBytes = wireBytes(
        std::array<unsigned char, 14>{0x08, 0x05, 0x10, 0x01, 0x18, 0x02, 0x20, 0x0A, 0x28, 0x14, 0x30, 0x29,
                                      0x38, 0x04});
    ruled::v1::PendingAbilityActivation pendingActivationMessage;
    ASSERT_TRUE(pendingActivationMessage.ParseFromString(pendingActivationBytes));
    EXPECT_EQ(pendingActivationMessage.transaction_id(), 5u);
    EXPECT_EQ(pendingActivationMessage.revision(), 1u);
    EXPECT_EQ(pendingActivationMessage.stage(), ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT);
    EXPECT_EQ(pendingActivationMessage.actor_player_id(), 10);
    EXPECT_EQ(pendingActivationMessage.deciding_player_id(), 20);
    EXPECT_EQ(pendingActivationMessage.source_object_id(), 41u);
    EXPECT_EQ(pendingActivationMessage.source_zone_change_generation(), 4u);
    EXPECT_EQ(pendingActivationMessage.cost_selections_size(), 0);
    EXPECT_EQ(pendingActivationMessage.flex_payments_size(), 0);
    EXPECT_FALSE(pendingActivationMessage.can_cancel());
    EXPECT_EQ(pendingActivationMessage.SerializeAsString(), pendingActivationBytes);
}

TEST_F(RuledBatchTest, AggregateCounterGroupsProjectAndCanonicalizeIncarnationReceipts)
{
    constexpr quint32 sourceId = 700u;
    constexpr quint64 sourceGeneration = 4u;
    constexpr quint32 firstContributorId = 11061u;
    constexpr quint64 firstContributorGeneration = 17u;
    constexpr quint32 secondContributorId = 11062u;
    constexpr quint64 secondContributorGeneration = 19u;
    const quint64 engineKey = (quint64{sourceId} << 32) | 1u;

    seedCardCatalog({"Grizzly Bears", "Island", "Hill Giant"});
    Server_Card *sourceCard = addCardToTable(p1, QStringLiteral("Grizzly Bears"));
    Server_Card *firstContributor = addCardToTable(p1, QStringLiteral("Island"));
    Server_Card *secondContributor = addCardToTable(p1, QStringLiteral("Hill Giant"));
    ASSERT_NE(sourceCard, nullptr);
    ASSERT_NE(firstContributor, nullptr);
    ASSERT_NE(secondContributor, nullptr);
    firstContributor->setFaceDown(true);
    secondContributor->setFaceDown(true);

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedZone = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto actorView = buildPerPlayerView(p1, {sourceId, firstContributorId, secondContributorId}, {false, false, false});
    auto *sourceView = actorView.mutable_battlefield_objects(0);
    sourceView->set_zone_change_generation(sourceGeneration);
    auto *firstView = actorView.mutable_battlefield_objects(1);
    firstView->set_zone_change_generation(firstContributorGeneration);
    firstView->set_face_down(true);
    auto *secondView = actorView.mutable_battlefield_objects(2);
    secondView->set_zone_change_generation(secondContributorGeneration);
    secondView->set_face_down(true);
    *seedZone->add_per_player() = actorView;
    *seedZone->add_per_player() = buildPerPlayerView(p2, {}, {});
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    EXPECT_EQ(findCardByEngineOid(p1, sourceId), sourceCard);
    EXPECT_EQ(findCardByEngineOid(p1, firstContributorId), firstContributor);
    EXPECT_EQ(findCardByEngineOid(p1, secondContributorId), secondContributor);

    ruled::v1::RuledEventBatch batch = seed.batch();
    auto *legal = &(*batch.mutable_legal_by_player())[p1->getPlayerId()];
    auto &legalChoices = (*legal->mutable_cost_choices_by_ability())[engineKey];
    auto *choice = legalChoices.add_choices();
    choice->set_cost_index(2u);
    choice->set_kind(ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS_FROM_PERMANENTS);
    auto *group = choice->mutable_counter_removal_group();
    group->set_required_count(3u);
    auto *firstCandidate = group->add_candidates();
    firstCandidate->mutable_object()->set_object_id(firstContributorId);
    firstCandidate->mutable_object()->set_zone_change_generation(firstContributorGeneration);
    auto *charge = firstCandidate->add_options();
    charge->set_option_id(7u);
    charge->set_label("Charge");
    charge->set_available_count(2u);
    auto *night = firstCandidate->add_options();
    night->set_option_id(13u);
    night->set_label("Night");
    night->set_available_count(1u);
    auto *secondCandidate = group->add_candidates();
    secondCandidate->mutable_object()->set_object_id(secondContributorId);
    secondCandidate->mutable_object()->set_zone_change_generation(secondContributorGeneration);
    auto *secondCharge = secondCandidate->add_options();
    secondCharge->set_option_id(7u);
    secondCharge->set_label("Charge");
    secondCharge->set_available_count(3u);

    EXPECT_TRUE(prepareIdentityBatch(batch)) << "the reviewed compiled schema identity must be supported";
    const auto projected = redactFor(batch, p1);
    ASSERT_TRUE(projected.legal_by_player().contains(p1->getPlayerId()));
    const auto &projectedLegal = projected.legal_by_player().at(p1->getPlayerId());
    const auto zoneViewEvent = std::find_if(projected.events().begin(), projected.events().end(),
                                            [](const auto &event) { return event.has_zone_view(); });
    ASSERT_NE(zoneViewEvent, projected.events().end());
    const auto *zoneView = &zoneViewEvent->zone_view();
    const ruled::v1::RuledPerPlayerView *projectedActorView = nullptr;
    for (const auto &playerView : zoneView->per_player()) {
        if (playerView.player_id() == p1->getPlayerId())
            projectedActorView = &playerView;
    }
    ASSERT_NE(projectedActorView, nullptr);
    ASSERT_EQ(projectedActorView->battlefield_objects_size(), 3);
    const auto &projectedSource = projectedActorView->battlefield_objects(0);
    const auto *projectedFirst = &projectedActorView->battlefield_objects(1);
    const auto *projectedSecond = &projectedActorView->battlefield_objects(2);
    EXPECT_EQ(projectedSource.object_id(), sourceId);
    EXPECT_EQ(projectedSource.zone_change_generation(), sourceGeneration);
    EXPECT_FALSE(projectedSource.face_down());
    EXPECT_TRUE(projectedFirst->face_down());
    EXPECT_TRUE(projectedSecond->face_down());
    EXPECT_NE(projectedFirst->object_id(), firstContributorId);
    EXPECT_NE(projectedFirst->zone_change_generation(), firstContributorGeneration);
    EXPECT_NE(projectedSecond->object_id(), secondContributorId);
    EXPECT_NE(projectedSecond->zone_change_generation(), secondContributorGeneration);

    const quint64 presentedKey = (quint64{sourceId} << 32) | 1u;
    EXPECT_EQ(presentedKey, engineKey);
    EXPECT_NE(projectedFirst->object_id(), projectedSecond->object_id());
    EXPECT_NE(projectedSource.object_id(), projectedFirst->object_id());
    EXPECT_NE(projectedSource.object_id(), projectedSecond->object_id());
    ASSERT_TRUE(projectedLegal.cost_choices_by_ability().contains(presentedKey));
    const auto &projectedChoices = projectedLegal.cost_choices_by_ability().at(presentedKey);
    ASSERT_EQ(projectedChoices.choices_size(), 1);
    const auto &projectedChoice = projectedChoices.choices(0);
    ASSERT_TRUE(projectedChoice.has_counter_removal_group());
    ASSERT_EQ(projectedChoice.counter_removal_group().candidates_size(), 2);
    EXPECT_EQ(projectedChoice.cost_index(), 2u);
    EXPECT_EQ(projectedChoice.kind(), ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS_FROM_PERMANENTS);
    EXPECT_EQ(projectedChoice.counter_removal_group().required_count(), 3u);

    const auto &firstProjectedCandidate = projectedChoice.counter_removal_group().candidates(0);
    EXPECT_EQ(firstProjectedCandidate.object().object_id(), projectedFirst->object_id());
    EXPECT_EQ(firstProjectedCandidate.object().zone_change_generation(), projectedFirst->zone_change_generation());
    ASSERT_EQ(firstProjectedCandidate.options_size(), 2);
    EXPECT_EQ(firstProjectedCandidate.options(0).option_id(), 7u);
    EXPECT_EQ(firstProjectedCandidate.options(0).label(), "Charge");
    EXPECT_EQ(firstProjectedCandidate.options(0).available_count(), 2u);
    EXPECT_EQ(firstProjectedCandidate.options(1).option_id(), 13u);
    EXPECT_EQ(firstProjectedCandidate.options(1).label(), "Night");
    EXPECT_EQ(firstProjectedCandidate.options(1).available_count(), 1u);
    const auto &secondProjectedCandidate = projectedChoice.counter_removal_group().candidates(1);
    EXPECT_EQ(secondProjectedCandidate.object().object_id(), projectedSecond->object_id());
    EXPECT_EQ(secondProjectedCandidate.object().zone_change_generation(), projectedSecond->zone_change_generation());
    ASSERT_EQ(secondProjectedCandidate.options_size(), 1);
    EXPECT_EQ(secondProjectedCandidate.options(0).option_id(), 7u);
    EXPECT_EQ(secondProjectedCandidate.options(0).label(), "Charge");
    EXPECT_EQ(secondProjectedCandidate.options(0).available_count(), 3u);

    const auto opponentProjection = redactFor(batch, p2);
    EXPECT_TRUE(opponentProjection.legal_by_player().empty());
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    const auto spectatorProjection = redactFor(batch, spectator);
    EXPECT_TRUE(spectatorProjection.legal_by_player().empty());

    const auto makeBeginCommand = [&](const ruled::v1::BattlefieldObject &firstObject,
                                      const ruled::v1::BattlefieldObject &secondObject) {
        ruled::v1::RuledCommand command;
        auto *activation = command.mutable_begin_ability_activation();
        activation->set_source_object_id(projectedSource.object_id());
        activation->set_expected_zone_change_generation(projectedSource.zone_change_generation());
        activation->set_ability_index(1u);
        auto *selection = activation->add_cost_selections();
        selection->set_cost_index(2u);
        auto *groupSelection = selection->mutable_counter_removal_group();
        const auto addContribution = [&](const ruled::v1::BattlefieldObject &object, quint32 optionId) {
            auto *contribution = groupSelection->add_contributions();
            contribution->mutable_object()->set_object_id(object.object_id());
            contribution->mutable_object()->set_zone_change_generation(object.zone_change_generation());
            contribution->set_option_id(optionId);
            contribution->set_count(1u);
        };
        addContribution(firstObject, 7u);
        addContribution(firstObject, 13u);
        addContribution(secondObject, 7u);
        auto *flex = activation->add_flex_payments();
        flex->set_pip_index(1u);
        flex->set_pay_life(true);
        return command;
    };

    // This exercises relay identity translation only; it does not claim engine acceptance of the selection.
    const ruled::v1::RuledCommand staleReceiptCommand = makeBeginCommand(*projectedFirst, *projectedSecond);
    ruled::v1::RuledCommand beginCommand = staleReceiptCommand;
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), beginCommand));
    const auto &canonicalBegin = beginCommand.begin_ability_activation();
    EXPECT_EQ(canonicalBegin.source_object_id(), sourceId);
    EXPECT_EQ(canonicalBegin.expected_zone_change_generation(), sourceGeneration);
    EXPECT_EQ(canonicalBegin.ability_index(), 1u);
    EXPECT_EQ(canonicalBegin.source_zone(), ruled::v1::ABILITY_SOURCE_ZONE_BATTLEFIELD);
    ASSERT_EQ(canonicalBegin.cost_selections_size(), 1);
    const auto &canonicalSelection = canonicalBegin.cost_selections(0);
    EXPECT_EQ(canonicalSelection.cost_index(), 2u);
    EXPECT_EQ(canonicalSelection.selection_case(), ruled::v1::CostSelection::kCounterRemovalGroup);
    ASSERT_EQ(canonicalSelection.counter_removal_group().contributions_size(), 3);
    const auto &canonicalCharge = canonicalSelection.counter_removal_group().contributions(0);
    EXPECT_EQ(canonicalCharge.object().object_id(), firstContributorId);
    EXPECT_EQ(canonicalCharge.object().zone_change_generation(), firstContributorGeneration);
    EXPECT_EQ(canonicalCharge.option_id(), 7u);
    EXPECT_EQ(canonicalCharge.count(), 1u);
    const auto &canonicalNight = canonicalSelection.counter_removal_group().contributions(1);
    EXPECT_EQ(canonicalNight.object().object_id(), firstContributorId);
    EXPECT_EQ(canonicalNight.object().zone_change_generation(), firstContributorGeneration);
    EXPECT_EQ(canonicalNight.option_id(), 13u);
    EXPECT_EQ(canonicalNight.count(), 1u);
    const auto &canonicalSecondCharge = canonicalSelection.counter_removal_group().contributions(2);
    EXPECT_EQ(canonicalSecondCharge.object().object_id(), secondContributorId);
    EXPECT_EQ(canonicalSecondCharge.object().zone_change_generation(), secondContributorGeneration);
    EXPECT_EQ(canonicalSecondCharge.option_id(), 7u);
    EXPECT_EQ(canonicalSecondCharge.count(), 1u);
    ASSERT_EQ(canonicalBegin.flex_payments_size(), 1);
    EXPECT_EQ(canonicalBegin.flex_payments(0).pip_index(), 1u);
    EXPECT_TRUE(canonicalBegin.flex_payments(0).pay_life());

    // Generation perturbations are decoded losslessly; exact-incarnation legality belongs to the engine.
    ruled::v1::RuledCommand perturbedGenerationCommand = staleReceiptCommand;
    auto *perturbedFirst = perturbedGenerationCommand.mutable_begin_ability_activation()
                               ->mutable_cost_selections(0)
                               ->mutable_counter_removal_group()
                               ->mutable_contributions(0)
                               ->mutable_object();
    perturbedFirst->set_zone_change_generation(perturbedFirst->zone_change_generation() ^ 1u);
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), perturbedGenerationCommand));
    const auto &perturbedBegin = perturbedGenerationCommand.begin_ability_activation();
    EXPECT_EQ(perturbedBegin.source_object_id(), sourceId);
    EXPECT_EQ(perturbedBegin.expected_zone_change_generation(), sourceGeneration);
    const auto &perturbedSelection = perturbedBegin.cost_selections(0);
    EXPECT_EQ(perturbedSelection.cost_index(), 2u);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(0).object().object_id(), firstContributorId);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(0).object().zone_change_generation(),
              firstContributorGeneration ^ 1u);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(0).option_id(), 7u);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(0).count(), 1u);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(1).object().object_id(), firstContributorId);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(1).object().zone_change_generation(),
              firstContributorGeneration);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(1).option_id(), 13u);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(2).object().object_id(), secondContributorId);
    EXPECT_EQ(perturbedSelection.counter_removal_group().contributions(2).object().zone_change_generation(),
              secondContributorGeneration);
    EXPECT_EQ(perturbedBegin.flex_payments(0).pip_index(), 1u);
    EXPECT_TRUE(perturbedBegin.flex_payments(0).pay_life());

    ruled::v1::RuledCommand legacyCommand;
    auto *legacyActivation = legacyCommand.mutable_activate_ability();
    legacyActivation->set_source_object_id(projectedSource.object_id());
    legacyActivation->set_ability_index(1u);
    legacyActivation->set_expected_zone_change_generation(projectedSource.zone_change_generation());
    auto *legacySelection = legacyActivation->add_cost_selections();
    legacySelection->set_cost_index(2u);
    auto *legacyGroup = legacySelection->mutable_counter_removal_group();
    auto *legacyNight = legacyGroup->add_contributions();
    legacyNight->mutable_object()->set_object_id(projectedFirst->object_id());
    legacyNight->mutable_object()->set_zone_change_generation(projectedFirst->zone_change_generation());
    legacyNight->set_option_id(13u);
    legacyNight->set_count(1u);
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), legacyCommand));
    EXPECT_EQ(legacyCommand.activate_ability().source_object_id(), sourceId);
    EXPECT_EQ(legacyCommand.activate_ability().expected_zone_change_generation(), sourceGeneration);
    ASSERT_EQ(legacyCommand.activate_ability().cost_selections_size(), 1);
    const auto &canonicalLegacySelection = legacyCommand.activate_ability().cost_selections(0);
    EXPECT_EQ(canonicalLegacySelection.cost_index(), 2u);
    ASSERT_EQ(canonicalLegacySelection.counter_removal_group().contributions_size(), 1);
    EXPECT_EQ(canonicalLegacySelection.counter_removal_group().contributions(0).object().object_id(),
              firstContributorId);
    EXPECT_EQ(canonicalLegacySelection.counter_removal_group().contributions(0).object().zone_change_generation(),
              firstContributorGeneration);
    EXPECT_EQ(canonicalLegacySelection.counter_removal_group().contributions(0).option_id(), 13u);
    EXPECT_EQ(canonicalLegacySelection.counter_removal_group().contributions(0).count(), 1u);

    constexpr quint64 replacementGeneration = 23u;
    ruled::v1::RuledEventBatch replacementBatch;
    auto *departure = replacementBatch.add_events()->mutable_permanent_moved();
    departure->set_object_id(firstContributorId);
    departure->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
    departure->set_object_id_publicly_observable(true);
    auto *identityBreak = replacementBatch.add_events()->mutable_presentation_identity_break();
    identityBreak->set_object_id(firstContributorId);
    identityBreak->set_zone_change_generation(replacementGeneration);
    auto *replacementZone = replacementBatch.add_events()->mutable_zone_view();
    auto replacementActorView =
        buildPerPlayerView(p1, {sourceId, firstContributorId, secondContributorId}, {false, false, false});
    replacementActorView.mutable_battlefield_objects(0)->set_zone_change_generation(sourceGeneration);
    auto *replacementFirstView = replacementActorView.mutable_battlefield_objects(1);
    replacementFirstView->set_zone_change_generation(replacementGeneration);
    replacementFirstView->set_face_down(true);
    auto *replacementSecondView = replacementActorView.mutable_battlefield_objects(2);
    replacementSecondView->set_zone_change_generation(secondContributorGeneration);
    replacementSecondView->set_face_down(true);
    *replacementZone->add_per_player() = replacementActorView;
    *replacementZone->add_per_player() = buildPerPlayerView(p2, {}, {});

    auto &replacementLegal = (*replacementBatch.mutable_legal_by_player())[p1->getPlayerId()];
    auto &replacementChoices = (*replacementLegal.mutable_cost_choices_by_ability())[engineKey];
    auto *replacementChoice = replacementChoices.add_choices();
    replacementChoice->set_cost_index(2u);
    replacementChoice->set_kind(ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS_FROM_PERMANENTS);
    auto *replacementGroup = replacementChoice->mutable_counter_removal_group();
    replacementGroup->set_required_count(3u);
    auto *replacementFirstCandidate = replacementGroup->add_candidates();
    replacementFirstCandidate->mutable_object()->set_object_id(firstContributorId);
    replacementFirstCandidate->mutable_object()->set_zone_change_generation(replacementGeneration);
    auto *replacementCharge = replacementFirstCandidate->add_options();
    replacementCharge->set_option_id(7u);
    replacementCharge->set_label("Charge");
    replacementCharge->set_available_count(2u);
    auto *replacementNight = replacementFirstCandidate->add_options();
    replacementNight->set_option_id(13u);
    replacementNight->set_label("Night");
    replacementNight->set_available_count(1u);
    auto *replacementSecondCandidate = replacementGroup->add_candidates();
    replacementSecondCandidate->mutable_object()->set_object_id(secondContributorId);
    replacementSecondCandidate->mutable_object()->set_zone_change_generation(secondContributorGeneration);
    auto *replacementSecondCharge = replacementSecondCandidate->add_options();
    replacementSecondCharge->set_option_id(7u);
    replacementSecondCharge->set_label("Charge");
    replacementSecondCharge->set_available_count(3u);

    ASSERT_TRUE(prepareIdentityBatch(replacementBatch));
    const auto replacementProjection = redactFor(replacementBatch, p1);
    const auto replacementZoneEvent = std::find_if(
        replacementProjection.events().begin(), replacementProjection.events().end(),
        [](const auto &event) { return event.has_zone_view(); });
    ASSERT_NE(replacementZoneEvent, replacementProjection.events().end());
    const ruled::v1::RuledPerPlayerView *replacementProjectedActorView = nullptr;
    for (const auto &playerView : replacementZoneEvent->zone_view().per_player()) {
        if (playerView.player_id() == p1->getPlayerId())
            replacementProjectedActorView = &playerView;
    }
    ASSERT_NE(replacementProjectedActorView, nullptr);
    ASSERT_EQ(replacementProjectedActorView->battlefield_objects_size(), 3);
    const auto &replacementProjectedSource = replacementProjectedActorView->battlefield_objects(0);
    const auto &replacementProjectedFirst = replacementProjectedActorView->battlefield_objects(1);
    const auto &replacementProjectedSecond = replacementProjectedActorView->battlefield_objects(2);
    EXPECT_FALSE(replacementProjectedSource.face_down());
    EXPECT_TRUE(replacementProjectedFirst.face_down());
    EXPECT_TRUE(replacementProjectedSecond.face_down());
    EXPECT_EQ(replacementProjectedSource.object_id(), projectedSource.object_id());
    EXPECT_EQ(replacementProjectedSource.zone_change_generation(), projectedSource.zone_change_generation());
    EXPECT_NE(replacementProjectedFirst.object_id(), projectedFirst->object_id());
    EXPECT_NE(replacementProjectedFirst.zone_change_generation(), projectedFirst->zone_change_generation());
    EXPECT_NE(replacementProjectedFirst.object_id(), firstContributorId);
    EXPECT_NE(replacementProjectedFirst.zone_change_generation(), replacementGeneration);
    EXPECT_EQ(replacementProjectedSecond.object_id(), projectedSecond->object_id());
    EXPECT_EQ(replacementProjectedSecond.zone_change_generation(), projectedSecond->zone_change_generation());

    ASSERT_TRUE(replacementProjection.legal_by_player().contains(p1->getPlayerId()));
    const auto &replacementProjectedLegal = replacementProjection.legal_by_player().at(p1->getPlayerId());
    ASSERT_TRUE(replacementProjectedLegal.cost_choices_by_ability().contains(presentedKey));
    const auto &replacementProjectedChoice =
        replacementProjectedLegal.cost_choices_by_ability().at(presentedKey).choices(0);
    ASSERT_TRUE(replacementProjectedChoice.has_counter_removal_group());
    ASSERT_EQ(replacementProjectedChoice.counter_removal_group().candidates_size(), 2);
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(0).object().object_id(),
              replacementProjectedFirst.object_id());
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(0).object().zone_change_generation(),
              replacementProjectedFirst.zone_change_generation());
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(0).options(0).option_id(), 7u);
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(0).options(0).available_count(), 2u);
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(0).options(1).option_id(), 13u);
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(0).options(1).available_count(), 1u);
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(1).object().object_id(),
              replacementProjectedSecond.object_id());
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(1).object().zone_change_generation(),
              replacementProjectedSecond.zone_change_generation());
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(1).options(0).option_id(), 7u);
    EXPECT_EQ(replacementProjectedChoice.counter_removal_group().candidates(1).options(0).available_count(), 3u);

    ruled::v1::RuledCommand retiredReceiptCommand = staleReceiptCommand;
    EXPECT_FALSE(canonicalizeClientCommand(p1->getPlayerId(), retiredReceiptCommand));
    ruled::v1::RuledCommand replacementReceiptCommand =
        makeBeginCommand(replacementProjectedFirst, replacementProjectedSecond);
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), replacementReceiptCommand));
    const auto &canonicalReplacement = replacementReceiptCommand.begin_ability_activation();
    EXPECT_EQ(canonicalReplacement.source_object_id(), sourceId);
    EXPECT_EQ(canonicalReplacement.expected_zone_change_generation(), sourceGeneration);
    EXPECT_EQ(canonicalReplacement.cost_selections(0).counter_removal_group().contributions(0).object().object_id(),
              firstContributorId);
    EXPECT_EQ(canonicalReplacement.cost_selections(0)
                  .counter_removal_group()
                  .contributions(0)
                  .object()
                  .zone_change_generation(),
              replacementGeneration);
    EXPECT_EQ(canonicalReplacement.cost_selections(0).counter_removal_group().contributions(0).option_id(), 7u);
    EXPECT_EQ(canonicalReplacement.cost_selections(0).counter_removal_group().contributions(0).count(), 1u);
    EXPECT_EQ(canonicalReplacement.cost_selections(0).counter_removal_group().contributions(1).object().object_id(),
              firstContributorId);
    EXPECT_EQ(canonicalReplacement.cost_selections(0)
                  .counter_removal_group()
                  .contributions(1)
                  .object()
                  .zone_change_generation(),
              replacementGeneration);
    EXPECT_EQ(canonicalReplacement.cost_selections(0).counter_removal_group().contributions(1).option_id(), 13u);
    EXPECT_EQ(canonicalReplacement.cost_selections(0).counter_removal_group().contributions(1).count(), 1u);
    EXPECT_EQ(canonicalReplacement.cost_selections(0).counter_removal_group().contributions(2).object().object_id(),
              secondContributorId);
    EXPECT_EQ(canonicalReplacement.cost_selections(0)
                  .counter_removal_group()
                  .contributions(2)
                  .object()
                  .zone_change_generation(),
              secondContributorGeneration);
    EXPECT_EQ(canonicalReplacement.flex_payments(0).pip_index(), 1u);
    EXPECT_TRUE(canonicalReplacement.flex_payments(0).pay_life());
}

TEST_F(RuledBatchTest, AggregateActivationAnnouncementsStayActorPrivateAcrossBroadcastAndReconnect)
{
    constexpr quint64 transactionId = 77u;
    constexpr quint64 promptId = 43001u;
    constexpr quint32 sourceId = 700u;
    constexpr quint64 sourceGeneration = 4u;
    constexpr quint32 announcedTargetId = 701u;
    constexpr quint64 announcedTargetGeneration = 5u;
    constexpr quint32 opponentTargetId = 702u;
    constexpr quint64 opponentTargetGeneration = 6u;

    seedCardCatalog({"Grizzly Bears", "Island", "Hill Giant"});
    Server_Card *sourceCard = addCardToTable(p1, QStringLiteral("Grizzly Bears"));
    Server_Card *announcedTarget = addCardToTable(p1, QStringLiteral("Island"));
    Server_Card *opponentTarget = addCardToTable(p2, QStringLiteral("Hill Giant"));
    ASSERT_NE(sourceCard, nullptr);
    ASSERT_NE(announcedTarget, nullptr);
    ASSERT_NE(opponentTarget, nullptr);

    auto *p3 = new Server_Player(game, 3, userA, false, nullptr);
    insertParticipant(3, p3);
    setupPlayerZonesAndCounters(p3);
    auto *spectator = new Server_Player(game, 4, userA, true, nullptr);
    insertParticipant(4, spectator);

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedZone = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1View = buildPerPlayerView(p1, {sourceId, announcedTargetId}, {false, false});
    p1View.mutable_battlefield_objects(0)->set_zone_change_generation(sourceGeneration);
    p1View.mutable_battlefield_objects(1)->set_zone_change_generation(announcedTargetGeneration);
    auto p2View = buildPerPlayerView(p2, {opponentTargetId}, {false});
    p2View.mutable_battlefield_objects(0)->set_zone_change_generation(opponentTargetGeneration);
    *seedZone->add_per_player() = p1View;
    *seedZone->add_per_player() = p2View;
    *seedZone->add_per_player() = buildPerPlayerView(p3, {}, {});
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    EXPECT_EQ(findCardByEngineOid(p1, sourceId), sourceCard);
    EXPECT_EQ(findCardByEngineOid(p1, announcedTargetId), announcedTarget);
    EXPECT_EQ(findCardByEngineOid(p2, opponentTargetId), opponentTarget);

    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    p2->setUserInterface(p2Capture.get());
    CapturingTestUserInterface p3Capture(&server);
    CapturingTestUserInterface spectatorCapture(&server);
    p3->setUserInterface(&p3Capture);
    spectator->setUserInterface(&spectatorCapture);
    struct DetachExtraParticipantInterfaces
    {
        Server_Player *seat = nullptr;
        Server_Player *spectator = nullptr;
        ~DetachExtraParticipantInterfaces()
        {
            if (seat)
                seat->setUserInterface(nullptr);
            if (spectator)
                spectator->setUserInterface(nullptr);
        }
    } detachExtraInterfaces{p3, spectator};

    struct Recipient
    {
        Server_Player *player;
        CapturingTestUserInterface *capture;
    };
    const std::array<Recipient, 4> recipients{{
        {p1, p1Capture.get()}, {p2, p2Capture.get()}, {p3, &p3Capture}, {spectator, &spectatorCapture}}};
    const std::array<Server_Player *, 3> seats{{p1, p2, p3}};

    const auto clearCaptures = [&] {
        p1Capture->gameEvents.clear();
        p2Capture->gameEvents.clear();
        p3Capture.gameEvents.clear();
        spectatorCapture.gameEvents.clear();
    };
    const auto appendRuledPayloads = [](const GameEventContainer &container,
                                        QList<ruled::v1::RuledEventBatch> &payloads) {
        for (const auto &gameEvent : container.event_list()) {
            if (!gameEvent.HasExtension(Event_RuledPayload::ext))
                continue;
            ruled::v1::RuledEventBatch batch;
            ASSERT_TRUE(batch.ParseFromString(gameEvent.GetExtension(Event_RuledPayload::ext).payload()));
            payloads.append(std::move(batch));
        }
    };
    const auto decodeCapturedPayloads = [&](const CapturingTestUserInterface &capture) {
        QList<ruled::v1::RuledEventBatch> payloads;
        for (const auto &container : capture.gameEvents)
            appendRuledPayloads(container, payloads);
        return payloads;
    };
    const auto decodeReconnectPayloads = [&](const ResponseContainer &response) {
        QList<ruled::v1::RuledEventBatch> payloads;
        for (const auto &queued : response.getPostResponseQueue()) {
            const auto *container = dynamic_cast<const GameEventContainer *>(queued.second);
            if (container)
                appendRuledPayloads(*container, payloads);
        }
        return payloads;
    };
    const auto expectOnlyRecipientLegalEntry = [](const QList<ruled::v1::RuledEventBatch> &payloads,
                                                  int recipientId,
                                                  bool isSpectator) {
        bool sawRecipientEntry = false;
        for (const auto &batch : payloads) {
            if (isSpectator) {
                EXPECT_TRUE(batch.legal_by_player().empty());
                continue;
            }
            if (batch.legal_by_player().empty())
                continue;
            sawRecipientEntry = true;
            EXPECT_EQ(batch.legal_by_player().size(), 1u);
            EXPECT_TRUE(batch.legal_by_player().contains(recipientId));
            for (const auto &entry : batch.legal_by_player())
                EXPECT_EQ(entry.first, recipientId);
        }
        if (!isSpectator)
            EXPECT_TRUE(sawRecipientEntry) << "the reconnect/live copy should retain this seat's public pending identity";
    };
    const auto expectPublicManaMarker = [&](const QList<ruled::v1::RuledEventBatch> &payloads,
                                            int recipientId,
                                            const char *route) {
        ASSERT_FALSE(payloads.isEmpty()) << route << " recipient " << recipientId << " received no decoded ruled payload";
        bool sawMana = false;
        for (const auto &payload : payloads) {
            for (const auto &event : payload.events()) {
                if (!event.has_mana_pool_updated())
                    continue;
                sawMana = true;
                EXPECT_EQ(event.mana_pool_updated().player_id(), p1->getPlayerId());
                EXPECT_EQ(event.mana_pool_updated().c(), 3u);
            }
        }
        EXPECT_TRUE(sawMana) << route << " recipient " << recipientId << " should retain the public mana marker";
    };
    const auto expectBattlefieldMapSnapshot = [&](const QList<ruled::v1::RuledEventBatch> &payloads,
                                                  int recipientId) {
        ASSERT_FALSE(payloads.isEmpty()) << "reconnect recipient " << recipientId << " received no decoded ruled payload";
        bool sawSnapshot = false;
        bool sawSource = false;
        bool sawActorContribution = false;
        bool sawOpponentContribution = false;
        for (const auto &payload : payloads) {
            for (const auto &event : payload.events()) {
                if (!event.has_battlefield_object_map())
                    continue;
                sawSnapshot = true;
                const auto &entries = event.battlefield_object_map().entries();
                ASSERT_EQ(entries.size(), 3);
                for (const auto &entry : entries) {
                    if (entry.player_id() == p1->getPlayerId() && entry.engine_object_id() == sourceId)
                        sawSource = true;
                    if (entry.player_id() == p1->getPlayerId() && entry.engine_object_id() == announcedTargetId) {
                        sawActorContribution = true;
                        EXPECT_EQ(entry.ordinal(), 1u);
                        EXPECT_EQ(entry.server_card_id(), announcedTarget->getId());
                    }
                    if (entry.player_id() == p2->getPlayerId() && entry.engine_object_id() == opponentTargetId)
                        sawOpponentContribution = true;
                }
            }
        }
        EXPECT_TRUE(sawSnapshot) << "reconnect recipient " << recipientId << " should receive the battlefield snapshot";
        EXPECT_TRUE(sawSource) << "the public source identity should remain in the reconnect snapshot";
        EXPECT_TRUE(sawActorContribution) << "the actor contribution identity should remain in the reconnect snapshot";
        EXPECT_TRUE(sawOpponentContribution) << "the opponent contribution identity should remain in the reconnect snapshot";
    };
    const auto pendingForTransaction = [&](const QList<ruled::v1::RuledEventBatch> &payloads) {
        QList<ruled::v1::PendingAbilityActivation> pendingEntries;
        for (const auto &batch : payloads) {
            for (const auto &entry : batch.legal_by_player()) {
                if (!entry.second.has_pending_ability_activation())
                    continue;
                const auto &pending = entry.second.pending_ability_activation();
                if (pending.transaction_id() == transactionId)
                    pendingEntries.append(pending);
            }
        }
        return pendingEntries;
    };
    const auto expectPublicPendingIdentity = [&](const ruled::v1::PendingAbilityActivation &pending,
                                                 quint64 revision) {
        EXPECT_EQ(pending.transaction_id(), transactionId);
        EXPECT_EQ(pending.revision(), revision);
        EXPECT_EQ(pending.stage(), ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION);
        EXPECT_EQ(pending.source_object_id(), sourceId);
        EXPECT_EQ(pending.source_zone_change_generation(), sourceGeneration);
        EXPECT_EQ(pending.actor_player_id(), p1->getPlayerId());
        EXPECT_EQ(pending.deciding_player_id(), p2->getPlayerId());
        EXPECT_EQ(pending.chosen_opponent_id(), p2->getPlayerId());
        EXPECT_EQ(pending.reserved_object_id(), 901u);
        ASSERT_EQ(pending.announced_targets_size(), 1);
        EXPECT_EQ(pending.announced_targets(0).object_id(), announcedTargetId);
        EXPECT_EQ(pending.announced_targets(0).zone_change_generation(), announcedTargetGeneration);
        EXPECT_EQ(pending.announced_targets(0).group_index(), 0u);
    };
    const auto expectActorAnnouncements = [&](const ruled::v1::PendingAbilityActivation &pending) {
        ASSERT_EQ(pending.cost_selections_size(), 1);
        const auto &selection = pending.cost_selections(0);
        EXPECT_EQ(selection.cost_index(), 2u);
        ASSERT_EQ(selection.selection_case(), ruled::v1::CostSelection::kCounterRemovalGroup);
        ASSERT_EQ(selection.counter_removal_group().contributions_size(), 3);
        const auto &charge = selection.counter_removal_group().contributions(0);
        EXPECT_EQ(charge.object().object_id(), announcedTargetId);
        EXPECT_EQ(charge.object().zone_change_generation(), announcedTargetGeneration);
        EXPECT_EQ(charge.option_id(), 7u);
        EXPECT_EQ(charge.count(), 1u);
        const auto &night = selection.counter_removal_group().contributions(1);
        EXPECT_EQ(night.object().object_id(), announcedTargetId);
        EXPECT_EQ(night.object().zone_change_generation(), announcedTargetGeneration);
        EXPECT_EQ(night.option_id(), 13u);
        EXPECT_EQ(night.count(), 1u);
        const auto &otherCharge = selection.counter_removal_group().contributions(2);
        EXPECT_EQ(otherCharge.object().object_id(), opponentTargetId);
        EXPECT_EQ(otherCharge.object().zone_change_generation(), opponentTargetGeneration);
        EXPECT_EQ(otherCharge.option_id(), 7u);
        EXPECT_EQ(otherCharge.count(), 1u);
        ASSERT_EQ(pending.flex_payments_size(), 2);
        EXPECT_EQ(pending.flex_payments(0).pip_index(), 1u);
        EXPECT_TRUE(pending.flex_payments(0).pay_life());
        EXPECT_EQ(pending.flex_payments(1).pip_index(), 2u);
        EXPECT_FALSE(pending.flex_payments(1).pay_life());
        EXPECT_EQ(pending.flex_payments(1).mana_color(), ruled::v1::MANA_COLOR_WHITE);
    };
    const auto expectNoActorAnnouncements = [](const ruled::v1::PendingAbilityActivation &pending) {
        EXPECT_EQ(pending.cost_selections_size(), 0);
        EXPECT_EQ(pending.flex_payments_size(), 0);
    };
    const auto expectNoOpponentTargetOffers = [](const ruled::v1::PendingAbilityActivation &pending) {
        EXPECT_FALSE(pending.has_target_group());
        EXPECT_EQ(pending.target_candidates_size(), 0);
    };
    const auto expectOpponentTargetOffers = [&](const ruled::v1::PendingAbilityActivation &pending) {
        ASSERT_TRUE(pending.has_target_group());
        EXPECT_TRUE(pending.target_group().chosen_by_opponent());
        ASSERT_EQ(pending.target_group().valid_permanent_ids_size(), 1);
        EXPECT_EQ(pending.target_group().valid_permanent_ids(0), opponentTargetId);
        ASSERT_EQ(pending.target_candidates_size(), 1);
        EXPECT_EQ(pending.target_candidates(0).object_id(), opponentTargetId);
        EXPECT_EQ(pending.target_candidates(0).zone_change_generation(), opponentTargetGeneration);
        EXPECT_EQ(pending.target_candidates(0).group_index(), 1u);
    };
    const auto makeActivationResponse = [&](quint64 revision, bool includeAnnouncements, bool includeTargetOffers) {
        ruled::v1::IpcResponse response;
        response.set_ok(true);
        auto *batch = response.mutable_batch();
        for (Server_Player *seat : seats) {
            auto *pending = (*batch->mutable_legal_by_player())[seat->getPlayerId()].mutable_pending_ability_activation();
            pending->set_transaction_id(transactionId);
            pending->set_revision(revision);
            pending->set_stage(ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION);
            pending->set_source_object_id(sourceId);
            pending->set_source_zone_change_generation(sourceGeneration);
            pending->set_actor_player_id(p1->getPlayerId());
            pending->set_deciding_player_id(p2->getPlayerId());
            pending->set_chosen_opponent_id(p2->getPlayerId());
            pending->set_reserved_object_id(901u);
            auto *announced = pending->add_announced_targets();
            announced->set_object_id(announcedTargetId);
            announced->set_zone_change_generation(announcedTargetGeneration);
            announced->set_group_index(0u);

            if (seat == p1 && includeAnnouncements) {
                auto *selection = pending->add_cost_selections();
                selection->set_cost_index(2u);
                auto *group = selection->mutable_counter_removal_group();
                const auto addContribution = [&](quint32 objectId, quint64 generation, quint32 optionId) {
                    auto *contribution = group->add_contributions();
                    contribution->mutable_object()->set_object_id(objectId);
                    contribution->mutable_object()->set_zone_change_generation(generation);
                    contribution->set_option_id(optionId);
                    contribution->set_count(1u);
                };
                addContribution(announcedTargetId, announcedTargetGeneration, 7u);
                addContribution(announcedTargetId, announcedTargetGeneration, 13u);
                addContribution(opponentTargetId, opponentTargetGeneration, 7u);
                auto *flex = pending->add_flex_payments();
                flex->set_pip_index(1u);
                flex->set_pay_life(true);
                auto *hybrid = pending->add_flex_payments();
                hybrid->set_pip_index(2u);
                hybrid->set_mana_color(ruled::v1::MANA_COLOR_WHITE);
            }
            if (seat == p2 && includeTargetOffers) {
                auto *candidate = pending->add_target_candidates();
                candidate->set_object_id(opponentTargetId);
                candidate->set_zone_change_generation(opponentTargetGeneration);
                candidate->set_group_index(1u);
                pending->mutable_target_group()->add_valid_permanent_ids(opponentTargetId);
                pending->mutable_target_group()->set_chosen_by_opponent(true);
            }
        }
        auto *mana = batch->add_events()->mutable_mana_pool_updated();
        mana->set_player_id(p1->getPlayerId());
        mana->set_c(3u);
        return response;
    };
    const auto expectOrdinaryRecipient = [&](const QList<ruled::v1::RuledEventBatch> &payloads,
                                             int recipientId,
                                             quint64 revision) {
        expectOnlyRecipientLegalEntry(payloads, recipientId, false);
        const auto pendingEntries = pendingForTransaction(payloads);
        ASSERT_EQ(pendingEntries.size(), 1);
        const auto &pending = pendingEntries.first();
        expectPublicPendingIdentity(pending, revision);
        if (recipientId == p1->getPlayerId()) {
            expectActorAnnouncements(pending);
            expectNoOpponentTargetOffers(pending);
        } else if (recipientId == p2->getPlayerId()) {
            expectNoActorAnnouncements(pending);
            expectOpponentTargetOffers(pending);
        } else {
            ASSERT_EQ(recipientId, p3->getPlayerId());
            expectNoActorAnnouncements(pending);
            expectNoOpponentTargetOffers(pending);
        }
    };
    const auto expectOrdinaryRoute = [&](quint64 revision) {
        for (const auto &recipient : recipients) {
            const int recipientId = recipient.player->getPlayerId();
            const auto livePayloads = decodeCapturedPayloads(*recipient.capture);
            expectPublicManaMarker(livePayloads, recipientId, "live ordinary");
            if (recipient.player == spectator) {
                for (const auto &payload : livePayloads)
                    EXPECT_TRUE(payload.legal_by_player().empty());
            } else {
                expectOrdinaryRecipient(livePayloads, recipientId, revision);
            }

            ResponseContainer reconnect(-1);
            game->createGameJoinedEvent(recipient.player, reconnect, true);
            const auto reconnectPayloads = decodeReconnectPayloads(reconnect);
            expectPublicManaMarker(reconnectPayloads, recipientId, "reconnect ordinary");
            if (recipient.player == spectator) {
                for (const auto &payload : reconnectPayloads)
                    EXPECT_TRUE(payload.legal_by_player().empty());
            } else {
                expectOrdinaryRecipient(reconnectPayloads, recipientId, revision);
            }
        }
    };

    ruled::v1::IpcResponse ordinary = makeActivationResponse(2u, true, true);
    clearCaptures();
    game->ruled()->broadcastRuledResponse(ordinary, true);
    expectOrdinaryRoute(2u);

    ruled::v1::IpcResponse nested = makeActivationResponse(3u, false, false);
    auto *nestedBatch = nested.mutable_batch();
    auto *prompt = nestedBatch->mutable_resolution_prompt_state();
    prompt->set_active(true);
    prompt->set_deciding_player_id(p2->getPlayerId());
    prompt->set_resolution_prompt_id(promptId);
    auto *choice = nestedBatch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p2->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
    choice->set_resolution_prompt_id(promptId);
    choice->set_prompt_text("Choose a damage prevention effect.");
    choice->add_candidate_object_ids(opponentTargetId);
    auto *replacement = choice->add_replacement_options();
    replacement->set_application_id(opponentTargetId);
    replacement->set_source_card_name("Hill Giant");
    replacement->set_effect_summary("Prevent the next damage");
    replacement->set_source_object_id(opponentTargetId);
    replacement->set_source_zone_change_generation(opponentTargetGeneration);

    clearCaptures();
    game->ruled()->broadcastRuledResponse(nested, true);
    for (const auto &recipient : recipients) {
        const int recipientId = recipient.player->getPlayerId();
        const auto checkNestedBoundary = [&](const QList<ruled::v1::RuledEventBatch> &payloads) {
            ASSERT_FALSE(payloads.isEmpty()) << "recipient " << recipientId << " received no decoded nested payload";
            if (recipient.player == spectator) {
                expectOnlyRecipientLegalEntry(payloads, recipientId, true);
            } else {
                expectOnlyRecipientLegalEntry(payloads, recipientId, false);
                const auto pendingEntries = pendingForTransaction(payloads);
                ASSERT_EQ(pendingEntries.size(), 1);
                const auto &pending = pendingEntries.first();
                expectPublicPendingIdentity(pending, 3u);
                expectNoActorAnnouncements(pending);
                expectNoOpponentTargetOffers(pending);
            }

            bool sawPromptState = false;
            bool sawChoice = false;
            for (const auto &payload : payloads) {
                if (payload.has_resolution_prompt_state()) {
                    sawPromptState = true;
                    EXPECT_TRUE(payload.resolution_prompt_state().active());
                    EXPECT_EQ(payload.resolution_prompt_state().deciding_player_id(), p2->getPlayerId());
                    EXPECT_EQ(payload.resolution_prompt_state().has_resolution_prompt_id(),
                              recipientId == p2->getPlayerId());
                    EXPECT_EQ(payload.resolution_prompt_state().resolution_prompt_id(),
                              recipientId == p2->getPlayerId() ? promptId : 0u);
                }
                for (const auto &event : payload.events()) {
                    if (!event.has_resolution_choice_required())
                        continue;
                    sawChoice = true;
                    const auto &restoredChoice = event.resolution_choice_required();
                    EXPECT_EQ(restoredChoice.deciding_player_id(), p2->getPlayerId());
                    EXPECT_EQ(restoredChoice.choice_kind(), ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
                    EXPECT_EQ(restoredChoice.resolution_prompt_id(), recipientId == p2->getPlayerId() ? promptId : 0u);
                    EXPECT_EQ(restoredChoice.prompt_text(), "Choose a damage prevention effect.");
                    ASSERT_EQ(restoredChoice.candidate_object_ids_size(), 1);
                    EXPECT_EQ(restoredChoice.candidate_object_ids(0), opponentTargetId);
                    ASSERT_EQ(restoredChoice.replacement_options_size(), 1);
                    EXPECT_EQ(restoredChoice.replacement_options(0).application_id(), opponentTargetId);
                }
            }
            EXPECT_TRUE(sawPromptState) << "the nested resolution prompt remains part of the per-seat projection";
            EXPECT_TRUE(sawChoice) << "the nested resolution choice boundary remains available to each game seat";
        };

        const auto livePayloads = decodeCapturedPayloads(*recipient.capture);
        checkNestedBoundary(livePayloads);
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient.player, reconnect, true);
        const auto reconnectPayloads = decodeReconnectPayloads(reconnect);
        checkNestedBoundary(reconnectPayloads);
    }

    ruled::v1::IpcResponse resumedOrdinary = makeActivationResponse(4u, true, true);
    clearCaptures();
    game->ruled()->broadcastRuledResponse(resumedOrdinary, true);
    expectOrdinaryRoute(4u);

    ruled::v1::IpcResponse cleared;
    cleared.set_ok(true);
    auto *clearedBatch = cleared.mutable_batch();
    auto *clearedPrompt = clearedBatch->mutable_resolution_prompt_state();
    clearedPrompt->set_active(false);
    clearedPrompt->set_deciding_player_id(p2->getPlayerId());
    for (Server_Player *seat : seats)
        (*clearedBatch->mutable_legal_by_player())[seat->getPlayerId()];
    auto *clearMana = clearedBatch->add_events()->mutable_mana_pool_updated();
    clearMana->set_player_id(p1->getPlayerId());
    clearMana->set_c(3u);
    clearCaptures();
    game->ruled()->broadcastRuledResponse(cleared, true);
    for (const auto &recipient : recipients) {
        const auto checkCleared = [&](const QList<ruled::v1::RuledEventBatch> &payloads) {
            ASSERT_FALSE(payloads.isEmpty()) << "recipient " << recipient.player->getPlayerId()
                                               << " received no decoded cleared payload";
            if (recipient.player == spectator) {
                for (const auto &payload : payloads)
                    EXPECT_TRUE(payload.legal_by_player().empty());
            }
            for (const auto &payload : payloads) {
                if (payload.has_resolution_prompt_state())
                    EXPECT_FALSE(payload.resolution_prompt_state().active());
                for (const auto &legalEntry : payload.legal_by_player()) {
                    EXPECT_FALSE(legalEntry.second.has_pending_ability_activation() &&
                                 legalEntry.second.pending_ability_activation().transaction_id() == transactionId)
                        << "the cleared authoritative row must retire the pending activation";
                    if (legalEntry.second.has_pending_ability_activation()) {
                        EXPECT_EQ(legalEntry.second.pending_ability_activation().cost_selections_size(), 0);
                        EXPECT_EQ(legalEntry.second.pending_ability_activation().flex_payments_size(), 0);
                    }
                }
                for (const auto &event : payload.events())
                    EXPECT_FALSE(event.has_resolution_choice_required());
            }
        };
        const auto liveClearedPayloads = decodeCapturedPayloads(*recipient.capture);
        expectPublicManaMarker(liveClearedPayloads, recipient.player->getPlayerId(), "live authoritative clear");
        checkCleared(liveClearedPayloads);
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient.player, reconnect, true);
        const auto reconnectClearedPayloads = decodeReconnectPayloads(reconnect);
        expectBattlefieldMapSnapshot(reconnectClearedPayloads, recipient.player->getPlayerId());
        checkCleared(reconnectClearedPayloads);
    }
}

TEST_F(RuledBatchTest, PresentationReferencesFollowTheirOwningPublicAndPerPlayerSurfaces)
{
    ruled::v1::RuledEventBatch batch;
    auto *stack = batch.add_events()->mutable_stack_pushed();
    stack->set_object_id(700);
    auto *publicPresentation = stack->mutable_primary_presentation();
    publicPresentation->set_card_id("public_card");
    publicPresentation->set_face_id("public_face");
    publicPresentation->set_fallback_text("public fallback");

    auto &privateLegal = (*batch.mutable_legal_by_player())[p1->getPlayerId()];
    auto *handAction = privateLegal.add_hand_actions();
    handAction->set_kind(ruled::v1::HAND_ACTION_CAST_SPELL);
    auto *privatePresentation = handAction->add_modes()->mutable_presentation();
    privatePresentation->set_card_id("private_hand_card");
    privatePresentation->set_fallback_text("private fallback");

    const auto forController = redactFor(batch, p1);
    ASSERT_EQ(forController.events_size(), 1);
    ASSERT_TRUE(forController.events(0).stack_pushed().has_primary_presentation());
    EXPECT_EQ(forController.events(0).stack_pushed().primary_presentation().card_id(), "public_card");
    ASSERT_TRUE(forController.legal_by_player().contains(p1->getPlayerId()));
    ASSERT_EQ(forController.legal_by_player().at(p1->getPlayerId()).hand_actions_size(), 1);
    EXPECT_EQ(forController.legal_by_player().at(p1->getPlayerId()).hand_actions(0).modes(0).presentation().card_id(),
              "private_hand_card");

    const auto forOpponent = redactFor(batch, p2);
    ASSERT_EQ(forOpponent.events_size(), 1);
    EXPECT_EQ(forOpponent.events(0).stack_pushed().primary_presentation().card_id(), "public_card");
    EXPECT_FALSE(forOpponent.legal_by_player().contains(p1->getPlayerId()));
}

TEST_F(RuledBatchTest, PublicLoyaltyXZeroRangeSurvivesRecipientRedaction)
{
    constexpr quint32 sourceOid = 0x6f1u;
    ruled::v1::RuledEventBatch batch;
    auto *view = batch.add_events()->mutable_zone_view()->add_per_player();
    view->set_player_id(p1->getPlayerId());
    auto *object = view->add_battlefield_objects();
    object->set_object_id(sourceOid);
    object->set_zone_change_generation(4);
    auto *ability = object->add_activated_abilities();
    ability->set_ability_index(3);
    ability->set_activatable(true);
    ability->mutable_loyalty_x_choice()->set_min_x(0);
    ability->mutable_loyalty_x_choice()->set_max_x(0);
    ASSERT_TRUE(prepareIdentityBatch(batch));

    const auto findAbility = [sourceOid](const ruled::v1::RuledEventBatch &filtered,
                                         int playerId) -> const ruled::v1::AbilityInfo * {
        for (const auto &event : filtered.events()) {
            if (!event.has_zone_view())
                continue;
            for (const auto &playerView : event.zone_view().per_player()) {
                if (playerView.player_id() != playerId)
                    continue;
                for (const auto &permanent : playerView.battlefield_objects()) {
                    if (permanent.object_id() != sourceOid)
                        continue;
                    for (const auto &entry : permanent.activated_abilities()) {
                        if (entry.ability_index() == 3)
                            return &entry;
                    }
                }
            }
        }
        return nullptr;
    };

    for (Server_AbstractParticipant *recipient : {static_cast<Server_AbstractParticipant *>(p1),
                                                   static_cast<Server_AbstractParticipant *>(p2)}) {
        const auto filtered = redactFor(batch, recipient);
        const auto *forwarded = findAbility(filtered, p1->getPlayerId());
        ASSERT_NE(forwarded, nullptr);
        ASSERT_TRUE(forwarded->has_loyalty_x_choice());
        EXPECT_EQ(forwarded->loyalty_x_choice().min_x(), 0u);
        EXPECT_EQ(forwarded->loyalty_x_choice().max_x(), 0u);
    }
}

TEST_F(RuledBatchTest, HandSourceActivationPublishesRevealAndKeepsCostCandidatesPerPlayer)
{
    ruled::v1::RuledEventBatch batch;
    auto *pending = (*batch.mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_ability_activation();
    pending->set_actor_player_id(p1->getPlayerId());
    pending->set_source_object_id(700);
    pending->set_source_zone(ruled::v1::ABILITY_SOURCE_ZONE_HAND);
    pending->set_return_tapped_creature_cost_index(1);
    auto *candidate = pending->add_return_tapped_creature_candidates();
    candidate->set_object_id(901);
    candidate->set_zone_change_generation(12);

    auto *reveal = batch.add_events()->mutable_active_public_reveal_snapshot()->add_reveals();
    reveal->set_source_object_id(700);
    reveal->set_reveal_id("activation:700:4:1");
    reveal->set_zone_owner_player_id(p1->getPlayerId());
    reveal->set_source_zone(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
    auto *card = reveal->add_cards();
    card->set_object_id(700);
    card->set_zone_change_generation(4);
    card->set_card_id("urban_retreat");
    card->set_card_name("Urban Retreat");

    const auto forActor = redactFor(batch, p1);
    ASSERT_TRUE(forActor.legal_by_player().contains(p1->getPlayerId()));
    const auto &actorPending = forActor.legal_by_player()
                                  .at(p1->getPlayerId())
                                  .pending_ability_activation();
    ASSERT_EQ(actorPending.return_tapped_creature_candidates_size(), 1);
    EXPECT_EQ(actorPending.return_tapped_creature_candidates(0).object_id(), 901u);
    EXPECT_EQ(actorPending.return_tapped_creature_candidates(0).zone_change_generation(), 12u);
    ASSERT_EQ(forActor.events_size(), 1);
    EXPECT_EQ(forActor.events(0).active_public_reveal_snapshot().reveals(0).cards(0).card_name(),
              "Urban Retreat");

    const auto forOpponent = redactFor(batch, p2);
    EXPECT_FALSE(forOpponent.legal_by_player().contains(p1->getPlayerId()));
    ASSERT_EQ(forOpponent.events_size(), 1);
    const auto &publicReveal = forOpponent.events(0).active_public_reveal_snapshot().reveals(0);
    ASSERT_EQ(publicReveal.cards_size(), 1);
    EXPECT_EQ(publicReveal.cards(0).object_id(), 700u);
    EXPECT_EQ(publicReveal.cards(0).zone_change_generation(), 4u);
    EXPECT_EQ(publicReveal.cards(0).card_id(), "urban_retreat");
}

TEST_F(RuledBatchTest, RedactionKeepsOnlyRecipientAuthorizedPrivateData)
{
    ruled::v1::RuledEventBatch batch;
    batch.add_events()->mutable_card_catalog()->add_entries()->set_card_id("secret_deck_card");
    auto *zoneView = batch.add_events()->mutable_zone_view();
    zoneView->set_battlefields_unchanged(true);
    auto *view = zoneView->add_per_player();
    view->set_player_id(1);
    view->add_hand_cards()->set_card_id("secret_hand_card");
    auto *privateLibraryCard = view->add_library_cards();
    privateLibraryCard->set_object_id(901u);
    privateLibraryCard->set_card_id("secret_top_card");
    // The omission marker describes the two concealed fields, so it is concealed with them:
    // a client learning "this player's hand did not change" is a (small) information leak.
    view->set_private_zones_unchanged(true);
    auto *publicHand = view->mutable_public_hand();
    auto *publicHandCard = publicHand->add_cards();
    publicHandCard->set_object_id(902u);
    publicHandCard->set_zone_change_generation(3u);
    publicHandCard->set_card_id("public_hand_card");
    publicHandCard->set_card_name("Revealed Hand Card");
    auto *publicPermanent = view->add_battlefield_objects();
    publicPermanent->set_object_id(101);
    publicPermanent->set_card_id("grizzly_bears");

    auto &p1Legal = (*batch.mutable_legal_by_player())[1];
    p1Legal.add_labels("P1 legal");
    p1Legal.add_affordable_hand_indices(3);
    auto *affordable = p1Legal.add_affordable_objects();
    affordable->set_object_id(901);
    affordable->set_zone_change_generation(8);
    p1Legal.add_attack_requirement_ids(101);
    p1Legal.set_minimum_attack_requirement_count(1);
    auto *playerCap = p1Legal.add_attack_declaration_limits();
    playerCap->set_attacked_player_id(0);
    playerCap->set_maximum_attackers(2);
    p1Legal.add_attack_declaration_limits()->set_maximum_attackers(4);
    auto *opening = p1Legal.mutable_opening();
    opening->set_stage(ruled::v1::OPENING_STAGE_BOTTOM);
    opening->set_deciding_player_id(1);
    opening->set_mulligans_taken(2);
    opening->set_bottom_cards_remaining(1);
    auto *faceUp = p1Legal.add_permanent_actions();
    faceUp->set_kind(ruled::v1::PERMANENT_ACTION_KIND_TURN_FACE_UP);
    faceUp->set_object_id(129u);
    faceUp->set_zone_change_generation(4u);
    faceUp->set_mana_cost("{1}{U}");
    faceUp->add_eligible_restricted_mana_group_ids(7u);
    auto *p1Cast = p1Legal.add_hand_actions();
    p1Cast->set_kind(ruled::v1::HAND_ACTION_CAST_SPELL);
    p1Cast->set_cast_method(ruled::v1::CAST_METHOD_SNEAK);
    for (const auto method : {ruled::v1::CAST_METHOD_NORMAL, ruled::v1::CAST_METHOD_WITHOUT_MANA_COST}) {
        auto *emblemCast = p1Legal.add_hand_actions();
        emblemCast->set_kind(ruled::v1::HAND_ACTION_CAST_SPELL);
        emblemCast->set_hand_index(3);
        emblemCast->set_card_name("Private Expensive Spell");
        emblemCast->set_cast_method(method);
    }
    auto *sneakChoice = p1Cast->mutable_cost_choices()->add_choices();
    sneakChoice->set_kind(ruled::v1::COST_CHOICE_KIND_RETURN_UNBLOCKED_ATTACKER);
    sneakChoice->set_zone(ruled::v1::COST_CHOICE_ZONE_BATTLEFIELD);
    sneakChoice->add_candidate_ids(7);
    auto *sneakCandidate = sneakChoice->add_candidate_objects()->mutable_object();
    sneakCandidate->set_object_id(7);
    sneakCandidate->set_zone_change_generation(9);
    auto *counterChoice = (*p1Legal.mutable_cost_choices_by_ability())[101].add_choices();
    counterChoice->set_kind(ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS);
    auto *counterRemoval = counterChoice->mutable_counter_removal();
    counterRemoval->mutable_source()->set_object_id(101);
    counterRemoval->mutable_source()->set_zone_change_generation(4);
    counterRemoval->set_count(1);
    counterRemoval->add_options()->set_option_id(3);
    auto *selectedCounterChoice = (*p1Legal.mutable_cost_choices_by_ability())[193].add_choices();
    selectedCounterChoice->set_kind(ruled::v1::COST_CHOICE_KIND_REMOVE_COUNTERS);
    selectedCounterChoice->set_zone(ruled::v1::COST_CHOICE_ZONE_BATTLEFIELD);
    selectedCounterChoice->add_candidate_ids(102);
    auto *selectedCounterCandidate = selectedCounterChoice->add_candidate_objects();
    selectedCounterCandidate->mutable_object()->set_object_id(102);
    selectedCounterCandidate->mutable_object()->set_zone_change_generation(6);
    selectedCounterCandidate->set_contribution(2);
    auto *selectedCounterRemoval = selectedCounterChoice->mutable_counter_removal();
    selectedCounterRemoval->set_count(1);
    selectedCounterRemoval->add_options()->set_option_id(1);
    auto *aggregateChoice = (*p1Legal.mutable_cost_choices_by_ability())[178].add_choices();
    aggregateChoice->set_kind(ruled::v1::COST_CHOICE_KIND_EXILE);
    aggregateChoice->set_zone(ruled::v1::COST_CHOICE_ZONE_GRAVEYARD);
    aggregateChoice->mutable_aggregate_minimum()->set_minimum(3);
    aggregateChoice->mutable_aggregate_minimum()->set_contribution_kind(
        ruled::v1::OBJECT_CONTRIBUTION_KIND_MANA_VALUE);
    auto *aggregateCandidate = aggregateChoice->add_candidate_objects();
    aggregateCandidate->mutable_object()->set_object_id(501);
    aggregateCandidate->mutable_object()->set_zone_change_generation(8);
    aggregateCandidate->set_contribution(2);
    auto *p1Reduction = (*p1Legal.mutable_valid_targets_by_hand_slot())[0].add_targeted_cost_reduction_applications();
    p1Reduction->set_application_id(701);
    p1Reduction->set_generic_mana(3);
    p1Reduction->add_qualifying_targets()->set_object_id(101);
    auto *p1Block = p1Legal.add_legal_block_pairs();
    p1Block->set_blocker_id(101);
    p1Block->set_attacker_id(201);
    auto *p1Ability = p1Legal.add_zone_ability_actions();
    p1Ability->set_source_zone(ruled::v1::ABILITY_SOURCE_ZONE_HAND);
    p1Ability->set_object_id(301);
    p1Ability->set_card_name("Shepherding Spirits");
    p1Ability->mutable_ability()->set_text("Plainscycling {2}");
    auto *p1ExilePermission = p1Legal.add_exile_play_permission_groups();
    p1ExilePermission->set_group_id(41);
    p1ExilePermission->set_source_label("Clockwork Percussionist");
    p1ExilePermission->add_object_ids(401);
    auto &p2Legal = (*batch.mutable_legal_by_player())[2];
    p2Legal.add_labels("P2 legal");
    p2Legal.mutable_opening()->set_stage(ruled::v1::OPENING_STAGE_BOTTOM);
    p2Legal.mutable_opening()->set_deciding_player_id(1);
    auto *p2Cast = p2Legal.add_hand_actions();
    p2Cast->set_kind(ruled::v1::HAND_ACTION_CAST_SPELL);
    p2Cast->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    auto *p2Choice = p2Cast->mutable_cost_choices()->add_choices();
    p2Choice->set_zone(ruled::v1::COST_CHOICE_ZONE_HAND);
    p2Choice->add_candidate_ids(9);
    auto *p2Reduction = (*p2Legal.mutable_valid_targets_by_hand_slot())[0].add_targeted_cost_reduction_applications();
    p2Reduction->set_application_id(702);
    p2Reduction->set_generic_mana(4);
    p2Reduction->add_qualifying_targets()->set_object_id(102);
    auto *p2Block = p2Legal.add_legal_block_pairs();
    p2Block->set_blocker_id(102);
    p2Block->set_attacker_id(202);
    auto *p2Ability = p2Legal.add_zone_ability_actions();
    p2Ability->set_source_zone(ruled::v1::ABILITY_SOURCE_ZONE_HAND);
    p2Ability->set_object_id(302);
    p2Ability->set_card_name("Daggermaw Megalodon");
    p2Ability->mutable_ability()->set_text("Islandcycling {2}");
    auto *p2ExilePermission = p2Legal.add_exile_play_permission_groups();
    p2ExilePermission->set_group_id(42);
    p2ExilePermission->set_source_label("Impossible Inferno");
    p2ExilePermission->add_object_ids(402);
    auto *handMap = batch.add_events()->mutable_hand_slot_map();
    handMap->add_entries()->set_player_id(1);
    handMap->add_entries()->set_player_id(2);

    auto *privateLog = batch.add_events()->mutable_log();
    privateLog->set_text("P1 only");
    privateLog->set_visible_to_player_id(1);
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_HAND_CARDS);
    choice->set_prompt_text("Choose a secret card");
    choice->add_candidate_object_ids(42);
    choice->add_candidate_card_ids("secret_hand_card");
    choice->add_candidate_names("Secret Hand Card");

    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    const auto forSpectator = redactFor(batch, spectator);
    EXPECT_TRUE(forSpectator.legal_by_player().empty());

    const auto forP1 = redactFor(batch, p1);
    ASSERT_EQ(forP1.legal_by_player_size(), 1);
    EXPECT_TRUE(forP1.legal_by_player().contains(1));
    const auto &combatLegal = forP1.legal_by_player().at(1);
    ASSERT_EQ(combatLegal.attack_requirement_ids_size(), 1);
    EXPECT_EQ(combatLegal.minimum_attack_requirement_count(), 1u);
    ASSERT_EQ(combatLegal.attack_declaration_limits_size(), 2);
    EXPECT_TRUE(combatLegal.attack_declaration_limits(0).has_attacked_player_id());
    EXPECT_EQ(combatLegal.attack_declaration_limits(0).attacked_player_id(), 0);
    EXPECT_EQ(combatLegal.attack_declaration_limits(0).maximum_attackers(), 2u);
    EXPECT_FALSE(combatLegal.attack_declaration_limits(1).has_attacked_player_id());
    EXPECT_EQ(combatLegal.attack_declaration_limits(1).maximum_attackers(), 4u);
    EXPECT_EQ(forP1.legal_by_player().at(1).opening().SerializeAsString(), opening->SerializeAsString());
    ASSERT_EQ(forP1.legal_by_player().at(1).permanent_actions_size(), 1);
    const auto &privateAction = forP1.legal_by_player().at(1).permanent_actions(0);
    EXPECT_EQ(privateAction.object_id(), 129u);
    EXPECT_EQ(privateAction.zone_change_generation(), 4u);
    EXPECT_EQ(privateAction.mana_cost(), "{1}{U}");
    ASSERT_EQ(privateAction.eligible_restricted_mana_group_ids_size(), 1);
    EXPECT_EQ(privateAction.eligible_restricted_mana_group_ids(0), 7u);
    const auto &privateSneak = forP1.legal_by_player().at(1).hand_actions(0);
    ASSERT_EQ(forP1.legal_by_player().at(1).hand_actions_size(), 3);
    EXPECT_EQ(forP1.legal_by_player().at(1).hand_actions(1).cast_method(), ruled::v1::CAST_METHOD_NORMAL);
    EXPECT_EQ(forP1.legal_by_player().at(1).hand_actions(2).cast_method(), ruled::v1::CAST_METHOD_WITHOUT_MANA_COST);
    EXPECT_EQ(privateSneak.cast_method(), ruled::v1::CAST_METHOD_SNEAK);
    EXPECT_EQ(privateSneak.cost_choices().choices(0).kind(),
              ruled::v1::COST_CHOICE_KIND_RETURN_UNBLOCKED_ATTACKER);
    EXPECT_EQ(privateSneak.cost_choices().choices(0).candidate_ids(0), 7u);
    EXPECT_EQ(privateSneak.cost_choices().choices(0).candidate_objects(0).object().zone_change_generation(), 9u);
    const auto &privateCounters =
        forP1.legal_by_player().at(1).cost_choices_by_ability().at(101).choices(0).counter_removal();
    EXPECT_EQ(privateCounters.source().zone_change_generation(), 4u);
    ASSERT_EQ(privateCounters.options_size(), 1);
    EXPECT_EQ(privateCounters.options(0).option_id(), 3u);
    const auto &privateSelectedCounters =
        forP1.legal_by_player().at(1).cost_choices_by_ability().at(193).choices(0);
    EXPECT_FALSE(privateSelectedCounters.counter_removal().has_source());
    ASSERT_EQ(privateSelectedCounters.candidate_objects_size(), 1);
    EXPECT_EQ(privateSelectedCounters.candidate_objects(0).object().object_id(), 102u);
    EXPECT_EQ(privateSelectedCounters.candidate_objects(0).object().zone_change_generation(), 6u);
    EXPECT_EQ(privateSelectedCounters.candidate_objects(0).contribution(), 2);
    const auto &privateAggregate =
        forP1.legal_by_player().at(1).cost_choices_by_ability().at(178).choices(0);
    EXPECT_EQ(privateAggregate.aggregate_minimum().minimum(), 3u);
    EXPECT_EQ(privateAggregate.candidate_objects(0).object().zone_change_generation(), 8u);
    EXPECT_EQ(privateAggregate.candidate_objects(0).contribution(), 2);
    EXPECT_EQ(forP1.legal_by_player()
                  .at(1)
                  .valid_targets_by_hand_slot()
                  .at(0)
                  .targeted_cost_reduction_applications(0)
                  .application_id(),
              701u);
    ASSERT_EQ(forP1.legal_by_player().at(1).legal_block_pairs_size(), 1);
    EXPECT_EQ(forP1.legal_by_player().at(1).legal_block_pairs(0).blocker_id(), 101u);
    ASSERT_EQ(forP1.legal_by_player().at(1).zone_ability_actions_size(), 1);
    EXPECT_EQ(forP1.legal_by_player().at(1).zone_ability_actions(0).card_name(), "Shepherding Spirits");
    ASSERT_EQ(forP1.legal_by_player().at(1).exile_play_permission_groups_size(), 1);
    EXPECT_EQ(forP1.legal_by_player().at(1).exile_play_permission_groups(0).object_ids(0), 401u);
    const auto forP2 = redactFor(batch, p2);
    ASSERT_EQ(forP2.legal_by_player_size(), 1);
    EXPECT_TRUE(forP2.legal_by_player().contains(2));
    EXPECT_EQ(forP1.legal_by_player().at(1).affordable_hand_indices(0), 3u);
    EXPECT_EQ(forP1.legal_by_player().at(1).affordable_objects(0).object_id(), 901u);
    EXPECT_EQ(forP1.legal_by_player().at(1).affordable_objects(0).zone_change_generation(), 8u);
    EXPECT_EQ(forP2.legal_by_player().at(2).affordable_hand_indices_size(), 0);
    EXPECT_EQ(forP2.legal_by_player().at(2).affordable_objects_size(), 0);
    EXPECT_EQ(forP2.legal_by_player().at(2).attack_requirement_ids_size(), 0);
    EXPECT_EQ(forP2.legal_by_player().at(2).minimum_attack_requirement_count(), 0u);
    EXPECT_EQ(forP2.legal_by_player().at(2).attack_declaration_limits_size(), 0);
    EXPECT_EQ(forP2.legal_by_player().at(2).opening().bottom_cards_remaining(), 0u);
    EXPECT_FALSE(forP2.legal_by_player().at(2).opening().can_keep());
    EXPECT_TRUE(forP2.legal_by_player().at(2).cost_choices_by_ability().empty());
    EXPECT_EQ(forP2.legal_by_player().at(2).permanent_actions_size(), 0);
    EXPECT_EQ(forP2.legal_by_player().at(2).hand_actions(0).cost_choices().choices(0).candidate_ids(0), 9u);
    EXPECT_EQ(forP2.legal_by_player()
                  .at(2)
                  .valid_targets_by_hand_slot()
                  .at(0)
                  .targeted_cost_reduction_applications(0)
                  .application_id(),
              702u);
    ASSERT_EQ(forP2.legal_by_player().at(2).legal_block_pairs_size(), 1);
    EXPECT_EQ(forP2.legal_by_player().at(2).legal_block_pairs(0).blocker_id(), 102u);
    ASSERT_EQ(forP2.legal_by_player().at(2).zone_ability_actions_size(), 1);
    EXPECT_EQ(forP2.legal_by_player().at(2).zone_ability_actions(0).card_name(), "Daggermaw Megalodon");
    ASSERT_EQ(forP2.legal_by_player().at(2).exile_play_permission_groups_size(), 1);
    EXPECT_EQ(forP2.legal_by_player().at(2).exile_play_permission_groups(0).object_ids(0), 402u);

    for (const auto *redacted : {&forP1, &forP2}) {
        EXPECT_TRUE(std::none_of(redacted->events().begin(), redacted->events().end(),
                                 [](const auto &event) { return event.has_card_catalog(); }));
        const auto zoneIt = std::find_if(redacted->events().begin(), redacted->events().end(),
                                         [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(zoneIt, redacted->events().end());
        const auto &redactedView = zoneIt->zone_view().per_player(0);
        EXPECT_TRUE(zoneIt->zone_view().battlefields_unchanged());
        EXPECT_EQ(redactedView.hand_cards_size(), 0);
        EXPECT_EQ(redactedView.library_cards_size(), 0);
        EXPECT_FALSE(redactedView.private_zones_unchanged());
        ASSERT_TRUE(redactedView.has_public_hand());
        ASSERT_EQ(redactedView.public_hand().cards_size(), 1);
        EXPECT_EQ(redactedView.public_hand().cards(0).object_id(), 902u);
        EXPECT_EQ(redactedView.public_hand().cards(0).zone_change_generation(), 3u);
        EXPECT_EQ(redactedView.public_hand().cards(0).card_id(), "public_hand_card");
        EXPECT_EQ(redactedView.public_hand().cards(0).card_name(), "Revealed Hand Card");
        ASSERT_EQ(redactedView.battlefield_objects_size(), 1);
        EXPECT_EQ(redactedView.battlefield_objects(0).object_id(), 101u);
    }

    const auto p1ChoiceIt = std::find_if(forP1.events().begin(), forP1.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1ChoiceIt, forP1.events().end());
    EXPECT_EQ(p1ChoiceIt->resolution_choice_required().candidate_object_ids_size(), 1);
    const auto p2ChoiceIt = std::find_if(forP2.events().begin(), forP2.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2ChoiceIt, forP2.events().end());
    EXPECT_EQ(p2ChoiceIt->resolution_choice_required().candidate_object_ids_size(), 0);
    EXPECT_EQ(p2ChoiceIt->resolution_choice_required().prompt_text(), "Opponent is making a resolution choice.");

    EXPECT_TRUE(std::any_of(forP1.events().begin(), forP1.events().end(),
                            [](const auto &event) { return event.has_log() && event.log().text() == "P1 only"; }));
    EXPECT_TRUE(
        std::none_of(forP2.events().begin(), forP2.events().end(), [](const auto &event) { return event.has_log(); }));
}

TEST_F(RuledBatchTest, ReconnectRestoresLiveAbilityCopiesBeforeTheirPendingChoice)
{
    ruled::v1::IpcResponse announced;
    auto *batch = announced.mutable_batch();
    auto *original = batch->add_events()->mutable_stack_pushed();
    original->set_object_id(900u);
    original->set_description("Voltaic Key");
    original->set_ability_controller_player_id(p1->getPlayerId());
    original->mutable_ability_source()->set_object_id(800u);
    original->mutable_ability_source()->set_zone_change_generation(4u);
    auto *copy = batch->add_events()->mutable_stack_pushed();
    copy->CopyFrom(*original);
    copy->set_object_id(901u);
    copy->set_is_copy(true);
    copy->set_copy_source_object_id(900u);
    auto *retired = batch->add_events()->mutable_stack_pushed();
    retired->CopyFrom(*copy);
    retired->set_object_id(902u);
    auto *parent = batch->add_events()->mutable_stack_pushed();
    parent->set_object_id(903u);
    parent->set_description("Rings of Brighthearth");
    parent->set_is_triggered(true);
    parent->set_ability_controller_player_id(p1->getPlayerId());
    auto *view = batch->add_events()->mutable_zone_view()->add_per_player();
    view->set_player_id(p1->getPlayerId());
    auto *source = view->add_battlefield_objects();
    source->set_object_id(800u);
    source->set_zone_change_generation(4u);
    source->set_card_id("voltaic_key");
    updatePendingResolutionChoiceCache(announced);

    ruled::v1::IpcResponse pending;
    pending.mutable_batch()->add_events()->mutable_stack_resolved()->set_object_id(902u);
    auto *choice = pending.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_TARGET_OBJECTS);
    choice->set_source_object_id(903u);
    choice->set_prompt_text("Keep or change the target.");
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(800u);
    choice->add_candidate_card_ids("voltaic_key");
    choice->add_candidate_names("Voltaic Key");
    updatePendingResolutionChoiceCache(pending);
    ASSERT_TRUE(hasCachedResolutionChoice());

    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        std::vector<quint32> stackIds;
        int lastPush = -1;
        int pendingChoice = -1;
        bool hasCurrentSourceView = false;
        for (int i = 0; i < restored.events_size(); ++i) {
            const auto &event = restored.events(i);
            if (event.has_stack_pushed()) {
                const auto &pushed = event.stack_pushed();
                stackIds.push_back(pushed.object_id());
                lastPush = i;
                ASSERT_TRUE(pushed.has_ability_controller_player_id());
                EXPECT_EQ(pushed.ability_controller_player_id(), p1->getPlayerId());
                if (pushed.object_id() != 903u) {
                    ASSERT_TRUE(pushed.has_ability_source());
                    EXPECT_EQ(pushed.ability_source().object_id(), 800u);
                    EXPECT_EQ(pushed.ability_source().zone_change_generation(), 4u);
                }
            } else if (event.has_resolution_choice_required()) {
                pendingChoice = i;
            } else if (event.has_zone_view()) {
                for (const auto &player : event.zone_view().per_player()) {
                    for (const auto &object : player.battlefield_objects()) {
                        hasCurrentSourceView |= object.object_id() == 800u && object.zone_change_generation() == 4u;
                    }
                }
            }
        }
        EXPECT_EQ(stackIds, (std::vector<quint32>{900u, 901u, 903u}));
        EXPECT_GE(lastPush, 0);
        ASSERT_TRUE(restored.has_resolution_prompt_state());
        EXPECT_TRUE(restored.resolution_prompt_state().active());
        EXPECT_EQ(restored.resolution_prompt_state().has_resolution_prompt_id(), recipient == p1);
        if (recipient == p1)
            EXPECT_GT(pendingChoice, lastPush) << "a restored copy must not clear the live target prompt";
        EXPECT_TRUE(hasCurrentSourceView);
    }
}

TEST_F(RuledBatchTest, ReconnectReplaysAStackObjectWithItsChangedTargets)
{
    ruled::v1::IpcResponse seed;
    for (quint32 oid : {900u, 901u}) {
        auto *push = seed.mutable_batch()->add_events()->mutable_stack_pushed();
        push->set_object_id(oid);
        push->set_description("Ability");
        push->set_ability_annotation("Ability text");
        auto *target = push->add_targets();
        target->set_object_id(p1->getPlayerId());
        target->set_kind(ruled::v1::TARGET_REF_KIND_PLAYER);
    }
    updatePendingResolutionChoiceCache(seed);
    ruled::v1::IpcResponse change;
    auto *changed = change.mutable_batch()->add_events()->mutable_stack_targets_changed();
    changed->set_object_id(900u);
    auto *target = changed->add_targets();
    target->set_object_id(p2->getPlayerId());
    target->set_kind(ruled::v1::TARGET_REF_KIND_PLAYER);
    updatePendingResolutionChoiceCache(change);

    ResponseContainer reconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, reconnect);
    ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
    const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
    ASSERT_NE(container, nullptr);
    ruled::v1::RuledEventBatch restored;
    ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    QHash<quint32, int> targets;
    for (const auto &event : restored.events()) {
        if (event.has_stack_pushed() && event.stack_pushed().targets_size() == 1)
            targets.insert(event.stack_pushed().object_id(), static_cast<int>(event.stack_pushed().targets(0).object_id()));
    }
    EXPECT_EQ(targets, (QHash<quint32, int>{{900u, p2->getPlayerId()}, {901u, p1->getPlayerId()}}));
}

TEST_F(RuledBatchTest, ReconnectStackReplayRetiresAllEngineExitEventsAndEmptyStack)
{
    ruled::v1::IpcResponse seed;
    for (quint32 oid : {900u, 901u, 902u, 903u, 904u}) {
        auto *push = seed.mutable_batch()->add_events()->mutable_stack_pushed();
        push->set_object_id(oid);
        push->set_description("Ability");
        push->set_ability_annotation("Ability text");
        push->set_ability_controller_player_id(p1->getPlayerId());
    }
    updatePendingResolutionChoiceCache(seed);
    ruled::v1::IpcResponse exits;
    exits.mutable_batch()->add_events()->mutable_stack_resolved()->set_object_id(900u);
    exits.mutable_batch()->add_events()->mutable_stack_object_countered()->set_object_id(901u);
    exits.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(902u);
    exits.mutable_batch()->add_events()->mutable_permanent_moved()->set_object_id(903u);
    updatePendingResolutionChoiceCache(exits);

    ResponseContainer reconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, reconnect);
    ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
    const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
    ASSERT_NE(container, nullptr);
    ruled::v1::RuledEventBatch restored;
    ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    EXPECT_TRUE(restored.replace_stack_presentation());
    std::vector<quint32> remaining;
    for (const auto &event : restored.events()) {
        if (event.has_stack_pushed())
            remaining.push_back(event.stack_pushed().object_id());
    }
    EXPECT_EQ(remaining, (std::vector<quint32>{904u}));

    ruled::v1::IpcResponse newPhase;
    newPhase.mutable_batch()->add_events()->mutable_phase_changed()->set_phase_id(ruled::v1::PHASE_ID_MAIN1);
    updatePendingResolutionChoiceCache(newPhase);
    ResponseContainer emptyReconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, emptyReconnect);
    ASSERT_EQ(emptyReconnect.getPostResponseQueue().size(), 1);
    const auto *emptyContainer =
        dynamic_cast<const GameEventContainer *>(emptyReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(emptyContainer, nullptr);
    ruled::v1::RuledEventBatch empty;
    ASSERT_TRUE(empty.ParseFromString(emptyContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    EXPECT_TRUE(empty.replace_stack_presentation());
    EXPECT_TRUE(std::none_of(empty.events().begin(), empty.events().end(),
                             [](const auto &event) { return event.has_stack_pushed(); }));
}

TEST_F(RuledBatchTest, CounterAllocationOffersAreActorPrivateAndAnnouncedSharesReconnectPublicly)
{
    // Synthetic engine response through the real relay and two serialized recipient interfaces.
    // This is a protocol contract test, not a sidecar or GUI acceptance run.
    seedCardCatalog({"Grizzly Bears", "Island", "Hill Giant"});
    ASSERT_NE(addCardToTable(p1, QStringLiteral("Island")), nullptr);
    ASSERT_NE(addCardToTable(p1, QStringLiteral("Grizzly Bears")), nullptr);
    ASSERT_NE(addCardToTable(p2, QStringLiteral("Hill Giant")), nullptr);
    ruled::v1::IpcResponse offer;
    offer.set_ok(true);
    offer.mutable_batch()->add_events()->mutable_priority_changed()->set_player_id(p1->getPlayerId());
    auto *zone = offer.mutable_batch()->add_events()->mutable_zone_view();
    auto first = buildPerPlayerView(p1, {800u, 801u}, {false, false});
    first.mutable_battlefield_objects(0)->set_zone_change_generation(4u);
    first.mutable_battlefield_objects(1)->set_zone_change_generation(5u);
    auto second = buildPerPlayerView(p2, {802u}, {false});
    second.mutable_battlefield_objects(0)->set_zone_change_generation(6u);
    *zone->add_per_player() = first;
    *zone->add_per_player() = second;
    ASSERT_TRUE(callBatchApply(offer).zoneViewApplied);
    auto &legal = (*offer.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()];
    auto &targets = (*legal.mutable_valid_targets_by_ability())[quint64{800} << 32];
    targets.mutable_counter_allocation()->set_fixed_total(3u);
    targets.mutable_counter_allocation()->set_group_index(0u);
    auto *group = targets.add_groups();
    group->set_group_index(0u);
    group->set_min(0u);
    group->set_max(3u);
    for (int index = 0; index < 2; ++index) {
        group->add_valid_permanent_ids(801u + index);
        auto *candidate = group->add_valid_permanent_targets();
        candidate->set_object_id(801u + index);
        candidate->set_zone_change_generation(5u + index);
    }
    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    p2->setUserInterface(p2Capture.get());
    const auto appendPayloads = [](const GameEventContainer &container,
                                    QList<ruled::v1::RuledEventBatch> &payloads) {
        for (const auto &event : container.event_list()) {
            if (!event.HasExtension(Event_RuledPayload::ext))
                continue;
            ruled::v1::RuledEventBatch batch;
            ASSERT_TRUE(batch.ParseFromString(event.GetExtension(Event_RuledPayload::ext).payload()));
            payloads.append(batch);
        }
    };
    const auto decodeCapture = [&](const CapturingTestUserInterface &capture) {
        QList<ruled::v1::RuledEventBatch> payloads;
        for (const auto &container : capture.gameEvents)
            appendPayloads(container, payloads);
        return payloads;
    };
    const auto decodeReconnect = [&](Server_Player *recipient) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient, reconnect, true);
        QList<ruled::v1::RuledEventBatch> payloads;
        for (const auto &queued : reconnect.getPostResponseQueue()) {
            const auto *container = dynamic_cast<const GameEventContainer *>(queued.second);
            if (container)
                appendPayloads(*container, payloads);
        }
        return payloads;
    };
    const auto expectOffer = [&](const QList<ruled::v1::RuledEventBatch> &payloads, bool actor, bool restored = true) {
        ASSERT_FALSE(payloads.isEmpty());
        bool sawAllocation = false;
        for (const auto &payload : payloads) {
            for (const auto &entry : payload.legal_by_player()) {
                EXPECT_EQ(entry.first, actor ? p1->getPlayerId() : p2->getPlayerId());
                for (const auto &ability : entry.second.valid_targets_by_ability()) {
                    ASSERT_TRUE(actor && restored) << "counter offer leaked or an unsubmitted draft was restored";
                    ASSERT_TRUE(ability.second.has_counter_allocation());
                    sawAllocation = true;
                    EXPECT_EQ(ability.first, quint64{800} << 32);
                    EXPECT_EQ(ability.second.counter_allocation().fixed_total(), 3u);
                    EXPECT_EQ(ability.second.counter_allocation().group_index(), 0u);
                    ASSERT_EQ(ability.second.groups_size(), 1);
                    const auto &offered = ability.second.groups(0);
                    ASSERT_EQ(offered.valid_permanent_targets_size(), 2);
                    for (int index = 0; index < 2; ++index) {
                        EXPECT_EQ(offered.valid_permanent_ids(index), 801u + index);
                        EXPECT_EQ(offered.valid_permanent_targets(index).object_id(), 801u + index);
                        EXPECT_EQ(offered.valid_permanent_targets(index).zone_change_generation(), 5u + index);
                    }
                }
            }
        }
        EXPECT_EQ(sawAllocation, actor && restored);
    };
    game->ruled()->broadcastRuledResponse(offer, true);
    { SCOPED_TRACE("actor live offer"); expectOffer(decodeCapture(*p1Capture), true); }
    { SCOPED_TRACE("observer live offer"); expectOffer(decodeCapture(*p2Capture), false); }
    // An unsubmitted ordinary draft is local. Existing idle reconnect does not restore it.
    { SCOPED_TRACE("actor reconnect before announcement"); expectOffer(decodeReconnect(p1), true, false); }
    { SCOPED_TRACE("observer reconnect offer"); expectOffer(decodeReconnect(p2), false); }

    ruled::v1::RuledCommand command;
    auto *activation = command.mutable_activate_ability();
    activation->set_source_object_id(800u);
    activation->set_expected_zone_change_generation(4u);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    committed.mutable_batch()->add_events()->mutable_priority_changed()->set_player_id(p1->getPlayerId());
    auto *push = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    push->set_object_id(900u);
    push->set_ability_controller_player_id(p1->getPlayerId());
    push->set_description("Prepared counter distribution");
    push->set_ability_annotation("Distribute three counters");
    for (int index = 0; index < 2; ++index) {
        auto *target = push->add_targets();
        target->set_object_id(801u + index);
        target->set_kind(ruled::v1::TARGET_REF_KIND_PERMANENT);
        target->set_group_index(0u);
        target->set_expected_zone_change_generation(5u + index);
        target->set_counter_amount(2u - index);
        *activation->add_targets() = *target;
    }
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
    EXPECT_EQ(command.activate_ability().source_object_id(), 800u);
    for (int index = 0; index < 2; ++index) {
        const auto &target = command.activate_ability().targets(index);
        EXPECT_EQ(target.object_id(), 801u + index);
        EXPECT_EQ(target.expected_zone_change_generation(), 5u + index);
        EXPECT_EQ(target.counter_amount(), 2u - index);
    }
    p1Capture->gameEvents.clear();
    p2Capture->gameEvents.clear();
    game->ruled()->broadcastRuledResponse(committed, true);
    const auto expectStack = [&](const QList<ruled::v1::RuledEventBatch> &payloads, int recipient) {
        ASSERT_FALSE(payloads.isEmpty());
        int pushes = 0;
        for (const auto &payload : payloads) {
            for (const auto &entry : payload.legal_by_player()) {
                EXPECT_EQ(entry.first, recipient);
                EXPECT_TRUE(entry.second.valid_targets_by_ability().empty());
            }
            for (const auto &event : payload.events()) {
                if (!event.has_stack_pushed())
                    continue;
                ++pushes;
                const auto &published = event.stack_pushed();
                ASSERT_EQ(published.targets_size(), 2);
                for (int index = 0; index < 2; ++index) {
                    const auto &target = published.targets(index);
                    EXPECT_EQ(target.object_id(), 801u + index);
                    EXPECT_EQ(target.kind(), ruled::v1::TARGET_REF_KIND_PERMANENT);
                    EXPECT_EQ(target.group_index(), 0u);
                    EXPECT_TRUE(target.has_expected_zone_change_generation());
                    EXPECT_EQ(target.expected_zone_change_generation(), 5u + index);
                    EXPECT_EQ(target.counter_amount(), 2u - index);
                    EXPECT_EQ(target.damage_amount(), 0u);
                }
            }
        }
        EXPECT_EQ(pushes, 1);
    };
    expectStack(decodeCapture(*p1Capture), p1->getPlayerId());
    expectStack(decodeCapture(*p2Capture), p2->getPlayerId());
    expectStack(decodeReconnect(p1), p1->getPlayerId());
    expectStack(decodeReconnect(p2), p2->getPlayerId());
}

TEST_F(RuledBatchTest, TargetedEmblemOfferAndIdlePublicStateSurviveRecipientReconnect)
{
    // Synthetic engine responses through the real relay and serialized interfaces, not a GUI run.
    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    p2->setUserInterface(p2Capture.get());
    const auto append = [](const GameEventContainer &container, QList<ruled::v1::RuledEventBatch> &out) {
        for (const auto &event : container.event_list()) {
            if (event.HasExtension(Event_RuledPayload::ext)) {
                ruled::v1::RuledEventBatch batch;
                ASSERT_TRUE(batch.ParseFromString(event.GetExtension(Event_RuledPayload::ext).payload()));
                out.append(batch);
            }
        }
    };
    const auto live = [&](const CapturingTestUserInterface &capture) {
        QList<ruled::v1::RuledEventBatch> out;
        for (const auto &container : capture.gameEvents)
            append(container, out);
        return out;
    };
    const auto reconnect = [&](Server_Player *recipient) {
        ResponseContainer response(-1);
        game->createGameJoinedEvent(recipient, response, true);
        QList<ruled::v1::RuledEventBatch> out;
        for (const auto &queued : response.getPostResponseQueue()) {
            if (const auto *container = dynamic_cast<const GameEventContainer *>(queued.second))
                append(*container, out);
        }
        return out;
    };
    const auto snapshot = [&](bool emblem, int poison) {
        ruled::v1::IpcResponse response;
        response.set_ok(true);
        auto *zone = response.mutable_batch()->add_events()->mutable_zone_view();
        auto first = buildPerPlayerView(p1, {}, {});
        if (emblem) {
            auto *marker = first.add_static_emblems();
            marker->set_object_id(9001u);
            marker->set_display_name("Synthetic Targeted Poison Emblem");
        }
        *zone->add_per_player() = first;
        auto second = buildPerPlayerView(p2, {}, {});
        auto *counter = second.add_player_counters();
        counter->set_name("poison");
        counter->set_count(poison);
        *zone->add_per_player() = second;
        return response;
    };
    auto waiting = snapshot(true, 0);
    auto *choice = waiting.mutable_batch()->add_events()->mutable_trigger_needs_target();
    choice->set_source_permanent_id(9001u);
    choice->set_source_zone_change_generation(0u);
    choice->set_controller_player_id(p1->getPlayerId());
    choice->set_ability_text("Target opponent gets two poison counters.");
    auto *group = choice->mutable_targets()->add_groups();
    group->set_min(1u);
    group->set_max(1u);
    group->add_valid_player_ids(static_cast<quint32>(p2->getPlayerId()));
    ASSERT_TRUE(callBatchApply(waiting).zoneViewApplied);
    game->ruled()->broadcastRuledResponse(waiting, true);
    const auto expectOffer = [&](const QList<ruled::v1::RuledEventBatch> &payloads, bool actor, int expectedIndex) {
        int offers = 0;
        for (const auto &batch : payloads) {
            for (const auto &event : batch.events()) {
                if (!event.has_trigger_needs_target())
                    continue;
                ++offers;
                const auto &offer = event.trigger_needs_target();
                EXPECT_EQ(offer.source_permanent_id(), 9001u);
                EXPECT_EQ(offer.controller_player_id(), p1->getPlayerId());
                EXPECT_EQ(offer.ability_index(), expectedIndex);
                EXPECT_FALSE(offer.may_decline());
                EXPECT_EQ(offer.has_targets(), actor);
                if (actor) {
                    ASSERT_EQ(offer.targets().groups_size(), 1);
                    const auto &offered = offer.targets().groups(0);
                    ASSERT_EQ(offered.valid_player_ids_size(), 1);
                    EXPECT_EQ(offered.valid_player_ids(0), static_cast<quint32>(p2->getPlayerId()));
                    EXPECT_EQ(offered.valid_permanent_ids_size(), 0);
                    EXPECT_EQ(offered.valid_permanent_targets_size(), 0);
                    EXPECT_EQ(offered.min(), 1u);
                    EXPECT_EQ(offered.max(), 1u);
                } else {
                    EXPECT_EQ(offer.modes_size(), 0);
                }
            }
        }
        EXPECT_EQ(offers, expectedIndex < 0 ? 0 : 1);
    };
    expectOffer(live(*p1Capture), true, 0);
    expectOffer(live(*p2Capture), false, 0);
    expectOffer(reconnect(p1), true, 0);
    expectOffer(reconnect(p2), false, 0);
    ruled::v1::IpcResponse query;
    query.set_ok(true);
    query.mutable_batch();
    game->ruled()->broadcastRuledResponse(query, false);
    expectOffer(reconnect(p1), true, 0);
    choice->set_ability_index(1u);
    game->ruled()->broadcastRuledResponse(waiting, true);
    expectOffer(reconnect(p1), true, 1);
    expectOffer(reconnect(p2), false, 1);

    auto announced = snapshot(true, 0);
    auto *push = announced.mutable_batch()->add_events()->mutable_stack_pushed();
    push->set_object_id(9100u);
    push->set_ability_controller_player_id(p1->getPlayerId());
    push->set_description("Synthetic Targeted Poison Emblem");
    push->set_ability_annotation("Target opponent gets two poison counters.");
    auto *target = push->add_targets();
    target->set_object_id(p2->getPlayerId());
    target->set_kind(ruled::v1::TARGET_REF_KIND_PLAYER);
    game->ruled()->broadcastRuledResponse(announced, true);
    for (auto *recipient : {p1, p2}) {
        const auto payloads = reconnect(recipient);
        expectOffer(payloads, recipient == p1, -1);
        int pushes = 0;
        for (const auto &batch : payloads) {
            for (const auto &event : batch.events()) {
                if (!event.has_stack_pushed())
                    continue;
                ++pushes;
                EXPECT_FALSE(event.stack_pushed().has_ability_source());
                ASSERT_EQ(event.stack_pushed().targets_size(), 1);
                EXPECT_EQ(event.stack_pushed().targets(0).object_id(), p2->getPlayerId());
                EXPECT_EQ(event.stack_pushed().targets(0).kind(), ruled::v1::TARGET_REF_KIND_PLAYER);
                EXPECT_EQ(event.stack_pushed().targets(0).counter_amount(), 0u);
                EXPECT_FALSE(event.stack_pushed().targets(0).has_expected_zone_change_generation());
            }
        }
        EXPECT_EQ(pushes, 1);
    }
    const auto expectIdle = [&](bool emblem, int poison) {
        for (auto *recipient : {p1, p2}) {
            int views = 0;
            for (const auto &batch : reconnect(recipient)) {
                for (const auto &event : batch.events()) {
                    EXPECT_FALSE(event.has_trigger_needs_target());
                    EXPECT_FALSE(event.has_stack_pushed());
                    if (!event.has_zone_view())
                        continue;
                    ++views;
                    for (const auto &player : event.zone_view().per_player()) {
                        if (player.player_id() == p1->getPlayerId())
                            EXPECT_EQ(player.static_emblems_size(), emblem ? 1 : 0);
                        if (player.player_id() == p2->getPlayerId()) {
                            ASSERT_EQ(player.player_counters_size(), 1);
                            EXPECT_EQ(player.player_counters(0).name(), "poison");
                            EXPECT_EQ(player.player_counters(0).count(), poison);
                        }
                    }
                }
            }
            EXPECT_EQ(views, 1);
        }
    };
    auto resolved = snapshot(true, 2);
    resolved.mutable_batch()->add_events()->mutable_stack_resolved()->set_object_id(9100u);
    ASSERT_TRUE(callBatchApply(resolved).zoneViewApplied);
    game->ruled()->broadcastRuledResponse(resolved, true);
    expectIdle(true, 2);
    auto cleared = snapshot(false, 0); // Explicit zero; omitted counters are a separate legacy boundary.
    ASSERT_TRUE(callBatchApply(cleared).zoneViewApplied);
    game->ruled()->broadcastRuledResponse(cleared, true);
    expectIdle(false, 0);
    EXPECT_TRUE(bindingFor(p1).staticEmblemServerCardIds.isEmpty());
    for (const auto *counter : p2->getCounters()) {
        if (counter && counter->getName() == QStringLiteral("poison"))
            EXPECT_EQ(counter->getCount(), 0);
    }
    game->ruled()->resetForNewGame();
    expectOffer(reconnect(p1), true, -1);
    expectOffer(reconnect(p2), false, -1);
}

TEST_F(RuledBatchTest, IdleStackReconnectRestoresLatestPriorityAndOnlyTheRecipientsLegalOffers)
{
    ruled::v1::IpcResponse initial;
    auto *batch = initial.mutable_batch();
    auto *push = batch->add_events()->mutable_stack_pushed();
    push->set_object_id(900u);
    push->set_description("Voltaic Key");
    push->set_ability_annotation("Untap target artifact.");
    push->set_ability_controller_player_id(p1->getPlayerId());
    batch->add_events()->mutable_priority_changed()->set_player_id(p1->getPlayerId());
    batch->add_events()->mutable_zone_view()->add_per_player()->set_player_id(p1->getPlayerId());
    updatePendingResolutionChoiceCache(initial);

    // The disconnecting client may have retained P1 priority; a later engine event gives P2
    // priority and publishes separate private action lists for both seats.
    ruled::v1::IpcResponse latest;
    latest.mutable_batch()->add_events()->mutable_priority_changed()->set_player_id(p2->getPlayerId());
    auto &first = (*latest.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()];
    first.add_labels("first seat only");
    constexpr quint64 modeOfferKey = (quint64{802} << 32) | 1u;
    auto &modeOffer = (*first.mutable_activated_ability_modes())[modeOfferKey];
    modeOffer.set_min_modes(1);
    modeOffer.set_max_modes(1);
    auto *targetMode = modeOffer.add_modes();
    targetMode->set_mode_index(0);
    targetMode->set_selectable(true);
    targetMode->set_needs_target(true);
    auto *targetGroup = targetMode->mutable_targets()->add_groups();
    targetGroup->set_group_index(0);
    targetGroup->set_min(1);
    targetGroup->set_max(1);
    targetGroup->add_valid_permanent_ids(803u);
    auto *targetCandidate = targetGroup->add_valid_permanent_targets();
    targetCandidate->set_object_id(803u);
    targetCandidate->set_zone_change_generation(5u);
    auto *selfMode = modeOffer.add_modes();
    selfMode->set_mode_index(1);
    selfMode->set_selectable(true);
    auto &second = (*latest.mutable_batch()->mutable_legal_by_player())[p2->getPlayerId()];
    second.add_labels("second seat only");
    auto *offered = second.add_zone_ability_actions();
    offered->set_source_zone(ruled::v1::ABILITY_SOURCE_ZONE_HAND);
    offered->set_object_id(801u);
    offered->set_zone_change_generation(3u);
    offered->set_card_name("Forgotten Cave");
    updatePendingResolutionChoiceCache(latest);

    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto priority = std::find_if(restored.events().begin(), restored.events().end(),
                                           [](const auto &event) { return event.has_priority_changed(); });
        EXPECT_NE(priority, restored.events().end());
        if (priority != restored.events().end())
            EXPECT_EQ(priority->priority_changed().player_id(), p2->getPlayerId());
        EXPECT_EQ(restored.legal_by_player_size(), 1);
        const auto own = restored.legal_by_player().find(recipient->getPlayerId());
        EXPECT_NE(own, restored.legal_by_player().end());
        if (own != restored.legal_by_player().end()) {
            EXPECT_EQ(own->second.labels_size(), 1);
            if (own->second.labels_size() == 1)
                EXPECT_EQ(own->second.labels(0), recipient == p1 ? "first seat only" : "second seat only");
            EXPECT_EQ(own->second.zone_ability_actions_size(), recipient == p2 ? 1 : 0);
            EXPECT_EQ(own->second.activated_ability_modes().size(), recipient == p1 ? 1u : 0u);
            if (recipient == p1) {
                const auto offer = own->second.activated_ability_modes().find(modeOfferKey);
                ASSERT_NE(offer, own->second.activated_ability_modes().end());
                ASSERT_EQ(offer->second.modes_size(), 2);
                ASSERT_EQ(offer->second.modes(0).targets().groups_size(), 1);
                const auto &candidate = offer->second.modes(0).targets().groups(0).valid_permanent_targets(0);
                EXPECT_EQ(candidate.object_id(), 803u);
                EXPECT_EQ(candidate.zone_change_generation(), 5u);
            }
        }
    }

    // The engine's terminal publication removes every legal seat and publishes no priority.
    // The previously observed priority must not be resurrected from the reconnect cache.
    ruled::v1::IpcResponse terminal;
    terminal.mutable_batch()->mutable_resolution_prompt_state()->set_active(false);
    updatePendingResolutionChoiceCache(terminal);
    ResponseContainer terminalReconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, terminalReconnect);
    ASSERT_EQ(terminalReconnect.getPostResponseQueue().size(), 1);
    const auto *terminalContainer =
        dynamic_cast<const GameEventContainer *>(terminalReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(terminalContainer, nullptr);
    ruled::v1::RuledEventBatch terminalSnapshot;
    ASSERT_TRUE(terminalSnapshot.ParseFromString(
        terminalContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    EXPECT_TRUE(terminalSnapshot.legal_by_player().empty());
    EXPECT_TRUE(std::none_of(terminalSnapshot.legal_by_player().begin(), terminalSnapshot.legal_by_player().end(),
                             [](const auto &entry) { return !entry.second.activated_ability_modes().empty(); }));
    EXPECT_TRUE(std::none_of(terminalSnapshot.events().begin(), terminalSnapshot.events().end(),
                             [](const auto &event) { return event.has_priority_changed(); }));
}

TEST_F(RuledBatchTest, AbilityCopySourceUsesTheSamePublicIdentityAndGenerationAsBattlefield)
{
    ruled::v1::RuledEventBatch batch;
    const auto canonicalSource = static_cast<quint32>(p1->getPlayerId());
    auto *view = batch.add_events()->mutable_zone_view()->add_per_player();
    view->set_player_id(p1->getPlayerId());
    auto *source = view->add_battlefield_objects();
    source->set_object_id(canonicalSource);
    source->set_zone_change_generation(4u);
    auto *copy = batch.add_events()->mutable_stack_pushed();
    copy->set_object_id(901u);
    copy->set_is_copy(true);
    copy->set_ability_controller_player_id(p1->getPlayerId());
    copy->mutable_ability_source()->set_object_id(canonicalSource);
    copy->mutable_ability_source()->set_zone_change_generation(4u);
    ASSERT_TRUE(prepareIdentityBatch(batch));
    for (Server_Player *recipient : {p1, p2}) {
        const auto routed = redactFor(batch, recipient);
        ASSERT_EQ(routed.events_size(), 2);
        const auto &visible = routed.events(0).zone_view().per_player(0).battlefield_objects(0);
        const auto &published = routed.events(1).stack_pushed();
        ASSERT_TRUE(published.has_ability_controller_player_id());
        EXPECT_EQ(published.ability_controller_player_id(), p1->getPlayerId());
        ASSERT_TRUE(published.has_ability_source());
        EXPECT_NE(visible.object_id(), canonicalSource) << "player/object collision uses a public handle";
        EXPECT_EQ(published.ability_source().object_id(), visible.object_id());
        EXPECT_EQ(published.ability_source().zone_change_generation(), visible.zone_change_generation());
    }
}

TEST_F(RuledBatchTest, AbilityCopySourceDoesNotProjectAsAReturnedIncarnation)
{
    constexpr quint32 oid = 800u;
    ruled::v1::RuledEventBatch initial;
    auto *old = initial.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    old->set_object_id(oid);
    old->set_zone_change_generation(4u);
    ASSERT_TRUE(prepareIdentityBatch(initial));
    const auto first = redactFor(initial, p2);
    ASSERT_EQ(first.events_size(), 1);
    const auto oldHandle = first.events(0).zone_view().per_player(0).battlefield_objects(0).object_id();
    const auto oldGeneration = first.events(0).zone_view().per_player(0).battlefield_objects(0).zone_change_generation();

    ruled::v1::RuledEventBatch returned;
    auto *boundary = returned.add_events()->mutable_presentation_identity_break();
    boundary->set_object_id(oid);
    boundary->set_zone_change_generation(6u);
    auto *current = returned.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    current->set_object_id(oid);
    current->set_zone_change_generation(6u);
    current->set_face_down(true);
    ASSERT_TRUE(prepareIdentityBatch(returned));
    const auto second = redactFor(returned, p2);
    ASSERT_EQ(second.events_size(), 1);
    const auto newHandle = second.events(0).zone_view().per_player(0).battlefield_objects(0).object_id();
    EXPECT_NE(newHandle, oldHandle);

    // A reconnect may replay a previously public push after the source's hidden-zone transition.
    ruled::v1::RuledEventBatch snapshot;
    auto *push = snapshot.add_events()->mutable_stack_pushed();
    push->set_object_id(901u);
    push->set_is_copy(true);
    push->set_ability_controller_player_id(p1->getPlayerId());
    push->mutable_ability_source()->set_object_id(oid);
    push->mutable_ability_source()->set_zone_change_generation(4u);
    auto *currentAgain = snapshot.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    currentAgain->CopyFrom(*current);
    ASSERT_TRUE(prepareIdentityBatch(snapshot));
    const auto projected = redactFor(snapshot, p2);
    ASSERT_EQ(projected.events_size(), 2);
    ASSERT_TRUE(projected.events(0).stack_pushed().has_ability_source());
    const auto &published = projected.events(0).stack_pushed().ability_source();
    EXPECT_EQ(published.object_id(), oldHandle);
    EXPECT_EQ(published.zone_change_generation(), oldGeneration);
    EXPECT_NE(published.object_id(), projected.events(1).zone_view().per_player(0).battlefield_objects(0).object_id());
}

TEST_F(RuledBatchTest, GenericResolutionChoiceReconnectRestoresCurrentPublicHandSnapshot)
{
    ruled::v1::IpcResponse seed;
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = seedView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    auto *publicHandCard = p1View->mutable_public_hand()->add_cards();
    publicHandCard->set_object_id(1201u);
    publicHandCard->set_zone_change_generation(2u);
    publicHandCard->set_card_id("island");
    publicHandCard->set_card_name("Island");
    auto *p2View = seedView->add_per_player();
    p2View->set_player_id(p2->getPlayerId());
    p2View->mutable_public_hand(); // Presence with no cards means a revealed empty hand.
    updatePendingResolutionChoiceCache(seed);

    ruled::v1::IpcResponse response;
    auto *batch = response.mutable_batch();
    auto *choice = batch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_RESOLUTION_BRANCH);
    choice->set_prompt_text("Pay 2 life for each revealed card?");
    updatePendingResolutionChoiceCache(response);

    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto restoredView = std::find_if(restored.events().begin(), restored.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(restoredView, restored.events().end());
        const auto p1Restored = std::find_if(restoredView->zone_view().per_player().begin(),
                                             restoredView->zone_view().per_player().end(),
                                             [this](const auto &view) { return view.player_id() == p1->getPlayerId(); });
        ASSERT_NE(p1Restored, restoredView->zone_view().per_player().end());
        ASSERT_TRUE(p1Restored->has_public_hand());
        ASSERT_EQ(p1Restored->public_hand().cards_size(), 1);
        EXPECT_EQ(p1Restored->public_hand().cards(0).object_id(), 1201u);
        const auto p2Restored = std::find_if(restoredView->zone_view().per_player().begin(),
                                             restoredView->zone_view().per_player().end(),
                                             [this](const auto &view) { return view.player_id() == p2->getPlayerId(); });
        ASSERT_NE(p2Restored, restoredView->zone_view().per_player().end());
        ASSERT_TRUE(p2Restored->has_public_hand());
        EXPECT_EQ(p2Restored->public_hand().cards_size(), 0);
    }

    // The in-flight draw may finish after Zur leaves, but reconnect must not retain its
    // continuous public-hand snapshot.
    ruled::v1::IpcResponse sourceLeft;
    auto *endedBatch = sourceLeft.mutable_batch();
    auto *endedView = endedBatch->add_events()->mutable_zone_view();
    endedView->add_per_player()->set_player_id(p1->getPlayerId());
    endedView->add_per_player()->set_player_id(p2->getPlayerId());
    auto *stillPending = endedBatch->add_events()->mutable_resolution_choice_required();
    stillPending->set_deciding_player_id(p1->getPlayerId());
    stillPending->set_choice_kind(ruled::v1::CHOICE_KIND_RESOLUTION_BRANCH);
    stillPending->set_prompt_text("Finish the already-started draw replacement.");
    updatePendingResolutionChoiceCache(sourceLeft);
    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto restoredView = std::find_if(restored.events().begin(), restored.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(restoredView, restored.events().end());
        for (const auto &playerView : restoredView->zone_view().per_player())
            EXPECT_FALSE(playerView.has_public_hand());
    }

    ruled::v1::IpcResponse completed;
    updatePendingResolutionChoiceCache(completed);
    ResponseContainer afterCompletion(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, afterCompletion);
    expectReconnectRestoresFaceDownMap(afterCompletion, p1->getPlayerId());
}

TEST_F(RuledBatchTest, ReissuedSpecialCastChoiceReplacesObserverPromptAndReconnects)
{
    ruled::v1::IpcResponse interrupted;
    auto *observerChoice = interrupted.mutable_batch()->add_events()->mutable_resolution_choice_required();
    observerChoice->set_deciding_player_id(p1->getPlayerId());
    observerChoice->set_choice_kind(ruled::v1::CHOICE_KIND_AURA_PERMANENT);
    observerChoice->set_prompt_text("Choose what Pacifism will enchant as it returns.");
    observerChoice->add_candidate_object_ids(601u);
    updatePendingResolutionChoiceCache(interrupted);

    ruled::v1::IpcResponse resumed;
    auto *specialCast = resumed.mutable_batch()->add_events()->mutable_resolution_choice_required();
    specialCast->set_deciding_player_id(p1->getPlayerId());
    specialCast->set_source_object_id(502u);
    specialCast->set_choice_kind(ruled::v1::CHOICE_KIND_SPECIAL_CAST);
    specialCast->set_prompt_text("Cast Opt without paying its mana cost?");
    specialCast->add_candidate_object_ids(700u);
    specialCast->add_candidate_card_ids("opt");
    specialCast->add_candidate_names("Opt");
    specialCast->add_candidate_selectable(true);
    specialCast->set_min(0);
    specialCast->set_max(1);
    updatePendingResolutionChoiceCache(resumed);

    for (Server_Player *recipient : {p1, p2}) {
        const auto routed = redactFor(resumed.batch(), recipient);
        const auto routedChoice = std::find_if(routed.events().begin(), routed.events().end(),
                                               [](const auto &event) {
                                                   return event.has_resolution_choice_required();
                                               });
        ASSERT_NE(routedChoice, routed.events().end());
        EXPECT_EQ(routedChoice->resolution_choice_required().choice_kind(),
                  ruled::v1::CHOICE_KIND_SPECIAL_CAST);
        if (recipient == p1) {
            ASSERT_EQ(routedChoice->resolution_choice_required().candidate_object_ids_size(), 1);
            EXPECT_EQ(routedChoice->resolution_choice_required().candidate_object_ids(0), 700u);
            EXPECT_EQ(routedChoice->resolution_choice_required().prompt_text(),
                      "Cast Opt without paying its mana cost?");
        } else {
            EXPECT_EQ(routedChoice->resolution_choice_required().candidate_object_ids_size(), 0);
            EXPECT_EQ(routedChoice->resolution_choice_required().candidate_names_size(), 0);
            EXPECT_EQ(routedChoice->resolution_choice_required().prompt_text(),
                      "Opponent is making a resolution choice.");
        }

        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container =
            dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto restoredChoice = std::find_if(restored.events().begin(), restored.events().end(),
                                                 [](const auto &event) {
                                                     return event.has_resolution_choice_required();
                                                 });
        ASSERT_NE(restoredChoice, restored.events().end());
        EXPECT_EQ(restoredChoice->resolution_choice_required().choice_kind(),
                  ruled::v1::CHOICE_KIND_SPECIAL_CAST);
        EXPECT_EQ(restoredChoice->resolution_choice_required().deciding_player_id(), p1->getPlayerId());
        if (recipient == p1) {
            ASSERT_EQ(restoredChoice->resolution_choice_required().candidate_object_ids_size(), 1);
            EXPECT_EQ(restoredChoice->resolution_choice_required().candidate_object_ids(0), 700u);
        } else {
            EXPECT_EQ(restoredChoice->resolution_choice_required().candidate_object_ids_size(), 0);
            EXPECT_EQ(restoredChoice->resolution_choice_required().candidate_names_size(), 0);
        }
    }
}

TEST_F(RuledBatchTest, ResolutionPromptIdIsRedactedForObserversOnLiveAndReconnectBatches)
{
    constexpr quint64 promptId = 41001;
    ruled::v1::IpcResponse response;
    auto *batch = response.mutable_batch();
    auto *prompt = batch->mutable_resolution_prompt_state();
    prompt->set_active(true);
    prompt->set_deciding_player_id(p1->getPlayerId());
    prompt->set_resolution_prompt_id(promptId);
    auto *choice = batch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_RESOLUTION_BRANCH);
    choice->set_resolution_prompt_id(promptId);
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(41002);
    choice->add_candidate_names("Branch");
    updatePendingResolutionChoiceCacheRaw(response);

    for (Server_Player *recipient : {p1, p2}) {
        const auto live = redactFor(response.batch(), recipient);
        ASSERT_TRUE(live.has_resolution_prompt_state());
        EXPECT_TRUE(live.resolution_prompt_state().active());
        EXPECT_EQ(live.resolution_prompt_state().deciding_player_id(), p1->getPlayerId());
        EXPECT_EQ(live.resolution_prompt_state().has_resolution_prompt_id(), recipient == p1);
        EXPECT_EQ(live.resolution_prompt_state().resolution_prompt_id(), recipient == p1 ? promptId : 0u);
        const auto liveChoice = std::find_if(live.events().begin(), live.events().end(), [](const auto &event) {
            return event.has_resolution_choice_required();
        });
        ASSERT_NE(liveChoice, live.events().end());
        EXPECT_EQ(liveChoice->resolution_choice_required().resolution_prompt_id(), recipient == p1 ? promptId : 0u);

        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        ASSERT_TRUE(restored.has_resolution_prompt_state());
        EXPECT_EQ(restored.resolution_prompt_state().active(), recipient == p1 || recipient == p2);
        EXPECT_EQ(restored.resolution_prompt_state().deciding_player_id(), p1->getPlayerId());
        EXPECT_EQ(restored.resolution_prompt_state().has_resolution_prompt_id(), recipient == p1);
        EXPECT_EQ(restored.resolution_prompt_state().resolution_prompt_id(), recipient == p1 ? promptId : 0u);
        const auto restoredChoice = std::find_if(restored.events().begin(), restored.events().end(), [](const auto &event) {
            return event.has_resolution_choice_required();
        });
        ASSERT_NE(restoredChoice, restored.events().end());
        EXPECT_EQ(restoredChoice->resolution_choice_required().resolution_prompt_id(), recipient == p1 ? promptId : 0u);
    }
}

TEST_F(RuledBatchTest, ResolutionPromptCachePreservesOnlyPurePreviewAndSameIdRefresh)
{
    auto publish = [this](quint64 promptId) {
        ruled::v1::IpcResponse response;
        auto *batch = response.mutable_batch();
        auto *prompt = batch->mutable_resolution_prompt_state();
        prompt->set_active(true);
        prompt->set_deciding_player_id(p1->getPlayerId());
        prompt->set_resolution_prompt_id(promptId);
        auto *choice = batch->add_events()->mutable_resolution_choice_required();
        choice->set_deciding_player_id(p1->getPlayerId());
        choice->set_choice_kind(ruled::v1::CHOICE_KIND_RESOLUTION_BRANCH);
        choice->set_resolution_prompt_id(promptId);
        choice->set_min(0);
        choice->set_max(1);
        choice->add_candidate_object_ids(static_cast<quint32>(promptId + 1));
        updatePendingResolutionChoiceCacheRaw(response);
    };
    publish(42001);
    ASSERT_TRUE(hasCachedResolutionChoice());
    EXPECT_EQ(cachedResolutionChoiceId(), 42001u);

    ruled::v1::IpcResponse preview;
    preview.mutable_batch()->mutable_payment_preview()->set_transaction_id(12);
    updatePendingResolutionChoiceCacheRaw(preview);
    ASSERT_TRUE(hasCachedResolutionChoice());
    EXPECT_EQ(cachedResolutionChoiceId(), 42001u);

    ruled::v1::IpcResponse samePromptRefresh;
    auto *sameState = samePromptRefresh.mutable_batch()->mutable_resolution_prompt_state();
    sameState->set_active(true);
    sameState->set_deciding_player_id(p1->getPlayerId());
    sameState->set_resolution_prompt_id(42001);
    updatePendingResolutionChoiceCacheRaw(samePromptRefresh);
    ASSERT_TRUE(hasCachedResolutionChoice());
    EXPECT_EQ(cachedResolutionChoiceId(), 42001u);
    ASSERT_TRUE(cachedResolutionPromptState().has_value());
    EXPECT_EQ(cachedResolutionPromptState()->resolution_prompt_id(), 42001u);
    ResponseContainer samePromptReconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, samePromptReconnect);
    ASSERT_EQ(samePromptReconnect.getPostResponseQueue().size(), 1);
    const auto *samePromptContainer =
        dynamic_cast<const GameEventContainer *>(samePromptReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(samePromptContainer, nullptr);
    ruled::v1::RuledEventBatch samePromptRestored;
    ASSERT_TRUE(samePromptRestored.ParseFromString(
        samePromptContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    ASSERT_TRUE(samePromptRestored.has_resolution_prompt_state());
    EXPECT_EQ(samePromptRestored.resolution_prompt_state().resolution_prompt_id(), 42001u);
    const auto samePromptChoice =
        std::find_if(samePromptRestored.events().begin(), samePromptRestored.events().end(), [](const auto &event) {
            return event.has_resolution_choice_required();
        });
    ASSERT_NE(samePromptChoice, samePromptRestored.events().end());
    EXPECT_EQ(samePromptChoice->resolution_choice_required().resolution_prompt_id(), 42001u);

    ruled::v1::IpcResponse mixedPreview;
    auto *mixedBatch = mixedPreview.mutable_batch();
    mixedBatch->mutable_payment_preview()->set_transaction_id(13);
    mixedBatch->add_events()->mutable_phase_changed()->set_phase_id(ruled::v1::PHASE_ID_MAIN1);
    auto *newState = mixedBatch->mutable_resolution_prompt_state();
    newState->set_active(true);
    newState->set_deciding_player_id(p1->getPlayerId());
    newState->set_resolution_prompt_id(42002);
    updatePendingResolutionChoiceCacheRaw(mixedPreview);
    EXPECT_FALSE(hasCachedResolutionChoice());
    ASSERT_TRUE(cachedResolutionPromptState().has_value());
    EXPECT_EQ(cachedResolutionPromptState()->resolution_prompt_id(), 42002u);

    ruled::v1::IpcResponse mismatchedChoice;
    auto *mismatchedBatch = mismatchedChoice.mutable_batch();
    auto *mismatchedState = mismatchedBatch->mutable_resolution_prompt_state();
    mismatchedState->set_active(true);
    mismatchedState->set_deciding_player_id(p1->getPlayerId());
    mismatchedState->set_resolution_prompt_id(42003);
    auto *mismatchedRcr = mismatchedBatch->add_events()->mutable_resolution_choice_required();
    mismatchedRcr->set_deciding_player_id(p1->getPlayerId());
    mismatchedRcr->set_choice_kind(ruled::v1::CHOICE_KIND_RESOLUTION_BRANCH);
    mismatchedRcr->set_resolution_prompt_id(42004);
    mismatchedRcr->set_min(0);
    mismatchedRcr->set_max(1);
    updatePendingResolutionChoiceCacheRaw(mismatchedChoice);
    EXPECT_FALSE(hasCachedResolutionChoice());

    ruled::v1::IpcResponse inactive;
    inactive.mutable_batch()->mutable_resolution_prompt_state()->set_active(false);
    inactive.mutable_batch()->mutable_resolution_prompt_state()->set_deciding_player_id(0);
    updatePendingResolutionChoiceCacheRaw(inactive);
    EXPECT_FALSE(hasCachedResolutionChoice());

    ResponseContainer reconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, reconnect);
    ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
    const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
    ASSERT_NE(container, nullptr);
    ruled::v1::RuledEventBatch restored;
    ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    ASSERT_TRUE(restored.has_resolution_prompt_state());
    EXPECT_FALSE(restored.resolution_prompt_state().active());
    EXPECT_FALSE(restored.resolution_prompt_state().has_resolution_prompt_id());
    EXPECT_EQ(std::count_if(restored.events().begin(), restored.events().end(), [](const auto &event) {
                  return event.has_resolution_choice_required();
              }),
              0);
}

TEST_F(RuledBatchTest, InactiveTransientResolutionChoiceKeepsPublicRevealButIsNotReconnectAction)
{
    ruled::v1::IpcResponse response;
    auto *batch = response.mutable_batch();
    batch->mutable_resolution_prompt_state()->set_active(false);
    batch->mutable_resolution_prompt_state()->set_deciding_player_id(0);
    auto *choice = batch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_OPPONENT_HAND);
    choice->set_resolution_prompt_id(0);
    choice->add_candidate_object_ids(43002);
    choice->add_candidate_card_ids("forest");
    choice->add_candidate_names("Forest");
    choice->add_candidate_server_card_ids(3);
    auto *reveal = batch->add_events()->mutable_active_public_reveal_snapshot()->add_reveals();
    reveal->set_reveal_id("transient:43001");
    reveal->set_source_object_id(43001);
    reveal->set_source_zone(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
    reveal->set_zone_owner_player_id(p2->getPlayerId());
    auto *revealedCard = reveal->add_cards();
    revealedCard->set_object_id(43002);
    revealedCard->set_card_id("forest");
    revealedCard->set_card_name("Forest");
    updatePendingResolutionChoiceCacheRaw(response);

    EXPECT_FALSE(hasCachedResolutionChoice());
    ASSERT_TRUE(hasCachedPublicReveal());
    EXPECT_EQ(cachedPublicRevealId(), QStringLiteral("transient:43001"));
}

TEST_F(RuledBatchTest, OrdinaryReconnectRestoresCurrentPublicHandAndRevealWithoutPrivateZones)
{
    ruled::v1::IpcResponse seed;
    auto *seedBatch = seed.mutable_batch();
    auto *view = seedBatch->add_events()->mutable_zone_view();
    auto *p1View = view->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    auto *privateHandCard = p1View->add_hand_cards();
    privateHandCard->set_object_id(1301u);
    privateHandCard->set_card_id("private_island");
    auto *publicHandCard = p1View->mutable_public_hand()->add_cards();
    publicHandCard->set_object_id(1301u);
    publicHandCard->set_zone_change_generation(4u);
    publicHandCard->set_card_id("island");
    publicHandCard->set_card_name("Island");
    auto *p2View = view->add_per_player();
    p2View->set_player_id(p2->getPlayerId());
    p2View->mutable_public_hand(); // Presence with no cards is a revealed empty hand.

    auto *activeReveal = seedBatch->add_events()->mutable_active_public_reveal_snapshot()->add_reveals();
    activeReveal->set_reveal_id("draw:52:801:1");
    activeReveal->set_source_object_id(801u);
    activeReveal->set_source_zone(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_LIBRARY);
    activeReveal->set_zone_owner_player_id(p2->getPlayerId());
    auto *revealedCard = activeReveal->add_cards();
    revealedCard->set_object_id(1401u);
    revealedCard->set_zone_change_generation(6u);
    revealedCard->set_card_id("forest");
    revealedCard->set_card_name("Forest");
    updatePendingResolutionChoiceCache(seed);

    std::string presentedRevealId;
    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));

        const auto restoredView = std::find_if(restored.events().begin(), restored.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(restoredView, restored.events().end());
        EXPECT_FALSE(restoredView->zone_view().battlefields_unchanged());
        const auto p1Restored = std::find_if(restoredView->zone_view().per_player().begin(),
                                             restoredView->zone_view().per_player().end(),
                                             [this](const auto &playerView) {
                                                 return playerView.player_id() == p1->getPlayerId();
                                             });
        ASSERT_NE(p1Restored, restoredView->zone_view().per_player().end());
        EXPECT_EQ(p1Restored->hand_cards_size(), 0);
        EXPECT_EQ(p1Restored->library_cards_size(), 0);
        EXPECT_FALSE(p1Restored->private_zones_unchanged());
        ASSERT_TRUE(p1Restored->has_public_hand());
        ASSERT_EQ(p1Restored->public_hand().cards_size(), 1);
        EXPECT_EQ(p1Restored->public_hand().cards(0).object_id(), 1301u);
        const auto snapshot = std::find_if(restored.events().begin(), restored.events().end(),
                                           [](const auto &event) {
                                               return event.has_active_public_reveal_snapshot();
                                           });
        ASSERT_NE(snapshot, restored.events().end());
        ASSERT_EQ(snapshot->active_public_reveal_snapshot().reveals_size(), 1);
        const auto &revealId = snapshot->active_public_reveal_snapshot().reveals(0).reveal_id();
        EXPECT_FALSE(revealId.empty());
        EXPECT_NE(revealId, "draw:52:801:1");
        if (presentedRevealId.empty()) presentedRevealId = revealId;
        EXPECT_EQ(revealId, presentedRevealId);
    }
}

TEST_F(RuledBatchTest, PrivateLibraryTopAndOffersAreRecipientScopedAndRestoredOnReconnect)
{
    ruled::v1::IpcResponse seed;
    auto *batch = seed.mutable_batch();
    auto *zoneView = batch->add_events()->mutable_zone_view();
    auto *p1View = zoneView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    auto *p1Top = p1View->mutable_private_library_top();
    p1Top->set_object_id(810u);
    p1Top->set_zone_change_generation(8u);
    p1Top->set_card_id("grizzly_bears");
    p1Top->set_card_name("Grizzly Bears");
    auto *p2View = zoneView->add_per_player();
    p2View->set_player_id(p2->getPlayerId());
    auto *p2Top = p2View->mutable_private_library_top();
    p2Top->set_object_id(910u);
    p2Top->set_zone_change_generation(9u);
    p2Top->set_card_id("grizzly_bears");
    p2Top->set_card_name("Grizzly Bears");
    auto *p1Offer = (*batch->mutable_legal_by_player())[p1->getPlayerId()].add_zone_cast_actions();
    p1Offer->set_source_zone(ruled::v1::CAST_SOURCE_ZONE_LIBRARY);
    p1Offer->set_object_id(810u);
    p1Offer->set_card_name("Grizzly Bears");
    p1Offer->set_zone_change_generation(8u);
    auto *p2Offer = (*batch->mutable_legal_by_player())[p2->getPlayerId()].add_zone_land_actions();
    p2Offer->set_source_zone(ruled::v1::CAST_SOURCE_ZONE_LIBRARY);
    p2Offer->set_object_id(910u);
    p2Offer->set_card_name("Grizzly Bears");
    p2Offer->set_zone_change_generation(9u);
    updatePendingResolutionChoiceCache(seed);
    EXPECT_TRUE(sharedReconnectViewHasNoPrivateLibraryTop()) << "the shared reconnect cache stays identity-free";

    for (Server_Player *recipient : {p1, p2}) {
        const quint32 ownTopId = recipient == p1 ? 810u : 910u;
        const auto routed = redactFor(seed.batch(), recipient);
        const auto routedView = std::find_if(routed.events().begin(), routed.events().end(),
                                             [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(routedView, routed.events().end());
        const auto ownView = std::find_if(
            routedView->zone_view().per_player().begin(), routedView->zone_view().per_player().end(),
            [recipient](const auto &view) { return view.player_id() == recipient->getPlayerId(); });
        const auto otherView = std::find_if(
            routedView->zone_view().per_player().begin(), routedView->zone_view().per_player().end(),
            [recipient](const auto &view) { return view.player_id() != recipient->getPlayerId(); });
        ASSERT_NE(ownView, routedView->zone_view().per_player().end());
        ASSERT_NE(otherView, routedView->zone_view().per_player().end());
        ASSERT_TRUE(ownView->has_private_library_top());
        EXPECT_EQ(ownView->private_library_top().object_id(), ownTopId);
        EXPECT_FALSE(otherView->has_private_library_top());

        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto rawView = std::find_if(restored.events().begin(), restored.events().end(),
                                          [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(rawView, restored.events().end());
        const auto ownRestoredView = std::find_if(
            rawView->zone_view().per_player().begin(), rawView->zone_view().per_player().end(),
            [recipient](const auto &view) { return view.player_id() == recipient->getPlayerId(); });
        const auto otherRestoredView = std::find_if(
            rawView->zone_view().per_player().begin(), rawView->zone_view().per_player().end(),
            [recipient](const auto &view) { return view.player_id() != recipient->getPlayerId(); });
        ASSERT_NE(ownRestoredView, rawView->zone_view().per_player().end());
        ASSERT_NE(otherRestoredView, rawView->zone_view().per_player().end());
        ASSERT_TRUE(ownRestoredView->has_private_library_top());
        EXPECT_EQ(ownRestoredView->private_library_top().object_id(), ownTopId);
        EXPECT_FALSE(otherRestoredView->has_private_library_top());
        const auto redactedReconnect = redactFor(restored, recipient);
        const auto redactedView = std::find_if(redactedReconnect.events().begin(), redactedReconnect.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(redactedView, redactedReconnect.events().end());
        const auto restoredOwnView = std::find_if(
            redactedView->zone_view().per_player().begin(), redactedView->zone_view().per_player().end(),
            [recipient](const auto &view) { return view.player_id() == recipient->getPlayerId(); });
        ASSERT_NE(restoredOwnView, redactedView->zone_view().per_player().end());
        ASSERT_TRUE(restoredOwnView->has_private_library_top());
        EXPECT_EQ(restoredOwnView->private_library_top().object_id(), ownTopId);
        ASSERT_EQ(restored.legal_by_player_size(), 1);
        EXPECT_NE(restored.legal_by_player().find(recipient->getPlayerId()), restored.legal_by_player().end());
    }

    ruled::v1::IpcResponse topReplaced;
    auto *replacementZoneView = topReplaced.mutable_batch()->add_events()->mutable_zone_view();
    const std::array<quint32, 2> replacementIds{811u, 911u};
    const std::array<quint64, 2> replacementGenerations{18u, 19u};
    const std::array<Server_Player *, 2> players{p1, p2};
    for (std::size_t index = 0; index < players.size(); ++index) {
        const auto *recipient = players[index];
        auto *playerView = replacementZoneView->add_per_player();
        playerView->set_player_id(recipient->getPlayerId());
        auto *top = playerView->mutable_private_library_top();
        top->set_object_id(replacementIds[index]);
        top->set_zone_change_generation(replacementGenerations[index]);
        top->set_card_id("grizzly_bears");
        top->set_card_name("Grizzly Bears");
        auto *offer = (*topReplaced.mutable_batch()->mutable_legal_by_player())[recipient->getPlayerId()]
                          .add_zone_cast_actions();
        offer->set_source_zone(ruled::v1::CAST_SOURCE_ZONE_LIBRARY);
        offer->set_object_id(replacementIds[index]);
        offer->set_zone_change_generation(replacementGenerations[index]);
        offer->set_card_name("Grizzly Bears");
    }
    updatePendingResolutionChoiceCache(topReplaced);
    for (std::size_t index = 0; index < players.size(); ++index) {
        Server_Player *recipient = players[index];
        ResponseContainer replacedReconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, replacedReconnect);
        ASSERT_EQ(replacedReconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(replacedReconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto view = std::find_if(restored.events().begin(), restored.events().end(),
                                       [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(view, restored.events().end());
        const auto ownView = std::find_if(view->zone_view().per_player().begin(), view->zone_view().per_player().end(),
                                          [recipient](const auto &playerView) {
                                              return playerView.player_id() == recipient->getPlayerId();
                                          });
        ASSERT_NE(ownView, view->zone_view().per_player().end());
        ASSERT_TRUE(ownView->has_private_library_top());
        EXPECT_EQ(ownView->private_library_top().object_id(), replacementIds[index]);
        const auto ownLegal = restored.legal_by_player().find(recipient->getPlayerId());
        ASSERT_NE(ownLegal, restored.legal_by_player().end());
        EXPECT_TRUE(std::any_of(ownLegal->second.zone_cast_actions().begin(), ownLegal->second.zone_cast_actions().end(),
                                [index, &replacementIds](const auto &action) {
                                    return action.source_zone() == ruled::v1::CAST_SOURCE_ZONE_LIBRARY &&
                                           action.object_id() == replacementIds[index];
                                }));
    }

    ruled::v1::IpcResponse permissionLost;
    auto *clearedView = permissionLost.mutable_batch()->add_events()->mutable_zone_view();
    clearedView->add_per_player()->set_player_id(p1->getPlayerId());
    clearedView->add_per_player()->set_player_id(p2->getPlayerId());
    updatePendingResolutionChoiceCache(permissionLost);
    for (Server_Player *recipient : {p1, p2}) {
        const auto cleared = redactFor(permissionLost.batch(), recipient);
        const auto view = std::find_if(cleared.events().begin(), cleared.events().end(),
                                       [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(view, cleared.events().end());
        for (const auto &playerView : view->zone_view().per_player()) {
            EXPECT_FALSE(playerView.has_private_library_top());
        }
    }

    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer afterPermissionLoss(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, afterPermissionLoss);
        ASSERT_EQ(afterPermissionLoss.getPostResponseQueue().size(), 1);
        const auto *clearedContainer = dynamic_cast<const GameEventContainer *>(
            afterPermissionLoss.getPostResponseQueue().last().second);
        ASSERT_NE(clearedContainer, nullptr);
        ruled::v1::RuledEventBatch clearedReconnect;
        ASSERT_TRUE(clearedReconnect.ParseFromString(
            clearedContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto clearedReconnectView = std::find_if(
            clearedReconnect.events().begin(), clearedReconnect.events().end(),
            [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(clearedReconnectView, clearedReconnect.events().end())
            << "reconnect must replace a formerly visible library top after permission loss";
        const auto clearedReconnectOwnView = std::find_if(
            clearedReconnectView->zone_view().per_player().begin(),
            clearedReconnectView->zone_view().per_player().end(),
            [recipient](const auto &view) { return view.player_id() == recipient->getPlayerId(); });
        ASSERT_NE(clearedReconnectOwnView, clearedReconnectView->zone_view().per_player().end());
        EXPECT_FALSE(clearedReconnectOwnView->has_private_library_top());
        const auto clearedReconnectLegal = clearedReconnect.legal_by_player().find(recipient->getPlayerId());
        ASSERT_NE(clearedReconnectLegal, clearedReconnect.legal_by_player().end());
        EXPECT_TRUE(std::none_of(clearedReconnectLegal->second.zone_cast_actions().begin(),
                                 clearedReconnectLegal->second.zone_cast_actions().end(),
                                 [](const auto &action) {
                                     return action.source_zone() == ruled::v1::CAST_SOURCE_ZONE_LIBRARY;
                                 }));
        EXPECT_TRUE(std::none_of(clearedReconnectLegal->second.zone_land_actions().begin(),
                                 clearedReconnectLegal->second.zone_land_actions().end(),
                                 [](const auto &action) {
                                     return action.source_zone() == ruled::v1::CAST_SOURCE_ZONE_LIBRARY;
                                 }));
    }

    updatePendingResolutionChoiceCache(topReplaced);
    ruled::v1::IpcResponse castBarrier;
    auto *barrierView = castBarrier.mutable_batch()->add_events()->mutable_zone_view();
    barrierView->add_per_player()->set_player_id(p1->getPlayerId());
    barrierView->add_per_player()->set_player_id(p2->getPlayerId());
    auto *pendingCast = (*castBarrier.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()]
                            .mutable_pending_spell_cast();
    pendingCast->set_transaction_id(44u);
    updatePendingResolutionChoiceCache(castBarrier);
    ResponseContainer barrierReconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, barrierReconnect);
    ASSERT_EQ(barrierReconnect.getPostResponseQueue().size(), 1);
    const auto *barrierContainer = dynamic_cast<const GameEventContainer *>(barrierReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(barrierContainer, nullptr);
    ruled::v1::RuledEventBatch restoredBarrier;
    ASSERT_TRUE(restoredBarrier.ParseFromString(
        barrierContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto restoredBarrierView = std::find_if(restoredBarrier.events().begin(), restoredBarrier.events().end(),
                                                   [](const auto &event) { return event.has_zone_view(); });
    ASSERT_NE(restoredBarrierView, restoredBarrier.events().end());
    const auto barrierOwnView = std::find_if(
        restoredBarrierView->zone_view().per_player().begin(), restoredBarrierView->zone_view().per_player().end(),
        [this](const auto &view) { return view.player_id() == p1->getPlayerId(); });
    ASSERT_NE(barrierOwnView, restoredBarrierView->zone_view().per_player().end());
    EXPECT_FALSE(barrierOwnView->has_private_library_top())
        << "a reconnect during CR 401.5 must not reveal the next top card";
    const auto barrierLegal = restoredBarrier.legal_by_player().find(p1->getPlayerId());
    ASSERT_NE(barrierLegal, restoredBarrier.legal_by_player().end());
    EXPECT_TRUE(barrierLegal->second.has_pending_spell_cast());
    EXPECT_TRUE(std::none_of(barrierLegal->second.zone_cast_actions().begin(),
                             barrierLegal->second.zone_cast_actions().end(),
                             [](const auto &action) {
                                 return action.source_zone() == ruled::v1::CAST_SOURCE_ZONE_LIBRARY;
                             }));
}

// The HandSlotMap is re-sent only when the mapping changed. It rides on every ruled command
// (priority passes, mana taps, phase rolls), so re-serializing an identical map — per batch and
// again per participant during redaction — was pure overhead. The client keeps the last map it
// received when the event is absent, so skipping it is only correct while nothing moved.
TEST_F(RuledBatchTest, HandSlotMapIsInjectedOnlyWhenTheHandMappingChanges)
{
    // First broadcast of the game is always carried: the clients start with an empty map.
    EXPECT_TRUE(appendedHandSlotMap());
    EXPECT_FALSE(appendedHandSlotMap());

    addCardToHand(p1, "Grizzly Bears");
    EXPECT_TRUE(appendedHandSlotMap());
    EXPECT_FALSE(appendedHandSlotMap());

    // The other seat's hand is part of the same map, so its changes re-send it too.
    addCardToHand(p2, "Hill Giant");
    EXPECT_TRUE(appendedHandSlotMap());
    EXPECT_FALSE(appendedHandSlotMap());

    // A joining spectator has no map yet, so a changed participant set forces a re-send even
    // though no hand moved.
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    EXPECT_TRUE(appendedHandSlotMap());
    EXPECT_FALSE(appendedHandSlotMap());

    // A new game in the same room starts the clients over from empty.
    game->ruled()->resetForNewGame();
    EXPECT_TRUE(appendedHandSlotMap());
}

// CR 701.18 scry looks at the top of a hidden zone, so LIBRARY_TOP must redact exactly like
// LIBRARY_SEARCH: the scrying player sees the cards, everyone else sees only that a choice is
// happening. Library cards have no Server_Card id, so the decider gets sequential indices.
TEST_F(RuledBatchTest, LibraryTopChoiceIsPrivateToTheScryingPlayerWithSequentialCardIds)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_LIBRARY_TOP);
    choice->set_prompt_text("Scry 2: choose any number of cards to put on the bottom");
    choice->add_candidate_object_ids(77);
    choice->add_candidate_object_ids(78);
    choice->add_candidate_card_ids("island");
    choice->add_candidate_card_ids("island");
    choice->add_candidate_names("Island");
    choice->add_candidate_names("Island");

    const auto forP1 = redactFor(batch, p1);
    const auto p1ChoiceIt = std::find_if(forP1.events().begin(), forP1.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1ChoiceIt, forP1.events().end());
    const auto &p1Choice = p1ChoiceIt->resolution_choice_required();
    EXPECT_EQ(p1Choice.candidate_object_ids_size(), 2);
    EXPECT_EQ(p1Choice.candidate_names_size(), 2);
    // Duplicate names still get distinct ids, which is why the index scheme exists.
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(1), 1);

    const auto forP2 = redactFor(batch, p2);
    const auto p2ChoiceIt = std::find_if(forP2.events().begin(), forP2.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2ChoiceIt, forP2.events().end());
    const auto &p2Choice = p2ChoiceIt->resolution_choice_required();
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_names_size(), 0);
    EXPECT_EQ(p2Choice.candidate_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");
}

TEST_F(RuledBatchTest, DiscardAlternativesArePrivateValidatedAndRestoredOnReconnect)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_HAND_CARDS);
    choice->set_min(1);
    choice->set_max(2);
    for (quint32 oid : {701u, 702u}) {
        choice->add_candidate_object_ids(oid);
    }
    auto *one = choice->add_selection_alternatives();
    one->set_count(1);
    one->add_candidate_indices(0);
    auto *two = choice->add_selection_alternatives();
    two->set_count(2);
    two->add_candidate_indices(0);
    two->add_candidate_indices(1);
    const auto owner = redactFor(batch, p1);
    const auto observer = redactFor(batch, p2);
    EXPECT_EQ(owner.events(0).resolution_choice_required().selection_alternatives_size(), 2);
    EXPECT_EQ(observer.events(0).resolution_choice_required().selection_alternatives_size(), 0);
    EXPECT_EQ(observer.events(0).resolution_choice_required().candidate_object_ids_size(), 0);

    for (bool duplicate : {false, true}) {
        auto malformed = batch;
        malformed.mutable_events(0)
            ->mutable_resolution_choice_required()
            ->mutable_selection_alternatives(0)
            ->add_candidate_indices(duplicate ? 0 : 99);
        const auto rejected = redactFor(malformed, p1);
        const auto &invalid = rejected.events(0).resolution_choice_required();
        EXPECT_EQ(invalid.candidate_object_ids_size(), 0);
        EXPECT_GT(invalid.min(), invalid.max());
    }

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.mutable_batch()->CopyFrom(batch);
    updatePendingResolutionChoiceCache(response);
    for (auto *participant : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(participant, reconnect, true);
        const auto *container =
            dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto *restoredChoice = onlyResolutionChoice(restored);
        ASSERT_NE(restoredChoice, nullptr);
        EXPECT_EQ(restoredChoice->selection_alternatives_size(), participant == p1 ? 2 : 0);
    }
}

TEST_F(RuledBatchTest, HeterogeneousLibrarySearchSlotsArePrivateAndMalformedSlotsFailClosed)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_LIBRARY_SEARCH);
    choice->set_prompt_text("Search for a basic land and, if kicked, a Shrine.");
    for (const quint32 oid : {701u, 702u, 703u}) {
        choice->add_candidate_object_ids(oid);
    }
    for (const char *cardId : {"forest", "sanctum", "dryad_shrine"}) {
        choice->add_candidate_card_ids(cardId);
    }
    for (const char *name : {"Forest", "Sanctum", "Dryad Shrine"}) {
        choice->add_candidate_names(name);
    }
    auto *basic = choice->add_selection_slots();
    basic->set_label("a basic land card");
    basic->add_candidate_indices(0);
    basic->add_candidate_indices(2);
    auto *shrine = choice->add_selection_slots();
    shrine->set_label("a Shrine card");
    shrine->add_candidate_indices(1);
    shrine->add_candidate_indices(2);

    const auto forP1 = redactFor(batch, p1);
    const auto forP2 = redactFor(batch, p2);
    const auto &p1Choice = std::find_if(forP1.events().begin(), forP1.events().end(), [](const auto &event) {
                               return event.has_resolution_choice_required();
                           })->resolution_choice_required();
    const auto &p2Choice = std::find_if(forP2.events().begin(), forP2.events().end(), [](const auto &event) {
                               return event.has_resolution_choice_required();
                           })->resolution_choice_required();
    ASSERT_EQ(p1Choice.selection_slots_size(), 2);
    EXPECT_EQ(p1Choice.selection_slots(1).label(), "a Shrine card");
    EXPECT_EQ(p2Choice.selection_slots_size(), 0);
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);

    ruled::v1::RuledEventBatch malformed = batch;
    malformed.mutable_events(0)
        ->mutable_resolution_choice_required()
        ->mutable_selection_slots(0)
        ->add_candidate_indices(99);
    const auto malformedForP1 = redactFor(malformed, p1);
    const auto &malformedChoice = malformedForP1.events(0).resolution_choice_required();
    EXPECT_EQ(malformedChoice.selection_slots_size(), 0);
    EXPECT_EQ(malformedChoice.candidate_object_ids_size(), 3);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.mutable_batch()->CopyFrom(batch);
    updatePendingResolutionChoiceCache(response);
    ResponseContainer deciderReconnect(-1);
    game->createGameJoinedEvent(p1, deciderReconnect, true);
    const auto *deciderContainer =
        dynamic_cast<const GameEventContainer *>(deciderReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(deciderContainer, nullptr);
    ruled::v1::RuledEventBatch restoredForDecider;
    ASSERT_TRUE(restoredForDecider.ParseFromString(
        deciderContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *restoredDeciderChoice = onlyResolutionChoice(restoredForDecider);
    ASSERT_NE(restoredDeciderChoice, nullptr);
    EXPECT_EQ(restoredDeciderChoice->selection_slots_size(), 2);

    ResponseContainer observerReconnect(-1);
    game->createGameJoinedEvent(p2, observerReconnect, true);
    const auto *observerContainer =
        dynamic_cast<const GameEventContainer *>(observerReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(observerContainer, nullptr);
    ruled::v1::RuledEventBatch restoredForObserver;
    ASSERT_TRUE(restoredForObserver.ParseFromString(
        observerContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *restoredObserverChoice = onlyResolutionChoice(restoredForObserver);
    ASSERT_NE(restoredObserverChoice, nullptr);
    EXPECT_EQ(restoredObserverChoice->selection_slots_size(), 0);
}

// CR 101.4: a player-set hidden choice advances from one decider to the next. Every replacement
// prompt must bind only that player's physical hand ids and reduce to an identity-free wait prompt
// for the other participant.
TEST_F(RuledBatchTest, SequentialPrivateHandChoicesSwitchPhysicalBindingAndRedaction)
{
    Server_Card *p1Card = addCardToHand(p1, QStringLiteral("Grizzly Bears"));
    Server_Card *p2Card = addCardToHand(p2, QStringLiteral("Hill Giant"));
    ruled::v1::RuledPerPlayerView p1View;
    p1View.set_player_id(p1->getPlayerId());
    auto *p1Hand = p1View.add_hand_cards();
    p1Hand->set_object_id(501u);
    p1Hand->set_card_id("grizzly_bears");
    applyZoneView(p1, p1View, nullptr);
    ruled::v1::RuledPerPlayerView p2View;
    p2View.set_player_id(p2->getPlayerId());
    auto *p2Hand = p2View.add_hand_cards();
    p2Hand->set_object_id(601u);
    p2Hand->set_card_id("hill_giant");
    applyZoneView(p2, p2View, nullptr);

    auto makeChoice = [](int decider, quint32 objectId, const char *cardId, const char *name) {
        ruled::v1::RuledEventBatch batch;
        auto *choice = batch.add_events()->mutable_resolution_choice_required();
        choice->set_deciding_player_id(decider);
        choice->set_choice_kind(ruled::v1::CHOICE_KIND_HAND_CARDS);
        choice->set_prompt_text("Choose one card to discard.");
        choice->set_min(1);
        choice->set_max(1);
        choice->add_candidate_object_ids(objectId);
        choice->add_candidate_card_ids(cardId);
        choice->add_candidate_names(name);
        choice->add_candidate_selectable(true);
        return batch;
    };
    auto findChoice = [](const ruled::v1::RuledEventBatch &batch) -> const ruled::v1::ResolutionChoiceRequired * {
        const auto it = std::find_if(batch.events().begin(), batch.events().end(),
                                     [](const auto &event) { return event.has_resolution_choice_required(); });
        return it == batch.events().end() ? nullptr : &it->resolution_choice_required();
    };

    const auto first = makeChoice(p1->getPlayerId(), 501u, "grizzly_bears", "Grizzly Bears");
    const auto firstForP1 = redactFor(first, p1);
    const auto firstForP2 = redactFor(first, p2);
    const auto *firstP1Choice = findChoice(firstForP1);
    const auto *firstP2Choice = findChoice(firstForP2);
    ASSERT_NE(firstP1Choice, nullptr);
    ASSERT_NE(firstP2Choice, nullptr);
    ASSERT_EQ(firstP1Choice->candidate_server_card_ids_size(), 1);
    EXPECT_EQ(firstP1Choice->candidate_server_card_ids(0), p1Card->getId());
    EXPECT_EQ(firstP2Choice->candidate_object_ids_size(), 0);
    EXPECT_EQ(firstP2Choice->prompt_text(), "Opponent is making a resolution choice.");

    const auto second = makeChoice(p2->getPlayerId(), 601u, "hill_giant", "Hill Giant");
    const auto secondForP1 = redactFor(second, p1);
    const auto secondForP2 = redactFor(second, p2);
    const auto *secondP1Choice = findChoice(secondForP1);
    const auto *secondP2Choice = findChoice(secondForP2);
    ASSERT_NE(secondP1Choice, nullptr);
    ASSERT_NE(secondP2Choice, nullptr);
    EXPECT_EQ(secondP1Choice->candidate_object_ids_size(), 0);
    EXPECT_EQ(secondP1Choice->prompt_text(), "Opponent is making a resolution choice.");
    ASSERT_EQ(secondP2Choice->candidate_server_card_ids_size(), 1);
    EXPECT_EQ(secondP2Choice->candidate_server_card_ids(0), p2Card->getId());
    EXPECT_EQ(secondP2Choice->candidate_object_ids(0), 601u);
}

TEST_F(RuledBatchTest, ManifestDreadChoiceIsPrivateAndGetsDistinctPhysicalCandidateIds)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_MANIFEST_DREAD);
    choice->set_prompt_text("Choose one of the top two cards to manifest");
    for (const quint32 oid : {91u, 92u}) {
        choice->add_candidate_object_ids(oid);
    }
    choice->add_candidate_card_ids("hill_giant");
    choice->add_candidate_card_ids("forest");
    choice->add_candidate_names("Hill Giant");
    choice->add_candidate_names("Forest");

    const auto forP1 = redactFor(batch, p1);
    const auto p1ChoiceIt = std::find_if(forP1.events().begin(), forP1.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1ChoiceIt, forP1.events().end());
    const auto &p1Choice = p1ChoiceIt->resolution_choice_required();
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(1), 1);

    const auto forP2 = redactFor(batch, p2);
    const auto p2ChoiceIt = std::find_if(forP2.events().begin(), forP2.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2ChoiceIt, forP2.events().end());
    const auto &p2Choice = p2ChoiceIt->resolution_choice_required();
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_names_size(), 0);
    EXPECT_EQ(p2Choice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");
}

// Looking at a fixed library cohort exposes the same hidden information as scry, but the engine
// also identifies which displayed cards satisfy the effect's filter. Both parallel arrays belong
// only to the deciding player; the other seat gets a wait prompt and no eligibility oracle.
TEST_F(RuledBatchTest, LibraryLookChoiceKeepsImagesAndEligibilityPrivate)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_LIBRARY_LOOK);
    choice->set_min(2);
    choice->set_max(2);
    choice->set_prompt_text("Look at three cards. Choose two matching cards.");
    for (const quint32 oid : {81u, 82u, 83u}) {
        choice->add_candidate_object_ids(oid);
    }

    for (const char *cardId : {"forest", "grizzly_bears", "island"}) {
        choice->add_candidate_card_ids(cardId);
    }
    for (const char *name : {"Forest", "Grizzly Bears", "Island"}) {
        choice->add_candidate_names(name);
    }
    choice->add_candidate_selectable(true);
    choice->add_candidate_selectable(true);
    choice->add_candidate_selectable(false);

    const auto forP1 = redactFor(batch, p1);
    const auto p1ChoiceIt = std::find_if(forP1.events().begin(), forP1.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1ChoiceIt, forP1.events().end());
    const auto &p1Choice = p1ChoiceIt->resolution_choice_required();
    EXPECT_EQ(p1Choice.min(), 2u);
    EXPECT_EQ(p1Choice.max(), 2u);
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 3);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(1), 1);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(2), 2);
    ASSERT_EQ(p1Choice.candidate_selectable_size(), 3);
    EXPECT_TRUE(p1Choice.candidate_selectable(0));
    EXPECT_TRUE(p1Choice.candidate_selectable(1));
    EXPECT_FALSE(p1Choice.candidate_selectable(2));

    const auto forP2 = redactFor(batch, p2);
    const auto p2ChoiceIt = std::find_if(forP2.events().begin(), forP2.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2ChoiceIt, forP2.events().end());
    const auto &p2Choice = p2ChoiceIt->resolution_choice_required();
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_names_size(), 0);
    EXPECT_EQ(p2Choice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_selectable_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");

    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    const auto forSpectator = redactFor(batch, spectator);
    const auto spectatorChoice = std::find_if(forSpectator.events().begin(), forSpectator.events().end(),
                                            [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(spectatorChoice, forSpectator.events().end());
    const auto &hidden = spectatorChoice->resolution_choice_required();
    EXPECT_EQ(hidden.candidate_object_ids_size(), 0);
    EXPECT_EQ(hidden.candidate_card_ids_size(), 0);
    EXPECT_EQ(hidden.candidate_names_size(), 0);
    EXPECT_EQ(hidden.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(hidden.candidate_selectable_size(), 0);
    EXPECT_EQ(hidden.prompt_text(), "Opponent is making a resolution choice.");
}

TEST_F(RuledBatchTest, LibraryLookLandAndNonlandWaitingPayloadsMatchLiveAndOnReconnect)
{
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    std::string previousLive[2];
    std::string previousReconnect[2];
    for (const bool land : {false, true}) {
        ruled::v1::RuledEventBatch batch;
        auto *choice = batch.add_events()->mutable_resolution_choice_required();
        choice->set_deciding_player_id(p1->getPlayerId());
        choice->set_choice_kind(ruled::v1::CHOICE_KIND_LIBRARY_LOOK);
        choice->set_min(0);
        choice->set_max(land ? 1 : 0);
        choice->set_prompt_text("Look at the top card. You may put it onto the battlefield if it is a land.");
        choice->add_candidate_object_ids(81);
        choice->add_candidate_card_ids(land ? "forest" : "divination");
        choice->add_candidate_names(land ? "Forest" : "Divination");
        choice->add_candidate_selectable(land);
        const auto owner = redactFor(batch, p1);
        const auto &ownerChoice = owner.events(0).resolution_choice_required();
        EXPECT_EQ(ownerChoice.max(), land ? 1u : 0u);
        ASSERT_EQ(ownerChoice.candidate_names_size(), 1);
        EXPECT_EQ(ownerChoice.candidate_names(0), land ? "Forest" : "Divination");
        ASSERT_EQ(ownerChoice.candidate_selectable_size(), 1);
        EXPECT_EQ(ownerChoice.candidate_selectable(0), land);
        ASSERT_EQ(ownerChoice.candidate_server_card_ids_size(), 1);
        int index = 0;
        for (auto *participant : {p2, spectator}) {
            const auto observer = redactFor(batch, participant);
            const auto &hidden = observer.events(0).resolution_choice_required();
            EXPECT_EQ(hidden.min(), 0u);
            EXPECT_EQ(hidden.max(), 0u);
            EXPECT_EQ(hidden.candidate_object_ids_size(), 0);
            EXPECT_EQ(hidden.candidate_card_ids_size(), 0);
            EXPECT_EQ(hidden.candidate_names_size(), 0);
            EXPECT_EQ(hidden.candidate_server_card_ids_size(), 0);
            EXPECT_EQ(hidden.candidate_selectable_size(), 0);
            if (land)
                EXPECT_EQ(hidden.SerializeAsString(), previousLive[index]);
            else
                previousLive[index] = hidden.SerializeAsString();
            ++index;
        }
        ruled::v1::IpcResponse response;
        response.set_ok(true);
        response.mutable_batch()->CopyFrom(batch);
        updatePendingResolutionChoiceCache(response);
        index = 0;
        for (auto *participant : {p2, spectator, p1}) {
            ResponseContainer reconnect(-1);
            game->createGameJoinedEvent(participant, reconnect, true);
            const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
            ASSERT_NE(container, nullptr);
            ruled::v1::RuledEventBatch restored;
            ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
            const auto found = std::find_if(restored.events().begin(), restored.events().end(),
                [](const auto &event) { return event.has_resolution_choice_required(); });
            ASSERT_NE(found, restored.events().end());
            const auto &hidden = found->resolution_choice_required();
            if (participant == p1) {
                EXPECT_EQ(hidden.max(), land ? 1u : 0u);
                ASSERT_EQ(hidden.candidate_names_size(), 1);
                EXPECT_EQ(hidden.candidate_names(0), land ? "Forest" : "Divination");
                ASSERT_EQ(hidden.candidate_selectable_size(), 1);
                EXPECT_EQ(hidden.candidate_selectable(0), land);
            } else {
                EXPECT_EQ(hidden.min(), 0u);
                EXPECT_EQ(hidden.max(), 0u);
                EXPECT_EQ(hidden.SerializeAsString(), previousLive[index]);
                if (land)
                    EXPECT_EQ(hidden.SerializeAsString(), previousReconnect[index]);
                else
                    previousReconnect[index] = hidden.SerializeAsString();
            }
            ++index;
        }
    }
}

TEST_F(RuledBatchTest, MultiZoneSearchMetadataAndTransientIdsAreDeciderPrivate)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_ZONE_SEARCH);
    choice->set_prompt_text("Search hand, graveyard, and library");
    for (const quint32 oid : {501u, 501u, 777u})
        choice->add_candidate_object_ids(oid);
    for (int i = 0; i < 3; ++i) {
        choice->add_candidate_card_ids("altanak");
        choice->add_candidate_names("Altanak, the Thrice-Called");
    }
    choice->add_candidate_source_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
    choice->add_candidate_source_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD);
    choice->add_candidate_source_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_LIBRARY);

    const auto forP1 = redactFor(batch, p1);
    const auto p1It = std::find_if(forP1.events().begin(), forP1.events().end(),
                                   [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1It, forP1.events().end());
    const auto &p1Choice = p1It->resolution_choice_required();
    EXPECT_EQ(p1Choice.candidate_source_zones_size(), 3);
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 3);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(1), 1);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(2), 2);

    const auto forP2 = redactFor(batch, p2);
    const auto p2It = std::find_if(forP2.events().begin(), forP2.events().end(),
                                   [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2It, forP2.events().end());
    const auto &p2Choice = p2It->resolution_choice_required();
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_names_size(), 0);
    EXPECT_EQ(p2Choice.candidate_source_zones_size(), 0);
    EXPECT_EQ(p2Choice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");
}

TEST_F(RuledBatchTest, CardNamePromptIsPublicAndTargetManaValuesStayWithTheChooser)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_CARD_NAME);
    choice->set_prompt_text("P1: choose a card name.");
    choice->set_min(1);
    choice->set_max(1);
    auto *trigger = batch.add_events()->mutable_trigger_needs_target();
    trigger->set_controller_player_id(1);
    auto *group = trigger->mutable_targets()->add_groups();
    group->add_valid_graveyard_ids(501);
    group->mutable_mana_value_budget()->set_maximum(4);
    group->mutable_mana_value_budget()->add_graveyard_mana_values(2);

    for (auto *participant : {p1, p2}) {
        const auto routed = redactFor(batch, participant);
        const auto &name = routed.events(0).resolution_choice_required();
        EXPECT_EQ(name.prompt_text(), "P1: choose a card name.");
        EXPECT_EQ(name.choice_kind(), ruled::v1::CHOICE_KIND_CARD_NAME);
        const auto &targets = routed.events(1).trigger_needs_target().targets();
        if (participant == p1) {
            ASSERT_EQ(targets.groups_size(), 1);
            EXPECT_EQ(targets.groups(0).mana_value_budget().maximum(), 4u);
            EXPECT_EQ(targets.groups(0).mana_value_budget().graveyard_mana_values(0), 2u);
        } else {
            EXPECT_EQ(targets.groups_size(), 0);
        }
    }
}

TEST_F(RuledBatchTest, FixedPublicZoneSearchFixtureMetadataAndTransientIdsAreDeciderPrivate)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_ZONE_SEARCH);
    choice->set_prompt_text("P1: choose one card from the public zones shown.");
    choice->set_min(1);
    choice->set_max(1);

    const std::vector<std::pair<quint32, ruled::v1::ChoiceCandidateSourceZone>> candidates{
        {501u, ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_BATTLEFIELD},
        {502u, ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD},
        {503u, ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_EXILE},
        {504u, ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_STACK},
        {505u, ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_COMMAND},
    };
    const std::vector<std::pair<const char *, const char *>> identities{
        {"forest", "Forest"},
        {"serra_angel", "Serra Angel"},
        {"shock", "Shock"},
        {"opt", "Opt"},
        {"kami_of_the_crescent_moon", "Kami of the Crescent Moon"},
    };
    for (std::size_t index = 0; index < candidates.size(); ++index) {
        choice->add_candidate_object_ids(candidates[index].first);
        choice->add_candidate_source_zones(candidates[index].second);
        choice->add_candidate_card_ids(identities[index].first);
        choice->add_candidate_names(identities[index].second);
        choice->add_candidate_selectable(true);
    }
    choice->set_source_object_id(504u);

    const auto forP1 = redactFor(batch, p1);
    const auto p1It = std::find_if(forP1.events().begin(), forP1.events().end(),
                                   [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1It, forP1.events().end());
    const auto &p1Choice = p1It->resolution_choice_required();
    ASSERT_EQ(p1Choice.candidate_object_ids_size(), 5);
    ASSERT_EQ(p1Choice.candidate_source_zones_size(), 5);
    ASSERT_EQ(p1Choice.candidate_card_ids_size(), 5);
    ASSERT_EQ(p1Choice.candidate_names_size(), 5);
    ASSERT_EQ(p1Choice.candidate_selectable_size(), 5);
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 5);
    EXPECT_EQ(p1Choice.source_object_id(), 504u);
    for (int index = 0; index < 5; ++index) {
        EXPECT_EQ(p1Choice.candidate_server_card_ids(index), index);
        EXPECT_EQ(p1Choice.candidate_object_ids(index), candidates[static_cast<std::size_t>(index)].first);
        EXPECT_EQ(p1Choice.candidate_source_zones(index), candidates[static_cast<std::size_t>(index)].second);
        EXPECT_EQ(p1Choice.candidate_card_ids(index), identities[static_cast<std::size_t>(index)].first);
        EXPECT_EQ(p1Choice.candidate_names(index), identities[static_cast<std::size_t>(index)].second);
        EXPECT_TRUE(p1Choice.candidate_selectable(index));
    }

    const auto forP2 = redactFor(batch, p2);
    const auto p2It = std::find_if(forP2.events().begin(), forP2.events().end(),
                                   [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2It, forP2.events().end());
    const auto &p2Choice = p2It->resolution_choice_required();
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_source_zones_size(), 0);
    EXPECT_EQ(p2Choice.candidate_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_names_size(), 0);
    EXPECT_EQ(p2Choice.candidate_selectable_size(), 0);
    EXPECT_EQ(p2Choice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");
}

TEST_F(RuledBatchTest, BeholdMixedZoneCandidatesAreDeciderPrivate)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_BEHOLD);
    choice->set_prompt_text("You may behold an Elf");
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(501);
    choice->add_candidate_object_ids(777);
    choice->add_candidate_card_ids("llanowar_elves");
    choice->add_candidate_card_ids("safewright_cavalry");
    choice->add_candidate_names("Llanowar Elves");
    choice->add_candidate_names("Safewright Cavalry");
    choice->add_candidate_source_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
    choice->add_candidate_source_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_BATTLEFIELD);

    const auto forP1 = redactFor(batch, p1);
    const auto p1It = std::find_if(forP1.events().begin(), forP1.events().end(),
                                   [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1It, forP1.events().end());
    const auto &p1Choice = p1It->resolution_choice_required();
    EXPECT_EQ(p1Choice.candidate_object_ids_size(), 2);
    EXPECT_EQ(p1Choice.candidate_source_zones_size(), 2);
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(1), 1);

    const auto forP2 = redactFor(batch, p2);
    const auto p2It = std::find_if(forP2.events().begin(), forP2.events().end(),
                                   [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2It, forP2.events().end());
    const auto &p2Choice = p2It->resolution_choice_required();
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_names_size(), 0);
    EXPECT_EQ(p2Choice.candidate_source_zones_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");

    ruled::v1::RuledEventBatch malformed;
    auto *bad = malformed.add_events()->mutable_resolution_choice_required();
    bad->CopyFrom(*choice);
    bad->mutable_candidate_source_zones()->RemoveLast();
    const auto malformedForP1 = redactFor(malformed, p1);
    const auto malformedIt = std::find_if(malformedForP1.events().begin(), malformedForP1.events().end(),
                                          [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(malformedIt, malformedForP1.events().end());
    const auto &malformedChoice = malformedIt->resolution_choice_required();
    EXPECT_EQ(malformedChoice.candidate_object_ids_size(), 0);
    EXPECT_EQ(malformedChoice.candidate_source_zones_size(), 0);
    EXPECT_EQ(malformedChoice.prompt_text(), "Resolution choice metadata is unavailable.");
}

// Private "look" effects such as Cracked Skull expose the complete target hand and the
// engine-authored eligibility mask only to the deciding player. The other seat gets neither the
// identities nor a derived type oracle.
TEST_F(RuledBatchTest, OpponentHandChoiceKeepsIdentitiesAndEligibilityPrivate)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_OPPONENT_HAND);
    choice->set_prompt_text("Choose a nonland card to exile.");
    choice->set_min(1);
    choice->set_max(1);
    for (const quint32 oid : {101u, 102u}) {
        choice->add_candidate_object_ids(oid);
    }
    for (const char *cardId : {"forest", "grizzly_bears"}) {
        choice->add_candidate_card_ids(cardId);
    }
    for (const char *name : {"Forest", "Grizzly Bears"}) {
        choice->add_candidate_names(name);
    }
    choice->add_candidate_selectable(false);
    choice->add_candidate_selectable(true);

    const auto forP1 = redactFor(batch, p1);
    const auto p1ChoiceIt = std::find_if(forP1.events().begin(), forP1.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1ChoiceIt, forP1.events().end());
    const auto &p1Choice = p1ChoiceIt->resolution_choice_required();
    ASSERT_EQ(p1Choice.candidate_names_size(), 2);
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(1), 1);
    ASSERT_EQ(p1Choice.candidate_selectable_size(), 2);
    EXPECT_FALSE(p1Choice.candidate_selectable(0));
    EXPECT_TRUE(p1Choice.candidate_selectable(1));

    const auto forP2 = redactFor(batch, p2);
    const auto p2ChoiceIt = std::find_if(forP2.events().begin(), forP2.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2ChoiceIt, forP2.events().end());
    const auto &p2Choice = p2ChoiceIt->resolution_choice_required();
    EXPECT_EQ(p2Choice.candidate_object_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_names_size(), 0);
    EXPECT_EQ(p2Choice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(p2Choice.candidate_selectable_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");
}

// CR 701.20a/e: a public reveal is visible to every participant, while CR 608.2d still gives
// only the deciding player submission authority and the engine-authored eligibility mask.
TEST_F(RuledBatchTest, PublicOpponentHandRevealPublishesIdentityButNotSelectionAuthority)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_OPPONENT_HAND);
    choice->set_prompt_text("Choose a nonland card to exile.");
    choice->set_min(1);
    choice->set_max(1);
    choice->mutable_public_reveal();
    choice->mutable_public_reveal()->set_zone_owner_player_id(2);
    for (const quint32 oid : {101u, 102u}) {
        choice->add_candidate_object_ids(oid);
    }
    for (const char *cardId : {"forest", "grizzly_bears"}) {
        choice->add_candidate_card_ids(cardId);
    }
    for (const char *name : {"Forest", "Grizzly Bears"}) {
        choice->add_candidate_names(name);
    }
    choice->add_candidate_selectable(false);
    choice->add_candidate_selectable(true);

    const auto forP1 = redactFor(batch, p1);
    const auto p1ChoiceIt = std::find_if(forP1.events().begin(), forP1.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1ChoiceIt, forP1.events().end());
    const auto &p1Choice = p1ChoiceIt->resolution_choice_required();
    ASSERT_EQ(p1Choice.candidate_names_size(), 2);
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(1), 1);
    ASSERT_EQ(p1Choice.candidate_selectable_size(), 2);
    EXPECT_FALSE(p1Choice.candidate_selectable(0));
    EXPECT_TRUE(p1Choice.candidate_selectable(1));
    EXPECT_EQ(p1Choice.prompt_text(), "Choose a nonland card to exile.");

    const auto forP2 = redactFor(batch, p2);
    const auto p2ChoiceIt = std::find_if(forP2.events().begin(), forP2.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2ChoiceIt, forP2.events().end());
    const auto &p2Choice = p2ChoiceIt->resolution_choice_required();
    ASSERT_EQ(p2Choice.candidate_object_ids_size(), 2);
    ASSERT_EQ(p2Choice.candidate_card_ids_size(), 2);
    ASSERT_EQ(p2Choice.candidate_names_size(), 2);
    ASSERT_EQ(p2Choice.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(p2Choice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(p2Choice.candidate_server_card_ids(1), 1);
    EXPECT_EQ(p2Choice.candidate_selectable_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");
    EXPECT_TRUE(p2Choice.has_public_reveal());
    ASSERT_TRUE(p2Choice.has_public_reveal());
    EXPECT_EQ(p2Choice.public_reveal().zone_owner_player_id(), 2);
}

// CR 701.44a: Explore reveals the top library card to every participant, but only that
// permanent's controller may choose whether a revealed nonland goes to the graveyard.
TEST_F(RuledBatchTest, PublicExploreLibraryRevealPublishesIdentityButNotSelectionAuthority)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_LIBRARY_LOOK);
    choice->set_prompt_text("Put the revealed card into your graveyard?");
    choice->set_min(0);
    choice->set_max(1);
    choice->mutable_public_reveal();
    choice->mutable_public_reveal()->set_zone_owner_player_id(1);
    choice->add_candidate_object_ids(101);
    choice->add_candidate_card_ids("grizzly_bears");
    choice->add_candidate_names("Grizzly Bears");
    choice->add_candidate_selectable(true);

    const auto forP1 = redactFor(batch, p1);
    const auto p1ChoiceIt = std::find_if(forP1.events().begin(), forP1.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p1ChoiceIt, forP1.events().end());
    const auto &p1Choice = p1ChoiceIt->resolution_choice_required();
    ASSERT_EQ(p1Choice.candidate_names_size(), 1);
    ASSERT_EQ(p1Choice.candidate_server_card_ids_size(), 1);
    EXPECT_EQ(p1Choice.candidate_server_card_ids(0), 0);
    ASSERT_EQ(p1Choice.candidate_selectable_size(), 1);
    EXPECT_TRUE(p1Choice.candidate_selectable(0));
    EXPECT_EQ(p1Choice.prompt_text(), "Put the revealed card into your graveyard?");

    const auto forP2 = redactFor(batch, p2);
    const auto p2ChoiceIt = std::find_if(forP2.events().begin(), forP2.events().end(),
                                         [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(p2ChoiceIt, forP2.events().end());
    const auto &p2Choice = p2ChoiceIt->resolution_choice_required();
    ASSERT_EQ(p2Choice.candidate_object_ids_size(), 1);
    ASSERT_EQ(p2Choice.candidate_card_ids_size(), 1);
    ASSERT_EQ(p2Choice.candidate_names_size(), 1);
    ASSERT_EQ(p2Choice.candidate_server_card_ids_size(), 1);
    EXPECT_EQ(p2Choice.candidate_names(0), "Grizzly Bears");
    EXPECT_EQ(p2Choice.candidate_selectable_size(), 0);
    EXPECT_EQ(p2Choice.prompt_text(), "Opponent is making a resolution choice.");
    EXPECT_TRUE(p2Choice.has_public_reveal());
    ASSERT_TRUE(p2Choice.has_public_reveal());
    EXPECT_EQ(p2Choice.public_reveal().zone_owner_player_id(), 1);
}

TEST_F(RuledBatchTest, PendingPublicRevealIsRestoredOnJoinAndClearedByNextAuthoritativeBatch)
{
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_OPPONENT_HAND);
    choice->set_prompt_text("Choose a nonland card to exile.");
    choice->mutable_public_reveal();
    choice->mutable_public_reveal()->set_zone_owner_player_id(2);
    choice->add_candidate_object_ids(101);
    choice->add_candidate_card_ids("grizzly_bears");
    choice->add_candidate_names("Grizzly Bears");
    choice->add_candidate_selectable(true);
    updatePendingResolutionChoiceCache(response);

    ResponseContainer reconnect(-1);
    game->createGameJoinedEvent(p2, reconnect, true);
    ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
    const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
    ASSERT_NE(container, nullptr);
    ASSERT_EQ(container->event_list_size(), 1);
    const auto &event = container->event_list(0);
    ASSERT_TRUE(event.HasExtension(Event_RuledPayload::ext));
    ruled::v1::RuledEventBatch restored;
    ASSERT_TRUE(restored.ParseFromString(event.GetExtension(Event_RuledPayload::ext).payload()));
    expectReconnectRestoresFaceDownMap(reconnect, p2->getPlayerId());
    const auto restoredChoiceEvent = std::find_if(restored.events().begin(), restored.events().end(),
                                                  [](const auto &candidate) {
                                                      return candidate.has_resolution_choice_required();
                                                  });
    ASSERT_NE(restoredChoiceEvent, restored.events().end());
    const auto &restoredChoice = restoredChoiceEvent->resolution_choice_required();
    ASSERT_EQ(restoredChoice.candidate_names_size(), 1);
    EXPECT_EQ(restoredChoice.candidate_names(0), "Grizzly Bears");
    ASSERT_EQ(restoredChoice.candidate_server_card_ids_size(), 1);
    EXPECT_EQ(restoredChoice.candidate_server_card_ids(0), 0);
    EXPECT_EQ(restoredChoice.candidate_selectable_size(), 0);

    ruled::v1::IpcResponse preview;
    preview.set_ok(true);
    preview.mutable_batch()->add_events()->mutable_attackers_preview()->set_declaring_player_id(1);
    game->ruled()->broadcastRuledResponse(preview, false);

    ResponseContainer afterPreview(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p2, afterPreview);
    ASSERT_EQ(afterPreview.getPostResponseQueue().size(), 1)
        << "a non-authoritative preview must not replace the reconnect choice cache";
    const auto *afterPreviewContainer =
        dynamic_cast<const GameEventContainer *>(afterPreview.getPostResponseQueue().last().second);
    ASSERT_NE(afterPreviewContainer, nullptr);
    ASSERT_EQ(afterPreviewContainer->event_list_size(), 1);
    ruled::v1::RuledEventBatch afterPreviewBatch;
    ASSERT_TRUE(afterPreviewBatch.ParseFromString(
        afterPreviewContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto afterPreviewChoice =
        std::find_if(afterPreviewBatch.events().begin(), afterPreviewBatch.events().end(),
                     [](const auto &event) { return event.has_resolution_choice_required(); });
    ASSERT_NE(afterPreviewChoice, afterPreviewBatch.events().end());
    expectReconnectRestoresFaceDownMap(afterPreview, p2->getPlayerId());

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    completed.mutable_batch()->add_events()->mutable_log()->set_text("Choice completed.");
    updatePendingResolutionChoiceCache(completed);

    ResponseContainer afterCompletion(-1);
    game->createGameJoinedEvent(p2, afterCompletion, true);
    expectReconnectRestoresFaceDownMap(afterCompletion, p2->getPlayerId());
}

// CR 603.3b: which abilities triggered is public information, so unlike a resolution choice this
// event survives redaction intact for everyone. Only the *choice* belongs to the deciding player,
// and that is enforced by the engine rejecting a SubmitTriggerOrder from anyone else.
TEST_F(RuledBatchTest, TriggerOrderRequiredSurvivesRedactionForEveryParticipant)
{
    ruled::v1::RuledEventBatch batch;
    auto *order = batch.add_events()->mutable_trigger_order_required();
    order->set_deciding_player_id(1);
    auto *first = order->add_candidates();
    first->set_trigger_object_id(501);
    first->set_source_permanent_id(41);
    first->set_source_card_name("Blood Artist");
    first->set_ability_text("Target player loses 1 life and you gain 1 life.");
    auto *second = order->add_candidates();
    second->set_trigger_object_id(502);
    second->set_source_permanent_id(42);
    second->set_source_card_name("Blood Artist");
    second->set_ability_text("Target player loses 1 life and you gain 1 life.");

    for (auto *participant : {p1, p2}) {
        const auto redacted = redactFor(batch, participant);
        const auto it = std::find_if(redacted.events().begin(), redacted.events().end(),
                                     [](const auto &event) { return event.has_trigger_order_required(); });
        ASSERT_NE(it, redacted.events().end()) << "the event must not be dropped for either seat";
        const auto &kept = it->trigger_order_required();
        EXPECT_EQ(kept.deciding_player_id(), 1);
        ASSERT_EQ(kept.candidates_size(), 2);
        EXPECT_EQ(kept.candidates(0).trigger_object_id(), 501u);
        EXPECT_EQ(kept.candidates(0).source_permanent_id(), 41u);
        EXPECT_EQ(kept.candidates(0).source_card_name(), "Blood Artist");
        EXPECT_FALSE(kept.candidates(1).ability_text().empty());
    }
}

// A player's speed ability has no source (CR 702.179d), so zero is not an object to project.
TEST_F(RuledBatchTest, SourcelessTriggerOrderCandidateSurvivesRedaction)
{
    ruled::v1::RuledEventBatch batch;
    auto *order = batch.add_events()->mutable_trigger_order_required();
    order->set_deciding_player_id(1);
    auto *candidate = order->add_candidates();
    candidate->set_trigger_object_id(503);
    candidate->set_source_card_name("Speed");

    for (auto *participant : {p1, p2}) {
        const auto redacted = redactFor(batch, participant);
        ASSERT_EQ(redacted.events_size(), 1);
        const auto &kept = redacted.events(0).trigger_order_required();
        ASSERT_EQ(kept.candidates_size(), 1);
        EXPECT_EQ(kept.candidates(0).trigger_object_id(), 503u);
        EXPECT_EQ(kept.candidates(0).source_permanent_id(), 0u);
        EXPECT_EQ(kept.candidates(0).source_card_name(), "Speed");
    }
}

// The relay needs no code for this event: nothing physical moves, so applying a batch containing
// only it must be a clean no-op. If a future change gives it card semantics, this fails first.
TEST_F(RuledBatchTest, TriggerOrderRequiredMovesNoPhysicalCards)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    const int tableCountBefore = p1->getZones().value(ZoneNames::TABLE)->getCards().size();

    ruled::v1::IpcResponse resp;
    auto *order = resp.mutable_batch()->add_events()->mutable_trigger_order_required();
    order->set_deciding_player_id(1);
    auto *candidate = order->add_candidates();
    candidate->set_trigger_object_id(501);
    candidate->set_source_permanent_id(41);
    candidate->set_source_card_name("Blood Artist");
    candidate->set_ability_text("Target player loses 1 life and you gain 1 life.");
    const auto outcome = callBatchApply(resp);

    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), tableCountBefore);
    EXPECT_FALSE(bear->getTapped());
    EXPECT_FALSE(outcome.zoneViewApplied);
    EXPECT_FALSE(outcome.handOrLibraryChanged);
    EXPECT_FALSE(outcome.tapStateEventsQueued);
    EXPECT_FALSE(outcome.phaseChanged);
}

TEST_F(RuledBatchTest, ZoneViewBuildsOidMapAndPropagatesTapState)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *wolf = addCardToTable(p1, "Timber Wolves");
    EXPECT_FALSE(bear->getTapped());
    EXPECT_FALSE(wolf->getTapped());

    ruled::v1::RuledPerPlayerView v = buildPerPlayerView(p1, {101u, 102u}, {true, false});

    GameEventStorage tapGes;
    // Default allowUntapReset=true (startup-style sync): engine may set taps freely.
    RuledPlayerBinding::RuledZoneSyncResult result = applyZoneView(p1, v, &tapGes);

    EXPECT_TRUE(result.tapStateChanged);
    EXPECT_TRUE(bear->getTapped());
    EXPECT_FALSE(wolf->getTapped());

    const QHash<quint32, int> &oidMap = result.engineOidToServerCardId;
    EXPECT_EQ(oidMap.value(101u, -1), bear->getId());
    EXPECT_EQ(oidMap.value(102u, -1), wolf->getId());

    EXPECT_EQ(findCardByEngineOid(p1, 101u), bear);
    EXPECT_EQ(findCardByEngineOid(p1, 102u), wolf);
    EXPECT_EQ(findCardByEngineOid(p1, 999u), nullptr);
}

TEST_F(RuledBatchTest, PhasedOutBattleMapRetainsPhysicalBindingAndUsesProtectorAnchorWithoutController)
{
    constexpr quint32 battleOid = 13101u;
    constexpr quint64 generation = 37u;
    seedCardCatalog({"Invasion of Zendikar"});

    // The physical card starts on the source seat's table with an established engine binding.
    // The synthetic source view retains the Battle on that seat, while its protector is the target
    // physical table. Controller is deliberately absent: map player_id below is a display anchor,
    // not evidence from which a controller can be inferred.
    Server_Card *physicalBattle = addCardToTable(p1, "Invasion of Zendikar");
    const int physicalCardId = physicalBattle->getId();
    auto initialView = buildPerPlayerView(p1, {battleOid}, {false});
    initialView.mutable_battlefield_objects(0)->set_zone_change_generation(generation);
    applyZoneView(p1, initialView, nullptr);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto *sourceView = zoneView->add_per_player();
    sourceView->set_player_id(p1->getPlayerId());
    auto *object = sourceView->add_battlefield_objects();
    object->set_object_id(battleOid);
    object->set_card_id("invasion_of_zendikar");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_zone_change_generation(generation);
    object->set_is_battle(true);
    object->set_battle_protector_player_id(p2->getPlayerId());
    object->set_phased_out(true);
    ASSERT_FALSE(object->has_controller_player_id());
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    ASSERT_TRUE(callBatchApply(response).zoneViewApplied);
    EXPECT_EQ(physicalBattle->getZone(), p2->getZones().value(ZoneNames::TABLE));
    EXPECT_EQ(physicalBattle->getId(), physicalCardId);
    EXPECT_EQ(bindingFor(p2).engineOidToServerCardId.value(battleOid, -1), physicalCardId);
    EXPECT_EQ(bindingFor(p2).engineOidToZoneChangeGeneration.value(battleOid, 0u), generation);
    EXPECT_TRUE(bindingFor(p2).isEngineOidPhasedOut(battleOid));
    EXPECT_FALSE(physicalBattle->getAnnotation().contains(QStringLiteral("Owner:")));
    EXPECT_FALSE(physicalBattle->getAnnotation().contains(QStringLiteral("Battle controller:")))
        << "the physical protector table is only a display anchor, not a controller fallback";

    const ruled::v1::RuledEventBatch maps = appendedServerMaps();
    const ruled::v1::BattlefieldObjectMap::Entry *row = nullptr;
    for (const auto &event : maps.events()) {
        if (!event.has_battlefield_object_map())
            continue;
        for (const auto &candidate : event.battlefield_object_map().entries()) {
            if (candidate.engine_object_id() == battleOid)
                row = &candidate;
        }
    }
    ASSERT_NE(row, nullptr);
    EXPECT_EQ(row->engine_object_id(), battleOid);
    EXPECT_EQ(row->server_card_id(), physicalCardId);
    EXPECT_EQ(row->player_id(), p2->getPlayerId());
    EXPECT_TRUE(row->phased_out());
}

TEST_F(RuledBatchTest, EnduringStoryViewCreatesOneOrdinaryUnboundBattlefieldToken)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto storyView = buildPerPlayerView(p1, {184u}, {false});
    storyView.set_has_enduring_story(true);
    *zoneView->add_per_player() = storyView;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    EXPECT_TRUE(callBatchApply(response).zoneViewApplied);
    const auto &tableCards = p1->getZones().value(ZoneNames::TABLE)->getCards();
    ASSERT_EQ(tableCards.size(), 2);
    const auto story = std::find_if(tableCards.begin(), tableCards.end(), [](const Server_Card *card) {
        return card && card->getName() == QStringLiteral("Enduring Story");
    });
    ASSERT_NE(story, tableCards.end());
    EXPECT_EQ((*story)->getAnnotation(), QStringLiteral("Token"));
    EXPECT_EQ((*story)->getY(), ruledBattlefieldGridY(false, false));
    EXPECT_EQ(findCardByEngineOid(p1, 184u), bear);
    EXPECT_EQ(bindingFor(p1).engineOidToServerCardId.size(), 1)
        << "the presentation-only story token must not acquire an engine ObjectId";

    EXPECT_TRUE(callBatchApply(response).zoneViewApplied);
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 2)
        << "repeated snapshots must not duplicate the helper token";
    EXPECT_EQ(findCardByEngineOid(p1, 184u), bear) << "the helper token must stay outside battlefield reconciliation";
}

TEST_F(RuledBatchTest, PreparationCopiesHaveDedicatedExileIdentityAndFullReplacementCleanup)
{
    seedCardCatalog({"Infirmary Healer // Stream of Life"});
    Server_Card *source = addCardToTable(p1, "Infirmary Healer // Stream of Life");
    Server_Card *physicalExile = addCardToExile(p1, "Infirmary Healer // Stream of Life");
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {203u}, {false});
    view.add_exile_object_ids(204u);
    view.add_exile_object_ids(9001u);
    auto *copy = view.add_exile_card_copies();
    copy->set_object_id(9001u);
    copy->set_display_name("Infirmary Healer // Stream of Life");
    copy->mutable_preparation_source()->set_object_id(203u);
    copy->mutable_preparation_source()->set_zone_change_generation(2u);
    view.add_exile_object_ids(9002u);
    auto *offeredCopy = view.add_exile_card_copies();
    offeredCopy->set_object_id(9002u);
    offeredCopy->set_display_name("Germination Practicum");
    view.mutable_battlefield_objects(0)->mutable_preparation()->set_copy_object_id(9001u);
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    EXPECT_TRUE(callBatchApply(response).zoneViewApplied);
    auto *exile = p1->getZones().value(ZoneNames::EXILE);
    ASSERT_EQ(exile->getCards().size(), 3);
    const auto *synthetic = bindingFor(p1).findExileCardByEngineOid(p1, 9001u);
    ASSERT_NE(synthetic, nullptr);
    EXPECT_NE(synthetic, physicalExile);
    EXPECT_EQ(synthetic->getName(), QStringLiteral("Infirmary Healer // Stream of Life"));
    EXPECT_EQ(synthetic->getAnnotation(), QStringLiteral("Prepare spell copy"));
    const auto *offered = bindingFor(p1).findExileCardByEngineOid(p1, 9002u);
    ASSERT_NE(offered, nullptr); // A copy that no permanent prepared, such as one from paradigm.
    EXPECT_EQ(offered->getAnnotation(), QStringLiteral("Copy"));
    EXPECT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, 204u), physicalExile);
    EXPECT_EQ(findCardByEngineOid(p1, 203u), source);
    const int copyCardId = synthetic->getId();
    callBatchApply(response);
    EXPECT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, 9001u)->getId(), copyCardId);

    ruled::v1::RuledCommand cast;
    auto *announcement = cast.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_exile_object_id(9001u);
    announcement->set_face_index(1u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending =
        (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(40u);
    pending->set_reserved_object_id(9001u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), cast, begun);
    EXPECT_TRUE(p1->getZones().value(ZoneNames::STACK)->getCards().isEmpty());
    EXPECT_EQ(findCardByEngineOid(p1, 203u), source);

    zoneView->set_battlefields_unchanged(true);
    auto *cleared = zoneView->mutable_per_player(0);
    cleared->clear_exile_card_copies();
    cleared->clear_exile_object_ids();
    cleared->add_exile_object_ids(204u);
    EXPECT_TRUE(callBatchApply(response).zoneViewApplied);
    ASSERT_EQ(exile->getCards().size(), 1);
    EXPECT_EQ(exile->getCards().first(), physicalExile);
    EXPECT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, 9001u), nullptr);
    EXPECT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, 9002u), nullptr);
    EXPECT_EQ(findCardByEngineOid(p1, 203u), source);
}

TEST_F(RuledBatchTest, GraveyardAlternativesReachOnlyTheDecider)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS);
    choice->set_min(0);
    choice->set_max(2);
    for (quint32 oid : {801u, 802u}) {
        choice->add_candidate_object_ids(oid);
        choice->add_candidate_card_ids("grizzly_bears");
        choice->add_candidate_names("Grizzly Bears");
        choice->add_candidate_source_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD);
    }
    for (quint32 count : {1u, 2u}) {
        auto *alternative = choice->add_selection_alternatives();
        alternative->set_count(count);
        alternative->add_candidate_indices(0);
        alternative->add_candidate_indices(1);
    }
    const auto ownerBatch = redactFor(batch, p1);
    const auto &owner = ownerBatch.events(0).resolution_choice_required();
    EXPECT_EQ(owner.max(), 2u);
    EXPECT_EQ(owner.selection_alternatives_size(), 2);
    EXPECT_EQ(owner.candidate_object_ids_size(), 2);
    EXPECT_EQ(owner.candidate_server_card_ids_size(), 2);
    const auto observerBatch = redactFor(batch, p2);
    EXPECT_EQ(observerBatch.events(0).resolution_choice_required().selection_alternatives_size(), 0);
}

TEST_F(RuledBatchTest, GraveyardTotalReachesOnlyTheDeciderAndSurvivesReconnect)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_GRAVEYARD_CARDS);
    choice->set_min(0);
    choice->set_max(2);
    for (quint32 oid : {801u, 802u}) {
        choice->add_candidate_object_ids(oid);
        choice->add_candidate_card_ids("grizzly_bears");
        choice->add_candidate_names("Grizzly Bears");
        choice->add_candidate_source_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD);
        choice->add_candidate_contributions(2);
    }
    choice->mutable_aggregate_minimum()->set_minimum(4);
    choice->mutable_aggregate_minimum()->set_contribution_kind(ruled::v1::OBJECT_CONTRIBUTION_KIND_MANA_VALUE);

    const auto expectView = [this](const ruled::v1::ResolutionChoiceRequired &view, Server_Player *participant) {
        const bool decider = participant == p1;
        EXPECT_EQ(view.has_aggregate_minimum(), decider);
        EXPECT_EQ(view.aggregate_minimum().minimum(), decider ? 4u : 0u);
        EXPECT_EQ(view.candidate_contributions_size(), decider ? 2 : 0);
    };
    for (auto *participant : {p1, p2})
        expectView(redactFor(batch, participant).events(0).resolution_choice_required(), participant);

    auto invalid = batch;
    invalid.mutable_events(0)->mutable_resolution_choice_required()->add_candidate_contributions(2);
    const auto rejectedBatch = redactFor(invalid, p1);
    const auto &rejected = rejectedBatch.events(0).resolution_choice_required();
    EXPECT_FALSE(rejected.has_aggregate_minimum());
    EXPECT_EQ(rejected.candidate_object_ids_size(), 0);
    EXPECT_GT(rejected.min(), rejected.max());

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.mutable_batch()->CopyFrom(batch);
    updatePendingResolutionChoiceCache(response);
    for (auto *participant : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(participant, reconnect, true);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto *restoredChoice = onlyResolutionChoice(restored);
        ASSERT_NE(restoredChoice, nullptr);
        expectView(*restoredChoice, participant);
    }
}

TEST_F(RuledBatchTest, LibraryAlternativesArePrivateValidatedAndRestoredOnReconnect)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_LIBRARY_SEARCH);
    choice->set_min(0);
    choice->set_max(2);
    for (quint32 oid : {801u, 802u, 803u}) {
        choice->add_candidate_object_ids(oid);
        choice->add_candidate_card_ids("forest");
        choice->add_candidate_names("Forest");
    }
    auto *one = choice->add_selection_alternatives();
    one->set_count(1);
    for (quint32 index : {0u, 1u, 2u})
        one->add_candidate_indices(index);
    auto *two = choice->add_selection_alternatives();
    two->set_count(2);
    two->add_candidate_indices(0);
    two->add_candidate_indices(1);
    const auto owner = redactFor(batch, p1);
    ASSERT_EQ(owner.events(0).resolution_choice_required().selection_alternatives_size(), 2);
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    for (auto *participant : {p2, spectator}) {
        const auto observer = redactFor(batch, participant);
        const auto &hidden = observer.events(0).resolution_choice_required();
        EXPECT_EQ(hidden.selection_alternatives_size(), 0);
        EXPECT_EQ(hidden.candidate_object_ids_size(), 0);
        EXPECT_EQ(hidden.candidate_card_ids_size(), 0);
        EXPECT_EQ(hidden.candidate_names_size(), 0);
    }
    for (int malformed = 0; malformed < 5; ++malformed) {
        auto invalid = batch;
        auto *bad = invalid.mutable_events(0)->mutable_resolution_choice_required();
        if (malformed == 0)
            bad->mutable_selection_alternatives(0)->add_candidate_indices(99);
        if (malformed == 1)
            bad->mutable_selection_alternatives(0)->add_candidate_indices(0);
        if (malformed == 2)
            bad->mutable_selection_alternatives(0)->set_count(0);
        if (malformed == 3)
            bad->mutable_selection_alternatives(0)->set_count(3);
        if (malformed == 4)
            bad->set_choice_kind(ruled::v1::CHOICE_KIND_ZONE_SEARCH);
        const auto rejected = redactFor(invalid, p1);
        EXPECT_EQ(rejected.events(0).resolution_choice_required().selection_alternatives_size(), 0);
        EXPECT_EQ(rejected.events(0).resolution_choice_required().candidate_object_ids_size(), 0);
        EXPECT_GT(rejected.events(0).resolution_choice_required().min(), rejected.events(0).resolution_choice_required().max());
    }
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.mutable_batch()->CopyFrom(batch);
    updatePendingResolutionChoiceCache(response);
    for (auto *participant : {p1, p2, spectator}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(participant, reconnect, true);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto *restoredChoice = onlyResolutionChoice(restored);
        ASSERT_NE(restoredChoice, nullptr);
        EXPECT_EQ(restoredChoice->selection_alternatives_size(), participant == p1 ? 2 : 0);
    }
}

TEST_F(RuledBatchTest, SimultaneousEntryOrderCandidatesStayPrivateUntilEntryCommits)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_SIMULTANEOUS_ENTRY_ORDER);
    choice->set_prompt_text("Choose timestamp order");
    choice->set_min(2);
    choice->set_max(2);
    choice->set_ordered(true);
    choice->add_candidate_object_ids(77);
    choice->add_candidate_object_ids(78);
    choice->add_candidate_card_ids("folio_of_fancies");
    choice->add_candidate_card_ids("twenty-toed_toad");
    choice->add_candidate_names("Folio of Fancies");
    choice->add_candidate_names("Twenty-Toed Toad");

    const auto forP1 = redactFor(batch, p1);
    const auto &owner = forP1.events(0).resolution_choice_required();
    EXPECT_EQ(owner.candidate_object_ids_size(), 2);
    EXPECT_EQ(owner.candidate_names_size(), 2);
    EXPECT_EQ(owner.candidate_server_card_ids_size(), 2);
    const auto forP2 = redactFor(batch, p2);
    const auto &observer = forP2.events(0).resolution_choice_required();
    EXPECT_EQ(observer.candidate_object_ids_size(), 0);
    EXPECT_EQ(observer.candidate_card_ids_size(), 0);
    EXPECT_EQ(observer.candidate_names_size(), 0);
    EXPECT_EQ(observer.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(observer.prompt_text(), "Opponent is making a resolution choice.");
}

TEST_F(RuledBatchTest, PublicGiftsGraveyardSubsetStaysVisibleThroughEntryOrderRouting)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_SIMULTANEOUS_ENTRY_ORDER);
    choice->set_prompt_text("Choose the order of the graveyard cards.");
    choice->set_min(2);
    choice->set_max(2);
    choice->set_ordered(true);

    auto *reveal = choice->mutable_public_reveal();
    reveal->set_reveal_id("gifts:4043:stack:900:cursor:0");
    reveal->set_source_object_id(900);
    reveal->set_source_zone(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_LIBRARY);
    reveal->set_zone_owner_player_id(p1->getPlayerId());
    reveal->set_source_description("Gifts Ungiven");
    const char *names[] = {"Forest", "Island", "Plains", "Swamp"};
    for (int i = 0; i < 4; ++i) {
        auto *card = reveal->add_cards();
        card->set_object_id(900u + static_cast<quint32>(i));
        card->set_zone_change_generation(4);
        card->set_card_id(QString::fromLatin1(names[i]).toLower().toStdString());
        card->set_card_name(names[i]);
    }
    for (const int revealIndex : {3, 1}) {
        const auto &card = reveal->cards(revealIndex);
        choice->add_candidate_object_ids(card.object_id());
        choice->add_candidate_card_ids(card.card_id());
        choice->add_candidate_names(card.card_name());
    }

    const auto forOwner = redactFor(batch, p1);
    const auto &owner = forOwner.events(0).resolution_choice_required();
    EXPECT_TRUE(owner.has_public_reveal());
    EXPECT_EQ(owner.public_reveal().cards_size(), 4);
    EXPECT_EQ(owner.candidate_object_ids_size(), 2);
    EXPECT_EQ(owner.candidate_object_ids(0), 903u);
    EXPECT_EQ(owner.candidate_object_ids(1), 901u);
    EXPECT_EQ(owner.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(owner.candidate_server_card_ids(0), 0);
    EXPECT_EQ(owner.candidate_server_card_ids(1), 1);

    const auto forObserver = redactFor(batch, p2);
    const auto &observer = forObserver.events(0).resolution_choice_required();
    EXPECT_TRUE(observer.has_public_reveal());
    EXPECT_EQ(observer.public_reveal().cards_size(), 4);
    EXPECT_EQ(observer.candidate_object_ids_size(), 2);
    EXPECT_EQ(observer.candidate_card_ids_size(), 2);
    EXPECT_EQ(observer.candidate_names_size(), 2);
    EXPECT_EQ(observer.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(observer.candidate_selectable_size(), 0);
    EXPECT_EQ(observer.prompt_text(), "Opponent is making a resolution choice.");

    auto malformed = batch;
    malformed.mutable_events(0)
        ->mutable_resolution_choice_required()
        ->set_candidate_card_ids(0, "not_in_the_reveal");
    const auto rejected = redactFor(malformed, p1);
    const auto &invalid = rejected.events(0).resolution_choice_required();
    EXPECT_FALSE(invalid.has_public_reveal());
    EXPECT_EQ(invalid.candidate_object_ids_size(), 0);
    EXPECT_EQ(invalid.candidate_names_size(), 0);
    EXPECT_GT(invalid.min(), invalid.max());
}

TEST_F(RuledBatchTest, ProposedTokenIdentitiesArePrivateValidatedAndRestoredOnReconnect)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_SIMULTANEOUS_ENTRY_ORDER);
    choice->set_min(3);
    choice->set_max(3);
    choice->set_ordered(true);
    for (const char *keyword : {"Flying", "Vigilance", "Trample"}) {
        choice->add_candidate_object_ids(701u + choice->candidate_object_ids_size());
        choice->add_candidate_card_ids(std::string("golem_variant_") + keyword);
        choice->add_candidate_names("Golem");
        auto *identity = choice->add_candidate_token_identities();
        identity->set_name("Golem");
        identity->set_pt("3/3");
        identity->set_is_creature(true);
        for (const char *type : {"Artifact", "Creature", "Golem"}) identity->add_types(type);
        identity->add_keywords(keyword);
    }
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    const auto physicalBefore = p1->getZones().value(ZoneNames::TABLE)->getCards().size();
    for (auto *participant : {p1, p2, spectator}) {
        const auto filtered = redactFor(batch, participant);
        const auto &routed = filtered.events(0).resolution_choice_required();
        EXPECT_EQ(routed.candidate_token_identities_size(), participant == p1 ? 3 : 0);
        EXPECT_EQ(routed.candidate_server_card_ids_size(), participant == p1 ? 3 : 0);
        if (participant == p1) {
            EXPECT_EQ(routed.candidate_server_card_ids(2), 2);
            EXPECT_EQ(routed.candidate_token_identities(1).keywords(0), "Vigilance");
        } else {
            EXPECT_EQ(routed.candidate_object_ids_size(), 0);
            EXPECT_EQ(filtered.SerializeAsString().find("Golem"), std::string::npos);
            EXPECT_EQ(filtered.SerializeAsString().find("Vigilance"), std::string::npos);
        }
    }
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), physicalBefore);
    for (int defect = 0; defect < 3; ++defect) {
        auto malformed = batch;
        auto *bad = malformed.mutable_events(0)->mutable_resolution_choice_required();
        if (defect == 0) bad->mutable_candidate_token_identities()->RemoveLast();
        if (defect == 1) bad->mutable_candidate_token_identities(0)->clear_pt();
        if (defect == 2) bad->set_candidate_object_ids(1, 701u);
        const auto filtered = redactFor(malformed, p1);
        const auto &invalid = filtered.events(0).resolution_choice_required();
        EXPECT_EQ(invalid.candidate_token_identities_size(), 0);
        EXPECT_EQ(invalid.candidate_object_ids_size(), 0);
        EXPECT_GT(invalid.min(), invalid.max());
    }
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.mutable_batch()->CopyFrom(batch);
    updatePendingResolutionChoiceCache(response);
    for (auto *participant : {p1, p2, spectator}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(participant, reconnect, true);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto *restoredChoice = onlyResolutionChoice(restored);
        ASSERT_NE(restoredChoice, nullptr);
        const auto &routed = *restoredChoice;
        ASSERT_EQ(routed.candidate_token_identities_size(), participant == p1 ? 3 : 0);
        ASSERT_EQ(routed.candidate_server_card_ids_size(), participant == p1 ? 3 : 0);
        if (participant == p1) {
            ASSERT_EQ(routed.candidate_token_identities(2).keywords_size(), 1);
            EXPECT_EQ(routed.candidate_token_identities(2).keywords(0), "Trample");
        }
    }
}

TEST_F(RuledBatchTest, SpellCastTransactionKeepsHandCardUntilCommit)
{
    seedCardCatalog({"Lightning Bolt"});
    Server_Card *first = addCardToHand(p1, "Lightning Bolt");
    Server_Card *second = addCardToHand(p1, "Lightning Bolt");
    const int secondPhysicalId = second->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    auto *firstView = p1Seed.add_hand_cards();
    firstView->set_object_id(301u);
    firstView->set_card_id("lightning_bolt");
    auto *secondView = p1Seed.add_hand_cards();
    secondView->set_object_id(302u);
    secondView->set_card_id("lightning_bolt");
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 0), first);
    ASSERT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 1), second);

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_hand_index(1u);
    announcement->add_targets()->set_object_id(777u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto &pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()];
    pending.mutable_pending_spell_cast()->set_transaction_id(41u);
    pending.mutable_pending_spell_cast()->set_reserved_object_id(302u);
    pending.mutable_pending_spell_cast()->mutable_announcement()->CopyFrom(*announcement);

    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    auto *stack = p1->getZones().value(ZoneNames::STACK);
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards(), (QList<Server_Card *>{first, second}));
    EXPECT_EQ(first->getZone()->getName(), QString(ZoneNames::HAND));
    auto *pendingView = begun.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Pending = buildPerPlayerView(p1, {}, {});
    auto *remaining = p1Pending.add_hand_cards();
    remaining->set_object_id(301u);
    remaining->set_card_id("lightning_bolt");
    *pendingView->add_per_player() = p1Pending;
    *pendingView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(begun);
    EXPECT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards(), (QList<Server_Card *>{first, second}));
    EXPECT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 0), first);
    const auto maps = appendedServerMaps();
    const auto handMap = std::find_if(maps.events().begin(), maps.events().end(),
                                      [](const auto &event) { return event.has_hand_slot_map(); });
    ASSERT_NE(handMap, maps.events().end());
    ASSERT_EQ(handMap->hand_slot_map().entries_size(), 1);
    EXPECT_EQ(handMap->hand_slot_map().entries(0).server_card_id(), first->getId());

    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(41u);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(900u);
    pushed->set_card_id("lightning_bolt");
    pushed->set_description("Lightning Bolt");

    applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
    callBatchApply(committed);
    ASSERT_EQ(stack->getCards().size(), 1) << "commit moves the reserved physical card exactly once";
    EXPECT_EQ(stack->getCards().first()->getId(), secondPhysicalId);
    EXPECT_EQ(boundStackServerCardId(900u), secondPhysicalId);
    EXPECT_EQ(boundStackTargets(900u), QVector<quint32>({777u}));
}

TEST_F(RuledBatchTest, DisguiseCastMovesTheReservedHandCardFaceDownAndResolvesItFaceDown)
{
    // CR 708.4: a disguise spell goes on the stack face down, concealed from everyone, and
    // resolves into a face-down permanent. The concealed push has no card id or name to match,
    // so the relay binds it by the engine's reserved object id.
    seedCardCatalog({"Dog Walker"});
    Server_Card *first = addCardToHand(p1, "Dog Walker");
    Server_Card *second = addCardToHand(p1, "Dog Walker");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    appendP1ZoneViewWithPrivateCards(seed, {{301u, QStringLiteral("dog_walker")}, {302u, QStringLiteral("dog_walker")}},
                                     {});
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 1), second);

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_hand_index(1u);
    announcement->set_cast_method(ruled::v1::CAST_METHOD_DISGUISE);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(51u);
    pending->set_reserved_object_id(302u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    appendP1ZoneViewWithPrivateCards(begun, {{301u, QStringLiteral("dog_walker")}}, {});
    callBatchApply(begun);

    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(51u);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *castBreak = committed.mutable_batch()->add_events()->mutable_presentation_identity_break();
    castBreak->set_object_id(302u);
    castBreak->set_zone_change_generation(3u);
    auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(302u);
    pushed->set_face_down(true);
    pushed->set_description("Face-down spell");
    applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
    callBatchApply(committed);

    auto *stack = p1->getZones().value(ZoneNames::STACK);
    ASSERT_EQ(stack->getCards().size(), 1) << "commit moves the reserved physical card exactly once";
    // Moving face down gives the card a fresh public id so it cannot be tracked; the binding
    // follows the same physical card.
    EXPECT_EQ(stack->getCards().first(), second);
    EXPECT_TRUE(second->getFaceDown());
    EXPECT_EQ(boundStackServerCardId(302u), second->getId());
    EXPECT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards(), (QList<Server_Card *>{first}));

    // CR 708.5: only the player who controls the spell may look at it.
    const QString spellLook = QStringLiteral("Dog Walker@%1").arg(second->getId());
    const auto onStack = privateFaceDownNamesAfter(committed);
    ASSERT_TRUE(onStack.has_value());
    EXPECT_EQ(onStack->value(p1->getPlayerId()), QStringList{spellLook});
    EXPECT_TRUE(onStack->value(p2->getPlayerId()).isEmpty());

    ruled::v1::IpcResponse resolvedResponse;
    resolvedResponse.set_ok(true);
    auto *resolved = resolvedResponse.mutable_batch()->add_events()->mutable_stack_resolved();
    resolved->set_object_id(302u);
    resolved->set_destination(ruled::v1::STACK_RESOLVE_DESTINATION_BATTLEFIELD);
    resolved->set_owner_player_id(p1->getPlayerId());
    auto *entryBreak = resolvedResponse.mutable_batch()->add_events()->mutable_presentation_identity_break();
    entryBreak->set_object_id(302u);
    entryBreak->set_zone_change_generation(4u);
    callBatchApply(resolvedResponse);

    EXPECT_TRUE(stack->getCards().isEmpty());
    const auto table = p1->getZones().value(ZoneNames::TABLE)->getCards();
    ASSERT_EQ(table.size(), 1);
    EXPECT_EQ(table.first(), second);
    EXPECT_TRUE(second->getFaceDown()) << "a face-down spell becomes a face-down permanent";

    const auto afterResolution = privateFaceDownNamesAfter(resolvedResponse);
    ASSERT_TRUE(afterResolution.has_value());
    EXPECT_TRUE(afterResolution->value(p1->getPlayerId()).isEmpty()) << "the stack look ends with the spell";
}

TEST_F(RuledBatchTest, FaceDownSpellWithoutItsOwnIdentityIsNotNamedToItsCaster)
{
    // The private name must never link a face-down spell to an object that was public before.
    seedCardCatalog({"Dog Walker"});
    Server_Card *card = addCardToHand(p1, "Dog Walker");
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    appendP1ZoneViewWithPrivateCards(seed, {{302u, QStringLiteral("dog_walker")}}, {});
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 0), card);

    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(302u);
    pushed->set_face_down(true);
    const auto names = privateFaceDownNamesAfter(committed);
    ASSERT_TRUE(names.has_value());
    EXPECT_TRUE(names->value(p1->getPlayerId()).isEmpty());
    EXPECT_TRUE(names->value(p2->getPlayerId()).isEmpty());
}

TEST_F(RuledBatchTest, LookingAtOpposingFaceDownCreaturesNamesThemOnlyToThatPlayer)
{
    // Lumbering Laundry: the engine lists the creatures one player may look at this turn.
    seedCardCatalog({"Hill Giant"});
    Server_Card *hidden = addCardToTable(p2, "Hill Giant");
    hidden->setFaceDown(true);
    const auto response = [&](bool looking) {
        ruled::v1::IpcResponse r;
        r.set_ok(true);
        auto *view = r.mutable_batch()->add_events()->mutable_zone_view();
        auto viewer = buildPerPlayerView(p1, {}, {});
        if (looking) {
            auto *look = viewer.add_private_face_down_creatures();
            look->set_card_id("hill_giant");
            look->set_object_id(9810u);
            look->set_zone_change_generation(7u);
        }
        *view->add_per_player() = viewer;
        auto controller = buildPerPlayerView(p2, {9810u}, {false});
        auto *object = controller.mutable_battlefield_objects(0);
        object->set_face_down(true);
        object->set_zone_change_generation(7u);
        *view->add_per_player() = controller;
        return r;
    };
    const QStringList name{QStringLiteral("Hill Giant@%1").arg(hidden->getId())};
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    for (const bool looking : {false, true, false}) {
        const auto r = response(looking);
        ASSERT_TRUE(callBatchApply(r).zoneViewApplied);
        const auto names = privateFaceDownNamesAfter(r);
        ASSERT_TRUE(names.has_value());
        EXPECT_EQ(names->value(p1->getPlayerId()), looking ? name : QStringList{});
        EXPECT_EQ(names->value(p2->getPlayerId()), name) << "its controller may always look at it";
        const auto publicViews = redactFor(r.batch(), spectator);
        for (const auto &event : publicViews.events())
            for (const auto &player : event.zone_view().per_player())
                EXPECT_EQ(player.private_face_down_creatures_size(), 0);
        const auto publicMaps = redactFor(appendedServerMaps(), spectator);
        for (const auto &event : publicMaps.events())
            EXPECT_EQ(event.face_down_object_map().entries_size(), 0);
    }
}

TEST_F(RuledBatchTest, CloakedPileMovesDoNotShowWhichPermanentEachCardWas)
{
    // CR 701.58: the pile is shuffled before it is cloaked. The engine's shuffled order must not
    // be undone by following physical card ids from the battlefield through exile and back.
    seedCardCatalog({"Grizzly Bears", "Hill Giant", "Dog Walker"});
    const QStringList names{"Grizzly Bears", "Hill Giant", "Dog Walker"};
    const std::array<std::string, 3> cardIds{"grizzly_bears", "hill_giant", "dog_walker"};
    const std::array<quint32, 3> oids{4101u, 4102u, 4103u};
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2->setUserInterface(p2Capture.get());

    // Every shuffled order must look the same to the opponent.
    std::optional<QList<QPair<int, int>>> shown;
    for (const std::array<int, 3> &order :
         {std::array<int, 3>{0, 1, 2}, std::array<int, 3>{2, 0, 1}, std::array<int, 3>{1, 2, 0}}) {
        std::array<Server_Card *, 3> cards{};
        for (int i = 0; i < 3; ++i) {
            cards[i] = addCardToTable(p1, names[i]);
            bindPublicObject(p1, oids[i], cards[i]);
        }
        p2Capture->gameEvents.clear();
        ruled::v1::IpcResponse cloak;
        cloak.set_ok(true);
        const auto addMove = [&](int i, ruled::v1::PermanentMoved::Destination destination) {
            auto *move = cloak.mutable_batch()->add_events()->mutable_permanent_moved();
            move->set_object_id(oids[i]);
            move->set_owner_player_id(p1->getPlayerId());
            move->set_controller_player_id(p1->getPlayerId());
            move->set_card_id(cardIds[i]);
            move->set_destination(destination);
            move->set_face_down(true);
        };
        for (int i = 0; i < 3; ++i)
            addMove(i, ruled::v1::PermanentMoved::DESTINATION_EXILE);
        for (const int i : order)
            addMove(i, ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
        callBatchApply(cloak);

        QList<int> exiled;
        QList<QPair<int, int>> returned;
        for (const auto &container : p2Capture->gameEvents) {
            for (const auto &event : container.event_list()) {
                if (!event.HasExtension(Event_MoveCard::ext))
                    continue;
                const auto &move = event.GetExtension(Event_MoveCard::ext);
                if (move.target_zone() == ZoneNames::EXILE)
                    exiled.append(move.new_card_id());
                else
                    returned.append({static_cast<int>(exiled.indexOf(move.card_id())),
                                     static_cast<int>(returned.size())});
                EXPECT_TRUE(move.card_name().empty() || move.target_zone() == ZoneNames::EXILE);
            }
        }
        ASSERT_EQ(exiled.size(), 3);
        ASSERT_EQ(returned.size(), 3);
        for (const auto &step : returned)
            EXPECT_GE(step.first, 0) << "every returning card is one the client knows in exile";
        if (shown)
            EXPECT_EQ(returned, *shown) << "the visible ids must not depend on the shuffled order";
        shown = returned;

        for (int i = 0; i < 3; ++i) {
            ASSERT_EQ(findCardByEngineOid(p1, oids[i]), cards[i]) << "the engine binding follows the real card";
            EXPECT_TRUE(cards[i]->getFaceDown());
        }
        auto *table = p1->getZones().value(ZoneNames::TABLE);
        for (Server_Card *card : cards) {
            table->removeCard(card);
            delete card;
        }
    }
    p2->setUserInterface(nullptr);
}

TEST_F(RuledBatchTest, LibrarySpellCastKeepsTheExactTopPhysicalCardHiddenUntilCommit)
{
    seedCardCatalog({"Lightning Bolt"});
    Server_Card *top = addCardToDeck(p1, "Lightning Bolt");
    Server_Card *next = addCardToDeck(p1, "Lightning Bolt");
    const int topPhysicalId = top->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    auto *topView = p1Seed.add_library_cards();
    topView->set_object_id(701u);
    topView->set_card_id("lightning_bolt");
    auto *nextView = p1Seed.add_library_cards();
    nextView->set_object_id(702u);
    nextView->set_card_id("lightning_bolt");
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(701u), topPhysicalId);

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_library_object_id(701u);
    announcement->mutable_source()->set_expected_zone_change_generation(4u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(70u);
    pending->set_reserved_object_id(701u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);

    auto *stack = p1->getZones().value(ZoneNames::STACK);
    auto *deck = p1->getZones().value(ZoneNames::DECK);
    EXPECT_TRUE(stack->getCards().isEmpty()) << "a library source stays concealed while the cast is paid";
    EXPECT_EQ(deck->getCards(), (QList<Server_Card *>{top, next}));

    auto *pendingView = begun.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Pending = buildPerPlayerView(p1, {}, {});
    auto *remaining = p1Pending.add_library_cards();
    remaining->set_object_id(702u);
    remaining->set_card_id("lightning_bolt");
    *pendingView->add_per_player() = p1Pending;
    *pendingView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(begun);
    EXPECT_EQ(deck->getCards(), (QList<Server_Card *>{top, next}));
    EXPECT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(701u), topPhysicalId);
    EXPECT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(702u), next->getId());

    ruled::v1::RuledCommand cancel;
    cancel.mutable_cancel_spell_cast()->set_transaction_id(70u);
    ruled::v1::IpcResponse canceled;
    canceled.set_ok(true);
    applyAcceptedCommandVisuals(p1->getPlayerId(), cancel, canceled);
    auto *cancelView = canceled.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Cancel = buildPerPlayerView(p1, {}, {});
    for (const auto &[oid, cardId] :
         {std::pair{701u, "lightning_bolt"}, std::pair{702u, "lightning_bolt"}}) {
        auto *libraryCard = p1Cancel.add_library_cards();
        libraryCard->set_object_id(oid);
        libraryCard->set_card_id(cardId);
    }
    *cancelView->add_per_player() = p1Cancel;
    *cancelView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(canceled);
    EXPECT_EQ(deck->getCards(), (QList<Server_Card *>{top, next}));
    EXPECT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(701u), topPhysicalId);
    EXPECT_TRUE(stack->getCards().isEmpty());
}

TEST_F(RuledBatchTest, LibrarySpellCastCommitMovesTheReservedDuplicateByEngineObjectIdentity)
{
    seedCardCatalog({"Lightning Bolt"});
    Server_Card *top = addCardToDeck(p1, "Lightning Bolt");
    Server_Card *next = addCardToDeck(p1, "Lightning Bolt");
    const int topPhysicalId = top->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    for (const quint32 oid : {801u, 802u}) {
        auto *libraryCard = p1Seed.add_library_cards();
        libraryCard->set_object_id(oid);
        libraryCard->set_card_id("lightning_bolt");
    }
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_library_object_id(801u);
    announcement->mutable_source()->set_expected_zone_change_generation(5u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(71u);
    pending->set_reserved_object_id(801u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    auto *stack = p1->getZones().value(ZoneNames::STACK);
    auto *deck = p1->getZones().value(ZoneNames::DECK);
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_EQ(deck->getCards(), (QList<Server_Card *>{top, next}));

    auto *pendingView = begun.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Pending = buildPerPlayerView(p1, {}, {});
    auto *remaining = p1Pending.add_library_cards();
    remaining->set_object_id(802u);
    remaining->set_card_id("lightning_bolt");
    *pendingView->add_per_player() = p1Pending;
    *pendingView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(begun);

    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(71u);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(801u);
    pushed->set_card_id("lightning_bolt");
    pushed->set_description("Lightning Bolt");
    applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
    callBatchApply(committed);

    ASSERT_EQ(stack->getCards().size(), 1);
    EXPECT_EQ(stack->getCards().first()->getId(), topPhysicalId);
    EXPECT_EQ(boundStackServerCardId(801u), topPhysicalId);
    EXPECT_EQ(deck->getCards(), (QList<Server_Card *>{next}));
}

// CR 708.4: a disguise spell cast from the library top shows an opponent a face-down card only.
TEST_F(RuledBatchTest, LibraryDisguiseCastMovesTheExactTopFaceDownWithoutNamingItToTheOpponent)
{
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2->setUserInterface(p2Capture.get());
    seedCardCatalog({"Dog Walker"});
    Server_Card *top = addCardToDeck(p1, "Dog Walker");
    Server_Card *next = addCardToDeck(p1, "Dog Walker");
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    for (const quint32 oid : {811u, 812u}) {
        auto *libraryCard = p1Seed.add_library_cards();
        libraryCard->set_object_id(oid);
        libraryCard->set_card_id("dog_walker");
    }
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_library_object_id(811u);
    announcement->set_cast_method(ruled::v1::CAST_METHOD_DISGUISE);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(72u);
    pending->set_reserved_object_id(811u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);

    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(72u);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(811u);
    pushed->set_face_down(true);
    pushed->set_description("Face-down spell");
    p2Capture->gameEvents.clear();
    applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
    callBatchApply(committed);

    EXPECT_EQ(p1->getZones().value(ZoneNames::STACK)->getCards(), (QList<Server_Card *>{top}));
    EXPECT_TRUE(top->getFaceDown());
    EXPECT_EQ(boundStackServerCardId(811u), top->getId());
    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), (QList<Server_Card *>{next}));
    const Event_MoveCard *opponentMove = lastMoveCard(*p2Capture);
    ASSERT_NE(opponentMove, nullptr);
    EXPECT_TRUE(opponentMove->face_down());
    for (const auto &container : p2Capture->gameEvents) {
        EXPECT_EQ(container.SerializeAsString().find("Dog Walker"), std::string::npos);
    }
}

// CR 702.170f: plotting the library top exiles that physical card, not a same-name duplicate.
TEST_F(RuledBatchTest, LibraryPlotExilesTheExactPhysicalDuplicate)
{
    seedCardCatalog({"Lightning Bolt"});
    Server_Card *first = addCardToDeck(p1, "Lightning Bolt");
    Server_Card *selected = addCardToDeck(p1, "Lightning Bolt");
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    for (const quint32 oid : {821u, 822u}) {
        auto *libraryCard = p1Seed.add_library_cards();
        libraryCard->set_object_id(oid);
        libraryCard->set_card_id("lightning_bolt");
    }
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    bindLibraryObject(p1, 821u, selected);
    bindLibraryObject(p1, 822u, first);

    ruled::v1::RuledCommand plot;
    auto *action = plot.mutable_execute_permanent_action();
    action->set_kind(ruled::v1::PERMANENT_ACTION_KIND_PLOT);
    action->set_object_id(821u);
    action->set_plot_for_mana_cost(true);
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(821u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("lightning_bolt");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
    applyAcceptedCommandVisuals(p1->getPlayerId(), plot, response);
    callBatchApply(response);

    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), (QList<Server_Card *>{first}));
    EXPECT_EQ(p1->getZones().value(ZoneNames::EXILE)->getCards(), (QList<Server_Card *>{selected}));
}

TEST_F(RuledBatchTest, CancelSpellCastRestoresTheExactPhysicalCardAndHandOrder)
{
    seedCardCatalog({"Lightning Bolt", "Giant Growth"});
    Server_Card *first = addCardToHand(p1, "Lightning Bolt");
    Server_Card *middle = addCardToHand(p1, "Giant Growth");
    Server_Card *last = addCardToHand(p1, "Lightning Bolt");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    for (const auto &[oid, cardId] :
         {std::pair{301u, "lightning_bolt"}, std::pair{302u, "giant_growth"},
          std::pair{303u, "lightning_bolt"}}) {
        auto *card = p1Seed.add_hand_cards();
        card->set_object_id(oid);
        card->set_card_id(cardId);
    }
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    const QList<Server_Card *> originalHand = p1->getZones().value(ZoneNames::HAND)->getCards();

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_hand_index(1u);
    announcement->set_face_index(0u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending =
        (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(52u);
    pending->set_reserved_object_id(302u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    EXPECT_TRUE(p1->getZones().value(ZoneNames::STACK)->getCards().isEmpty());
    EXPECT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards(), originalHand);

    ruled::v1::RuledCommand cancel;
    cancel.mutable_cancel_spell_cast()->set_transaction_id(52u);
    ruled::v1::IpcResponse canceled;
    canceled.set_ok(true);
    applyAcceptedCommandVisuals(p1->getPlayerId(), cancel, canceled);

    const auto &hand = p1->getZones().value(ZoneNames::HAND)->getCards();
    ASSERT_EQ(hand.size(), 3);
    EXPECT_EQ(hand, originalHand);
    EXPECT_TRUE(hand.contains(first));
    EXPECT_TRUE(hand.contains(middle));
    EXPECT_TRUE(hand.contains(last));
    EXPECT_TRUE(p1->getZones().value(ZoneNames::STACK)->getCards().isEmpty());
}

TEST_F(RuledBatchTest, GraveyardSpellCastTransactionCommitsWithTheReservedPhysicalCard)
{
    seedCardCatalog({"Lightning Bolt"});
    Server_Card *older = addCardToGraveyard(p1, "Lightning Bolt");
    Server_Card *source = addCardToGraveyard(p1, "Lightning Bolt");
    const int sourcePhysicalId = source->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    p1Seed.add_graveyard_object_ids(401u);
    p1Seed.add_graveyard_object_ids(402u);
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).findGraveyardCardByEngineOid(p1, 402u), source);

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_graveyard_object_id(402u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending =
        (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(61u);
    pending->set_reserved_object_id(402u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    ASSERT_EQ(p1->getZones().value(ZoneNames::STACK)->getCards().size(), 1);
    EXPECT_EQ(p1->getZones().value(ZoneNames::STACK)->getCards().first(), source);
    EXPECT_EQ(older->getZone()->getName(), QString(ZoneNames::GRAVE));

    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(61u);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(402u);
    pushed->set_card_id("lightning_bolt");
    pushed->set_description("Lightning Bolt");
    applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
    callBatchApply(committed);
    EXPECT_EQ(boundStackServerCardId(402u), sourcePhysicalId);
    ASSERT_EQ(p1->getZones().value(ZoneNames::STACK)->getCards().size(), 1);
}

TEST_F(RuledBatchTest, CancelSpellCastRestoresExactExileCardAndPileOrder)
{
    seedCardCatalog({"Lightning Bolt"});
    Server_Card *oldest = addCardToExile(p1, "Lightning Bolt");
    Server_Card *middle = addCardToExile(p1, "Lightning Bolt");
    Server_Card *newest = addCardToExile(p1, "Lightning Bolt");
    middle->setFaceDown(true);
    const int originalPhysicalCardId = middle->getId();

    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    p2->setUserInterface(p2Capture.get());

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    p1Seed.add_exile_object_ids(501u);
    p1Seed.add_exile_object_ids(502u);
    p1Seed.add_exile_object_ids(503u);
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    const QList<Server_Card *> originalExile = p1->getZones().value(ZoneNames::EXILE)->getCards();
    ASSERT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, 502u), middle);

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_exile_object_id(502u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending =
        (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(62u);
    pending->set_reserved_object_id(502u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    ASSERT_EQ(p1->getZones().value(ZoneNames::STACK)->getCards().size(), 1);
    const Event_MoveCard *beginMove = lastMoveCard(*p2Capture);
    ASSERT_NE(beginMove, nullptr);
    EXPECT_EQ(beginMove->card_name(), "Lightning Bolt")
        << "the accepted cast proposal has publicly disclosed the face-down exile card";
    EXPECT_FALSE(beginMove->face_down());

    ruled::v1::RuledCommand cancel;
    cancel.mutable_cancel_spell_cast()->set_transaction_id(62u);
    ruled::v1::IpcResponse canceled;
    canceled.set_ok(true);
    auto *cancelView = canceled.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Cancel = buildPerPlayerView(p1, {}, {});
    p1Cancel.add_exile_object_ids(501u);
    p1Cancel.add_exile_object_ids(502u);
    p1Cancel.add_exile_object_ids(503u);
    *cancelView->add_per_player() = p1Cancel;
    *cancelView->add_per_player() = buildPerPlayerView(p2, {}, {});
    applyAcceptedCommandVisuals(p1->getPlayerId(), cancel, canceled);

    EXPECT_EQ(p1->getZones().value(ZoneNames::EXILE)->getCards(), originalExile);
    EXPECT_TRUE(originalExile.contains(oldest));
    EXPECT_TRUE(originalExile.contains(middle));
    EXPECT_TRUE(originalExile.contains(newest));
    EXPECT_TRUE(p1->getZones().value(ZoneNames::STACK)->getCards().isEmpty());
    EXPECT_TRUE(middle->getFaceDown()) << "cancel restores the original physical face-down presentation";
    EXPECT_NE(middle->getId(), originalPhysicalCardId)
        << "returning a publicly shown card face down re-identifies it within the hidden destination";

    const Event_MoveCard *cancelMove = lastMoveCard(*p2Capture);
    ASSERT_NE(cancelMove, nullptr);
    EXPECT_EQ(cancelMove->start_zone(), ZoneNames::STACK);
    EXPECT_EQ(cancelMove->target_zone(), ZoneNames::EXILE);
    EXPECT_TRUE(cancelMove->has_card_name());
    EXPECT_TRUE(cancelMove->card_name().empty());
    EXPECT_FALSE(cancelMove->has_new_card_provider_id());
    EXPECT_TRUE(cancelMove->face_down()) << "the recipient wire restores the face-down state";
    EXPECT_EQ(cancelMove->card_id(), originalPhysicalCardId)
        << "the event identifies the public Stack incarnation being returned";
    EXPECT_EQ(cancelMove->new_card_id(), middle->getId())
        << "the destination-scoped ID in the recipient event matches the restored physical card";
    EXPECT_NE(cancelMove->new_card_id(), cancelMove->card_id())
        << "the hidden destination gets a fresh ID after the public Stack incarnation";
    EXPECT_TRUE(callBatchApply(canceled).zoneViewApplied);
    EXPECT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, 502u), middle)
        << "the exact engine Exile object remains bound to the same physical card after re-identification";
    EXPECT_EQ(bindingFor(p1).exileEngineOidToServerCardId.value(502u), middle->getId())
        << "the post-cancel ZoneView retains the exact OID-to-card binding among same-name copies";
}

TEST_F(RuledBatchTest, StaticEmblemSnapshotReconcilesPresentationOnlyTableTokens)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto emblemView = buildPerPlayerView(p1, {203u}, {false});
    auto *first = emblemView.add_static_emblems();
    first->set_object_id(9001u);
    first->set_display_name("Kaito, Bane of Nightmares Emblem");
    auto *second = emblemView.add_static_emblems();
    second->set_object_id(9002u);
    second->set_display_name("Kaito, Bane of Nightmares Emblem");
    *zoneView->add_per_player() = emblemView;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    EXPECT_TRUE(callBatchApply(response).zoneViewApplied);
    const auto &tableCards = p1->getZones().value(ZoneNames::TABLE)->getCards();
    ASSERT_EQ(tableCards.size(), 3);
    EXPECT_EQ(std::count_if(tableCards.begin(), tableCards.end(), [](const Server_Card *card) {
                  return card && card->getAnnotation() == QStringLiteral("Emblem");
              }),
              2);
    EXPECT_EQ(findCardByEngineOid(p1, 203u), bear);
    EXPECT_EQ(bindingFor(p1).engineOidToServerCardId.size(), 1)
        << "presentation-only emblems must stay outside battlefield identity";

    EXPECT_TRUE(callBatchApply(response).zoneViewApplied);
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 3)
        << "repeated snapshots must not duplicate emblem tokens";

    ruled::v1::IpcResponse reduced;
    reduced.set_ok(true);
    auto *reducedZoneView = reduced.mutable_batch()->add_events()->mutable_zone_view();
    reducedZoneView->set_battlefields_unchanged(true);
    auto reducedP1 = buildPerPlayerView(p1, {}, {});
    reducedP1.set_private_zones_unchanged(true);
    auto *remaining = reducedP1.add_static_emblems();
    remaining->set_object_id(9001u);
    remaining->set_display_name("Kaito, Bane of Nightmares Emblem");
    *reducedZoneView->add_per_player() = reducedP1;
    auto reducedP2 = buildPerPlayerView(p2, {}, {});
    reducedP2.set_private_zones_unchanged(true);
    *reducedZoneView->add_per_player() = reducedP2;
    EXPECT_TRUE(callBatchApply(reduced).zoneViewApplied);
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 2);
    EXPECT_EQ(bindingFor(p1).staticEmblemServerCardIds.size(), 1);
    EXPECT_EQ(findCardByEngineOid(p1, 203u), bear);
}

TEST_F(RuledBatchTest, EarthbendUpdatesBadgeAndRowOnAnExistingLand)
{
    seedCardCatalog({"Forest"});
    Server_Card *land = addCardToTable(p1, "Forest");
    const int physicalId = land->getId();
    auto view = buildPerPlayerView(p1, {101u}, {false});
    auto *object = view.mutable_battlefield_objects(0);
    object->set_is_land(true);
    object->set_is_creature(false);
    GameEventStorage events;
    applyZoneView(p1, view, &events);
    EXPECT_EQ(land->getY(), 2);
    EXPECT_TRUE(land->getPT().isEmpty());

    object->set_is_creature(true);
    object->set_power(2);
    object->set_toughness(2);
    object->add_keywords("Haste");
    EXPECT_TRUE(applyZoneView(p1, view, &events).battlefieldOrderChanged);
    EXPECT_EQ(land->getY(), 0);
    EXPECT_EQ(land->getPT(), QStringLiteral("2/2"));

    object->set_tapped(true);
    object->set_power(4);
    object->set_toughness(5);
    applyZoneView(p1, view, &events);
    EXPECT_TRUE(land->getTapped());
    EXPECT_EQ(land->getPT(), QStringLiteral("4/5"));

    object->set_is_creature(false);
    object->set_power(0);
    object->set_toughness(0);
    object->clear_keywords();
    EXPECT_TRUE(applyZoneView(p1, view, &events).battlefieldOrderChanged);
    EXPECT_EQ(land->getY(), 2);
    EXPECT_TRUE(land->getPT().isEmpty()) << "a former creature must lose its rendered P/T badge";
    EXPECT_TRUE(land->getTapped());
    EXPECT_EQ(land->getId(), physicalId);
    EXPECT_EQ(findCardByEngineOid(p1, 101u), land);
}

TEST_F(RuledBatchTest, NegativeEnginePowerRendersAsASignedBadge)
{
    // Issue #540: Char-Rumbler prints -1/3; the badge must not wrap to an unsigned value.
    seedCardCatalog({"Char-Rumbler"});
    Server_Card *rumbler = addCardToTable(p1, "Char-Rumbler");
    auto view = buildPerPlayerView(p1, {148u}, {false});
    auto *object = view.mutable_battlefield_objects(0);
    object->set_is_creature(true);
    object->set_power(-1);
    object->set_toughness(3);
    GameEventStorage events;
    applyZoneView(p1, view, &events);
    EXPECT_EQ(rumbler->getPT(), QStringLiteral("-1/3"));

    object->set_power(0);
    applyZoneView(p1, view, &events);
    EXPECT_EQ(rumbler->getPT(), QStringLiteral("0/3"));
}

TEST_F(RuledBatchTest, StationThresholdUpdatesExistingPhysicalCardWithoutChangingIdentity)
{
    seedCardCatalog({"Wurmwall Sweeper"});
    Server_Card *spacecraft = addCardToTable(p1, "Wurmwall Sweeper");
    spacecraft->setAnnotation(QStringLiteral("User note"));
    const int physicalId = spacecraft->getId();

    auto view = buildPerPlayerView(p1, {147u}, {false});
    auto *object = view.mutable_battlefield_objects(0);
    object->set_is_creature(false);
    object->set_counters_annotation("3 charge counter(s)");
    GameEventStorage events;
    applyZoneView(p1, view, &events);
    EXPECT_FALSE(bindingFor(p1).isEngineOidCreature(147u));
    EXPECT_TRUE(spacecraft->getPT().isEmpty());
    EXPECT_EQ(spacecraft->getAnnotation(), QStringLiteral("User note\n3 charge counter(s)"));

    object->set_is_creature(true);
    object->set_power(2);
    object->set_toughness(2);
    object->add_keywords("Flying");
    object->set_counters_annotation("4 charge counter(s)");
    EXPECT_TRUE(applyZoneView(p1, view, &events).battlefieldOrderChanged);
    EXPECT_TRUE(bindingFor(p1).isEngineOidCreature(147u));
    EXPECT_EQ(spacecraft->getPT(), QStringLiteral("2/2"));
    EXPECT_EQ(spacecraft->getAnnotation(), QStringLiteral("User note\n4 charge counter(s)"));

    object->set_is_creature(false);
    object->set_power(0);
    object->set_toughness(0);
    object->clear_keywords();
    object->set_counters_annotation("3 charge counter(s)");
    EXPECT_TRUE(applyZoneView(p1, view, &events).battlefieldOrderChanged);
    EXPECT_FALSE(bindingFor(p1).isEngineOidCreature(147u));
    EXPECT_TRUE(spacecraft->getPT().isEmpty());
    EXPECT_EQ(spacecraft->getId(), physicalId);
    EXPECT_EQ(findCardByEngineOid(p1, 147u), spacecraft);
}

TEST_F(RuledBatchTest, ZoneViewPlacesPermanentsByAuthoritativeEffectiveType)
{
    seedCardCatalog({"Forest", "Sol Ring"});
    Server_Card *creature = addCardToTable(p1, "Grizzly Bears");
    Server_Card *creatureLand = addCardToTable(p1, "Timber Wolves");
    Server_Card *land = addCardToTable(p1, "Forest");
    Server_Card *other = addCardToTable(p1, "Sol Ring");

    ruled::v1::RuledPerPlayerView view = buildPerPlayerView(p1, {101u, 102u, 103u, 104u}, {false, false, false, false});
    view.mutable_battlefield_objects(0)->set_is_creature(true);
    view.mutable_battlefield_objects(1)->set_is_creature(true);
    view.mutable_battlefield_objects(1)->set_is_land(true);
    view.mutable_battlefield_objects(2)->set_is_land(true);

    GameEventStorage ges;
    const auto result = applyZoneView(p1, view, &ges);

    EXPECT_TRUE(result.battlefieldOrderChanged);
    EXPECT_EQ(creature->getY(), 0);
    EXPECT_EQ(creatureLand->getY(), 0) << "creature takes precedence over land";
    EXPECT_EQ(land->getY(), 2);
    EXPECT_EQ(other->getY(), 1);

    ruled::v1::RuledPerPlayerView omitted;
    omitted.set_player_id(p1->getPlayerId());
    omitted.set_private_zones_unchanged(true);
    const auto retained = applyZoneView(p1, omitted, &ges, true, nullptr, true);
    EXPECT_FALSE(retained.battlefieldOrderChanged);
    EXPECT_EQ(land->getY(), 2) << "an omitted battlefield retains the prior authoritative row";
}

TEST_F(RuledBatchTest, PermanentMovedLandUsesAuthoritativeBottomRowAndStableIdentity)
{
    seedCardCatalog({"Mountain"});
    Server_Card *mountain = addCardToGraveyard(p1, "Mountain");
    const int physicalId = mountain->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    p1Seed.add_graveyard_object_ids(201u);
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).findGraveyardCardByEngineOid(p1, 201u), mountain);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(201u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("mountain");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = zoneView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    p1View->set_private_zones_unchanged(true);
    auto *object = p1View->add_battlefield_objects();
    object->set_object_id(201u);
    object->set_card_id("mountain");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_is_land(true);
    auto *p2View = zoneView->add_per_player();
    p2View->set_player_id(p2->getPlayerId());
    p2View->set_private_zones_unchanged(true);

    callBatchApply(response);

    ASSERT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 1);
    EXPECT_EQ(mountain->getZone()->getName(), QString(ZoneNames::TABLE));
    EXPECT_EQ(mountain->getId(), physicalId);
    EXPECT_EQ(findCardByEngineOid(p1, 201u), mountain);
    EXPECT_EQ(mountain->getY(), 2);
}

TEST_F(RuledBatchTest, AcceptedGraveyardLandPlayWaitsForCompletionAndMovesTheExactBoundPhysicalCard)
{
    seedCardCatalog({"Mountain"});
    Server_Card *first = addCardToGraveyard(p1, "Mountain");
    Server_Card *second = addCardToGraveyard(p1, "Mountain");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    p1Seed.add_graveyard_object_ids(2141u);
    p1Seed.add_graveyard_object_ids(2142u);
    *zoneView->add_per_player() = p1Seed;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).findGraveyardCardByEngineOid(p1, 2141u), first);
    ASSERT_EQ(bindingFor(p1).findGraveyardCardByEngineOid(p1, 2142u), second);

    ruled::v1::RuledCommand command;
    auto *playLand = command.mutable_play_land();
    playLand->mutable_source()->set_graveyard_object_id(2142u);
    playLand->mutable_source()->set_expected_zone_change_generation(7u);
    playLand->set_face_index(0);
    applyAcceptedCommandVisuals(p1->getPlayerId(), command);

    EXPECT_EQ(second->getZone()->getName(), QString(ZoneNames::GRAVE));
    EXPECT_EQ(first->getZone()->getName(), QString(ZoneNames::GRAVE));

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    auto *moved = completed.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(2142u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("mountain");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    auto *completedView = completed.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = completedView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    p1View->set_private_zones_unchanged(true);
    p1View->add_graveyard_object_ids(2141u);
    auto *object = p1View->add_battlefield_objects();
    object->set_object_id(2142u);
    object->set_card_id("mountain");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_is_land(true);
    auto *p2View = completedView->add_per_player();
    p2View->set_player_id(p2->getPlayerId());
    p2View->set_private_zones_unchanged(true);

    callBatchApply(completed);

    EXPECT_EQ(second->getZone()->getName(), QString(ZoneNames::TABLE));
    EXPECT_EQ(second->getY(), 2);
    EXPECT_EQ(first->getZone()->getName(), QString(ZoneNames::GRAVE));
    EXPECT_EQ(findCardByEngineOid(p1, 2142u), second);
}

TEST_F(RuledBatchTest, CompletedHandLandMovePreservesPhysicalIdentity)
{
    seedCardCatalog({"Watery Grave"});
    Server_Card *wateryGrave = addCardToHand(p1, "Watery Grave");
    const int physicalId = wateryGrave->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    auto *handCard = p1Seed.add_hand_cards();
    handCard->set_object_id(2091u);
    handCard->set_card_id("watery_grave");
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(findCardByEngineOid(p1, 2091u), wateryGrave);

    ruled::v1::RuledCommand command;
    command.mutable_play_land()->mutable_source()->set_hand_index(0);
    applyAcceptedCommandVisuals(p1->getPlayerId(), command);
    ASSERT_EQ(wateryGrave->getZone()->getName(), QString(ZoneNames::HAND));

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    auto *moved = completed.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(2091u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("watery_grave");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    auto *zoneView = completed.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = zoneView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    auto *object = p1View->add_battlefield_objects();
    object->set_object_id(2091u);
    object->set_card_id("watery_grave");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_is_land(true);
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    callBatchApply(completed);

    EXPECT_EQ(wateryGrave->getZone()->getName(), QString(ZoneNames::TABLE));
    EXPECT_EQ(wateryGrave->getId(), physicalId);
    EXPECT_EQ(wateryGrave->getY(), 2);
    EXPECT_EQ(findCardByEngineOid(p1, 2091u), wateryGrave);
}

TEST_F(RuledBatchTest, CompletedMdfcLandMoveRevealsTheAuthoritativeEnteredFace)
{
    seedMultifaceCatalog("riverglide_pathway", "Riverglide Pathway // Lavaglide Pathway",
                         {"Riverglide Pathway", "Lavaglide Pathway"},
                         {"Riverglide Pathway // Lavaglide Pathway", "Lavaglide Pathway"});
    Server_Card *pathway = addCardToHand(p1, "Riverglide Pathway // Lavaglide Pathway");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    auto *handCard = p1Seed.add_hand_cards();
    handCard->set_object_id(2092u);
    handCard->set_card_id("riverglide_pathway");
    *seedView->add_per_player() = p1Seed;
    callBatchApply(seed);

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    auto *moved = completed.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(2092u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("riverglide_pathway");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    auto *zoneView = completed.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = zoneView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    auto *object = p1View->add_battlefield_objects();
    object->set_object_id(2092u);
    object->set_card_id("riverglide_pathway");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_face_up_index(1);
    object->set_effective_display_name("Lavaglide Pathway");
    object->set_is_land(true);

    callBatchApply(completed);

    EXPECT_EQ(pathway->getZone()->getName(), QString(ZoneNames::TABLE));
    EXPECT_EQ(pathway->getName(), QString("Lavaglide Pathway"));
    EXPECT_EQ(findCardByEngineOid(p1, 2092u), pathway);
}

TEST_F(RuledBatchTest, CompletedFaceDownHandMoveKeepsUnderlyingPhysicalIdentity)
{
    seedCardCatalog({"Grizzly Bears"});
    Server_Card *bear = addCardToHand(p1, "Grizzly Bears");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    auto *handCard = p1Seed.add_hand_cards();
    handCard->set_object_id(2093u);
    handCard->set_card_id("grizzly_bears");
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(findCardByEngineOid(p1, 2093u), bear);

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    auto *moved = completed.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(2093u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("grizzly_bears");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    moved->set_face_down(true);
    auto *zoneView = completed.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = zoneView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    auto *object = p1View->add_battlefield_objects();
    object->set_object_id(2093u);
    object->set_card_id("grizzly_bears");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_face_down(true);
    object->set_effective_display_name("Face-down creature");
    object->set_is_creature(true);
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    callBatchApply(completed);

    EXPECT_EQ(bear->getZone()->getName(), QString(ZoneNames::TABLE));
    EXPECT_EQ(bear->getName(), QString("Grizzly Bears"));
    EXPECT_TRUE(bear->getFaceDown());
    EXPECT_EQ(findCardByEngineOid(p1, 2093u), bear);
}

// The IPC movement below is synthetic; the assertion exercises the real relay move producer.
TEST_F(RuledBatchTest, RuledFaceDownHandToExileExplicitlyClearsCommonCardIdentity)
{
    Server_Card *bear = addCardToHand(p1, "Grizzly Bears");
    const int oldPhysicalId = bear->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    auto *handCard = p1Seed.add_hand_cards();
    handCard->set_object_id(2094u);
    handCard->set_card_id("grizzly_bears");
    *seedView->add_per_player() = p1Seed;
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);
    ASSERT_EQ(findCardByEngineOid(p1, 2094u), bear);

    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    p2->setUserInterface(p2Capture.get());
    auto spectatorCapture = std::make_unique<CapturingTestUserInterface>(&server);
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    spectator->setUserInterface(spectatorCapture.get());

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    auto *moved = completed.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(2094u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
    moved->set_face_down(true);
    callBatchApply(completed);
    spectator->setUserInterface(nullptr);

    ASSERT_EQ(bear->getZone()->getName(), QString(ZoneNames::EXILE));
    EXPECT_TRUE(bear->getFaceDown());
    EXPECT_EQ(bear->getName(), QString("Grizzly Bears"));
    EXPECT_NE(bear->getId(), oldPhysicalId);
    for (const auto *capture : {p1Capture.get(), p2Capture.get(), spectatorCapture.get()}) {
        const auto *move = lastMoveCard(*capture);
        ASSERT_NE(move, nullptr);
        EXPECT_TRUE(move->face_down());
        EXPECT_TRUE(move->has_card_name()) << "the destination must clear a previously known CardRef";
        EXPECT_TRUE(move->card_name().empty());
        EXPECT_FALSE(move->has_new_card_provider_id());
    }
}

// Synthetic IPC batches exercise the real mixed-owner relay and recipient envelopes.
TEST_F(RuledBatchTest, MixedOwnerFaceDownExileAndHandReturnRouteEachMoveToItsOwner)
{
    seedCardCatalog({"Grizzly Bears", "Hill Giant"});
    std::array<Server_Player *, 2> owners{p1, p2};
    std::array<Server_Card *, 2> cards{addCardToHand(p1, "Grizzly Bears"), addCardToHand(p2, "Hill Giant")};
    const std::array<quint32, 2> objectIds{2095u, 2096u};
    const std::array<std::string, 2> cardIds{"grizzly_bears", "hill_giant"};
    const std::array<std::string, 2> names{"Grizzly Bears", "Hill Giant"};
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *view = seed.mutable_batch()->add_events()->mutable_zone_view();
    for (int i = 0; i < 2; ++i) {
        auto player = buildPerPlayerView(owners[i], {}, {});
        auto *hand = player.add_hand_cards();
        hand->set_object_id(objectIds[i]);
        hand->set_card_id(cardIds[i]);
        *view->add_per_player() = player;
    }
    callBatchApply(seed);
    for (int i = 0; i < 2; ++i)
        ASSERT_EQ(findCardByEngineOid(owners[i], objectIds[i]), cards[i]);

    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    p2->setUserInterface(p2Capture.get());
    auto spectatorCapture = std::make_unique<CapturingTestUserInterface>(&server);
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    spectator->setUserInterface(spectatorCapture.get());

    const auto movesFor = [](const CapturingTestUserInterface &capture) {
        std::vector<Event_MoveCard> moves;
        for (const auto &container : capture.gameEvents)
            for (const auto &event : container.event_list())
                if (event.HasExtension(Event_MoveCard::ext))
                    moves.push_back(event.GetExtension(Event_MoveCard::ext));
        return moves;
    };
    const auto clearCaptures = [&] {
        p1Capture->gameEvents.clear();
        p2Capture->gameEvents.clear();
        spectatorCapture->gameEvents.clear();
    };
    for (bool reverse : {false, true}) {
        const std::array<int, 2> order = reverse ? std::array<int, 2>{1, 0} : std::array<int, 2>{0, 1};
        clearCaptures();
        ruled::v1::IpcResponse exile;
        exile.set_ok(true);
        for (int i : order) {
            auto *move = exile.mutable_batch()->add_events()->mutable_permanent_moved();
            move->set_object_id(objectIds[i]);
            move->set_owner_player_id(owners[i]->getPlayerId());
            move->set_controller_player_id(owners[i]->getPlayerId());
            move->set_card_id(cardIds[i]);
            move->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
            move->set_face_down(true);
        }
        callBatchApply(exile);
        for (const auto &recipient : {std::make_pair(p1Capture.get(), p1->getPlayerId()),
                                      std::make_pair(p2Capture.get(), p2->getPlayerId()),
                                      std::make_pair(spectatorCapture.get(), spectator->getPlayerId())}) {
            const auto moves = movesFor(*recipient.first);
            ASSERT_EQ(moves.size(), 2u);
            for (size_t index = 0; index < order.size(); ++index) {
                const int i = order[index];
                EXPECT_EQ(moves[index].start_player_id(), owners[i]->getPlayerId());
                EXPECT_EQ(moves[index].target_player_id(), owners[i]->getPlayerId());
                EXPECT_EQ(moves[index].start_zone(), ZoneNames::HAND);
                EXPECT_EQ(moves[index].target_zone(), ZoneNames::EXILE);
                EXPECT_TRUE(moves[index].face_down());
                EXPECT_TRUE(moves[index].has_card_name());
                EXPECT_TRUE(moves[index].card_name().empty());
                EXPECT_FALSE(moves[index].has_new_card_provider_id());
                EXPECT_EQ(moves[index].new_card_id(), cards[i]->getId());
                if (recipient.second != owners[i]->getPlayerId()) {
                    EXPECT_EQ(moves[index].card_id(), -1);
                    EXPECT_EQ(moves[index].position(), 0);
                }
            }
        }
        clearCaptures();
        ruled::v1::IpcResponse returned;
        returned.set_ok(true);
        for (int i : order) {
            auto *move = returned.mutable_batch()->add_events()->mutable_permanent_moved();
            move->set_object_id(objectIds[i]);
            move->set_owner_player_id(owners[i]->getPlayerId());
            move->set_controller_player_id(owners[i]->getPlayerId());
            move->set_card_id(cardIds[i]);
            move->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
            move->set_face_down(false);
        }
        callBatchApply(returned);
        for (const auto &recipient : {std::make_pair(p1Capture.get(), p1->getPlayerId()),
                                      std::make_pair(p2Capture.get(), p2->getPlayerId()),
                                      std::make_pair(spectatorCapture.get(), spectator->getPlayerId())}) {
            const auto moves = movesFor(*recipient.first);
            ASSERT_EQ(moves.size(), 2u);
            for (size_t index = 0; index < order.size(); ++index) {
                const int i = order[index];
                EXPECT_EQ(moves[index].start_player_id(), owners[i]->getPlayerId());
                EXPECT_EQ(moves[index].target_player_id(), owners[i]->getPlayerId());
                EXPECT_EQ(moves[index].start_zone(), ZoneNames::EXILE);
                EXPECT_EQ(moves[index].target_zone(), ZoneNames::HAND);
                EXPECT_EQ(moves[index].card_id(), cards[i]->getId());
                if (recipient.second == owners[i]->getPlayerId()) {
                    EXPECT_EQ(moves[index].card_name(), names[i]);
                    EXPECT_TRUE(moves[index].has_new_card_provider_id());
                } else {
                    EXPECT_TRUE(moves[index].card_name().empty());
                    EXPECT_FALSE(moves[index].has_new_card_provider_id());
                }
            }
        }
    }
    spectator->setUserInterface(nullptr);
}

TEST_F(RuledBatchTest, BattlefieldLandClassificationIsServerOnly)
{
    ruled::v1::RuledEventBatch batch;
    auto *zoneView = batch.add_events()->mutable_zone_view();
    auto *view = zoneView->add_per_player();
    view->set_player_id(p1->getPlayerId());
    auto *object = view->add_battlefield_objects();
    object->set_object_id(301u);
    object->set_is_land(true);

    for (Server_AbstractParticipant *participant :
         {static_cast<Server_AbstractParticipant *>(p1), static_cast<Server_AbstractParticipant *>(p2)}) {
        const auto redacted = redactFor(batch, participant);
        ASSERT_EQ(redacted.events_size(), 1);
        ASSERT_TRUE(redacted.events(0).has_zone_view());
        ASSERT_EQ(redacted.events(0).zone_view().per_player_size(), 1);
        ASSERT_EQ(redacted.events(0).zone_view().per_player(0).battlefield_objects_size(), 1);
        EXPECT_FALSE(redacted.events(0).zone_view().per_player(0).battlefield_objects(0).is_land());
    }
}

TEST_F(RuledBatchTest, ReplacementEffectChoiceSurvivesRedactionForEveryParticipant)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
    choice->set_prompt_text("Choose the next replacement effect for Diregraf Ghoul entering the battlefield.");
    choice->add_candidate_object_ids(7001);
    choice->add_candidate_object_ids(7002);
    choice->add_candidate_names("Diregraf Ghoul - enters tapped");
    choice->add_candidate_names("Orb of Dreams - permanents enter tapped");
    for (quint32 id : {7001u, 7002u}) {
        auto *option = choice->add_replacement_options();
        option->set_application_id(id);
        option->set_source_card_name(id == 7001 ? "Diregraf Ghoul" : "Orb of Dreams");
        option->set_effect_summary("Enters tapped");
    }

    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    for (auto *participant : {p1, p2, spectator}) {
        const auto redacted = redactFor(batch, participant);
        const auto it = std::find_if(redacted.events().begin(), redacted.events().end(),
                                     [](const auto &event) { return event.has_resolution_choice_required(); });
        ASSERT_NE(it, redacted.events().end());
        const auto &kept = it->resolution_choice_required();
        EXPECT_EQ(kept.choice_kind(), ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
        ASSERT_EQ(kept.candidate_object_ids_size(), 2);
        EXPECT_EQ(kept.candidate_object_ids(0), 7001u);
        EXPECT_EQ(kept.candidate_names(1), "Orb of Dreams - permanents enter tapped");
        ASSERT_EQ(kept.replacement_options_size(), 2);
        EXPECT_EQ(kept.replacement_options(1).source_card_name(), "Orb of Dreams");
        EXPECT_EQ(kept.replacement_options(1).application_id(), 7002u);
        EXPECT_EQ(kept.candidate_server_card_ids_size(), 0);
    }
}

TEST_F(RuledBatchTest, AcceptedPermanentSelectionsRemainPublicAcrossRelayRedaction)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_source_object_id(900u);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_PERMANENT_OBJECTS);
    choice->set_min(3);
    choice->set_max(3);
    choice->add_candidate_object_ids(101u);
    choice->add_candidate_object_ids(102u);
    choice->add_candidate_card_ids("bear_a");
    choice->add_candidate_card_ids("bear_b");
    choice->add_candidate_names("Bear");
    choice->add_candidate_names("Bear");
    choice->add_candidate_server_card_ids(11);
    choice->add_candidate_server_card_ids(12);
    auto *selection = choice->add_accepted_permanent_selections();
    selection->set_selecting_player_id(p1->getPlayerId());
    selection->set_object_id(77u);
    selection->set_zone_change_generation(4u);
    auto *progress = batch.add_events()->mutable_resolution_choice_progress();
    progress->set_source_object_id(900u);

    for (auto *participant : {static_cast<Server_AbstractParticipant *>(p1),
                               static_cast<Server_AbstractParticipant *>(p2)}) {
        const auto redacted = redactFor(batch, participant);
        ASSERT_EQ(redacted.events_size(), 2);
        ASSERT_TRUE(redacted.events(0).has_resolution_choice_required());
        const auto &kept = redacted.events(0).resolution_choice_required();
        ASSERT_EQ(kept.accepted_permanent_selections_size(), 1);
        EXPECT_EQ(kept.accepted_permanent_selections(0).object_id(), 77u);
        EXPECT_EQ(kept.accepted_permanent_selections(0).zone_change_generation(), 4u);
        EXPECT_EQ(kept.candidate_object_ids_size(), 2);
        EXPECT_TRUE(redacted.events(1).has_resolution_choice_progress());
    }
}

TEST_F(RuledBatchTest, ReplacementImagesRestoreOnReconnectAndNeverDecoratePrivateChoices)
{
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
    choice->add_candidate_object_ids(8123);
    auto *option = choice->add_replacement_options();
    option->set_application_id(8123);
    option->set_source_card_name("Healing Salve");
    option->set_effect_summary("Prevent the next damage");
    option->set_source_object_id(101);
    option->set_source_zone_change_generation(9);
    updatePendingResolutionChoiceCache(response);
    for (auto *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient, reconnect, true);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
        const auto *container =
            dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        expectReconnectRestoresFaceDownMap(reconnect, recipient->getPlayerId());
        const auto restoredChoiceEvent = std::find_if(restored.events().begin(), restored.events().end(),
                                                      [](const auto &event) {
                                                          return event.has_resolution_choice_required();
                                                      });
        ASSERT_NE(restoredChoiceEvent, restored.events().end());
        const auto &restoredChoice = restoredChoiceEvent->resolution_choice_required();
        ASSERT_EQ(restoredChoice.replacement_options_size(), 1);
        EXPECT_EQ(restoredChoice.replacement_options(0).SerializeAsString(), option->SerializeAsString());
        EXPECT_EQ(restoredChoice.candidate_server_card_ids_size(), 0);
    }
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_PRIVATE_REPLACEMENT);
    const auto filtered = redactFor(response.batch(), p2);
    EXPECT_EQ(filtered.SerializeAsString().find("Healing Salve"), std::string::npos);
    EXPECT_EQ(filtered.events(0).resolution_choice_required().replacement_options_size(), 0);
}

TEST_F(RuledBatchTest, ExileOidMapReversesEngineAndPhysicalPileOrder)
{
    Server_Card *oldest = addCardToExile(p1, "Bonecrusher Giant // Stomp");
    Server_Card *newest = addCardToExile(p1, "Bonecrusher Giant // Stomp");
    ruled::v1::RuledPerPlayerView view = buildPerPlayerView(p1, {}, {});
    view.add_exile_object_ids(701u); // engine order: oldest first
    view.add_exile_object_ids(702u);
    GameEventStorage ges;
    applyZoneView(p1, view, &ges);

    const auto &binding = bindingFor(p1);
    EXPECT_EQ(binding.findExileCardByEngineOid(p1, 701u), oldest);
    EXPECT_EQ(binding.findExileCardByEngineOid(p1, 702u), newest);
    EXPECT_EQ(binding.findExileCardByEngineOid(p1, 999u), nullptr);
}

TEST_F(RuledBatchTest, PublicPileReorderingPreservesBoundDuplicateIdentities)
{
    for (const bool exile : {false, true}) {
        Server_Card *first = exile ? addCardToExile(p1, "Forest") : addCardToGraveyard(p1, "Forest");
        Server_Card *second = exile ? addCardToExile(p1, "Forest") : addCardToGraveyard(p1, "Forest");
        ruled::v1::RuledPerPlayerView view = buildPerPlayerView(p1, {}, {});
        auto *oids = exile ? view.mutable_exile_object_ids() : view.mutable_graveyard_object_ids();
        oids->Add(701u);
        oids->Add(702u);
        GameEventStorage ges;
        applyZoneView(p1, view, &ges);
        oids->SwapElements(0, 1);
        const auto result = applyZoneView(p1, view, &ges);
        EXPECT_TRUE(result.publicZoneOrderChanged);
        auto *zone = p1->getZones().value(exile ? ZoneNames::EXILE : ZoneNames::GRAVE);
        EXPECT_EQ(zone->getCards().first(), first);
        const auto &binding = bindingFor(p1);
        EXPECT_EQ(exile ? binding.findExileCardByEngineOid(p1, 701u) : binding.findGraveyardCardByEngineOid(p1, 701u),
                  first);
        EXPECT_EQ(exile ? binding.findExileCardByEngineOid(p1, 702u) : binding.findGraveyardCardByEngineOid(p1, 702u),
                  second);
    }
}

TEST_F(RuledBatchTest, PermanentMovedFromExileUsesTheExactBoundPhysicalCard)
{
    Server_Card *oldest = addCardToExile(p1, "Grizzly Bears");
    Server_Card *newest = addCardToExile(p1, "Grizzly Bears");
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    p1Seed.add_exile_object_ids(701u);
    p1Seed.add_exile_object_ids(702u);
    *seedView->add_per_player() = p1Seed;
    callBatchApply(seed);

    ruled::v1::IpcResponse returned;
    returned.set_ok(true);
    auto *moved = returned.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(702u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("grizzly_bears");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    auto *returnedView = returned.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Returned = buildPerPlayerView(p1, {702u}, {false});
    p1Returned.add_exile_object_ids(701u);
    *returnedView->add_per_player() = p1Returned;

    callBatchApply(returned);

    ASSERT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 1);
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().first(), newest);
    ASSERT_EQ(p1->getZones().value(ZoneNames::EXILE)->getCards().size(), 1);
    EXPECT_EQ(p1->getZones().value(ZoneNames::EXILE)->getCards().first(), oldest);
}

TEST_F(RuledBatchTest, EmptyGraveyardSnapshotClearsTheLastPublishedPhysicalBinding)
{
    Server_Card *card = addCardToGraveyard(p1, "Grizzly Bears");
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Seed = buildPerPlayerView(p1, {}, {});
    p1Seed.add_graveyard_object_ids(701u);
    *seedView->add_per_player() = p1Seed;
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p1).findGraveyardCardByEngineOid(p1, 701u), card);

    ruled::v1::IpcResponse moved;
    moved.set_ok(true);
    auto *permanentMoved = moved.mutable_batch()->add_events()->mutable_permanent_moved();
    permanentMoved->set_object_id(701u);
    permanentMoved->set_owner_player_id(p1->getPlayerId());
    permanentMoved->set_controller_player_id(p1->getPlayerId());
    permanentMoved->set_card_id("grizzly_bears");
    permanentMoved->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
    auto *movedView = moved.mutable_batch()->add_events()->mutable_zone_view();
    auto p1Moved = buildPerPlayerView(p1, {}, {});
    p1Moved.add_exile_object_ids(701u);
    *movedView->add_per_player() = p1Moved;
    callBatchApply(moved);

    const ruled::v1::RuledEventBatch maps = appendedServerMaps();
    const auto graveyardMap = std::find_if(maps.events().begin(), maps.events().end(),
                                           [](const auto &event) { return event.has_graveyard_object_map(); });
    ASSERT_NE(graveyardMap, maps.events().end());
    EXPECT_EQ(graveyardMap->graveyard_object_map().entries_size(), 0)
        << "an empty full-replacement snapshot is required to clear the client's stale map";
}

// The engine omits hand + library while they are unchanged. Servatrice must then leave the
// physical zones alone — and, crucially, must not treat the empty concealed fields as a real
// (and wildly wrong) count, which is what the pre-guard code did: the reconcile bailed on a
// count mismatch and took the battlefield oid-map rebuild down with it.
TEST_F(RuledBatchTest, InitialCommandZoneSnapshotBindsCommanderObjectsInDeclaredOrder)
{
    auto *command = new Server_CardZone(p1, ZoneNames::COMMAND, false, ServerInfo_Zone::PublicZone);
    p1->addZone(command);
    auto *firstCommander = new Server_Card({QStringLiteral("Atraxa, Praetors’ Voice"), QStringLiteral("atraxa")},
                                           p1->newCardId(), 0, 0, command);
    auto *secondCommander = new Server_Card({QStringLiteral("Kami of the Crescent Moon"), QStringLiteral("kami")},
                                            p1->newCardId(), 0, 0, command);
    command->insertCard(firstCommander, -1, 0);
    command->insertCard(secondCommander, -1, 0);

    ruled::v1::RuledPerPlayerView view = buildPerPlayerView(p1, {}, {});
    view.add_command_zone_object_ids(501u);
    view.add_command_zone_object_ids(502u);
    GameEventStorage ges;
    applyZoneView(p1, view, &ges);

    EXPECT_EQ(findCardByEngineOid(p1, 501u), firstCommander);
    EXPECT_EQ(findCardByEngineOid(p1, 502u), secondCommander);
}

TEST_F(RuledBatchTest, PermanentMovedFromCommandUsesExactIdentityBeforeSameNameLibraryFallback)
{
    auto *command = new Server_CardZone(p1, ZoneNames::COMMAND, false, ServerInfo_Zone::PublicZone);
    p1->addZone(command);
    auto *selected = new Server_Card({QStringLiteral("Grizzly Bears")}, p1->newCardId(), 0, 0, command);
    auto *otherCommander = new Server_Card({QStringLiteral("Grizzly Bears")}, p1->newCardId(), 0, 0, command);
    command->insertCard(selected, -1, 0);
    command->insertCard(otherCommander, -1, 0);
    auto *libraryDuplicate = addCardToDeck(p1, "Grizzly Bears");
    const int selectedPhysicalId = selected->getId();

    ruled::v1::RuledPerPlayerView initial = buildPerPlayerView(p1, {}, {});
    initial.add_command_zone_object_ids(601u);
    initial.add_command_zone_object_ids(602u);
    auto *libraryCard = initial.add_library_cards();
    libraryCard->set_object_id(701u);
    libraryCard->set_card_id("grizzly_bears");
    applyZoneView(p1, initial, nullptr);
    ASSERT_EQ(findCardByEngineOid(p1, 601u), selected);
    ASSERT_EQ(findCardByEngineOid(p1, 602u), otherCommander);
    ASSERT_EQ(findCardByEngineOid(p1, 701u), libraryDuplicate);

    ruled::v1::IpcResponse entered;
    entered.set_ok(true);
    auto *move = entered.mutable_batch()->add_events()->mutable_permanent_moved();
    move->set_object_id(601u);
    move->set_owner_player_id(p1->getPlayerId());
    move->set_controller_player_id(p1->getPlayerId());
    move->set_card_id("grizzly_bears");
    move->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    // Inspect physical movement before a later snapshot can rebind identical cards.
    callBatchApply(entered);
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards(), QList<Server_Card *>({selected}));
    EXPECT_EQ(command->getCards(), QList<Server_Card *>({otherCommander}));
    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), QList<Server_Card *>({libraryDuplicate}));
    EXPECT_EQ(selected->getId(), selectedPhysicalId);

    auto finalView = buildPerPlayerView(p1, {601u}, {false});
    finalView.add_command_zone_object_ids(602u);
    *finalView.add_library_cards() = *libraryCard;
    applyZoneView(p1, finalView, nullptr);
    EXPECT_EQ(findCardByEngineOid(p1, 601u), selected);
    EXPECT_EQ(findCardByEngineOid(p1, 602u), otherCommander);
    EXPECT_EQ(findCardByEngineOid(p1, 701u), libraryDuplicate);
}

TEST_F(RuledBatchTest, CommandEntryAndImmediateDepartureKeepExactPhysicalIdentity)
{
    expectCommandEntryAndImmediateDeparture(p1);
}

TEST_F(RuledBatchTest, CommandEntryUnderAnotherControllerAndImmediateDepartureKeepExactPhysicalIdentity)
{
    expectCommandEntryAndImmediateDeparture(p2);
}

TEST_F(RuledBatchTest, PermanentMovedToCommandPreservesOwnedPhysicalCardsAndAuthoritativeOrder)
{
    auto *command = new Server_CardZone(p1, ZoneNames::COMMAND, false, ServerInfo_Zone::PublicZone);
    p1->addZone(command);
    auto *existing = new Server_Card({QStringLiteral("Grizzly Bears")}, p1->newCardId(), 0, 0, command);
    command->insertCard(existing, -1, 0);
    auto *first = addCardToTable(p2, "Grizzly Bears");
    auto *second = addCardToTable(p2, "Grizzly Bears");
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerView = buildPerPlayerView(p1, {}, {});
    ownerView.add_command_zone_object_ids(601u);
    *seedView->add_per_player() = ownerView;
    *seedView->add_per_player() = buildPerPlayerView(p2, {703u, 704u}, {false, false},
                                                   {p1->getPlayerId(), p1->getPlayerId()});
    callBatchApply(seed);

    ruled::v1::IpcResponse returned;
    returned.set_ok(true);
    for (const auto oid : {703u, 704u}) {
        auto *move = returned.mutable_batch()->add_events()->mutable_permanent_moved();
        move->set_object_id(oid);
        move->set_owner_player_id(p1->getPlayerId());
        move->set_controller_player_id(p1->getPlayerId());
        move->set_card_id("grizzly_bears");
        move->set_destination(ruled::v1::PermanentMoved::DESTINATION_COMMAND);
    }
    auto *finalView = returned.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerFinal = buildPerPlayerView(p1, {}, {});
    for (const auto oid : {601u, 704u, 703u}) {
        ownerFinal.add_command_zone_object_ids(oid);
    }
    *finalView->add_per_player() = ownerFinal;
    *finalView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(returned);

    ASSERT_EQ(command->getCards().size(), 3);
    EXPECT_EQ(command->getCards(), QList<Server_Card *>({first, second, existing}));
    EXPECT_EQ(findCardByEngineOid(p1, 601u), existing);
    EXPECT_EQ(findCardByEngineOid(p1, 703u), first);
    EXPECT_EQ(findCardByEngineOid(p1, 704u), second);
    EXPECT_TRUE(p2->getZones().value(ZoneNames::TABLE)->getCards().isEmpty());
    EXPECT_TRUE(p1->getZones().value(ZoneNames::GRAVE)->getCards().isEmpty());
    EXPECT_TRUE(p2->getZones().value(ZoneNames::GRAVE)->getCards().isEmpty());
}

TEST_F(RuledBatchTest, PrivateZonesUnchangedSkipsTheHandAndLibraryReconcile)
{
    Server_Card *inHand = addCardToHand(p1, "Hill Giant");
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");

    // A full view first: one card in hand, nothing in the library, one permanent.
    ruled::v1::RuledPerPlayerView full = buildPerPlayerView(p1, {101u}, {false});
    auto *fullHandCard = full.add_hand_cards();
    fullHandCard->set_card_id("hill_giant");
    fullHandCard->set_object_id(201u);
    GameEventStorage firstGes;
    RuledPlayerBinding::RuledZoneSyncResult first = applyZoneView(p1, full, &firstGes);
    ASSERT_EQ(first.engineOidToServerCardId.value(101u, -1), bear->getId());
    ASSERT_EQ(first.engineOidToServerCardId.value(201u, -1), inHand->getId());
    ASSERT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 0), inHand);
    ASSERT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 1), nullptr);
    ASSERT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards().size(), 1);

    // Then an omission: no hand, no library, battlefield still in full.
    ruled::v1::RuledPerPlayerView omitted = buildPerPlayerView(p1, {101u}, {true});
    omitted.set_private_zones_unchanged(true);
    GameEventStorage secondGes;
    RuledPlayerBinding::RuledZoneSyncResult second = applyZoneView(p1, omitted, &secondGes);

    const QList<Server_Card *> &hand = p1->getZones().value(ZoneNames::HAND)->getCards();
    ASSERT_EQ(hand.size(), 1);
    EXPECT_EQ(hand.first(), inHand) << "an omitted view must leave the physical hand untouched";
    EXPECT_TRUE(p1->getZones().value(ZoneNames::DECK)->getCards().isEmpty());
    EXPECT_FALSE(second.handOrLibraryChanged);
    // The rest of the view is unaffected by the omission: the oid map is rebuilt and tap state
    // still propagates, which is what would have been lost to an early return.
    EXPECT_EQ(second.engineOidToServerCardId.value(101u, -1), bear->getId());
    EXPECT_EQ(second.engineOidToServerCardId.value(201u, -1), inHand->getId())
        << "an omitted private-zone view must preserve the hand oid map";
    EXPECT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, 0), inHand)
        << "an omitted private-zone view must preserve authoritative hand order";
    EXPECT_TRUE(second.tapStateChanged);
    EXPECT_TRUE(bear->getTapped());

    // Cleanup happens after several unchanged priority/phase batches in a manual game. The next
    // batch names the discarded hand card only by its engine oid; the preserved mapping must let
    // PermanentMoved move that exact physical card before the full zone view reconciles 0 hand +
    // 0 library cards against the now-empty physical pool.
    ruled::v1::IpcResponse discardResp;
    discardResp.set_ok(true);
    auto *discardBatch = discardResp.mutable_batch();
    auto *moved = discardBatch->add_events()->mutable_permanent_moved();
    moved->set_object_id(201u);
    moved->set_owner_player_id(1);
    moved->set_controller_player_id(1);
    moved->set_card_id("hill_giant");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);
    auto *postDiscardZoneView = discardBatch->add_events()->mutable_zone_view();
    ruled::v1::RuledPerPlayerView postDiscard = buildPerPlayerView(p1, {101u}, {true});
    postDiscard.add_graveyard_object_ids(201u);
    *postDiscardZoneView->add_per_player() = postDiscard;

    const BatchOutcome discardOutcome = callBatchApply(discardResp);
    EXPECT_TRUE(discardOutcome.zoneViewApplied);
    EXPECT_FALSE(discardOutcome.handOrLibraryChanged)
        << "PermanentMoved already updated the physical hand before reconciliation";
    EXPECT_TRUE(p1->getZones().value(ZoneNames::HAND)->getCards().isEmpty());
    const QList<Server_Card *> &graveyard = p1->getZones().value(ZoneNames::GRAVE)->getCards();
    ASSERT_EQ(graveyard.size(), 1);
    EXPECT_EQ(graveyard.first(), inHand) << "cleanup must move the selected physical card";
}

TEST_F(RuledBatchTest, OpponentHandExileMovesTheBoundPhysicalCardToPublicExile)
{
    Server_Card *selected = addCardToHand(p2, "Grizzly Bears");
    const int physicalId = selected->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    ruled::v1::RuledPerPlayerView p2View = buildPerPlayerView(p2, {}, {});
    auto *handCard = p2View.add_hand_cards();
    handCard->set_card_id("grizzly_bears");
    handCard->set_object_id(12601u);
    *seedView->add_per_player() = p2View;
    callBatchApply(seed);
    ASSERT_EQ(bindingFor(p2).findCardByEngineOid(p2, 12601u), selected);

    ruled::v1::IpcResponse exile;
    exile.set_ok(true);
    auto *moved = exile.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(12601u);
    moved->set_owner_player_id(p2->getPlayerId());
    moved->set_controller_player_id(p2->getPlayerId());
    moved->set_card_id("grizzly_bears");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
    auto *postView = exile.mutable_batch()->add_events()->mutable_zone_view();
    ruled::v1::RuledPerPlayerView postP2 = buildPerPlayerView(p2, {}, {});
    postP2.add_exile_object_ids(12601u);
    *postView->add_per_player() = postP2;

    callBatchApply(exile);

    EXPECT_TRUE(p2->getZones().value(ZoneNames::HAND)->getCards().isEmpty());
    const QList<Server_Card *> &publicExile = p2->getZones().value(ZoneNames::EXILE)->getCards();
    ASSERT_EQ(publicExile.size(), 1);
    EXPECT_EQ(publicExile.first(), selected);
    EXPECT_EQ(publicExile.first()->getId(), physicalId);
}

TEST_F(RuledBatchTest, BattlefieldOmissionRetainsMapsFlagsAndPhysicalState)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    ruled::v1::RuledPerPlayerView full = buildPerPlayerView(p1, {101u}, {true});
    full.mutable_battlefield_objects(0)->set_summoning_sick(true);
    full.mutable_battlefield_objects(0)->set_is_creature(true);
    full.mutable_battlefield_objects(0)->add_keywords("Haste");
    full.mutable_battlefield_objects(0)->add_keywords("Trample");
    GameEventStorage firstGes;
    const auto first = applyZoneView(p1, full, &firstGes);
    ASSERT_EQ(first.engineOidToServerCardId.value(101u, -1), bear->getId());
    ASSERT_TRUE(bear->getTapped());

    ruled::v1::RuledPerPlayerView omitted;
    omitted.set_player_id(p1->getPlayerId());
    omitted.set_private_zones_unchanged(true);
    GameEventStorage omittedGes;
    const auto retained = applyZoneView(p1, omitted, &omittedGes, true, nullptr, true);

    EXPECT_EQ(retained.engineOidToServerCardId.value(101u, -1), bear->getId());
    EXPECT_EQ(findCardByEngineOid(p1, 101u), bear);
    EXPECT_TRUE(bindingFor(p1).isEngineOidSummoningSick(101u));
    EXPECT_TRUE(bindingFor(p1).isEngineOidHaste(101u));
    EXPECT_TRUE(bindingFor(p1).isEngineOidTrample(101u));
    EXPECT_TRUE(bindingFor(p1).isEngineOidCreature(101u));
    EXPECT_TRUE(bear->getTapped());
    EXPECT_FALSE(retained.tapStateChanged);
    EXPECT_FALSE(retained.battlefieldOrderChanged);
}

TEST_F(RuledBatchTest, ZoneViewDoesNotForceUntapOutsideUntapStep)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    bear->setTapped(true);
    ruled::v1::RuledPerPlayerView v = buildPerPlayerView(p1, {101u}, {false});

    GameEventStorage tapGes;
    RuledPlayerBinding::RuledZoneSyncResult result = applyZoneView(p1, v, &tapGes, false);
    EXPECT_FALSE(result.tapStateChanged);
    EXPECT_TRUE(bear->getTapped());
}

TEST_F(RuledBatchTest, ZoneViewForcesUntapDuringUntapStepBatch)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    bear->setTapped(true);
    ruled::v1::RuledPerPlayerView v = buildPerPlayerView(p1, {101u}, {false});

    GameEventStorage tapGes;
    RuledPlayerBinding::RuledZoneSyncResult result = applyZoneView(p1, v, &tapGes, true);
    EXPECT_TRUE(result.tapStateChanged);
    EXPECT_FALSE(bear->getTapped());
}

// CR 701.20: an untap *effect* (Seeker of Skybreak, Vitalize) resolves mid-turn, so the untap-step
// guard above would swallow it and leave the client drawing an untapped permanent sideways. The
// engine names the objects it genuinely untapped, and those are applied regardless of the guard.
TEST_F(RuledBatchTest, ZoneViewAppliesEngineReportedUntapOutsideUntapStep)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    bear->setTapped(true);
    ruled::v1::RuledPerPlayerView v = buildPerPlayerView(p1, {101u}, {false});

    const QSet<quint32> untapped{101u};
    GameEventStorage tapGes;
    RuledPlayerBinding::RuledZoneSyncResult result = applyZoneView(p1, v, &tapGes, false, &untapped);
    EXPECT_TRUE(result.tapStateChanged);
    EXPECT_FALSE(bear->getTapped());
}

// Only the named objects are exempt: a permanent the engine did not report stays put, so a manual
// tap the engine has not seen yet is still protected.
TEST_F(RuledBatchTest, ZoneViewUntapExemptionIsPerObject)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *wolf = addCardToTable(p1, "Timber Wolves");
    bear->setTapped(true);
    wolf->setTapped(true);
    ruled::v1::RuledPerPlayerView v = buildPerPlayerView(p1, {101u, 102u}, {false, false});

    const QSet<quint32> untapped{101u};
    GameEventStorage tapGes;
    applyZoneView(p1, v, &tapGes, false, &untapped);
    EXPECT_FALSE(bear->getTapped());
    EXPECT_TRUE(wolf->getTapped());
}

// End to end through RuledBatchSynchronizer::applyBatch: a PermanentsUntapped event anywhere in the batch (here
// *after* the zone view, as the engine emits it) reaches the binding, with no untap-step phase
// change to fall back on.
TEST_F(RuledBatchTest, ApplyRuledBatchAppliesUntapEffectMidTurn)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    bear->setTapped(true);

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *batch = resp.mutable_batch();
    auto *evZv = batch->add_events()->mutable_zone_view();
    *evZv->add_per_player() = buildPerPlayerView(p1, {101u}, {false});
    batch->add_events()->mutable_permanents_untapped()->add_object_ids(101u);

    BatchOutcome r = callBatchApply(resp);
    EXPECT_TRUE(r.zoneViewApplied);
    EXPECT_TRUE(r.tapStateEventsQueued);
    EXPECT_FALSE(bear->getTapped());
}

// Canonical priority settlement can coalesce an entire turn boundary into one response. The
// explicit edge remains authoritative even when the zone-view cache omits the battlefield
// replacement; the relay already has the ObjectId binding from the preceding full view.
TEST_F(RuledBatchTest, ApplyRuledBatchAppliesReportedUntapWhenBattlefieldIsOmitted)
{
    game->setActivePlayer(p2->getPlayerId());
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *wolf = addCardToTable(p1, "Timber Wolves");
    bear->setTapped(true);
    wolf->setTapped(true);

    ruled::v1::IpcResponse seedResp;
    seedResp.set_ok(true);
    auto *seedView = seedResp.mutable_batch()->add_events()->mutable_zone_view();
    *seedView->add_per_player() = buildPerPlayerView(p1, {101u, 102u}, {true, true});
    ASSERT_TRUE(callBatchApply(seedResp).zoneViewApplied);
    ASSERT_EQ(findCardByEngineOid(p1, 101u), bear);
    ASSERT_EQ(findCardByEngineOid(p1, 102u), wolf);

    ruled::v1::IpcResponse untapResp;
    untapResp.set_ok(true);
    auto *batch = untapResp.mutable_batch();
    auto *omittedView = batch->add_events()->mutable_zone_view();
    omittedView->set_battlefields_unchanged(true);
    auto *playerView = omittedView->add_per_player();
    playerView->set_player_id(p1->getPlayerId());
    playerView->set_private_zones_unchanged(true);
    batch->add_events()->mutable_permanents_untapped()->add_object_ids(101u);

    const BatchOutcome result = callBatchApply(untapResp);
    EXPECT_TRUE(result.zoneViewApplied);
    EXPECT_TRUE(result.tapStateEventsQueued);
    EXPECT_FALSE(bear->getTapped());
    EXPECT_TRUE(wolf->getTapped());
}

TEST_F(RuledBatchTest, ApplyRuledBatchMovesPermanentToGraveyard)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *wolf = addCardToTable(p1, "Timber Wolves");
    addCardToTable(p2, "Hill Giant");

    // First batch: zone-view-only sync to seed the engine_oid map. Without it the
    // server can't translate PermanentMoved (the engine has already removed the
    // dead permanent, so the freshly-rebuilt map omits its oid).
    {
        ruled::v1::IpcResponse seedResp;
        seedResp.set_ok(true);
        auto *batch = seedResp.mutable_batch();
        auto *evZv = batch->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {201u, 202u}, {false, false});
        *evZv->add_per_player() = buildPerPlayerView(p2, {301u}, {false});

        BatchOutcome r = callBatchApply(seedResp);
        EXPECT_TRUE(r.zoneViewApplied);
    }

    EXPECT_EQ(findCardByEngineOid(p1, 201u), bear);
    EXPECT_EQ(findCardByEngineOid(p1, 202u), wolf);
    Server_CardZone *p1Table = p1->getZones().value(ZoneNames::TABLE);
    Server_CardZone *p1Grave = p1->getZones().value(ZoneNames::GRAVE);
    ASSERT_NE(p1Table, nullptr);
    ASSERT_NE(p1Grave, nullptr);
    EXPECT_EQ(p1Table->getCards().size(), 2);
    EXPECT_EQ(p1Grave->getCards().size(), 0);

    // Second batch: engine reports the bear (oid 201) was destroyed. The server
    // must look up the bear via the *pre-batch* oid map (the engine has already
    // culled it from its battlefield, so the freshly-rebuilt map omits it) and
    // moveCard it to the grave. We deliberately omit the post-kill zone-view —
    // the test is about the PermanentMoved translation, and the zone-view
    // reconciliation is exercised separately by the first test in this fixture.
    {
        ruled::v1::IpcResponse killResp;
        killResp.set_ok(true);
        auto *batch = killResp.mutable_batch();

        auto *moved = batch->add_events()->mutable_permanent_moved();
        moved->set_object_id(201u);
        moved->set_owner_player_id(1);
        moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);

        callBatchApply(killResp);
    }

    EXPECT_EQ(p1Table->getCards().size(), 1);
    EXPECT_EQ(p1Grave->getCards().size(), 1);
    if (p1Grave->getCards().size() == 1) {
        EXPECT_EQ(p1Grave->getCards().first(), bear);
    }
    if (p1Table->getCards().size() == 1) {
        EXPECT_EQ(p1Table->getCards().first(), wolf);
    }
}

TEST_F(RuledBatchTest, TriggerModeTargetsReachOnlyTheController)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_trigger_needs_target();
    choice->set_controller_player_id(1);
    choice->set_source_permanent_id(41);
    choice->set_ability_text("Choose one.");
    auto *mode = choice->add_modes();
    mode->set_mode_index(0);
    mode->set_label("Target creature gets +2/+2");
    mode->set_selectable(true);
    mode->set_needs_target(true);
    mode->mutable_targets()->add_groups()->add_valid_permanent_ids(101);

    const auto forController = redactFor(batch, p1);
    ASSERT_EQ(forController.events(0).trigger_needs_target().modes_size(), 1);
    EXPECT_EQ(forController.events(0).trigger_needs_target().modes(0).targets().groups(0).valid_permanent_ids(0), 101u);

    const auto forOpponent = redactFor(batch, p2);
    EXPECT_EQ(forOpponent.events(0).trigger_needs_target().modes_size(), 0);
}

TEST_F(RuledBatchTest, ResolutionBranchMetadataReachesOnlyTheDecidingPlayer)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_RESOLUTION_BRANCH);
    choice->set_prompt_text("Choose one.");
    auto *branch = choice->add_resolution_branches();
    branch->set_branch_index(0);
    branch->set_label("Discard a creature card");
    branch->set_selectable(true);
    branch->add_search_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
    branch->add_search_zones(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_LIBRARY);

    const auto forController = redactFor(batch, p1);
    ASSERT_EQ(forController.events(0).resolution_choice_required().resolution_branches_size(), 1);
    EXPECT_EQ(forController.events(0).resolution_choice_required().resolution_branches(0).branch_index(), 0u);
    EXPECT_EQ(forController.events(0).resolution_choice_required().resolution_branches(0).search_zones_size(), 2);

    const auto forOpponent = redactFor(batch, p2);
    EXPECT_EQ(forOpponent.events(0).resolution_choice_required().resolution_branches_size(), 0);
}

TEST_F(RuledBatchTest, MobilizeDefenderOptionsReachOnlyTheDecidingPlayer)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_ATTACKING_TOKEN_DEFENDER);
    choice->set_min(1);
    choice->set_max(1);
    choice->set_prompt_text("Choose what the Warrior token attacks.");
    auto *option = choice->add_combat_defender_options();
    option->mutable_defender()->set_kind(ruled::v1::TARGET_REF_KIND_PERMANENT);
    option->mutable_defender()->set_object_id(501u);
    option->set_defender_zone_change_generation(9u);
    option->set_defending_player_id(2);

    const auto forController = redactFor(batch, p1);
    const auto &controllerChoice = forController.events(0).resolution_choice_required();
    ASSERT_EQ(controllerChoice.combat_defender_options_size(), 1);
    EXPECT_EQ(controllerChoice.combat_defender_options(0).defender().object_id(), 501u);
    EXPECT_EQ(controllerChoice.combat_defender_options(0).defender_zone_change_generation(), 9u);

    const auto forOpponent = redactFor(batch, p2);
    const auto &opponentChoice = forOpponent.events(0).resolution_choice_required();
    EXPECT_EQ(opponentChoice.combat_defender_options_size(), 0);
    EXPECT_EQ(opponentChoice.deciding_player_id(), 1);
}

TEST_F(RuledBatchTest, PermanentMovedToLibraryReordersTheOwnersPrivateDeckWithoutLeakingIds)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");

    ruled::v1::IpcResponse seedResp;
    seedResp.set_ok(true);
    auto *seedZoneView = seedResp.mutable_batch()->add_events()->mutable_zone_view();
    *seedZoneView->add_per_player() = buildPerPlayerView(p1, {211u}, {false});
    *seedZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    ASSERT_TRUE(callBatchApply(seedResp).zoneViewApplied);
    ASSERT_EQ(findCardByEngineOid(p1, 211u), bear);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto *moved = batch->add_events()->mutable_permanent_moved();
    moved->set_object_id(211u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
    moved->set_card_id("grizzly_bears");

    auto *zoneView = batch->add_events()->mutable_zone_view();
    auto *ownerView = zoneView->add_per_player();
    ownerView->set_player_id(p1->getPlayerId());
    auto *libraryCard = ownerView->add_library_cards();
    libraryCard->set_object_id(211u);
    libraryCard->set_card_id("grizzly_bears");
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    const auto forOpponent = redactFor(*batch, p2);
    const auto redactedZoneView = std::find_if(forOpponent.events().begin(), forOpponent.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
    ASSERT_NE(redactedZoneView, forOpponent.events().end());
    ASSERT_EQ(redactedZoneView->zone_view().per_player_size(), 2);
    EXPECT_EQ(redactedZoneView->zone_view().per_player(0).library_cards_size(), 0);

    const BatchOutcome outcome = callBatchApply(response);
    EXPECT_TRUE(outcome.zoneViewApplied);
    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    Server_CardZone *deck = p1->getZones().value(ZoneNames::DECK);
    ASSERT_NE(table, nullptr);
    ASSERT_NE(deck, nullptr);
    EXPECT_TRUE(table->getCards().isEmpty());
    ASSERT_EQ(deck->getCards().size(), 1);
    EXPECT_EQ(deck->getCards().first(), bear);
    EXPECT_EQ(findCardByEngineOid(p1, 211u), bear);
}

TEST_F(RuledBatchTest, CastCostCandidatesStayPrivateWhileActiveBeholdRevealIsPublic)
{
    ruled::v1::RuledEventBatch batch;
    auto *action = (*batch.mutable_legal_by_player())[p1->getPlayerId()].add_hand_actions();
    action->set_kind(ruled::v1::HAND_ACTION_CAST_SPELL);
    action->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    action->set_hand_index(3);
    auto *option = action->mutable_cost_choices()->add_cast_cost_groups()->add_options();
    option->set_option_index(0);
    option->set_label("Behold a Dragon");
    option->set_kind(ruled::v1::CAST_COST_OPTION_KIND_BEHOLD);
    option->add_valid_hand_indices(7);
    option->add_valid_permanent_ids(900);
    option->add_valid_permanent_generations(12);
    option->set_selectable(true);
    auto *repeated = action->mutable_cost_choices()->mutable_cast_cost_groups(0)->add_options();
    repeated->set_option_index(1);
    repeated->set_kind(ruled::v1::CAST_COST_OPTION_KIND_MANA);
    repeated->set_label("Multikicker {2}");
    repeated->set_additional_mana_cost("{2}");
    repeated->set_maximum_repetitions(1073741823u);
    repeated->set_selectable(true);
    auto *reveal = batch.add_events()->mutable_active_public_reveal_snapshot()->add_reveals();
    reveal->set_source_object_id(700);
    reveal->set_reveal_id("stack:700:cost:0");
    reveal->set_zone_owner_player_id(p1->getPlayerId());
    reveal->set_source_description("Caustic Exhale");
    reveal->add_cards()->set_card_id("adult_gold_dragon");
    reveal->mutable_cards(0)->set_card_name("Adult Gold Dragon");

    const auto forController = redactFor(batch, p1);
    ASSERT_TRUE(forController.legal_by_player().contains(p1->getPlayerId()));
    const auto &controllerOption = forController.legal_by_player()
                                       .at(p1->getPlayerId())
                                       .hand_actions(0)
                                       .cost_choices()
                                       .cast_cost_groups(0)
                                       .options(0);
    EXPECT_EQ(controllerOption.valid_hand_indices_size(), 1);
    EXPECT_EQ(controllerOption.valid_permanent_generations(0), 12u);
    const auto &controllerRepeated = forController.legal_by_player()
                                         .at(p1->getPlayerId())
                                         .hand_actions(0)
                                         .cost_choices()
                                         .cast_cost_groups(0)
                                         .options(1);
    ASSERT_TRUE(controllerRepeated.has_maximum_repetitions());
    EXPECT_EQ(controllerRepeated.maximum_repetitions(), 1073741823u);
    ASSERT_EQ(forController.events_size(), 1);
    EXPECT_EQ(forController.events(0).active_public_reveal_snapshot().reveals(0).cards(0).card_name(),
              "Adult Gold Dragon");

    const auto forOpponent = redactFor(batch, p2);
    EXPECT_FALSE(forOpponent.legal_by_player().contains(p1->getPlayerId()));
    ASSERT_EQ(forOpponent.events_size(), 1);
    EXPECT_EQ(forOpponent.events(0).active_public_reveal_snapshot().reveals(0).cards(0).card_id(), "adult_gold_dragon");
}

TEST_F(RuledBatchTest, ExileCastingPermissionIdentityAndOfferStayOwnerOnly)
{
    ruled::v1::RuledEventBatch batch;
    auto &actions = (*batch.mutable_legal_by_player())[p1->getPlayerId()];
    auto *group = actions.add_exile_play_permission_groups();
    group->set_group_id(149);
    group->set_source_label("Airbending Lesson");
    group->add_object_ids(700);
    auto *action = actions.add_zone_cast_actions();
    action->set_source_zone(ruled::v1::CAST_SOURCE_ZONE_EXILE);
    action->set_object_id(700);
    action->set_card_name("Grizzly Bears");
    action->set_cost("{2}");
    action->set_cast_method(ruled::v1::CAST_METHOD_PERMISSION);
    action->set_zone_change_generation(9);
    action->set_casting_permission_id(149);

    const auto forOwner = redactFor(batch, p1);
    ASSERT_TRUE(forOwner.legal_by_player().contains(p1->getPlayerId()));
    const auto &ownerActions = forOwner.legal_by_player().at(p1->getPlayerId());
    ASSERT_EQ(ownerActions.zone_cast_actions_size(), 1);
    EXPECT_TRUE(ownerActions.zone_cast_actions(0).has_casting_permission_id());
    EXPECT_EQ(ownerActions.zone_cast_actions(0).casting_permission_id(), 149u);
    ASSERT_EQ(ownerActions.exile_play_permission_groups_size(), 1);
    EXPECT_EQ(ownerActions.exile_play_permission_groups(0).source_label(), "Airbending Lesson");

    const auto forOpponent = redactFor(batch, p2);
    EXPECT_FALSE(forOpponent.legal_by_player().contains(p1->getPlayerId()));
}

TEST_F(RuledBatchTest, PendingPrivateWardDiscardIsRestoredForPayerAndRedactedForOpponent)
{
    Server_Card *bear = addCardToHand(p1, QStringLiteral("Grizzly Bears"));
    ruled::v1::RuledPerPlayerView view;
    view.set_player_id(p1->getPlayerId());
    auto *handCard = view.add_hand_cards();
    handCard->set_object_id(501u);
    handCard->set_card_id("grizzly_bears");
    applyZoneView(p1, view, nullptr);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_HAND_CARDS);
    choice->set_prompt_text("Discard a matching card to pay for Ward—Discard a card, or decline.");
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(501u);
    choice->add_candidate_card_ids("grizzly_bears");
    choice->add_candidate_names("Grizzly Bears");
    updatePendingResolutionChoiceCache(response);

    ResponseContainer payerReconnect(-1);
    game->createGameJoinedEvent(p1, payerReconnect, true);
    ASSERT_EQ(payerReconnect.getPostResponseQueue().size(), 3);
    const auto *payerContainer =
        dynamic_cast<const GameEventContainer *>(payerReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(payerContainer, nullptr);
    ruled::v1::RuledEventBatch payerBatch;
    ASSERT_TRUE(
        payerBatch.ParseFromString(payerContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *payerChoiceEvent = onlyResolutionChoice(payerBatch);
    ASSERT_NE(payerChoiceEvent, nullptr);
    const auto &payerChoice = *payerChoiceEvent;
    ASSERT_EQ(payerChoice.candidate_object_ids_size(), 1);
    EXPECT_EQ(payerChoice.candidate_object_ids(0), 501u);
    ASSERT_EQ(payerChoice.candidate_server_card_ids_size(), 1);
    EXPECT_EQ(payerChoice.candidate_server_card_ids(0), bear->getId());
    EXPECT_EQ(payerChoice.prompt_text(), "Discard a matching card to pay for Ward—Discard a card, or decline.");

    ResponseContainer opponentReconnect(-1);
    game->createGameJoinedEvent(p2, opponentReconnect, true);
    ASSERT_EQ(opponentReconnect.getPostResponseQueue().size(), 3);
    const auto *opponentContainer =
        dynamic_cast<const GameEventContainer *>(opponentReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(opponentContainer, nullptr);
    ruled::v1::RuledEventBatch opponentBatch;
    ASSERT_TRUE(opponentBatch.ParseFromString(
        opponentContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *opponentChoiceEvent = onlyResolutionChoice(opponentBatch);
    ASSERT_NE(opponentChoiceEvent, nullptr);
    const auto &opponentChoice = *opponentChoiceEvent;
    EXPECT_EQ(opponentChoice.candidate_object_ids_size(), 0);
    EXPECT_EQ(opponentChoice.candidate_card_ids_size(), 0);
    EXPECT_EQ(opponentChoice.candidate_names_size(), 0);
    EXPECT_EQ(opponentChoice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(opponentChoice.prompt_text(), "Opponent is making a resolution choice.");
}

TEST_F(RuledBatchTest, EntryRevealReconnectRestoresCoherentPrivateChoiceAndOnlyAcceptedPublicReceipt)
{
    seedCardCatalog({"Forest", "Mountain", "Game Trail"});
    Server_Card *forest = addCardToHand(p1, QStringLiteral("Forest"));
    ruled::v1::RuledPerPlayerView view;
    view.set_player_id(p1->getPlayerId());
    auto *hand = view.add_hand_cards();
    hand->set_object_id(501u);
    hand->set_card_id("forest");
    applyZoneView(p1, view, nullptr);
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    (*batch->mutable_legal_by_player())[p1->getPlayerId()];
    (*batch->mutable_legal_by_player())[p2->getPlayerId()];
    auto *choice = batch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_HAND_CARDS);
    choice->set_prompt_text("As Game Trail enters, reveal one qualifying card or choose none.");
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(501u);
    choice->add_candidate_card_ids("forest");
    choice->add_candidate_names("Forest");
    auto *active = batch->add_events()->mutable_active_public_reveal_snapshot();
    auto *reveal = active->add_reveals();
    reveal->set_reveal_id("entry:700:0:static_01");
    reveal->set_source_object_id(700u);
    reveal->set_source_description("Game Trail");
    reveal->set_zone_owner_player_id(p1->getPlayerId());
    reveal->set_source_zone(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
    auto *revealed = reveal->add_cards();
    revealed->set_object_id(502u);
    revealed->set_zone_change_generation(9u);
    revealed->set_card_id("mountain");
    revealed->set_card_name("Mountain");
    updatePendingResolutionChoiceCache(response);
    ruled::v1::IpcResponse preview;
    preview.set_ok(true);
    preview.mutable_batch()->add_events()->mutable_active_public_reveal_snapshot();
    game->ruled()->broadcastRuledResponse(preview, false);
    std::string presentedEntryRevealId;
    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        EXPECT_TRUE(restored.legal_by_player().contains(recipient->getPlayerId()));
        EXPECT_FALSE(restored.legal_by_player().contains(recipient == p1 ? p2->getPlayerId() : p1->getPlayerId()));
        const auto *restoredChoiceEvent = onlyResolutionChoice(restored);
        ASSERT_NE(restoredChoiceEvent, nullptr);
        const auto &restoredChoice = *restoredChoiceEvent;
        EXPECT_FALSE(restoredChoice.has_public_reveal());
        EXPECT_EQ(restoredChoice.candidate_object_ids_size(), recipient == p1 ? 1 : 0);
        EXPECT_EQ(restoredChoice.candidate_names_size(), recipient == p1 ? 1 : 0);
        ASSERT_EQ(restoredChoice.candidate_server_card_ids_size(), recipient == p1 ? 1 : 0);
        if (recipient == p1) EXPECT_EQ(restoredChoice.candidate_server_card_ids(0), forest->getId());
        const auto snapshot = std::find_if(restored.events().begin(), restored.events().end(), [](const auto &event) { return event.has_active_public_reveal_snapshot(); });
        ASSERT_NE(snapshot, restored.events().end());
        ASSERT_EQ(snapshot->active_public_reveal_snapshot().reveals_size(), 1);
        auto presented = snapshot->active_public_reveal_snapshot().reveals(0);
        EXPECT_FALSE(presented.reveal_id().empty());
        EXPECT_NE(presented.reveal_id(), reveal->reveal_id());
        if (presentedEntryRevealId.empty()) presentedEntryRevealId = presented.reveal_id();
        EXPECT_EQ(presented.reveal_id(), presentedEntryRevealId);
        presented.set_reveal_id(reveal->reveal_id());
        EXPECT_EQ(presented.SerializeAsString(), reveal->SerializeAsString());
        EXPECT_FALSE(std::any_of(restored.events().begin(), restored.events().end(), [](const auto &event) { return event.has_cards_revealed() || event.has_permanent_moved(); }));
    }
    active->clear_reveals();
    updatePendingResolutionChoiceCache(response);
    ResponseContainer cleared(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, cleared);
    const auto *container = dynamic_cast<const GameEventContainer *>(cleared.getPostResponseQueue().last().second);
    ASSERT_NE(container, nullptr);
    ruled::v1::RuledEventBatch restored;
    ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto snapshot = std::find_if(restored.events().begin(), restored.events().end(), [](const auto &event) { return event.has_active_public_reveal_snapshot(); });
    ASSERT_NE(snapshot, restored.events().end());
    EXPECT_EQ(snapshot->active_public_reveal_snapshot().reveals_size(), 0);
    game->ruled()->resetForNewGame();
    ResponseContainer reset(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, reset);
    expectReconnectRestoresFaceDownMap(reset, p1->getPlayerId());
}

TEST_F(RuledBatchTest, EntryRevealEmptyAndMatchingHandsHaveIdenticalOpponentAndSpectatorWaitingViews)
{
    seedCardCatalog({"Forest", "Game Trail"});
    Server_Card *forest = addCardToHand(p1, QStringLiteral("Forest"));
    ruled::v1::RuledPerPlayerView view;
    view.set_player_id(p1->getPlayerId());
    auto *hand = view.add_hand_cards();
    hand->set_object_id(501u);
    hand->set_card_id("forest");
    applyZoneView(p1, view, nullptr);
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);

    std::string previousOpponent;
    std::string previousSpectator;
    // Empty, present-but-ineligible, and eligible private hand cohorts all publish the same
    // optional public bounds and retain the same wait prompt for the other recipients.
    for (const int cohort : {0, 1, 2}) {
        ruled::v1::IpcResponse response;
        response.set_ok(true);
        auto *batch = response.mutable_batch();
        (*batch->mutable_legal_by_player())[p1->getPlayerId()];
        (*batch->mutable_legal_by_player())[p2->getPlayerId()];
        batch->add_events()->mutable_active_public_reveal_snapshot();
        auto *choice = batch->add_events()->mutable_resolution_choice_required();
        choice->set_deciding_player_id(p1->getPlayerId());
        choice->set_source_object_id(700u);
        choice->set_choice_kind(ruled::v1::CHOICE_KIND_HAND_CARDS);
        choice->set_prompt_text("As Game Trail enters, reveal one qualifying card or choose none.");
        choice->set_min(0);
        choice->set_max(7);
        if (cohort != 0) {
            choice->add_candidate_object_ids(501u);
            choice->add_candidate_card_ids("forest");
            choice->add_candidate_names("Forest");
            choice->add_candidate_selectable(cohort == 2);
        }

        const auto deciderView = redactFor(*batch, p1);
        const auto opponent = redactFor(*batch, p2);
        const auto spectatorView = redactFor(*batch, spectator);
        const auto *deciderChoice = onlyResolutionChoice(deciderView);
        const auto *opponentChoice = onlyResolutionChoice(opponent);
        const auto *spectatorChoice = onlyResolutionChoice(spectatorView);
        ASSERT_NE(deciderChoice, nullptr);
        ASSERT_NE(opponentChoice, nullptr);
        ASSERT_NE(spectatorChoice, nullptr);
        for (const auto *projected : {deciderChoice, opponentChoice, spectatorChoice}) {
            EXPECT_EQ(projected->min(), 0u) << "cohort=" << cohort;
            EXPECT_EQ(projected->max(), 7u) << "cohort=" << cohort;
        }

        const int expectedPrivateCount = cohort == 0 ? 0 : 1;
        EXPECT_EQ(deciderChoice->candidate_object_ids_size(), expectedPrivateCount);
        EXPECT_EQ(deciderChoice->candidate_card_ids_size(), expectedPrivateCount);
        EXPECT_EQ(deciderChoice->candidate_names_size(), expectedPrivateCount);
        EXPECT_EQ(deciderChoice->candidate_server_card_ids_size(), expectedPrivateCount);
        EXPECT_EQ(deciderChoice->candidate_selectable_size(), expectedPrivateCount);
        if (expectedPrivateCount == 1) {
            EXPECT_EQ(deciderChoice->candidate_object_ids(0), 501u);
            EXPECT_EQ(deciderChoice->candidate_card_ids(0), "forest");
            EXPECT_EQ(deciderChoice->candidate_names(0), "Forest");
            EXPECT_EQ(deciderChoice->candidate_server_card_ids(0), forest->getId());
            EXPECT_EQ(deciderChoice->candidate_selectable(0), cohort == 2);
        }

        for (const auto *waiting : {opponentChoice, spectatorChoice}) {
            EXPECT_EQ(waiting->candidate_object_ids_size(), 0);
            EXPECT_EQ(waiting->candidate_card_ids_size(), 0);
            EXPECT_EQ(waiting->candidate_names_size(), 0);
            EXPECT_EQ(waiting->candidate_server_card_ids_size(), 0);
            EXPECT_EQ(waiting->candidate_selectable_size(), 0);
            EXPECT_EQ(waiting->candidate_source_zones_size(), 0);
            EXPECT_EQ(waiting->candidate_player_ids_size(), 0);
            EXPECT_EQ(waiting->candidate_token_identities_size(), 0);
            EXPECT_EQ(waiting->prompt_text(), "Opponent is making a resolution choice.");
        }

        if (cohort == 0) {
            previousOpponent = opponent.SerializeAsString();
            previousSpectator = spectatorView.SerializeAsString();
        } else {
            EXPECT_EQ(opponent.SerializeAsString(), previousOpponent);
            EXPECT_EQ(spectatorView.SerializeAsString(), previousSpectator);
        }

        updatePendingResolutionChoiceCache(response);
        for (Server_Player *recipient : {p1, p2, spectator}) {
            ResponseContainer reconnect(-1);
            game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, reconnect);
            ASSERT_EQ(reconnect.getPostResponseQueue().size(), 1);
            const auto *container =
                dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
            ASSERT_NE(container, nullptr);
            ruled::v1::RuledEventBatch restored;
            ASSERT_TRUE(
                restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
            const auto *restoredChoice = onlyResolutionChoice(restored);
            ASSERT_NE(restoredChoice, nullptr);
            EXPECT_EQ(restoredChoice->min(), 0u);
            EXPECT_EQ(restoredChoice->max(), 7u);
            EXPECT_EQ(restoredChoice->candidate_object_ids_size(),
                      recipient == p1 && expectedPrivateCount == 1 ? 1 : 0);
            if (recipient == p1 && expectedPrivateCount == 1) {
                ASSERT_EQ(restoredChoice->candidate_card_ids_size(), 1);
                EXPECT_EQ(restoredChoice->candidate_card_ids(0), "forest");
                ASSERT_EQ(restoredChoice->candidate_names_size(), 1);
                EXPECT_EQ(restoredChoice->candidate_names(0), "Forest");
                ASSERT_EQ(restoredChoice->candidate_server_card_ids_size(), 1);
                EXPECT_EQ(restoredChoice->candidate_server_card_ids(0), forest->getId());
                ASSERT_EQ(restoredChoice->candidate_selectable_size(), 1);
                EXPECT_EQ(restoredChoice->candidate_selectable(0), cohort == 2);
            } else if (recipient != p1) {
                EXPECT_EQ(restoredChoice->candidate_names_size(), 0);
                EXPECT_EQ(restoredChoice->candidate_server_card_ids_size(), 0);
                EXPECT_EQ(restoredChoice->candidate_selectable_size(), 0);
                EXPECT_EQ(restoredChoice->prompt_text(), "Opponent is making a resolution choice.");
            }
        }
    }
}

TEST_F(RuledBatchTest, PendingTapPaymentCohortIsRestoredForPayerAndRedactedForOpponent)
{
    Server_Card *bear = addCardToTable(p1, QStringLiteral("Grizzly Bears"));
    Server_Card *wolf = addCardToTable(p1, QStringLiteral("Timber Wolves"));
    ruled::v1::RuledPerPlayerView view = buildPerPlayerView(p1, {601u, 602u}, {false, false});
    applyZoneView(p1, view, nullptr);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_COST_OBJECTS);
    choice->set_prompt_text("Tap two untapped permanents you control.");
    choice->set_min(2);
    choice->set_max(2);
    choice->add_candidate_object_ids(601u);
    choice->add_candidate_object_ids(602u);
    choice->add_candidate_card_ids("grizzly_bears");
    choice->add_candidate_card_ids("timber_wolves");
    choice->add_candidate_names("Grizzly Bears");
    choice->add_candidate_names("Timber Wolves");
    updatePendingResolutionChoiceCache(response);

    ResponseContainer payerReconnect(-1);
    game->createGameJoinedEvent(p1, payerReconnect, true);
    ASSERT_EQ(payerReconnect.getPostResponseQueue().size(), 3);
    const auto *payerContainer =
        dynamic_cast<const GameEventContainer *>(payerReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(payerContainer, nullptr);
    ruled::v1::RuledEventBatch payerBatch;
    ASSERT_TRUE(
        payerBatch.ParseFromString(payerContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *payerChoiceEvent = onlyResolutionChoice(payerBatch);
    ASSERT_NE(payerChoiceEvent, nullptr);
    const auto &payerChoice = *payerChoiceEvent;
    ASSERT_EQ(payerChoice.candidate_object_ids_size(), 2);
    EXPECT_EQ(payerChoice.candidate_object_ids(0), 601u);
    EXPECT_EQ(payerChoice.candidate_object_ids(1), 602u);
    ASSERT_EQ(payerChoice.candidate_server_card_ids_size(), 2);
    EXPECT_EQ(payerChoice.candidate_server_card_ids(0), bear->getId());
    EXPECT_EQ(payerChoice.candidate_server_card_ids(1), wolf->getId());
    EXPECT_EQ(payerChoice.prompt_text(), "Tap two untapped permanents you control.");

    ResponseContainer opponentReconnect(-1);
    game->createGameJoinedEvent(p2, opponentReconnect, true);
    ASSERT_EQ(opponentReconnect.getPostResponseQueue().size(), 3);
    const auto *opponentContainer =
        dynamic_cast<const GameEventContainer *>(opponentReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(opponentContainer, nullptr);
    ruled::v1::RuledEventBatch opponentBatch;
    ASSERT_TRUE(opponentBatch.ParseFromString(
        opponentContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *opponentChoiceEvent = onlyResolutionChoice(opponentBatch);
    ASSERT_NE(opponentChoiceEvent, nullptr);
    const auto &opponentChoice = *opponentChoiceEvent;
    EXPECT_EQ(opponentChoice.candidate_object_ids_size(), 0);
    EXPECT_EQ(opponentChoice.candidate_card_ids_size(), 0);
    EXPECT_EQ(opponentChoice.candidate_names_size(), 0);
    EXPECT_EQ(opponentChoice.candidate_server_card_ids_size(), 0);
    EXPECT_EQ(opponentChoice.prompt_text(), "Opponent is making a resolution choice.");
}

TEST_F(RuledBatchTest, ProliferateChoiceShowsPublicPermanentsButRoutesPlayerIdsOnlyToDecider)
{
    Server_Card *bear = addCardToTable(p1, QStringLiteral("Grizzly Bears"));
    ruled::v1::RuledPerPlayerView view = buildPerPlayerView(p1, {601u}, {false});
    applyZoneView(p1, view, nullptr);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_PROLIFERATE);
    choice->set_prompt_text("Choose any number of permanents and/or players with counters.");
    choice->set_min(0);
    choice->set_max(3);
    choice->add_candidate_object_ids(601u);
    choice->add_candidate_names("Grizzly Bears");
    choice->add_candidate_player_ids(p1->getPlayerId());
    choice->add_candidate_player_ids(p2->getPlayerId());
    updatePendingResolutionChoiceCache(response);

    ResponseContainer deciderReconnect(-1);
    game->createGameJoinedEvent(p1, deciderReconnect, true);
    ASSERT_EQ(deciderReconnect.getPostResponseQueue().size(), 3);
    const auto *deciderContainer =
        dynamic_cast<const GameEventContainer *>(deciderReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(deciderContainer, nullptr);
    ruled::v1::RuledEventBatch deciderBatch;
    ASSERT_TRUE(deciderBatch.ParseFromString(
        deciderContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *deciderChoiceEvent = onlyResolutionChoice(deciderBatch);
    ASSERT_NE(deciderChoiceEvent, nullptr);
    const auto &deciderChoice = *deciderChoiceEvent;
    ASSERT_EQ(deciderChoice.candidate_object_ids_size(), 1);
    EXPECT_EQ(deciderChoice.candidate_object_ids(0), 601u);
    ASSERT_EQ(deciderChoice.candidate_player_ids_size(), 2);
    EXPECT_EQ(deciderChoice.candidate_player_ids(0), p1->getPlayerId());
    EXPECT_EQ(deciderChoice.candidate_player_ids(1), p2->getPlayerId());
    EXPECT_EQ(deciderChoice.prompt_text(), "Choose any number of permanents and/or players with counters.");

    ResponseContainer opponentReconnect(-1);
    game->createGameJoinedEvent(p2, opponentReconnect, true);
    ASSERT_EQ(opponentReconnect.getPostResponseQueue().size(), 3);
    const auto *opponentContainer =
        dynamic_cast<const GameEventContainer *>(opponentReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(opponentContainer, nullptr);
    ruled::v1::RuledEventBatch opponentBatch;
    ASSERT_TRUE(opponentBatch.ParseFromString(
        opponentContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *opponentChoiceEvent = onlyResolutionChoice(opponentBatch);
    ASSERT_NE(opponentChoiceEvent, nullptr);
    const auto &opponentChoice = *opponentChoiceEvent;
    ASSERT_EQ(opponentChoice.candidate_object_ids_size(), 1);
    EXPECT_EQ(opponentChoice.candidate_object_ids(0), 601u);
    EXPECT_EQ(opponentChoice.candidate_player_ids_size(), 0);
    EXPECT_EQ(opponentChoice.prompt_text(), "Choose any number of permanents and/or players with counters.");
    EXPECT_EQ(findCardByEngineOid(p1, 601u), bear);
}

TEST_F(RuledBatchTest, CopyRetargetKeepsPlayerCandidatesPrivateWhileObjectCandidatesStayPublic)
{
    Server_Card *bear = addCardToTable(p1, QStringLiteral("Grizzly Bears"));
    ruled::v1::RuledPerPlayerView view = buildPerPlayerView(p1, {601u}, {false});
    applyZoneView(p1, view, nullptr);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_TARGET_OBJECTS);
    choice->set_prompt_text("Target 1 of 1 for the copy: choose a new target or keep the original");
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(601u);
    choice->add_candidate_player_ids(p2->getPlayerId());
    updatePendingResolutionChoiceCache(response);

    ResponseContainer deciderReconnect(-1);
    game->createGameJoinedEvent(p1, deciderReconnect, true);
    ASSERT_EQ(deciderReconnect.getPostResponseQueue().size(), 3);
    const auto *deciderContainer =
        dynamic_cast<const GameEventContainer *>(deciderReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(deciderContainer, nullptr);
    ruled::v1::RuledEventBatch deciderBatch;
    ASSERT_TRUE(deciderBatch.ParseFromString(
        deciderContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *deciderChoiceEvent = onlyResolutionChoice(deciderBatch);
    ASSERT_NE(deciderChoiceEvent, nullptr);
    const auto &deciderChoice = *deciderChoiceEvent;
    EXPECT_EQ(deciderChoice.choice_kind(), ruled::v1::CHOICE_KIND_TARGET_OBJECTS);
    ASSERT_EQ(deciderChoice.candidate_object_ids_size(), 1);
    EXPECT_EQ(deciderChoice.candidate_object_ids(0), 601u);
    ASSERT_EQ(deciderChoice.candidate_player_ids_size(), 1);
    EXPECT_EQ(deciderChoice.candidate_player_ids(0), p2->getPlayerId());
    EXPECT_EQ(deciderChoice.prompt_text(), "Target 1 of 1 for the copy: choose a new target or keep the original");

    ResponseContainer opponentReconnect(-1);
    game->createGameJoinedEvent(p2, opponentReconnect, true);
    ASSERT_EQ(opponentReconnect.getPostResponseQueue().size(), 3);
    const auto *opponentContainer =
        dynamic_cast<const GameEventContainer *>(opponentReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(opponentContainer, nullptr);
    ruled::v1::RuledEventBatch opponentBatch;
    ASSERT_TRUE(opponentBatch.ParseFromString(
        opponentContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *opponentChoiceEvent = onlyResolutionChoice(opponentBatch);
    ASSERT_NE(opponentChoiceEvent, nullptr);
    const auto &opponentChoice = *opponentChoiceEvent;
    EXPECT_EQ(opponentChoice.choice_kind(), ruled::v1::CHOICE_KIND_TARGET_OBJECTS);
    ASSERT_EQ(opponentChoice.candidate_object_ids_size(), 1);
    EXPECT_EQ(opponentChoice.candidate_object_ids(0), 601u);
    EXPECT_EQ(opponentChoice.candidate_player_ids_size(), 0);
    EXPECT_EQ(opponentChoice.prompt_text(), "Target 1 of 1 for the copy: choose a new target or keep the original");
    EXPECT_EQ(findCardByEngineOid(p1, 601u), bear);
}

TEST_F(RuledBatchTest, ResolvedOmenMovesTheExactStackCardFaceDownAndReconcilesDuplicateLibraryCards)
{
    const QString cardId = QStringLiteral("dirgur_island_dragon_skimming_strike");
    const QString combinedName = QStringLiteral("Dirgur Island Dragon // Skimming Strike");
    seedMultifaceCatalog(cardId, combinedName, {"Dirgur Island Dragon", "Skimming Strike"},
                         {combinedName, combinedName});
    Server_Card *battlefieldCard = addCardToTable(p1, QStringLiteral("Grizzly Bears"));
    Server_Card *staysInLibrary = addCardToDeck(p1, combinedName);
    Server_Card *resolvingOmen = addCardToDeck(p1, combinedName);

    ruled::v1::RuledPerPlayerView initial;
    initial.set_player_id(p1->getPlayerId());
    auto *first = initial.add_library_cards();
    first->set_object_id(301u);
    first->set_card_id(cardId.toStdString());
    auto *second = initial.add_library_cards();
    second->set_object_id(302u);
    second->set_card_id(cardId.toStdString());
    auto *initialBattlefield = initial.add_battlefield_objects();
    initialBattlefield->set_object_id(211u);
    initialBattlefield->set_card_id("grizzly_bears");
    initialBattlefield->set_owner_player_id(p1->getPlayerId());
    applyZoneView(p1, initial, nullptr);
    ASSERT_EQ(findCardByEngineOid(p1, 302u), resolvingOmen);

    Server_CardZone *deck = p1->getZones().value(ZoneNames::DECK);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *grave = p1->getZones().value(ZoneNames::GRAVE);
    ASSERT_NE(deck, nullptr);
    ASSERT_NE(stack, nullptr);
    ASSERT_NE(grave, nullptr);
    deck->removeCard(resolvingOmen);
    stack->insertCard(resolvingOmen, -1, 0);
    bindStackObject(302u, resolvingOmen, p1->getPlayerId(), QStringLiteral("Skimming Strike"));

    // A spell above the Omen can remove a permanent and force a battlefield replacement before
    // the Omen resolves. That sync must not discard the still-live stack object's physical map.
    ruled::v1::RuledPerPlayerView interveningBattlefieldSync;
    interveningBattlefieldSync.set_player_id(p1->getPlayerId());
    interveningBattlefieldSync.set_private_zones_unchanged(true);
    auto *interveningBattlefield = interveningBattlefieldSync.add_battlefield_objects();
    interveningBattlefield->CopyFrom(*initialBattlefield);
    applyZoneView(p1, interveningBattlefieldSync, nullptr);
    ASSERT_EQ(findCardByEngineOid(p1, 302u), resolvingOmen);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto *resolved = batch->add_events()->mutable_stack_resolved();
    resolved->set_object_id(302u);
    resolved->set_destination(ruled::v1::STACK_RESOLVE_DESTINATION_LIBRARY);
    resolved->set_owner_player_id(p1->getPlayerId());
    auto *zoneView = batch->add_events()->mutable_zone_view();
    auto *ownerView = zoneView->add_per_player();
    ownerView->set_player_id(p1->getPlayerId());
    auto *top = ownerView->add_library_cards();
    top->set_object_id(302u);
    top->set_card_id(cardId.toStdString());
    auto *bottom = ownerView->add_library_cards();
    bottom->set_object_id(301u);
    bottom->set_card_id(cardId.toStdString());
    auto *finalBattlefield = ownerView->add_battlefield_objects();
    finalBattlefield->CopyFrom(*initialBattlefield);
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    const BatchOutcome outcome = callBatchApply(response);

    EXPECT_TRUE(outcome.zoneViewApplied);
    EXPECT_TRUE(outcome.handOrLibraryChanged);
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_TRUE(grave->getCards().isEmpty());
    ASSERT_EQ(deck->getCards().size(), 2);
    EXPECT_EQ(deck->getCards().at(0), resolvingOmen);
    EXPECT_EQ(deck->getCards().at(1), staysInLibrary);
    EXPECT_TRUE(resolvingOmen->getFaceDown());
    EXPECT_EQ(findCardByEngineOid(p1, 302u), resolvingOmen);
    EXPECT_EQ(findCardByEngineOid(p1, 301u), staysInLibrary);
    EXPECT_EQ(findCardByEngineOid(p1, 211u), battlefieldCard);

    const ruled::v1::RuledEventBatch publicMaps = appendedServerMaps();
    bool sawBattlefieldCard = false;
    for (const auto &event : publicMaps.events()) {
        if (!event.has_battlefield_object_map()) {
            continue;
        }
        for (const auto &entry : event.battlefield_object_map().entries()) {
            sawBattlefieldCard = sawBattlefieldCard || entry.engine_object_id() == 211u;
            EXPECT_NE(entry.engine_object_id(), 301u);
            EXPECT_NE(entry.engine_object_id(), 302u);
        }
    }
    EXPECT_TRUE(sawBattlefieldCard);
}

TEST_F(RuledBatchTest, ForeignOwnedResolvingSpellUsesOwnerForEveryNonbattlefieldExit)
{
    seedCardCatalog({"Blue Sun's Zenith"});
    const struct
    {
        ruled::v1::StackResolveDestination destination;
        const char *zone;
    } cases[] = {
        {ruled::v1::STACK_RESOLVE_DESTINATION_LIBRARY, ZoneNames::DECK},
        {ruled::v1::STACK_RESOLVE_DESTINATION_EXILE, ZoneNames::EXILE},
        {ruled::v1::STACK_RESOLVE_DESTINATION_GRAVEYARD, ZoneNames::GRAVE},
    };
    quint32 oid = 750u;
    for (const auto &testCase : cases) {
        SCOPED_TRACE(testCase.zone);
        Server_Card *source = addCardToHand(p1, QStringLiteral("Blue Sun's Zenith"));
        Server_CardZone *hand = p1->getZones().value(ZoneNames::HAND);
        Server_CardZone *stack = p2->getZones().value(ZoneNames::STACK);
        Server_CardZone *ownerDestination = p1->getZones().value(testCase.zone);
        Server_CardZone *casterDestination = p2->getZones().value(testCase.zone);
        ASSERT_NE(stack, nullptr);
        ASSERT_NE(ownerDestination, nullptr);
        hand->removeCard(source);
        stack->insertCard(source, -1, 0);
        bindStackObject(oid, source, p2->getPlayerId(), QStringLiteral("Blue Sun's Zenith"));

        ruled::v1::IpcResponse response;
        response.set_ok(true);
        auto *resolved = response.mutable_batch()->add_events()->mutable_stack_resolved();
        resolved->set_object_id(oid);
        resolved->set_destination(testCase.destination);
        resolved->set_owner_player_id(p1->getPlayerId());
        callBatchApply(response);

        EXPECT_TRUE(stack->getCards().isEmpty());
        EXPECT_TRUE(ownerDestination->getCards().contains(source));
        EXPECT_FALSE(casterDestination->getCards().contains(source));
        Server_Card *bound = testCase.destination == ruled::v1::STACK_RESOLVE_DESTINATION_LIBRARY
                                 ? findCardByEngineOid(p1, oid)
                             : testCase.destination == ruled::v1::STACK_RESOLVE_DESTINATION_EXILE
                                 ? bindingFor(p1).findExileCardByEngineOid(p1, oid)
                                 : bindingFor(p1).findGraveyardCardByEngineOid(p1, oid);
        EXPECT_EQ(bound, source);
        EXPECT_EQ(source->getFaceDown(), testCase.destination == ruled::v1::STACK_RESOLVE_DESTINATION_LIBRARY);
        ++oid;
    }
}

TEST_F(RuledBatchTest, CanonicalStackLookupUsesLowestExistingPhysicalZone)
{
    Server_CardZone *p1Stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *p2Stack = p2->getZones().value(ZoneNames::STACK);
    ASSERT_NE(p1Stack, nullptr);
    ASSERT_NE(p2Stack, nullptr);
    EXPECT_EQ(canonicalStackZoneForTest(), p1Stack);

    // Conceded is a server cleanup flag, not engine liveness. An extant physical Stack stays eligible.
    p1->setConceded(true);
    EXPECT_EQ(canonicalStackZoneForTest(), p1Stack);
    EXPECT_EQ(canonicalStackZoneForTest(p1->getPlayerId()), p2Stack);
    p1->setConceded(false);

    removeEmptyZoneForTest(p1, ZoneNames::STACK);
    EXPECT_EQ(canonicalStackZoneForTest(), p2Stack)
        << "lookup must skip a lower-ID participant whose Stack zone no longer exists";
    EXPECT_EQ(canonicalStackZoneForTest(p2->getPlayerId()), nullptr);
}

TEST_F(RuledBatchTest, CanonicalStackRehomeKeepsSameNamePointerOrderAcrossScopedIdCollision)
{
    Server_CardZone *p1Stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *p2Stack = p2->getZones().value(ZoneNames::STACK);
    ASSERT_NE(p1Stack, nullptr);
    ASSERT_NE(p2Stack, nullptr);
    Server_Card *first = addCardToStack(p1, QStringLiteral("Lightning Bolt"));
    Server_Card *second = addCardToStack(p1, QStringLiteral("Lightning Bolt"));
    ASSERT_EQ(first->getId(), 0);
    ASSERT_EQ(second->getId(), 1);
    ASSERT_EQ(p1Stack->getCards(), (QList<Server_Card *>{first, second}));

    // B's first rehosted card gets ID 1, aliasing the still-unmoved second source card's old ID.
    addCardToHand(p2, QStringLiteral("Unrelated card"));
    bindStackObject(710u, first, p2->getPlayerId(), QStringLiteral("Lightning Bolt"), {31u, 32u});
    bindStackObject(711u, second, p2->getPlayerId(), QStringLiteral("Lightning Bolt"), {33u});

    rehomeCanonicalStackForTest(p1->getPlayerId());

    EXPECT_TRUE(p1Stack->getCards().isEmpty());
    EXPECT_EQ(p2Stack->getCards(), (QList<Server_Card *>{first, second}));
    EXPECT_EQ(first->getZone(), p2Stack);
    EXPECT_EQ(second->getZone(), p2Stack);
    EXPECT_EQ(first->getId(), 1);
    EXPECT_EQ(second->getId(), 2);
    EXPECT_EQ(boundStackServerCardId(710u), first->getId());
    EXPECT_EQ(boundStackServerCardId(711u), second->getId());
    EXPECT_EQ(boundStackCaster(710u), p2->getPlayerId());
    EXPECT_EQ(boundStackCaster(711u), p2->getPlayerId());
    EXPECT_EQ(boundStackTargets(710u), (QVector<quint32>{31u, 32u}));
    EXPECT_EQ(boundStackTargets(711u), (QVector<quint32>{33u}));

    const auto maps = appendedServerMaps();
    const auto mapEvent = std::find_if(maps.events().begin(), maps.events().end(),
                                       [](const auto &event) { return event.has_battlefield_object_map(); });
    ASSERT_NE(mapEvent, maps.events().end());
    for (const auto &[oid, card] : std::array<std::pair<quint32, Server_Card *>, 2>{{{710u, first}, {711u, second}}}) {
        const auto entry = std::find_if(mapEvent->battlefield_object_map().entries().begin(),
                                       mapEvent->battlefield_object_map().entries().end(),
                                       [oid](const auto &candidate) { return candidate.engine_object_id() == oid; });
        ASSERT_NE(entry, mapEvent->battlefield_object_map().entries().end());
        EXPECT_EQ(entry->player_id(), p2->getPlayerId());
        EXPECT_EQ(entry->server_card_id(), card->getId());
    }
}

struct PublicPendingCastScenario
{
    bool exileSource;
    bool commit;
};

class PublicPendingStackRehomeTest : public RuledBatchTest,
                                    public ::testing::WithParamInterface<PublicPendingCastScenario>
{
};

TEST_P(PublicPendingStackRehomeTest, AcceptedPublicBeginSurvivesHostDepartureForCommitOrCancel)
{
    const PublicPendingCastScenario scenario = GetParam();
    const QString cardName = scenario.exileSource ? QStringLiteral("Airbent Bears")
                                                  : QStringLiteral("Unending Whisper");
    const QString cardId = cardName.toLower().replace(QLatin1Char(' '), QLatin1Char('_'));
    const QString sourceZoneName = scenario.exileSource ? ZoneNames::EXILE : ZoneNames::GRAVE;
    seedCardCatalog({cardName});

    Server_CardZone *sourceZone = p2->getZones().value(sourceZoneName);
    Server_CardZone *p1Stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *p2Stack = p2->getZones().value(ZoneNames::STACK);
    ASSERT_NE(sourceZone, nullptr);
    ASSERT_NE(p1Stack, nullptr);
    ASSERT_NE(p2Stack, nullptr);
    if (scenario.exileSource) {
        addCardToExile(p2, QStringLiteral("Unrelated card"));
    } else {
        addCardToGraveyard(p2, QStringLiteral("Unrelated card"));
    }
    Server_Card *sourceCard = scenario.exileSource ? addCardToExile(p2, cardName) : addCardToGraveyard(p2, cardName);
    const CardRef originalCardRef = sourceCard->getCardRef();
    const int originalSourceId = sourceCard->getId();
    const int originalPosition = sourceZone->getCards().indexOf(sourceCard);
    ASSERT_EQ(originalPosition, 0);
    constexpr quint32 sourceOid = 712u;
    constexpr quint32 reservedOid = 713u;
    constexpr int transactionId = 714;
    constexpr quint32 targetOid = 715u;
    if (scenario.exileSource) {
        bindExileObject(p2, sourceOid, sourceCard);
    } else {
        bindGraveyardObject(p2, sourceOid, sourceCard);
    }

    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    if (scenario.exileSource) {
        announcement->mutable_source()->set_exile_object_id(sourceOid);
    } else {
        announcement->mutable_source()->set_graveyard_object_id(sourceOid);
    }
    auto *target = announcement->add_targets();
    target->set_kind(ruled::v1::TARGET_REF_KIND_PLAYER);
    target->set_object_id(targetOid);

    ruled::v1::IpcResponse acceptedBegin;
    acceptedBegin.set_ok(true);
    auto *pending = (*acceptedBegin.mutable_batch()->mutable_legal_by_player())[p2->getPlayerId()]
                        .mutable_pending_spell_cast();
    pending->set_transaction_id(transactionId);
    pending->set_reserved_object_id(reservedOid);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p2->getPlayerId(), begin, acceptedBegin);

    ASSERT_TRUE(p1Stack->getCards().contains(sourceCard));
    ASSERT_TRUE(p2Stack->getCards().isEmpty());
    ASSERT_NE(sourceCard->getId(), originalSourceId)
        << "BEGIN crosses to A's scoped ID namespace before host departure";
    EXPECT_EQ(pendingCastServerCardId(transactionId, p2->getPlayerId()), sourceCard->getId());
    EXPECT_EQ(pendingCastSourceZone(transactionId, p2->getPlayerId()), sourceZoneName);
    EXPECT_EQ(pendingCastSourcePlayer(transactionId, p2->getPlayerId()), p2->getPlayerId());
    EXPECT_EQ(pendingCastSourcePosition(transactionId, p2->getPlayerId()), originalPosition);
    EXPECT_EQ(pendingCastFaceIndex(transactionId, p2->getPlayerId()), 0);
    EXPECT_EQ(boundStackServerCardId(reservedOid), -1)
        << "a reservation is not yet a committed StackPushed binding";

    rehomeCanonicalStackForTest(p1->getPlayerId());
    ASSERT_TRUE(p1Stack->getCards().isEmpty());
    ASSERT_EQ(p2Stack->getCards(), (QList<Server_Card *>{sourceCard}));
    EXPECT_EQ(sourceCard->getZone(), p2Stack);
    EXPECT_EQ(pendingCastServerCardId(transactionId, p2->getPlayerId()), sourceCard->getId());
    EXPECT_EQ(pendingCastSourceZone(transactionId, p2->getPlayerId()), sourceZoneName);
    EXPECT_EQ(pendingCastSourcePlayer(transactionId, p2->getPlayerId()), p2->getPlayerId());
    EXPECT_EQ(pendingCastSourcePosition(transactionId, p2->getPlayerId()), originalPosition);
    EXPECT_EQ(sourceCard->getCardRef(), originalCardRef);
    EXPECT_EQ(boundStackServerCardId(reservedOid), -1);

    removeEmptyZoneForTest(p1, ZoneNames::STACK);
    if (scenario.commit) {
        ruled::v1::RuledCommand commit;
        commit.mutable_commit_spell_cast()->set_transaction_id(transactionId);
        applyAcceptedCommandVisuals(p2->getPlayerId(), commit);

        ruled::v1::IpcResponse pushed;
        pushed.set_ok(true);
        auto *stackPush = pushed.mutable_batch()->add_events()->mutable_stack_pushed();
        stackPush->set_object_id(reservedOid);
        stackPush->set_card_id(cardId.toStdString());
        stackPush->set_description(cardName.toStdString());
        auto *pushedTarget = stackPush->add_targets();
        pushedTarget->set_object_id(targetOid);
        callBatchApply(pushed);

        EXPECT_EQ(pendingCastVisualCount(), 0);
        EXPECT_EQ(boundStackServerCardId(reservedOid), sourceCard->getId());
        EXPECT_EQ(boundStackCaster(reservedOid), p2->getPlayerId());
        EXPECT_EQ(boundStackTargets(reservedOid), (QVector<quint32>{targetOid}));
        EXPECT_EQ(sourceCard->getZone(), p2Stack);
    } else {
        ruled::v1::RuledCommand cancel;
        cancel.mutable_cancel_spell_cast()->set_transaction_id(transactionId);
        applyAcceptedCommandVisuals(p2->getPlayerId(), cancel);

        EXPECT_EQ(pendingCastVisualCount(), 0);
        EXPECT_TRUE(p2Stack->getCards().isEmpty());
        EXPECT_EQ(sourceZone->getCards().at(originalPosition), sourceCard);
        EXPECT_EQ(sourceCard->getZone(), sourceZone);
        EXPECT_EQ(sourceCard->getCardRef(), originalCardRef)
            << "cancel restores the exact original CardRef after both cross-player moves";
        EXPECT_EQ(boundStackServerCardId(reservedOid), -1);
    }
}

INSTANTIATE_TEST_SUITE_P(GraveyardAndExile,
                         PublicPendingStackRehomeTest,
                         ::testing::Values(PublicPendingCastScenario{false, true},
                                           PublicPendingCastScenario{false, false},
                                           PublicPendingCastScenario{true, true},
                                           PublicPendingCastScenario{true, false}),
                         [](const ::testing::TestParamInfo<PublicPendingCastScenario> &info) {
                             const QString zone = info.param.exileSource ? QStringLiteral("Exile")
                                                                        : QStringLiteral("Graveyard");
                             return (zone + (info.param.commit ? QStringLiteral("Commit")
                                                              : QStringLiteral("Cancel")))
                                 .toStdString();
                         });

struct DeferredPrivateCastScenario
{
    bool librarySource;
};

class DeferredPrivateStackRehomeTest : public RuledBatchTest,
                                       public ::testing::WithParamInterface<DeferredPrivateCastScenario>
{
};

TEST_P(DeferredPrivateStackRehomeTest, PrivateReservationCollisionDoesNotCaptureCommittedStackCard)
{
    const QString sourceZoneName = GetParam().librarySource ? ZoneNames::DECK : ZoneNames::HAND;
    Server_CardZone *privateZone = p2->getZones().value(sourceZoneName);
    Server_CardZone *p1Stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *p2Stack = p2->getZones().value(ZoneNames::STACK);
    ASSERT_NE(privateZone, nullptr);
    ASSERT_NE(p1Stack, nullptr);
    ASSERT_NE(p2Stack, nullptr);

    Server_Card *privateCard = GetParam().librarySource ? addCardToDeck(p2, QStringLiteral("Lightning Bolt"))
                                                       : addCardToHand(p2, QStringLiteral("Lightning Bolt"));
    const int privateCardId = privateCard->getId();
    Server_Card *first = addCardToStack(p1, QStringLiteral("Lightning Bolt"));
    Server_Card *second = addCardToStack(p1, QStringLiteral("Lightning Bolt"));
    ASSERT_EQ(privateCardId, first->getId());
    bindStackObject(716u, first, p1->getPlayerId(), QStringLiteral("Lightning Bolt"), {41u});
    bindStackObject(717u, second, p2->getPlayerId(), QStringLiteral("Lightning Bolt"), {42u});
    constexpr int transactionId = 718;
    constexpr quint32 reservedOid = 719u;
    seedPendingCastVisualForTest(transactionId,
                                 reservedOid,
                                 privateCard,
                                 p2->getPlayerId(),
                                 p2->getPlayerId(),
                                 sourceZoneName,
                                 privateZone->getCards().indexOf(privateCard),
                                 1,
                                 {43u});

    rehomeCanonicalStackForTest(p1->getPlayerId());

    EXPECT_EQ(p1Stack->getCards().size(), 0);
    EXPECT_EQ(p2Stack->getCards(), (QList<Server_Card *>{first, second}));
    EXPECT_EQ(boundStackServerCardId(716u), first->getId());
    EXPECT_EQ(boundStackServerCardId(717u), second->getId());
    EXPECT_EQ(boundStackTargets(716u), (QVector<quint32>{41u}));
    EXPECT_EQ(boundStackTargets(717u), (QVector<quint32>{42u}));
    EXPECT_EQ(privateCard->getZone(), privateZone);
    EXPECT_TRUE(privateZone->getCards().contains(privateCard));
    EXPECT_EQ(privateCard->getId(), privateCardId);
    EXPECT_EQ(pendingCastServerCardId(transactionId, p2->getPlayerId()), privateCardId);
    EXPECT_EQ(pendingCastSourceZone(transactionId, p2->getPlayerId()), sourceZoneName);
    EXPECT_EQ(pendingCastSourcePlayer(transactionId, p2->getPlayerId()), p2->getPlayerId());
    EXPECT_EQ(pendingCastSourcePosition(transactionId, p2->getPlayerId()), 0);
    EXPECT_EQ(pendingCastFaceIndex(transactionId, p2->getPlayerId()), 1);
    EXPECT_EQ(boundStackServerCardId(reservedOid), -1);
}

INSTANTIATE_TEST_SUITE_P(HandAndLibrary,
                         DeferredPrivateStackRehomeTest,
                         ::testing::Values(DeferredPrivateCastScenario{false}, DeferredPrivateCastScenario{true}),
                         [](const ::testing::TestParamInfo<DeferredPrivateCastScenario> &info) {
                             return info.param.librarySource ? "Library" : "Hand";
                         });

TEST_F(RuledBatchTest, ServerAllZoneCleanupStillClearsTheBoardWithoutRehosting)
{
    Server_CardZone *p1Stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *p2Stack = p2->getZones().value(ZoneNames::STACK);
    Server_Card *spell = addCardToStack(p1, QStringLiteral("Lightning Bolt"));
    bindStackObject(720u, spell, p2->getPlayerId(), QStringLiteral("Lightning Bolt"));
    p1->setConceded(true);

    rehomeCanonicalStackForTest(p1->getPlayerId());
    ASSERT_EQ(p1Stack->getCards(), (QList<Server_Card *>{spell}))
        << "the exact server cleanup predicate skips an unnecessary host transfer";
    EXPECT_TRUE(p2Stack->getCards().isEmpty());

    // This is the legacy Servatrice cleanup predicate, not evidence about engine terminal status.
    game->stopGameIfFinished();
    EXPECT_TRUE(p1->getZones().isEmpty());
    EXPECT_TRUE(p2->getZones().isEmpty());
}

TEST_F(RuledBatchTest, StackObjectCounteredRetiresOnlyTheExactAbilityOrCopyBinding)
{
    seedSyntheticStackBookkeeping(900u, 101u, true);
    seedSyntheticStackBookkeeping(901u, 102u, false);
    ASSERT_TRUE(hasSyntheticStackBookkeeping(900u));
    ASSERT_TRUE(hasSyntheticStackBookkeeping(901u));

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.mutable_batch()->add_events()->mutable_stack_object_countered()->set_object_id(900u);
    callBatchApply(response);

    EXPECT_FALSE(hasSyntheticStackBookkeeping(900u));
    EXPECT_TRUE(hasSyntheticStackBookkeeping(901u));
}

TEST_F(RuledBatchTest, StackObjectRemovedDeletesOnlyExactPhysicalCardAndRetiresSyntheticObjects)
{
    Server_CardZone *hand = p1->getZones().value(ZoneNames::HAND);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(hand, nullptr);
    ASSERT_NE(stack, nullptr);
    ASSERT_NE(table, nullptr);

    Server_Card *departingBolt = addCardToHand(p1, QStringLiteral("Lightning Bolt"));
    Server_Card *sameNameSurvivor = addCardToHand(p1, QStringLiteral("Lightning Bolt"));
    hand->removeCard(departingBolt);
    hand->removeCard(sameNameSurvivor);
    stack->insertCard(departingBolt, -1, 0);
    stack->insertCard(sameNameSurvivor, -1, 0);
    Server_Card *abilitySource = addCardToTable(p1, QStringLiteral("Grizzly Bears"));
    bindStackObject(900u, departingBolt, p1->getPlayerId(), QStringLiteral("Lightning Bolt"));
    bindStackObject(901u, sameNameSurvivor, p1->getPlayerId(), QStringLiteral("Lightning Bolt"));
    seedSyntheticStackBookkeeping(902u, 777u, true);
    seedSyntheticStackBookkeeping(903u, 778u, false, true);
    ASSERT_TRUE(hasSyntheticStackBookkeeping(902u));
    ASSERT_TRUE(hasSyntheticStackBookkeeping(903u));

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(900u);
    response.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(902u);
    response.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(903u);
    response.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(
        900u); // duplicate delivery is a no-op after exact retirement
    response.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(
        999u); // unknown OIDs never fall back to a name or stack position
    callBatchApply(response);

    EXPECT_EQ(stack->getCards(), (QList<Server_Card *>{sameNameSurvivor}));
    EXPECT_TRUE(table->getCards().contains(abilitySource))
        << "retiring a synthetic ability/copy stack item must leave its source permanent alone";
    EXPECT_FALSE(hasSyntheticStackBookkeeping(900u));
    EXPECT_TRUE(hasSyntheticStackBookkeeping(901u));
    EXPECT_FALSE(hasSyntheticStackBookkeeping(902u));
    EXPECT_FALSE(hasSyntheticStackBookkeeping(903u));
    EXPECT_EQ(boundStackServerCardId(900u), -1);
    EXPECT_EQ(boundStackServerCardId(901u), sameNameSurvivor->getId());
}

TEST_F(RuledBatchTest, SameBatchStackPushAndRemovalRetiresDeferredCastAndSyntheticBindings)
{
    seedCardCatalog({"Lightning Bolt"});
    const QString cardId = QStringLiteral("lightning_bolt");
    const QString displayName = QStringLiteral("Lightning Bolt");
    Server_CardZone *hand = p1->getZones().value(ZoneNames::HAND);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    ASSERT_NE(hand, nullptr);
    ASSERT_NE(stack, nullptr);

    // Keep an unrelated same-name spell on the shared stack. The deferred hand cast below must
    // bind and remove its own exact Server_Card even though name lookup has a valid sibling.
    Server_Card *castCard = addCardToHand(p1, displayName);
    Server_Card *sameNameSurvivor = addCardToHand(p1, displayName);
    hand->removeCard(sameNameSurvivor);
    stack->insertCard(sameNameSurvivor, -1, 0);
    bindStackObject(819u, sameNameSurvivor, p2->getPlayerId(), displayName);

    ruled::v1::IpcResponse seeded;
    seeded.set_ok(true);
    appendP1ZoneViewWithPrivateCards(seeded, {{817u, cardId}}, {});
    ASSERT_TRUE(callBatchApply(seeded).zoneViewApplied);

    // Model the private-zone begin/commit flow: Begin reserves the exact hand card and publishes a
    // pending visual; Commit's response can push and remove the resulting stack object together.
    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_hand_index(0u);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(43u);
    pending->set_reserved_object_id(818u);
    pending->mutable_announcement()->CopyFrom(*announcement);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    // Reserved private cards stay physically in hand but disappear from the accepted hand view.
    appendP1ZoneViewWithPrivateCards(begun, {}, {});
    ASSERT_TRUE(callBatchApply(begun).zoneViewApplied);
    ASSERT_EQ(hand->getCards(), (QList<Server_Card *>{castCard}));
    ASSERT_EQ(stack->getCards(), (QList<Server_Card *>{sameNameSurvivor}));
    ASSERT_EQ(pendingCastVisualCount(), 1);

    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(43u);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *physicalPush = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    physicalPush->set_object_id(830u);
    physicalPush->set_card_id(cardId.toStdString());
    physicalPush->set_description(displayName.toStdString());
    auto *copyPush = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    copyPush->set_object_id(831u);
    copyPush->set_card_id(cardId.toStdString());
    copyPush->set_description(displayName.toStdString());
    copyPush->set_is_copy(true);
    auto *abilityPush = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    abilityPush->set_object_id(832u);
    abilityPush->set_description(displayName.toStdString());
    abilityPush->set_is_triggered(true);
    // Engine identity is exact: only the newly pushed physical spell leaves this batch, while the
    // unrelated same-name sibling remains. Copy and ability OIDs have no physical card to delete.
    committed.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(830u);
    committed.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(831u);
    committed.mutable_batch()->add_events()->mutable_stack_object_removed()->set_object_id(832u);
    applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
    ASSERT_TRUE(stack->getCards().contains(castCard));
    ASSERT_EQ(stack->getCards(), (QList<Server_Card *>{sameNameSurvivor, castCard}));
    ASSERT_EQ(pendingCastVisualCount(), 1);

    callBatchApply(committed);

    EXPECT_EQ(stack->getCards(), (QList<Server_Card *>{sameNameSurvivor}));
    EXPECT_FALSE(stack->getCards().contains(castCard));
    EXPECT_EQ(boundStackServerCardId(830u), -1);
    EXPECT_EQ(boundStackServerCardId(819u), sameNameSurvivor->getId());
    EXPECT_FALSE(hasSyntheticStackBookkeeping(830u));
    EXPECT_FALSE(hasSyntheticStackBookkeeping(831u));
    EXPECT_FALSE(hasSyntheticStackBookkeeping(832u));
    EXPECT_EQ(pendingCastVisualCount(), 0);
}

TEST_F(RuledBatchTest, AbilityCopyNeverBindsOrMovesItsPhysicalSource)
{
    seedCardCatalog({"Voltaic Key"});
    Server_Card *source = addCardToTable(p1, QStringLiteral("Voltaic Key"));
    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    ASSERT_NE(table, nullptr);
    ASSERT_NE(stack, nullptr);
    bindPublicObject(p1, 800u, source);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *copy = response.mutable_batch()->add_events()->mutable_stack_pushed();
    copy->set_object_id(901u);
    copy->set_description("Voltaic Key");
    copy->set_ability_annotation("Untap target artifact. (copy)");
    copy->set_is_copy(true);
    copy->set_is_triggered(false);
    copy->set_copy_source_object_id(900u);
    callBatchApply(response);

    EXPECT_TRUE(table->getCards().contains(source));
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_EQ(boundStackServerCardId(901u), -1);
    EXPECT_TRUE(hasSyntheticStackBookkeeping(901u));

    ruled::v1::IpcResponse resolved;
    resolved.set_ok(true);
    resolved.mutable_batch()->add_events()->mutable_stack_resolved()->set_object_id(901u);
    callBatchApply(resolved);
    EXPECT_TRUE(table->getCards().contains(source));
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_FALSE(hasSyntheticStackBookkeeping(901u));
}

TEST_F(RuledBatchTest, PermanentMovedFromStackRetiresItsBindingAndRegistersLibraryIdentity)
{
    seedCardCatalog({"Blue Sun's Zenith"});
    const QString cardId = QStringLiteral("blue_suns_zenith");
    const QString displayName = QStringLiteral("Blue Sun's Zenith");
    Server_Card *spell = addCardToHand(p1, displayName);
    Server_Card *libraryDuplicate = addCardToDeck(p1, displayName);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *library = p1->getZones().value(ZoneNames::DECK);
    ASSERT_NE(stack, nullptr);
    ASSERT_NE(library, nullptr);

    ruled::v1::IpcResponse seeded;
    seeded.set_ok(true);
    bindPublicObject(p1, 800u, spell);
    bindLibraryObject(p1, 801u, libraryDuplicate);
    appendP1ZoneViewWithPrivateCards(seeded, {{800u, cardId}}, {{801u, cardId}});
    ASSERT_TRUE(callBatchApply(seeded).zoneViewApplied);
    ASSERT_EQ(bindingFor(p1).engineOidToServerCardId.value(800u), spell->getId());
    ASSERT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(801u), libraryDuplicate->getId());
    seedSyntheticStackBookkeeping(802u, 803u, false);

    ASSERT_EQ(commitHandSpellForTest(0u, 800u, 810u, 41u, cardId, displayName, {}, {{801u, cardId}}),
              spell->getId());
    ASSERT_EQ(stack->getCards(), (QList<Server_Card *>{spell}));
    EXPECT_EQ(boundStackServerCardId(810u), spell->getId());

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(810u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
    moved->set_card_id(cardId.toStdString());
    appendP1ZoneViewWithPrivateCards(response, {}, {{801u, cardId}, {810u, cardId}});
    ASSERT_EQ(response.batch().events_size(), 2);
    EXPECT_TRUE(response.batch().events(0).has_permanent_moved());
    EXPECT_TRUE(response.batch().events(1).has_zone_view());
    EXPECT_FALSE(std::any_of(response.batch().events().begin(), response.batch().events().end(), [](const auto &event) {
        return event.has_stack_resolved() || event.has_stack_object_countered();
    }));
    ASSERT_TRUE(callBatchApply(response).zoneViewApplied);

    EXPECT_EQ(library->getCards(), (QList<Server_Card *>{libraryDuplicate, spell}));
    EXPECT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(801u), libraryDuplicate->getId());
    EXPECT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(810u), spell->getId());
    EXPECT_EQ(findCardByEngineOid(p1, 801u), libraryDuplicate);
    EXPECT_EQ(findCardByEngineOid(p1, 810u), spell);
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_FALSE(hasSyntheticStackBookkeeping(810u));
    EXPECT_EQ(boundStackServerCardId(810u), -1);
    EXPECT_TRUE(hasSyntheticStackBookkeeping(802u));
}

TEST_F(RuledBatchTest, PermanentMovedFromStackRegistersTheExactHandIdentityAfterZoneReconcile)
{
    seedCardCatalog({"Blue Sun's Zenith"});
    const QString cardId = QStringLiteral("blue_suns_zenith");
    const QString displayName = QStringLiteral("Blue Sun's Zenith");
    Server_Card *spell = addCardToHand(p1, displayName);
    Server_Card *libraryDuplicate = addCardToDeck(p1, displayName);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    Server_CardZone *hand = p1->getZones().value(ZoneNames::HAND);
    ASSERT_NE(stack, nullptr);
    ASSERT_NE(hand, nullptr);

    // A pre-existing same-name physical spell makes the subsequent StackPushed association
    // prove which new cast moved, rather than merely finding an unambiguous name match.
    Server_Card *stackSibling = addCardToHand(p1, displayName);
    hand->removeCard(stackSibling);
    stack->insertCard(stackSibling, -1, 0);
    bindStackObject(819u, stackSibling, p1->getPlayerId(), displayName);

    ruled::v1::IpcResponse seeded;
    seeded.set_ok(true);
    bindPublicObject(p1, 820u, spell);
    bindLibraryObject(p1, 821u, libraryDuplicate);
    appendP1ZoneViewWithPrivateCards(seeded, {{820u, cardId}}, {{821u, cardId}});
    ASSERT_TRUE(callBatchApply(seeded).zoneViewApplied);
    ASSERT_EQ(bindingFor(p1).engineOidToServerCardId.value(820u), spell->getId());
    ASSERT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(821u), libraryDuplicate->getId());
    EXPECT_EQ(boundStackServerCardId(819u), stackSibling->getId());
    seedSyntheticStackBookkeeping(822u, 823u, false);

    ASSERT_EQ(commitHandSpellForTest(0u, 820u, 830u, 42u, cardId, displayName, {}, {{821u, cardId}}), spell->getId());
    ASSERT_EQ(stack->getCards().size(), 2);
    EXPECT_TRUE(stack->getCards().contains(stackSibling));
    EXPECT_TRUE(stack->getCards().contains(spell));
    EXPECT_EQ(boundStackServerCardId(830u), spell->getId());

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(830u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
    moved->set_card_id(cardId.toStdString());
    appendP1ZoneViewWithPrivateCards(response, {{830u, cardId}}, {{821u, cardId}});
    ASSERT_EQ(response.batch().events_size(), 2);
    EXPECT_TRUE(response.batch().events(0).has_permanent_moved());
    EXPECT_TRUE(response.batch().events(1).has_zone_view());
    EXPECT_FALSE(std::any_of(response.batch().events().begin(), response.batch().events().end(), [](const auto &event) {
        return event.has_stack_resolved() || event.has_stack_object_countered();
    }));
    ASSERT_TRUE(callBatchApply(response).zoneViewApplied);

    EXPECT_EQ(hand->getCards(), (QList<Server_Card *>{spell}));
    EXPECT_EQ(bindingFor(p1).engineOidToServerCardId.value(830u), spell->getId());
    EXPECT_EQ(findCardByEngineOid(p1, 830u), spell);
    EXPECT_EQ(boundStackServerCardId(819u), stackSibling->getId());
    EXPECT_EQ(bindingFor(p1).libraryEngineOidToServerCardId.value(821u), libraryDuplicate->getId());
    EXPECT_EQ(findCardByEngineOid(p1, 821u), libraryDuplicate);
    EXPECT_EQ(stack->getCards(), (QList<Server_Card *>{stackSibling}));
    EXPECT_FALSE(hasSyntheticStackBookkeeping(830u));
    EXPECT_EQ(boundStackServerCardId(830u), -1);
    EXPECT_TRUE(hasSyntheticStackBookkeeping(822u));
}

// --------------------------------------------------------------------------------------------
// CR 110.2 control vs CR 108.3 ownership across the relay (reanimation).

// A permanent entering the battlefield under a player who does not own it must land on the
// *controller's* table, and the identity map must report it under the controller.
TEST_F(RuledBatchTest, PermanentMovedToBattlefieldUsesControllerNotOwner)
{
    // P1 owns a bear sitting in their graveyard; the engine puts it onto P2's battlefield.
    Server_CardZone *p1Grave = p1->getZones().value(ZoneNames::GRAVE);
    Server_CardZone *p2Table = p2->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(p1Grave, nullptr);
    ASSERT_NE(p2Table, nullptr);
    auto *bear = new Server_Card({"Grizzly Bears", "grizzly_bears"}, p1->newCardId(), 0, 0);
    p1Grave->insertCard(bear, 0, 0);

    // Seed the graveyard oid map so the driver can resolve the card by engine oid.
    {
        ruled::v1::IpcResponse seedResp;
        seedResp.set_ok(true);
        auto *evZv = seedResp.mutable_batch()->add_events()->mutable_zone_view();
        auto v1 = buildPerPlayerView(p1, {}, {});
        v1.add_graveyard_object_ids(901u);
        *evZv->add_per_player() = v1;
        *evZv->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seedResp);
    }

    {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *moved = resp.mutable_batch()->add_events()->mutable_permanent_moved();
        moved->set_object_id(901u);
        moved->set_owner_player_id(1);
        moved->set_controller_player_id(2);
        moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
        callBatchApply(resp);
    }

    EXPECT_EQ(p1Grave->getCards().size(), 0) << "the card left its owner's graveyard";
    ASSERT_EQ(p2Table->getCards().size(), 1) << "and landed on the CONTROLLER's table";
    EXPECT_EQ(p2Table->getCards().first()->getName(), QString("Grizzly Bears"));
}

// The return trip: a permanent controlled by a non-owner goes to its OWNER's graveyard
// (CR 400.3), which is a cross-player move into a coordinate-less public zone — the case
// upstream's moveCard guard rejects unless ruledAllowsCrossPlayerMove lets it through.
TEST_F(RuledBatchTest, ForeignControlledPermanentDiesToItsOwnersGraveyard)
{
    // P1 owns the bear but P2 controls it: physically on P2's table, reported in P2's view.
    Server_CardZone *p2Table = p2->getZones().value(ZoneNames::TABLE);
    Server_CardZone *p1Grave = p1->getZones().value(ZoneNames::GRAVE);
    ASSERT_NE(p2Table, nullptr);
    ASSERT_NE(p1Grave, nullptr);
    auto *bear = new Server_Card({"Grizzly Bears", "grizzly_bears"}, p2->newCardId(), 0, 0);
    p2Table->insertCard(bear, -1, 0);

    {
        ruled::v1::IpcResponse seedResp;
        seedResp.set_ok(true);
        auto *evZv = seedResp.mutable_batch()->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {}, {});
        *evZv->add_per_player() = buildPerPlayerView(p2, {902u}, {false}, {1});
        callBatchApply(seedResp);
    }

    {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *moved = resp.mutable_batch()->add_events()->mutable_permanent_moved();
        moved->set_object_id(902u);
        moved->set_owner_player_id(1);
        // Control ends with the permanent; the engine reports the owner again (CR 400.7).
        moved->set_controller_player_id(1);
        moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);
        callBatchApply(resp);
    }

    EXPECT_EQ(p2Table->getCards().size(), 0) << "the controller's table lets go of it";
    ASSERT_EQ(p1Grave->getCards().size(), 1) << "CR 400.3: it goes to its OWNER's graveyard";
    EXPECT_EQ(p1Grave->getCards().first()->getName(), QString("Grizzly Bears"));
}

// A permanent whose owner differs from the seat controlling it is annotated "Owner: <name>",
// and the annotation is removed again once the two agree.
TEST_F(RuledBatchTest, ForeignControlledPermanentIsAnnotatedWithItsOwner)
{
    Server_Card *bear = addCardToTable(p2, "Grizzly Bears");

    {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *evZv = resp.mutable_batch()->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {}, {});
        *evZv->add_per_player() = buildPerPlayerView(p2, {903u}, {false}, {1});
        callBatchApply(resp);
    }
    EXPECT_TRUE(bear->getAnnotation().contains(QStringLiteral("Owner: ")))
        << "annotation was: " << bear->getAnnotation().toStdString();

    // Same permanent, now owned by the seat that controls it: the line must disappear.
    {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *evZv = resp.mutable_batch()->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {}, {});
        *evZv->add_per_player() = buildPerPlayerView(p2, {903u}, {false});
        callBatchApply(resp);
    }
    EXPECT_FALSE(bear->getAnnotation().contains(QStringLiteral("Owner: ")))
        << "annotation was: " << bear->getAnnotation().toStdString();
}

TEST_F(RuledBatchTest, FullSnapshotMovesControlledPermanentBetweenPlayerTablesWithoutChangingIdentity)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");

    {
        ruled::v1::IpcResponse seed;
        seed.set_ok(true);
        auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
        *zoneView->add_per_player() = buildPerPlayerView(p1, {904u}, {false});
        *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seed);
    }
    ASSERT_EQ(findCardByEngineOid(p1, 904u), bear);

    {
        ruled::v1::IpcResponse stolen;
        stolen.set_ok(true);
        auto *zoneView = stolen.mutable_batch()->add_events()->mutable_zone_view();
        auto *p1View = zoneView->add_per_player();
        p1View->set_player_id(p1->getPlayerId());
        auto *p2View = zoneView->add_per_player();
        p2View->set_player_id(p2->getPlayerId());
        auto *object = p2View->add_battlefield_objects();
        object->set_object_id(904u);
        object->set_card_id("grizzly_bears");
        object->set_owner_player_id(p1->getPlayerId());
        callBatchApply(stolen);
    }

    ASSERT_EQ(findCardByEngineOid(p2, 904u), bear);
    ASSERT_NE(bear->getZone(), nullptr);
    EXPECT_EQ(bear->getZone()->getPlayer(), p2);
    EXPECT_TRUE(bear->getAnnotation().contains(QStringLiteral("Owner: ")));

    {
        ruled::v1::IpcResponse restored;
        restored.set_ok(true);
        auto *zoneView = restored.mutable_batch()->add_events()->mutable_zone_view();
        auto *p1View = zoneView->add_per_player();
        p1View->set_player_id(p1->getPlayerId());
        auto *object = p1View->add_battlefield_objects();
        object->set_object_id(904u);
        object->set_card_id("grizzly_bears");
        object->set_owner_player_id(p1->getPlayerId());
        auto *p2View = zoneView->add_per_player();
        p2View->set_player_id(p2->getPlayerId());
        callBatchApply(restored);
    }

    EXPECT_EQ(findCardByEngineOid(p1, 904u), bear);
    EXPECT_EQ(bear->getZone()->getPlayer(), p1);
    EXPECT_FALSE(bear->getAnnotation().contains(QStringLiteral("Owner: ")));
}

TEST_F(RuledBatchTest, ControlTransferRestoresAttachmentAcrossPlayerTables)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *aura = addCardToTable(p1, "Timber Wolves");

    {
        ruled::v1::IpcResponse seed;
        seed.set_ok(true);
        auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
        auto p1View = buildPerPlayerView(p1, {905u, 906u}, {false, false});
        p1View.mutable_battlefield_objects(1)->mutable_attachment_recipient()->set_object_id(905u);
        *zoneView->add_per_player() = p1View;
        *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seed);
    }
    ASSERT_EQ(aura->getParentCard(), bear);

    ruled::v1::IpcResponse stolen;
    stolen.set_ok(true);
    auto *zoneView = stolen.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = zoneView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    auto *auraObject = p1View->add_battlefield_objects();
    auraObject->set_object_id(906u);
    auraObject->set_card_id("timber_wolves");
    auraObject->set_owner_player_id(p1->getPlayerId());
    auraObject->mutable_attachment_recipient()->set_object_id(905u);
    auto *p2View = zoneView->add_per_player();
    p2View->set_player_id(p2->getPlayerId());
    auto *bearObject = p2View->add_battlefield_objects();
    bearObject->set_object_id(905u);
    bearObject->set_card_id("grizzly_bears");
    bearObject->set_owner_player_id(p1->getPlayerId());
    callBatchApply(stolen);

    EXPECT_EQ(findCardByEngineOid(p1, 906u), aura);
    EXPECT_EQ(findCardByEngineOid(p2, 905u), bear);
    EXPECT_EQ(aura->getZone()->getPlayer(), p1);
    EXPECT_EQ(bear->getZone()->getPlayer(), p2);
    EXPECT_EQ(aura->getParentCard(), bear);
}

TEST_F(RuledBatchTest, EquipmentAttachmentThenOwnerLibraryMoveKeepsExactPhysicalIdentity)
{
    seedCardCatalog({"Illvoi Light Jammer"});
    Server_Card *creature = addCardToTable(p1, "Grizzly Bears");
    Server_Card *equipment = addCardToTable(p1, "Illvoi Light Jammer");

    ruled::v1::IpcResponse attached;
    attached.set_ok(true);
    auto *attachedView = attached.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerView = buildPerPlayerView(p1, {907u, 908u}, {false, false});
    ownerView.mutable_battlefield_objects(1)->mutable_attachment_recipient()->set_object_id(907u);
    *attachedView->add_per_player() = ownerView;
    *attachedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(attached);
    ASSERT_EQ(equipment->getParentCard(), creature);

    ruled::v1::IpcResponse stolen;
    stolen.set_ok(true);
    auto *stolenView = stolen.mutable_batch()->add_events()->mutable_zone_view();
    auto *equipmentOwnerView = stolenView->add_per_player();
    equipmentOwnerView->set_player_id(p1->getPlayerId());
    auto *equipmentObject = equipmentOwnerView->add_battlefield_objects();
    equipmentObject->set_object_id(908u);
    equipmentObject->set_card_id("illvoi_light_jammer");
    equipmentObject->set_owner_player_id(p1->getPlayerId());
    equipmentObject->mutable_attachment_recipient()->set_object_id(907u);
    auto *stolenCreatureView = stolenView->add_per_player();
    stolenCreatureView->set_player_id(p2->getPlayerId());
    auto *creatureObject = stolenCreatureView->add_battlefield_objects();
    creatureObject->set_object_id(907u);
    creatureObject->set_card_id("grizzly_bears");
    creatureObject->set_owner_player_id(p1->getPlayerId());
    callBatchApply(stolen);
    ASSERT_EQ(findCardByEngineOid(p2, 907u), creature);
    ASSERT_EQ(equipment->getParentCard(), creature);

    ruled::v1::IpcResponse moved;
    moved.set_ok(true);
    auto *batch = moved.mutable_batch();
    auto *permanentMoved = batch->add_events()->mutable_permanent_moved();
    permanentMoved->set_object_id(907u);
    permanentMoved->set_owner_player_id(p1->getPlayerId());
    permanentMoved->set_controller_player_id(p2->getPlayerId());
    permanentMoved->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
    permanentMoved->set_card_id("grizzly_bears");
    auto *finalView = batch->add_events()->mutable_zone_view();
    auto *finalOwnerView = finalView->add_per_player();
    finalOwnerView->set_player_id(p1->getPlayerId());
    auto *remainingEquipment = finalOwnerView->add_battlefield_objects();
    remainingEquipment->set_object_id(908u);
    remainingEquipment->set_card_id("illvoi_light_jammer");
    remainingEquipment->set_owner_player_id(p1->getPlayerId());
    auto *libraryCard = finalOwnerView->add_library_cards();
    libraryCard->set_object_id(907u);
    libraryCard->set_card_id("grizzly_bears");
    *finalView->add_per_player() = buildPerPlayerView(p2, {}, {});

    const auto opponentBatch = redactFor(*batch, p2);
    const auto opponentZoneView = std::find_if(opponentBatch.events().begin(), opponentBatch.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
    ASSERT_NE(opponentZoneView, opponentBatch.events().end());
    EXPECT_EQ(opponentZoneView->zone_view().per_player(0).library_cards_size(), 0);

    callBatchApply(moved);
    ASSERT_EQ(findCardByEngineOid(p1, 907u), creature);
    EXPECT_EQ(creature->getZone()->getName(), QString(ZoneNames::DECK));
    EXPECT_EQ(creature->getZone()->getPlayer(), p1);
    EXPECT_EQ(equipment->getParentCard(), nullptr);
}

TEST_F(RuledBatchTest, PlayerAttachmentStaysInNormalRowAndTransitionsWithoutLosingAnnotations)
{
    seedCardCatalog({"Curse of Disturbance"});
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *curse = addCardToTable(p1, "Curse of Disturbance");
    curse->setAnnotation(QStringLiteral("User note"));

    ruled::v1::IpcResponse objectAttached;
    objectAttached.set_ok(true);
    auto *objectZoneView = objectAttached.mutable_batch()->add_events()->mutable_zone_view();
    auto objectView = buildPerPlayerView(p1, {920u, 921u}, {false, false});
    objectView.mutable_battlefield_objects(1)->mutable_attachment_recipient()->set_object_id(920u);
    *objectZoneView->add_per_player() = objectView;
    *objectZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(objectAttached);
    ASSERT_EQ(curse->getParentCard(), bear);
    EXPECT_EQ(curse->getX(), -1);

    ruled::v1::IpcResponse playerAttached;
    playerAttached.set_ok(true);
    auto *playerZoneView = playerAttached.mutable_batch()->add_events()->mutable_zone_view();
    auto playerView = buildPerPlayerView(p1, {920u, 921u}, {false, false});
    auto *curseObject = playerView.mutable_battlefield_objects(1);
    curseObject->mutable_attachment_recipient()->set_player_id(p2->getPlayerId());
    curseObject->set_counters_annotation("1 lore counter(s)");
    curseObject->set_copy_annotation("Copy: Curse of Disturbance");
    curseObject->add_rules_annotation_labels("Hexproof");
    *playerZoneView->add_per_player() = playerView;
    *playerZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(playerAttached);

    EXPECT_EQ(curse->getParentCard(), nullptr);
    EXPECT_GE(curse->getX(), 0);
    EXPECT_EQ(curse->getY(), 1);
    EXPECT_EQ(curse->getZone()->getPlayer(), p1);
    EXPECT_EQ(curse->getAnnotation(),
              QStringLiteral("User note\n1 lore counter(s)\nCopy: Curse of Disturbance\nEnchanting: bob\n"
                             "Effects: Hexproof"));

    ruled::v1::IpcResponse backToObject;
    backToObject.set_ok(true);
    auto *backZoneView = backToObject.mutable_batch()->add_events()->mutable_zone_view();
    auto backView = buildPerPlayerView(p1, {920u, 921u}, {false, false});
    backView.mutable_battlefield_objects(1)->mutable_attachment_recipient()->set_object_id(920u);
    *backZoneView->add_per_player() = backView;
    *backZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(backToObject);

    EXPECT_EQ(curse->getParentCard(), bear);
    EXPECT_FALSE(curse->getAnnotation().contains(QStringLiteral("Enchanting: ")));

    ruled::v1::IpcResponse detached;
    detached.set_ok(true);
    auto *detachedZoneView = detached.mutable_batch()->add_events()->mutable_zone_view();
    *detachedZoneView->add_per_player() = buildPerPlayerView(p1, {920u, 921u}, {false, false});
    *detachedZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(detached);
    EXPECT_EQ(curse->getParentCard(), nullptr);
    EXPECT_GE(curse->getX(), 0);
    EXPECT_EQ(curse->getY(), 1);
}

TEST_F(RuledBatchTest, GenericCounterAnnotationsReplacePriorEngineLinesAndPreserveUserNotes)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    bear->setAnnotation(QStringLiteral("User note"));

    ruled::v1::IpcResponse first;
    first.set_ok(true);
    auto *firstZoneView = first.mutable_batch()->add_events()->mutable_zone_view();
    auto firstView = buildPerPlayerView(p1, {924u}, {false});
    firstView.mutable_battlefield_objects(0)->set_counters_annotation("2 flying counter(s)\n1 stun counter(s)");
    *firstZoneView->add_per_player() = firstView;
    *firstZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(first);

    EXPECT_EQ(bear->getAnnotation(), QStringLiteral("User note\n2 flying counter(s)\n1 stun counter(s)"));

    ruled::v1::IpcResponse second;
    second.set_ok(true);
    auto *secondZoneView = second.mutable_batch()->add_events()->mutable_zone_view();
    auto secondView = buildPerPlayerView(p1, {924u}, {false});
    secondView.mutable_battlefield_objects(0)->set_counters_annotation("1 stun counter(s)");
    *secondZoneView->add_per_player() = secondView;
    *secondZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(second);

    EXPECT_EQ(bear->getAnnotation(), QStringLiteral("User note\n1 stun counter(s)"));

    ruled::v1::IpcResponse cleared;
    cleared.set_ok(true);
    auto *clearedZoneView = cleared.mutable_batch()->add_events()->mutable_zone_view();
    *clearedZoneView->add_per_player() = buildPerPlayerView(p1, {924u}, {false});
    *clearedZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(cleared);

    EXPECT_EQ(bear->getAnnotation(), QStringLiteral("User note"));
}

TEST_F(RuledBatchTest, PlayerAttachmentUsesIdFallbackAndIsPublicToBothSeats)
{
    seedCardCatalog({"Curse of Opulence"});
    Server_Card *curse = addCardToTable(p1, "Curse of Opulence");

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {922u}, {false});
    view.mutable_battlefield_objects(0)->mutable_attachment_recipient()->set_player_id(99);
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(response);
    EXPECT_EQ(curse->getAnnotation(), QStringLiteral("Enchanting: P99"));

    for (auto *participant : {p1, p2}) {
        const auto redacted = redactFor(response.batch(), participant);
        ASSERT_EQ(redacted.events_size(), 1);
        const auto &publicObject = redacted.events(0).zone_view().per_player(0).battlefield_objects(0);
        ASSERT_TRUE(publicObject.has_attachment_recipient());
        EXPECT_EQ(publicObject.attachment_recipient().player_id(), 99);
    }
}

TEST_F(RuledBatchTest, PlayerAttachmentAnnotationIsStrippedBeforeEveryBattlefieldExit)
{
    seedCardCatalog({"Curse of Opulence", "Curse of Disturbance"});
    Server_Card *toGraveyard = addCardToTable(p1, "Curse of Opulence");
    Server_Card *toHand = addCardToTable(p1, "Curse of Disturbance");
    Server_Card *toExile = addCardToTable(p1, "Curse of Opulence");

    ruled::v1::IpcResponse attached;
    attached.set_ok(true);
    auto *zoneView = attached.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {923u, 924u, 925u}, {false, false, false});
    for (auto &object : *view.mutable_battlefield_objects()) {
        object.mutable_attachment_recipient()->set_player_id(p2->getPlayerId());
    }
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(attached);
    ASSERT_TRUE(toGraveyard->getAnnotation().contains(QStringLiteral("Enchanting: bob")));
    ASSERT_TRUE(toHand->getAnnotation().contains(QStringLiteral("Enchanting: bob")));
    ASSERT_TRUE(toExile->getAnnotation().contains(QStringLiteral("Enchanting: bob")));

    ruled::v1::IpcResponse moved;
    moved.set_ok(true);
    const auto addMove = [&moved, this](quint32 oid, ruled::v1::PermanentMoved::Destination destination) {
        auto *event = moved.mutable_batch()->add_events()->mutable_permanent_moved();
        event->set_object_id(oid);
        event->set_owner_player_id(p1->getPlayerId());
        event->set_controller_player_id(p1->getPlayerId());
        event->set_destination(destination);
    };
    addMove(923u, ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);
    addMove(924u, ruled::v1::PermanentMoved::DESTINATION_HAND);
    addMove(925u, ruled::v1::PermanentMoved::DESTINATION_EXILE);
    callBatchApply(moved);

    EXPECT_EQ(toGraveyard->getZone()->getName(), QString(ZoneNames::GRAVE));
    EXPECT_EQ(toHand->getZone()->getName(), QString(ZoneNames::HAND));
    EXPECT_EQ(toExile->getZone()->getName(), QString(ZoneNames::EXILE));
    for (Server_Card *card : {toGraveyard, toHand, toExile}) {
        EXPECT_FALSE(card->getAnnotation().contains(QStringLiteral("Enchanting: ")));
    }
}

// Rules labels are attached to the physical card bound to the engine OID, coexist with other
// annotation text, and are removed on the next authoritative sync or zone transition.
TEST_F(RuledBatchTest, RulesEffectsAnnotateOnlyTheBoundBattlefieldCardAndClearCleanly)
{
    Server_Card *first = addCardToTable(p1, "Grizzly Bears");
    Server_Card *second = addCardToTable(p1, "Timber Wolves");
    first->setAnnotation(QStringLiteral("Keep me"));
    second->setAnnotation(QStringLiteral("Keep me\nGranted: Flying"));

    {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *evZv = resp.mutable_batch()->add_events()->mutable_zone_view();
        auto view = buildPerPlayerView(p1, {910u, 911u}, {false, false});
        auto *object = view.mutable_battlefield_objects(1);
        object->add_rules_annotation_labels("Loses all abilities");
        object->add_rules_annotation_labels("Solved");
        object->add_rules_annotation_labels("Deathtouch");
        object->add_rules_annotation_labels("Can't be blocked");
        *evZv->add_per_player() = view;
        *evZv->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(resp);
    }

    Server_Card *unaffected = findCardByEngineOid(p1, 910u);
    Server_Card *enhanced = findCardByEngineOid(p1, 911u);
    ASSERT_NE(unaffected, nullptr);
    ASSERT_NE(enhanced, nullptr);
    ASSERT_NE(unaffected, enhanced);
    EXPECT_FALSE(unaffected->getAnnotation().contains(QStringLiteral("Effects:")));
    EXPECT_EQ(enhanced->getAnnotation(),
              QStringLiteral("Keep me\nEffects: Loses all abilities, Solved, Deathtouch, Can't be blocked"));
    EXPECT_FALSE(enhanced->getAnnotation().contains(QStringLiteral("Granted:")));

    {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *evZv = resp.mutable_batch()->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {910u, 911u}, {false, false});
        *evZv->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(resp);
    }
    EXPECT_EQ(enhanced->getAnnotation(), QStringLiteral("Keep me"));

    // Re-add the line, then prove a battlefield -> graveyard move cannot carry it into the new
    // object generation. The normal ruled move resets transient card attributes.
    enhanced->setAnnotation(QStringLiteral("Effects: Deathtouch"));
    {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *moved = resp.mutable_batch()->add_events()->mutable_permanent_moved();
        moved->set_object_id(911u);
        moved->set_owner_player_id(p1->getPlayerId());
        moved->set_controller_player_id(p1->getPlayerId());
        moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);
        callBatchApply(resp);
    }
    ASSERT_NE(enhanced->getZone(), nullptr);
    EXPECT_EQ(enhanced->getZone()->getName(), QString(ZoneNames::GRAVE));
    EXPECT_TRUE(enhanced->getAnnotation().isEmpty());
}

TEST_F(RuledBatchTest, RoomDoorsReplaceAnnotationWithoutChangingPhysicalIdentity)
{
    seedCardCatalog({"Ticket Booth // Tunnel of Hate"});
    Server_Card *room = addCardToTable(p1, "Ticket Booth // Tunnel of Hate");
    const int physicalId = room->getId();
    room->setAnnotation(QStringLiteral("Keep me"));

    const auto applyDoors = [this](bool ticketUnlocked, bool tunnelUnlocked) {
        ruled::v1::IpcResponse response;
        response.set_ok(true);
        auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
        auto view = buildPerPlayerView(p1, {990u}, {false});
        auto *object = view.mutable_battlefield_objects(0);
        auto *ticket = object->add_room_doors();
        ticket->set_face_index(0u);
        ticket->set_name("Ticket Booth");
        ticket->set_unlocked(ticketUnlocked);
        auto *tunnel = object->add_room_doors();
        tunnel->set_face_index(1u);
        tunnel->set_name("Tunnel of Hate");
        tunnel->set_unlocked(tunnelUnlocked);
        *zoneView->add_per_player() = view;
        *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(response);
    };

    applyDoors(true, false);
    ASSERT_EQ(findCardByEngineOid(p1, 990u), room);
    EXPECT_EQ(room->getId(), physicalId);
    EXPECT_EQ(room->getAnnotation(),
              QStringLiteral("Keep me\nDoors: Ticket Booth (unlocked), Tunnel of Hate (locked)"));

    applyDoors(true, true);
    ASSERT_EQ(findCardByEngineOid(p1, 990u), room);
    EXPECT_EQ(room->getId(), physicalId);
    EXPECT_EQ(room->getAnnotation(),
              QStringLiteral("Keep me\nDoors: Ticket Booth (unlocked), Tunnel of Hate (unlocked)"));
}

// ruledAllowsCrossPlayerMove decides which engine-driven moves may cross seats. It lives in
// ruled_utils, but is exercised here because it needs a real Server_Game and zone pair.
TEST_F(RuledBatchTest, CrossPlayerMovePredicateAllowsOnlyEngineDrivenRuledMoves)
{
    Server_CardZone *p1Table = p1->getZones().value(ZoneNames::TABLE);
    Server_CardZone *p1Hand = p1->getZones().value(ZoneNames::HAND);
    Server_CardZone *p2Grave = p2->getZones().value(ZoneNames::GRAVE);
    Server_CardZone *p2Stack = p2->getZones().value(ZoneNames::STACK);
    Server_CardZone *p2Table = p2->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(p1Table, nullptr);
    ASSERT_NE(p1Hand, nullptr);
    ASSERT_NE(p2Grave, nullptr);
    ASSERT_NE(p2Stack, nullptr);
    ASSERT_NE(p2Table, nullptr);

    // Leaving a foreign-controlled battlefield for the owner's zones — reanimation's return trip.
    EXPECT_TRUE(ruledAllowsCrossPlayerMove(game, p1Table, p2Grave));
    // Casting onto the shared stack.
    EXPECT_TRUE(ruledAllowsCrossPlayerMove(game, p1Hand, p2Stack));
    // Resolving off the shared stack into the caster's graveyard.
    EXPECT_TRUE(ruledAllowsCrossPlayerMove(game, p2Stack, p1->getZones().value(ZoneNames::GRAVE)));
    // Not a cross-player move at all.
    EXPECT_FALSE(ruledAllowsCrossPlayerMove(game, p1Table, p1Hand));
    // A client-style hand-to-hand grab stays refused.
    EXPECT_FALSE(ruledAllowsCrossPlayerMove(game, p1Hand, p2->getZones().value(ZoneNames::HAND)));
    // A null game is never exempt.
    EXPECT_FALSE(ruledAllowsCrossPlayerMove(nullptr, p1Table, p2Grave));

    // Nothing is exempt outside a ruled game either — freeform's trust model is upstream's
    // business, and widening this predicate must never loosen it.
    auto *freeformGame = new Server_Game(GameConfig{.creatorInfo = userA, .gameId = 1, .maxPlayers = 2,
                                                  .spectatorsAllowed = false, .spectatorsCanTalk = false,
                                                  .spectatorsSeeEverything = false, .shareDecklistsOnLoad = false,
                                                  .ruledGame = false}, room);
    auto *f1 = new Server_Player(freeformGame, 1, userA, false, nullptr);
    auto *f2 = new Server_Player(freeformGame, 2, userB, false, nullptr);
    setupPlayerZonesAndCounters(f1);
    setupPlayerZonesAndCounters(f2);
    EXPECT_FALSE(ruledAllowsCrossPlayerMove(freeformGame, f1->getZones().value(ZoneNames::TABLE),
                                            f2->getZones().value(ZoneNames::GRAVE)));
    EXPECT_FALSE(ruledAllowsCrossPlayerMove(freeformGame, f1->getZones().value(ZoneNames::HAND),
                                            f2->getZones().value(ZoneNames::STACK)));
    delete f1;
    delete f2;
    delete freeformGame;
}

TEST_F(RuledBatchTest, ApplyRuledBatchPutsMostRecentGraveyardCardAtTheFrontOfThePile)
{
    // A pile zone renders only its front card (PileZone::paint draws index 0), and the freeform
    // client sends x=0 for graveyard moves for exactly that reason. Appending instead would leave
    // whichever card entered the graveyard first showing forever, no matter how much is milled.
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *wolf = addCardToTable(p1, "Timber Wolves");

    {
        ruled::v1::IpcResponse seedResp;
        seedResp.set_ok(true);
        auto *batch = seedResp.mutable_batch();
        auto *evZv = batch->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {701u, 702u}, {false, false});
        *evZv->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seedResp);
    }

    Server_CardZone *p1Grave = p1->getZones().value(ZoneNames::GRAVE);
    ASSERT_NE(p1Grave, nullptr);

    auto sendToGraveyard = [this](quint32 engineOid) {
        ruled::v1::IpcResponse resp;
        resp.set_ok(true);
        auto *moved = resp.mutable_batch()->add_events()->mutable_permanent_moved();
        moved->set_object_id(engineOid);
        moved->set_owner_player_id(1);
        moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);
        callBatchApply(resp);
    };

    sendToGraveyard(701u); // bear dies first
    ASSERT_EQ(p1Grave->getCards().size(), 1);
    EXPECT_EQ(p1Grave->getCards().at(0), bear);

    sendToGraveyard(702u); // wolf dies second and must become the visible card
    ASSERT_EQ(p1Grave->getCards().size(), 2);
    EXPECT_EQ(p1Grave->getCards().at(0), wolf) << "most recent card belongs at the front of the pile";
    EXPECT_EQ(p1Grave->getCards().at(1), bear);
}

TEST_F(RuledBatchTest, ApplyRuledBatchCreatesTokenOnControllerTable)
{
    // A TokenCreated event has no physical card behind it (CR 111): the relay must mint one on
    // the controller's table and bind it to the engine ObjectId so later syncs can find it.
    Server_CardZone *p1Table = p1->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(p1Table, nullptr);
    EXPECT_EQ(p1Table->getCards().size(), 0);

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *batch = resp.mutable_batch();
    auto *tc = batch->add_events()->mutable_token_created();
    tc->set_object_id(501u);
    tc->set_controller_player_id(1);
    tc->set_card_id("soldier");
    auto *id = tc->mutable_identity();
    id->set_name("Soldier");
    id->set_pt("1/1");
    id->set_color("w");
    id->set_is_creature(true);
    id->add_ability_texts(
        "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)");

    callBatchApply(resp);

    ASSERT_EQ(p1Table->getCards().size(), 1);
    Server_Card *token = p1Table->getCards().first();
    EXPECT_EQ(token->getName(), QStringLiteral("Soldier"));
    EXPECT_EQ(token->getPT(), QStringLiteral("1/1"));
    EXPECT_EQ(token->getColor(), QStringLiteral("w"));
    EXPECT_EQ(token->getTokenAbilityTexts(),
              QStringList({QStringLiteral(
                  "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)")}));
    EXPECT_TRUE(token->getDestroyOnZoneChange());

    ServerInfo_Card info;
    token->getInfo(&info);
    ASSERT_EQ(info.ability_texts_size(), 1);
    EXPECT_EQ(info.ability_texts(0),
              "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)");
    EXPECT_EQ(info.token_base_pt(), "1/1");
    // The engine ObjectId is bound to the minted card for subsequent zone-view / combat sync.
    EXPECT_EQ(findCardByEngineOid(p1, 501u), token);
    // The opponent received no token (controller-only effect).
    EXPECT_EQ(p2->getZones().value(ZoneNames::TABLE)->getCards().size(), 0);
}

TEST_F(RuledBatchTest, Issue237TokenFaceSnapshotRefreshesIdentityInPlaceAndOnReconnect)
{
    ruled::v1::IpcResponse created;
    created.set_ok(true);
    auto *tokenEvent = created.mutable_batch()->add_events()->mutable_token_created();
    tokenEvent->set_object_id(501u);
    tokenEvent->set_controller_player_id(1);
    tokenEvent->set_card_id("reckless_waif_merciless_predator");
    auto *identity = tokenEvent->mutable_identity();
    identity->set_name("Reckless Waif");
    identity->set_pt("1/1");
    identity->set_color("r");
    identity->set_is_creature(true);
    identity->add_ability_texts("Reckless Waif — triggered ability (triggered_01)");
    callBatchApply(created);
    Server_Card *token = findCardByEngineOid(p1, 501u);
    ASSERT_NE(token, nullptr);
    const int serverId = token->getId();

    ruled::v1::IpcResponse changed;
    changed.set_ok(true);
    auto view = buildPerPlayerView(p1, {501u}, {false});
    auto *object = view.mutable_battlefield_objects(0);
    object->set_card_id("reckless_waif_merciless_predator");
    object->set_face_up_index(1);
    object->set_effective_display_name("Merciless Predator");
    object->set_is_creature(true);
    object->set_power(5); // two counters must not become the token's printed identity
    object->set_toughness(4);
    ruled::v1::TokenIdentity back;
    back.set_name("Merciless Predator");
    back.set_pt("3/2");
    back.set_color("r");
    back.set_mana_cost("{3}{R}{R}");
    back.set_mana_value(5);
    back.set_is_creature(true);
    back.add_ability_texts("Merciless Predator — triggered ability (triggered_01)");
    *object->mutable_token_identity() = back;
    auto *zone = changed.mutable_batch()->add_events()->mutable_zone_view();
    *zone->add_per_player() = view;
    *zone->add_per_player() = buildPerPlayerView(p2, {}, {});
    EXPECT_TRUE(callBatchApply(changed).battlefieldDisplayChanged);
    EXPECT_EQ(findCardByEngineOid(p1, 501u), token);
    EXPECT_EQ(token->getId(), serverId);
    EXPECT_EQ(token->getName(), QStringLiteral("Merciless Predator"));
    EXPECT_EQ(token->getPT(), QStringLiteral("5/4"));
    EXPECT_EQ(token->getTokenBasePt(), QStringLiteral("3/2"));
    EXPECT_TRUE(token->getDestroyOnZoneChange());

    ServerInfo_Card reconnect;
    token->getInfo(&reconnect);
    EXPECT_EQ(reconnect.name(), "Merciless Predator");
    EXPECT_EQ(reconnect.token_base_pt(), "3/2");
    EXPECT_EQ(reconnect.token_base_mana_cost(), "{3}{R}{R}");
    EXPECT_EQ(reconnect.token_base_mana_value(), 5u);
    ASSERT_EQ(reconnect.ability_texts_size(), 1);
    EXPECT_EQ(reconnect.ability_texts(0), back.ability_texts(0));
    EXPECT_FALSE(callBatchApply(changed).battlefieldDisplayChanged)
        << "an identical snapshot must not request another full-state refresh";
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 1);

    // Same-name copy changes still replace metadata, including clearing old ability lists.
    auto *updated = zone->mutable_per_player(0)->mutable_battlefield_objects(0)->mutable_token_identity();
    updated->clear_ability_texts();
    updated->set_color("u");
    updated->set_pt("2/2");
    updated->set_mana_cost("{2}{U}");
    updated->set_mana_value(3);
    EXPECT_TRUE(callBatchApply(changed).battlefieldDisplayChanged);
    reconnect.Clear();
    token->getInfo(&reconnect);
    EXPECT_EQ(reconnect.name(), "Merciless Predator");
    EXPECT_EQ(reconnect.color(), "u");
    EXPECT_EQ(reconnect.token_base_pt(), "2/2");
    EXPECT_EQ(reconnect.token_base_mana_cost(), "{2}{U}");
    EXPECT_EQ(reconnect.token_base_mana_value(), 3u);
    EXPECT_EQ(reconnect.ability_texts_size(), 0);
    EXPECT_EQ(token->getId(), serverId);
}

TEST_F(RuledBatchTest, MobilizeTokenEntersTappedAndJoinsExistingAttackers)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    {
        ruled::v1::IpcResponse seed;
        seed.set_ok(true);
        auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
        *zoneView->add_per_player() = buildPerPlayerView(p1, {401u}, {false});
        *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seed);
    }

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto *declared = batch->add_events()->mutable_attackers_declared();
    declared->set_attacking_player_id(1);
    declared->add_assignments()->set_attacker_object_id(401u);

    auto *created = batch->add_events()->mutable_token_created();
    created->set_object_id(501u);
    created->set_controller_player_id(1);
    created->set_card_id("warrior_r_1_1");
    created->set_enters_tapped(true);
    created->mutable_identity()->set_name("Warrior");
    created->mutable_identity()->set_pt("1/1");
    created->mutable_identity()->set_color("r");
    created->mutable_identity()->set_is_creature(true);

    auto *added = batch->add_events()->mutable_attackers_added();
    added->add_assignments()->set_attacker_object_id(501u);
    callBatchApply(response);

    Server_Card *token = findCardByEngineOid(p1, 501u);
    ASSERT_NE(token, nullptr);
    EXPECT_TRUE(token->getTapped());
    EXPECT_TRUE(token->getAttacking());
    EXPECT_TRUE(bear->getAttacking()) << "Mobilize must append instead of clearing declared attackers";
}

TEST_F(RuledBatchTest, OrdinaryTokenEntersTappedWithoutJoiningCombat)
{
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *created = response.mutable_batch()->add_events()->mutable_token_created();
    created->set_object_id(502u);
    created->set_controller_player_id(1);
    created->set_card_id("robot_c_2_2");
    created->set_enters_tapped(true);
    created->mutable_identity()->set_name("Robot");
    created->mutable_identity()->set_pt("2/2");
    created->mutable_identity()->set_is_creature(true);

    callBatchApply(response);

    Server_Card *token = findCardByEngineOid(p1, 502u);
    ASSERT_NE(token, nullptr);
    EXPECT_EQ(token->getName(), QStringLiteral("Robot"));
    EXPECT_EQ(token->getPT(), QStringLiteral("2/2"));
    EXPECT_TRUE(token->getDestroyOnZoneChange());
    EXPECT_TRUE(token->getTapped());
    EXPECT_FALSE(token->getAttacking()) << "ordinary tapped entry must not imply attacking";
}

TEST_F(RuledBatchTest, BattleIsDisplayedOnProtectorsTableWithControllerAnnotation)
{
    seedMultifaceCatalog(QStringLiteral("invasion_of_ulgrotha_grandmother_ravi_sengir"),
                         QStringLiteral("Invasion of Ulgrotha // Grandmother Ravi Sengir"),
                         {QStringLiteral("Invasion of Ulgrotha"), QStringLiteral("Grandmother Ravi Sengir")},
                         {QStringLiteral("Invasion of Ulgrotha"), QStringLiteral("Grandmother Ravi Sengir")});
    Server_Card *battle = addCardToTable(p1, "Invasion of Ulgrotha");
    ruled::v1::RuledPerPlayerView initialView;
    initialView.set_player_id(p1->getPlayerId());
    initialView.set_private_zones_unchanged(true);
    auto *initialObject = initialView.add_battlefield_objects();
    initialObject->set_object_id(701u);
    initialObject->set_card_id("invasion_of_ulgrotha_grandmother_ravi_sengir");
    initialObject->set_owner_player_id(p1->getPlayerId());
    applyZoneView(p1, initialView, nullptr);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zone = response.mutable_batch()->add_events()->mutable_zone_view();
    auto *controllerView = zone->add_per_player();
    controllerView->set_player_id(p1->getPlayerId());
    controllerView->set_private_zones_unchanged(true);
    auto *object = controllerView->add_battlefield_objects();
    object->set_object_id(701u);
    object->set_card_id("invasion_of_ulgrotha_grandmother_ravi_sengir");
    object->set_owner_player_id(p1->getPlayerId());
    object->set_is_battle(true);
    object->set_defense(5);
    object->set_battle_protector_player_id(p2->getPlayerId());
    object->set_controller_player_id(p1->getPlayerId());
    auto *protectorView = zone->add_per_player();
    protectorView->set_player_id(p2->getPlayerId());
    protectorView->set_private_zones_unchanged(true);

    callBatchApply(response);

    EXPECT_TRUE(p1->getZones().value(ZoneNames::TABLE)->getCards().isEmpty());
    ASSERT_EQ(p2->getZones().value(ZoneNames::TABLE)->getCards().size(), 1);
    EXPECT_EQ(p2->getZones().value(ZoneNames::TABLE)->getCards().first(), battle);
    EXPECT_EQ(findCardByEngineOid(p2, 701u), battle);
    EXPECT_TRUE(battle->getAnnotation().contains(QStringLiteral("Battle controller: alice")));
}

TEST_F(RuledBatchTest, ApplyRuledBatchIndexesAMidGameCardCatalog)
{
    // The catalog used to be indexed only from the startup batch, which meant a card that was in
    // no decklist could never be resolved by name — and the zone reconcile, which translates every
    // physical card's name through this index, would silently abandon its sync. Dev conjuring
    // re-emits the catalog mid-game, so the synchronizer has to pick it up too.
    EXPECT_TRUE(game->ruled()->ruledCardIdForName(QStringLiteral("Serra Angel")).isEmpty());

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *entry = resp.mutable_batch()->add_events()->mutable_card_catalog()->add_entries();
    entry->set_card_id("serra_angel");
    entry->set_name("Serra Angel");

    callBatchApply(resp);

    EXPECT_EQ(game->ruled()->ruledCardIdForName(QStringLiteral("Serra Angel")), QStringLiteral("serra_angel"));
    EXPECT_EQ(game->ruled()->ruledCardNameForId(QStringLiteral("serra_angel")), QStringLiteral("Serra Angel"));
}

TEST_F(RuledBatchTest, ApplyRuledBatchLeavesTheCatalogAloneWhenTheBatchHasNone)
{
    // The common case: almost every batch carries no CardCatalog. Indexing must not treat that as
    // "the catalog is now empty", or the first ordinary command after startup would wipe the index
    // and break every name lookup for the rest of the game.
    seedCardCatalog({QStringLiteral("Lightning Bolt")});
    ASSERT_EQ(game->ruled()->ruledCardIdForName(QStringLiteral("Lightning Bolt")), QStringLiteral("lightning_bolt"));

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    resp.mutable_batch()->add_events()->mutable_life_changed()->set_player_id(1);

    callBatchApply(resp);

    EXPECT_EQ(game->ruled()->ruledCardIdForName(QStringLiteral("Lightning Bolt")), QStringLiteral("lightning_bolt"));
}

TEST_F(RuledBatchTest, ApplyRuledBatchMintsConjuredCardOnTableAsARealCardNotAToken)
{
    // A dev-conjured card has no deck card behind it, so the relay must mint one -- but unlike a
    // token it is a real card: the CR 111.7 "ceases to exist" treatment must NOT be applied, or it
    // would vanish client-side the moment the engine moved it off the battlefield.
    Server_CardZone *p1Table = p1->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(p1Table, nullptr);
    EXPECT_EQ(p1Table->getCards().size(), 0);

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *dc = resp.mutable_batch()->add_events()->mutable_dev_card_conjured();
    dc->set_object_id(701u);
    dc->set_owner_player_id(1);
    dc->set_card_name("Serra Angel");
    dc->set_zone(ruled::v1::DEV_ZONE_BATTLEFIELD);
    dc->set_is_creature(true);

    callBatchApply(resp);

    ASSERT_EQ(p1Table->getCards().size(), 1);
    Server_Card *conjured = p1Table->getCards().first();
    EXPECT_EQ(conjured->getName(), QStringLiteral("Serra Angel"));
    EXPECT_FALSE(conjured->getDestroyOnZoneChange()) << "a conjured card is not a token";
    EXPECT_NE(conjured->getAnnotation(), QStringLiteral("Token"));
    // Bound to the engine ObjectId, or the zone-view sync in this same batch finds no physical
    // card for the engine's new slot and abandons the whole reconcile.
    EXPECT_EQ(findCardByEngineOid(p1, 701u), conjured);
    EXPECT_EQ(p2->getZones().value(ZoneNames::TABLE)->getCards().size(), 0);
}

TEST_F(RuledBatchTest, ApplyRuledBatchMintsConjuredLandInBottomRow)
{
    seedCardCatalog({"Forest"});
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *conjured = response.mutable_batch()->add_events()->mutable_dev_card_conjured();
    conjured->set_object_id(703u);
    conjured->set_owner_player_id(p1->getPlayerId());
    conjured->set_card_name("Forest");
    conjured->set_zone(ruled::v1::DEV_ZONE_BATTLEFIELD);
    conjured->set_is_creature(false);

    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto *p1View = zoneView->add_per_player();
    p1View->set_player_id(p1->getPlayerId());
    p1View->set_private_zones_unchanged(true);
    auto *forest = p1View->add_battlefield_objects();
    forest->set_object_id(703u);
    forest->set_card_id("forest");
    forest->set_owner_player_id(p1->getPlayerId());
    forest->set_is_land(true);
    auto *p2View = zoneView->add_per_player();
    p2View->set_player_id(p2->getPlayerId());
    p2View->set_private_zones_unchanged(true);

    callBatchApply(response);

    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    ASSERT_EQ(table->getCards().size(), 1);
    Server_Card *card = table->getCards().first();
    EXPECT_EQ(card->getName(), QStringLiteral("Forest"));
    EXPECT_EQ(card->getY(), 2);
    EXPECT_EQ(findCardByEngineOid(p1, 703u), card);
}

TEST_F(RuledBatchTest, ApplyRuledBatchMintsConjuredCardIntoHandAndFlagsAResync)
{
    // Conjuring into a hand deliberately broadcasts no creation event -- Event_CreateToken's plain
    // path goes to every player, which would reveal the card to the opponent. Instead the hand is
    // flagged as changed so the caller issues the ordinary full-state resync, which redacts
    // private zones per recipient.
    Server_CardZone *p1Hand = p1->getZones().value(ZoneNames::HAND);
    ASSERT_NE(p1Hand, nullptr);
    const int handBefore = p1Hand->getCards().size();

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *dc = resp.mutable_batch()->add_events()->mutable_dev_card_conjured();
    dc->set_object_id(702u);
    dc->set_owner_player_id(1);
    dc->set_card_name("Lightning Bolt");
    dc->set_zone(ruled::v1::DEV_ZONE_HAND);

    BatchOutcome r = callBatchApply(resp);

    ASSERT_EQ(p1Hand->getCards().size(), handBefore + 1);
    EXPECT_EQ(p1Hand->getCards().last()->getName(), QStringLiteral("Lightning Bolt"));
    EXPECT_EQ(bindingFor(p1).findHandCardByEngineIndex(p1, handBefore), p1Hand->getCards().last());
    EXPECT_TRUE(r.handOrLibraryChanged) << "a hand conjure must trigger the redacted full resync";
}

TEST_F(RuledBatchTest, ApplyRuledBatchUpdatesLifeCounter)
{
    Server_Counter *p2Life = p2->getCounters().value(0, nullptr);
    ASSERT_NE(p2Life, nullptr);
    EXPECT_EQ(p2Life->getName(), QStringLiteral("life"));
    EXPECT_EQ(p2Life->getCount(), 20);

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *batch = resp.mutable_batch();
    auto *lc = batch->add_events()->mutable_life_changed();
    lc->set_player_id(2);
    lc->set_new_total(16);
    lc->set_delta(-4);

    callBatchApply(resp);

    EXPECT_EQ(p2Life->getCount(), 16);

    Server_Counter *p1Life = p1->getCounters().value(0, nullptr);
    ASSERT_NE(p1Life, nullptr);
    EXPECT_EQ(p1Life->getCount(), 20);
}

TEST_F(RuledBatchTest, ApplyRuledBatchProjectsEnginePlayerCountersToVisibleCounters)
{
    ruled::v1::RuledPerPlayerView view;
    view.set_player_id(p2->getPlayerId());
    auto *poison = view.add_player_counters();
    poison->set_name("poison");
    poison->set_count(4);

    callPlayerCounterProjection(view);

    Server_Counter *poisonCounter = nullptr;
    for (Server_Counter *counter : p2->getCounters()) {
        if (counter && counter->getName() == QStringLiteral("poison")) {
            poisonCounter = counter;
            break;
        }
    }
    ASSERT_NE(poisonCounter, nullptr) << "the authoritative player counter must be displayed";
    EXPECT_EQ(poisonCounter->getCount(), 4);
}

TEST_F(RuledBatchTest, ApplyRuledBatchProjectsPublicSpeedToOneVisibleCounter)
{
    const auto speedCounters = [this] {
        QList<Server_Counter *> found;
        for (Server_Counter *counter : p2->getCounters()) {
            if (counter && counter->getName() == QStringLiteral("speed")) {
                found.append(counter);
            }
        }
        return found;
    };
    ruled::v1::RuledPerPlayerView view;
    view.set_player_id(p2->getPlayerId());
    callPlayerCounterProjection(view);
    EXPECT_TRUE(speedCounters().isEmpty()) << "a player without speed shows no speed counter";

    view.set_speed(1);
    callPlayerCounterProjection(view);
    ASSERT_EQ(speedCounters().size(), 1);
    EXPECT_EQ(speedCounters().first()->getCount(), 1);

    view.set_speed(4);
    callPlayerCounterProjection(view);
    ASSERT_EQ(speedCounters().size(), 1) << "later snapshots update the same counter";
    EXPECT_EQ(speedCounters().first()->getCount(), 4);

    ruled::v1::RuledEventBatch batch;
    *batch.add_events()->mutable_zone_view()->add_per_player() = view;
    const auto opponentCopy = redactFor(batch, p1);
    ASSERT_TRUE(opponentCopy.events(0).zone_view().per_player(0).has_speed()) << "speed is public";
    EXPECT_EQ(opponentCopy.events(0).zone_view().per_player(0).speed(), 4u);
}

TEST_F(RuledBatchTest, ApplyRuledBatchUsesUpperGeneralCounterForColorlessMana)
{
    auto *colorless = new Server_Counter(6, "x", makeColor(255, 255, 255), 20, 0);
    auto *storm = new Server_Counter(7, "storm", makeColor(255, 150, 30), 20, 0);
    p2->addCounter(colorless);
    p2->addCounter(storm);

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *pool = resp.mutable_batch()->add_events()->mutable_mana_pool_updated();
    pool->set_player_id(2);
    pool->set_c(3);

    callBatchApply(resp);

    EXPECT_EQ(colorless->getCount(), 3);
    EXPECT_EQ(storm->getCount(), 0);
}

TEST_F(RuledBatchTest, ApplyRuledBatchDoesNotMergeRestrictedManaIntoGeneralCounters)
{
    auto *red = new Server_Counter(4, "r", makeColor(255, 0, 0), 20, 0);
    auto *colorless = new Server_Counter(6, "x", makeColor(255, 255, 255), 20, 0);
    p2->addCounter(red);
    p2->addCounter(colorless);

    ruled::v1::IpcResponse resp;
    resp.set_ok(true);
    auto *pool = resp.mutable_batch()->add_events()->mutable_mana_pool_updated();
    pool->set_player_id(2);
    auto *restricted = pool->add_restricted_groups();
    restricted->set_restriction_group_id(1);
    restricted->set_r(1);
    restricted->set_c(2);
    restricted->set_display_label("Spend only to cast an instant or sorcery spell.");

    callBatchApply(resp);

    EXPECT_EQ(red->getCount(), 0);
    EXPECT_EQ(colorless->getCount(), 0);
}

TEST_F(RuledBatchTest, ApplyRuledBatchMarksAttackers)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *wolf = addCardToTable(p1, "Timber Wolves");

    {
        ruled::v1::IpcResponse seedResp;
        seedResp.set_ok(true);
        auto *batch = seedResp.mutable_batch();
        auto *evZv = batch->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {401u, 402u}, {false, false});
        *evZv->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seedResp);
    }

    EXPECT_FALSE(bear->getAttacking());
    EXPECT_FALSE(wolf->getAttacking());

    {
        ruled::v1::IpcResponse atkResp;
        atkResp.set_ok(true);
        auto *batch = atkResp.mutable_batch();
        auto *ad = batch->add_events()->mutable_attackers_declared();
        ad->set_attacking_player_id(1);
        ad->add_assignments()->set_attacker_object_id(401u);
        ad->add_assignments()->set_attacker_object_id(402u);
        callBatchApply(atkResp);
    }

    EXPECT_TRUE(bear->getAttacking());
    EXPECT_TRUE(wolf->getAttacking());
}

TEST_F(RuledBatchTest, ApplyRuledBatchClearsStaleAttackersBeforeMarkingNewOnes)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");
    Server_Card *wolf = addCardToTable(p1, "Timber Wolves");

    {
        ruled::v1::IpcResponse seedResp;
        seedResp.set_ok(true);
        auto *batch = seedResp.mutable_batch();
        auto *evZv = batch->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {501u, 502u}, {false, false});
        *evZv->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seedResp);
    }

    bear->setAttacking(true);
    wolf->setAttacking(true);
    EXPECT_TRUE(bear->getAttacking());
    EXPECT_TRUE(wolf->getAttacking());

    {
        ruled::v1::IpcResponse atkResp;
        atkResp.set_ok(true);
        auto *batch = atkResp.mutable_batch();
        auto *ad = batch->add_events()->mutable_attackers_declared();
        ad->set_attacking_player_id(1);
        ad->add_assignments()->set_attacker_object_id(502u);
        callBatchApply(atkResp);
    }

    EXPECT_FALSE(bear->getAttacking());
    EXPECT_TRUE(wolf->getAttacking());
}

TEST_F(RuledBatchTest, ApplyRuledBatchClearsAttackersOnEmptyDeclare)
{
    Server_Card *bear = addCardToTable(p1, "Grizzly Bears");

    {
        ruled::v1::IpcResponse seedResp;
        seedResp.set_ok(true);
        auto *batch = seedResp.mutable_batch();
        auto *evZv = batch->add_events()->mutable_zone_view();
        *evZv->add_per_player() = buildPerPlayerView(p1, {601u}, {false});
        *evZv->add_per_player() = buildPerPlayerView(p2, {}, {});
        callBatchApply(seedResp);
    }

    bear->setAttacking(true);
    EXPECT_TRUE(bear->getAttacking());

    {
        ruled::v1::IpcResponse atkResp;
        atkResp.set_ok(true);
        auto *batch = atkResp.mutable_batch();
        auto *ad = batch->add_events()->mutable_attackers_declared();
        ad->set_attacking_player_id(1);
        callBatchApply(atkResp);
    }

    EXPECT_FALSE(bear->getAttacking());
}

TEST_F(RuledBatchTest, FaceChangedRenamesPermanentInPlace)
{
    const QString cardId = "reckless_waif_merciless_predator";
    seedMultifaceCatalog(cardId, "Reckless Waif // Merciless Predator", {"Reckless Waif", "Merciless Predator"},
                         {"Reckless Waif", "Merciless Predator"});
    Server_Card *card = addCardToTable(p1, "Reckless Waif");
    const int serverId = card->getId();
    card->setCoords(4, 1);
    card->setTapped(true);

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {701u}, {true});
    view.mutable_battlefield_objects(0)->set_card_id(cardId.toStdString());
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);

    ruled::v1::IpcResponse changed;
    changed.set_ok(true);
    auto *face = changed.mutable_batch()->add_events()->mutable_face_changed();
    face->set_object_id(701u);
    face->set_controller_player_id(1);
    face->set_face_up_index(1);
    const BatchOutcome outcome = callBatchApply(changed);

    EXPECT_TRUE(outcome.battlefieldDisplayChanged);
    EXPECT_EQ(card->getName(), QString("Merciless Predator"));
    EXPECT_EQ(card->getId(), serverId);
    EXPECT_EQ(card->getX(), 4);
    EXPECT_EQ(card->getY(), 1);
    EXPECT_TRUE(card->getTapped());
    EXPECT_EQ(findCardByEngineOid(p1, 701u), card);
}

TEST_F(RuledBatchTest, LibrarySelectionsKeepTheExactDuplicateCardsWhenReconciledIntoHand)
{
    Server_Card *first = addCardToDeck(p1, "Grizzly Bears");
    Server_Card *second = addCardToDeck(p1, "Grizzly Bears");
    Server_Card *third = addCardToDeck(p1, "Grizzly Bears");
    ruled::v1::RuledPerPlayerView initial;
    initial.set_player_id(1);
    for (quint32 oid : {701u, 702u, 703u}) {
        auto *card = initial.add_library_cards();
        card->set_object_id(oid);
        card->set_card_id("grizzly_bears");
    }
    applyZoneView(p1, initial, nullptr);
    ASSERT_EQ(findCardByEngineOid(p1, 702u), second);
    ASSERT_EQ(findCardByEngineOid(p1, 703u), third);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    for (quint32 oid : {703u, 702u}) {
        auto *move = response.mutable_batch()->add_events()->mutable_permanent_moved();
        move->set_object_id(oid);
        move->set_owner_player_id(1);
        move->set_controller_player_id(1);
        move->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
        move->set_card_id("grizzly_bears");
    }
    // Inspect the move pass before a zone snapshot could hide a wrong physical move by
    // silently rearranging identical cards back into the requested logical order.
    callBatchApply(response);
    EXPECT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards(), QList<Server_Card *>({third, second}));
    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), QList<Server_Card *>({first}));
    response.mutable_batch()->clear_events();
    auto *view = response.mutable_batch()->add_events()->mutable_zone_view()->add_per_player();
    view->set_player_id(1);
    for (quint32 oid : {703u, 702u}) {
        auto *card = view->add_hand_cards();
        card->set_object_id(oid);
        card->set_card_id("grizzly_bears");
    }
    auto *remaining = view->add_library_cards();
    remaining->set_object_id(701u);
    remaining->set_card_id("grizzly_bears");
    ASSERT_TRUE(callBatchApply(response).zoneViewApplied);
    EXPECT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards(), QList<Server_Card *>({third, second}));
    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), QList<Server_Card *>({first}));
    EXPECT_EQ(findCardByEngineOid(p1, 701u), first);
    EXPECT_EQ(findCardByEngineOid(p1, 702u), second);
    EXPECT_EQ(findCardByEngineOid(p1, 703u), third);
}

TEST_F(RuledBatchTest, TokenLibraryDeparturePreservesCardOnlyPoolAndDuplicateBindingsThroughPausedViews)
{
    Server_Card *first = addCardToDeck(p1, "Grizzly Bears");
    Server_Card *second = addCardToDeck(p1, "Grizzly Bears");
    Server_Card *third = addCardToDeck(p1, "Grizzly Bears");
    ruled::v1::RuledPerPlayerView initial;
    initial.set_player_id(p1->getPlayerId());
    for (quint32 oid : {701u, 702u, 703u}) {
        auto *card = initial.add_library_cards();
        card->set_object_id(oid);
        card->set_card_id("grizzly_bears");
    }
    applyZoneView(p1, initial, nullptr);
    ruled::v1::IpcResponse created;
    created.set_ok(true);
    auto *token = created.mutable_batch()->add_events()->mutable_token_created();
    token->set_object_id(704u);
    token->set_controller_player_id(p1->getPlayerId());
    token->set_card_id("grizzly_bears");
    token->mutable_identity()->set_name("Grizzly Bears");
    token->mutable_identity()->set_pt("2/2");
    token->mutable_identity()->set_is_creature(true);
    token->mutable_identity()->add_types("Creature");
    callBatchApply(created);
    ASSERT_NE(findCardByEngineOid(p1, 704u), nullptr);
    ASSERT_TRUE(findCardByEngineOid(p1, 704u)->getDestroyOnZoneChange());

    ruled::v1::IpcResponse paused;
    paused.set_ok(true);
    auto *move = paused.mutable_batch()->add_events()->mutable_permanent_moved();
    move->set_object_id(704u);
    move->set_card_id("grizzly_bears");
    move->set_owner_player_id(p1->getPlayerId());
    move->set_controller_player_id(p1->getPlayerId());
    move->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
    auto *view = paused.mutable_batch()->add_events()->mutable_zone_view()->add_per_player();
    view->set_player_id(p1->getPlayerId());
    // The authoritative engine still retains the token until SBAs. Its physical-card
    // projection excludes it while an Aura/replacement choice is paused.
    for (quint32 oid : {703u, 701u, 702u}) {
        auto *card = view->add_library_cards();
        card->set_object_id(oid);
        card->set_card_id("grizzly_bears");
    }
    ASSERT_TRUE(callBatchApply(paused).zoneViewApplied);
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 0);
    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), QList<Server_Card *>({third, first, second}));
    EXPECT_EQ(findCardByEngineOid(p1, 701u), first);
    EXPECT_EQ(findCardByEngineOid(p1, 702u), second);
    EXPECT_EQ(findCardByEngineOid(p1, 703u), third);
    EXPECT_EQ(findCardByEngineOid(p1, 704u), nullptr);

    ruled::v1::IpcResponse omitted;
    omitted.set_ok(true);
    auto *unchanged = omitted.mutable_batch()->add_events()->mutable_zone_view()->add_per_player();
    unchanged->set_player_id(p1->getPlayerId());
    unchanged->set_private_zones_unchanged(true);
    callBatchApply(omitted);
    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards(), QList<Server_Card *>({third, first, second}));
    EXPECT_EQ(findCardByEngineOid(p1, 701u), first);
    EXPECT_EQ(findCardByEngineOid(p1, 702u), second);
    EXPECT_EQ(findCardByEngineOid(p1, 703u), third);
}

TEST_F(RuledBatchTest, IndexedLibraryMoveUsesTheExactDuplicateAndEntersFaceDown)
{
    Server_CardZone *deck = p1->getZones().value(ZoneNames::DECK);
    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(deck, nullptr);
    ASSERT_NE(table, nullptr);
    auto *first = new Server_Card({"Grizzly Bears", "grizzly_bears"}, p1->newCardId(), 0, 0);
    auto *second = new Server_Card({"Grizzly Bears", "grizzly_bears"}, p1->newCardId(), 0, 0);
    deck->insertCard(first, -1, 0);
    deck->insertCard(second, -1, 0);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(9801u);
    moved->set_owner_player_id(1);
    moved->set_controller_player_id(1);
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    moved->set_card_id("grizzly_bears");
    moved->set_face_down(true);
    moved->set_source_library_position(1);
    callBatchApply(response);

    ASSERT_EQ(deck->getCards().size(), 1);
    EXPECT_EQ(deck->getCards().first(), first);
    ASSERT_EQ(table->getCards().size(), 1);
    EXPECT_EQ(table->getCards().first(), second);
    EXPECT_TRUE(second->getFaceDown());
}

TEST_F(RuledBatchTest, LibraryTopLandMoveDoesNotSubstituteDuplicateWhenExactBindingIsMissing)
{
    seedCardCatalog({"Forest"});
    Server_CardZone *deck = p1->getZones().value(ZoneNames::DECK);
    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(deck, nullptr);
    ASSERT_NE(table, nullptr);
    Server_Card *first = addCardToDeck(p1, "Forest");
    Server_Card *selected = addCardToDeck(p1, "Forest");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedZoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerView = buildPerPlayerView(p1, {}, {});
    auto *selectedLibraryCard = ownerView.add_library_cards();
    selectedLibraryCard->set_object_id(9891u);
    selectedLibraryCard->set_card_id("forest");
    auto *nextLibraryCard = ownerView.add_library_cards();
    nextLibraryCard->set_object_id(9890u);
    nextLibraryCard->set_card_id("forest");
    *seedZoneView->add_per_player() = ownerView;
    *seedZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    bindLibraryObject(p1, 9891u, selected);
    bindLibraryObject(p1, 9890u, first);
    // Simulate a stale physical deck order: the accepted engine top is the second duplicate.
    deck->removeCard(selected);
    deck->removeCard(first);
    deck->insertCard(first, -1, 0);
    deck->insertCard(selected, -1, 0);
    unbindLibraryObject(p1, 9891u);

    ruled::v1::RuledCommand play;
    auto *land = play.mutable_play_land();
    land->mutable_source()->set_library_object_id(9891u);
    land->mutable_source()->set_expected_zone_change_generation(0u);
    land->set_face_index(0u);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(9891u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("forest");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    applyAcceptedCommandVisuals(p1->getPlayerId(), play, response);
    callBatchApply(response);

    EXPECT_EQ(deck->getCards(), QList<Server_Card *>({first, selected}))
        << "without the exact top binding, no same-name library card may be moved";
    EXPECT_TRUE(table->getCards().isEmpty());
}

TEST_F(RuledBatchTest, LibraryTopLandMoveUsesTheExactPhysicalDuplicateWhenBound)
{
    seedCardCatalog({"Forest"});
    Server_CardZone *deck = p1->getZones().value(ZoneNames::DECK);
    Server_CardZone *table = p1->getZones().value(ZoneNames::TABLE);
    ASSERT_NE(deck, nullptr);
    ASSERT_NE(table, nullptr);
    Server_Card *first = addCardToDeck(p1, "Forest");
    Server_Card *selected = addCardToDeck(p1, "Forest");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedZoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerView = buildPerPlayerView(p1, {}, {});
    auto *selectedLibraryCard = ownerView.add_library_cards();
    selectedLibraryCard->set_object_id(9892u);
    selectedLibraryCard->set_card_id("forest");
    auto *nextLibraryCard = ownerView.add_library_cards();
    nextLibraryCard->set_object_id(9893u);
    nextLibraryCard->set_card_id("forest");
    *seedZoneView->add_per_player() = ownerView;
    *seedZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    bindLibraryObject(p1, 9892u, selected);
    bindLibraryObject(p1, 9893u, first);

    ruled::v1::RuledCommand play;
    auto *land = play.mutable_play_land();
    land->mutable_source()->set_library_object_id(9892u);
    land->mutable_source()->set_expected_zone_change_generation(0u);
    land->set_face_index(0u);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(9892u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("forest");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    applyAcceptedCommandVisuals(p1->getPlayerId(), play, response);
    callBatchApply(response);

    EXPECT_EQ(deck->getCards(), QList<Server_Card *>({first}));
    EXPECT_EQ(table->getCards(), QList<Server_Card *>({selected}));
}

TEST_F(RuledBatchTest, FaceDownIdentityIsControllerOnlyAndFaceUpKeepsServerCard)
{
    Server_Card *card = addCardToTable(p1, "Grizzly Bears");
    const int serverId = card->getId();
    card->setFaceDown(true);

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerView = buildPerPlayerView(p1, {9802u}, {false});
    auto *object = ownerView.mutable_battlefield_objects(0);
    object->set_face_down(true);
    object->set_zone_change_generation(7);
    object->set_is_creature(true);
    object->set_power(2);
    object->set_toughness(2);
    object->set_effective_display_name("Face-down creature");
    *zoneView->add_per_player() = ownerView;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    EXPECT_EQ(card->getName(), QString("Grizzly Bears")) << "shared identity stays underlying";

    const auto maps = appendedServerMaps();
    const auto forController = redactFor(maps, p1);
    const auto forOpponent = redactFor(maps, p2);
    const auto findFaceMap = [](const ruled::v1::RuledEventBatch &batch) -> const ruled::v1::FaceDownObjectMap * {
        for (const auto &event : batch.events()) {
            if (event.has_face_down_object_map()) {
                return &event.face_down_object_map();
            }
        }
        return nullptr;
    };
    const auto *controllerMap = findFaceMap(forController);
    const auto *opponentMap = findFaceMap(forOpponent);
    ASSERT_NE(controllerMap, nullptr);
    ASSERT_NE(opponentMap, nullptr);
    ASSERT_EQ(controllerMap->entries_size(), 1);
    EXPECT_EQ(controllerMap->entries(0).engine_object_id(), 9802u);
    EXPECT_EQ(controllerMap->entries(0).zone_change_generation(), 7u);
    EXPECT_EQ(controllerMap->entries(0).server_card_id(), serverId);
    EXPECT_EQ(controllerMap->entries(0).card_name(), "Grizzly Bears");
    EXPECT_EQ(opponentMap->entries_size(), 0);

    ruled::v1::IpcResponse turnUp;
    turnUp.set_ok(true);
    auto *changed = turnUp.mutable_batch()->add_events()->mutable_face_changed();
    changed->set_object_id(9802u);
    changed->set_controller_player_id(1);
    changed->set_face_up_index(0);
    changed->set_face_down(false);
    callBatchApply(turnUp);
    EXPECT_FALSE(card->getFaceDown());
    EXPECT_EQ(card->getId(), serverId);
    EXPECT_EQ(findCardByEngineOid(p1, 9802u), card);
}

TEST_F(RuledBatchTest, FaceDownBattlefieldViewHidesRetainedPrototypeDesignation)
{
    ruled::v1::RuledEventBatch batch;
    auto *view = batch.add_events()->mutable_zone_view();
    auto *ownerView = view->add_per_player();
    ownerView->set_player_id(p1->getPlayerId());
    auto *object = ownerView->add_battlefield_objects();
    object->set_object_id(9810u);
    object->set_face_down(true);
    object->set_prototyped(true);
    auto *opponentView = view->add_per_player();
    opponentView->set_player_id(p2->getPlayerId());

    const auto verifyRedacted = [&](Server_AbstractParticipant *recipient) {
        const auto filtered = redactFor(batch, recipient);
        const ruled::v1::BattlefieldObject *seen = nullptr;
        for (const auto &event : filtered.events()) {
            if (!event.has_zone_view()) {
                continue;
            }
            for (const auto &playerView : event.zone_view().per_player()) {
                for (const auto &candidate : playerView.battlefield_objects()) {
                    if (candidate.object_id() == 9810u) {
                        seen = &candidate;
                    }
                }
            }
        }
        ASSERT_NE(seen, nullptr);
        EXPECT_TRUE(seen->face_down());
        EXPECT_FALSE(seen->prototyped());
    };
    verifyRedacted(p1);
    verifyRedacted(p2);
}

TEST_F(RuledBatchTest, ReconnectRestoresPhasedStatusAndKeepsFaceDownIdentityPrivateOnBothSurfaces)
{
    constexpr quint32 p1Oid = 13201u;
    constexpr quint32 p2Oid = 13202u;
    constexpr quint64 p1Generation = 41u;
    constexpr quint64 p2Generation = 52u;
    seedCardCatalog({"Island", "Hill Giant"});

    Server_Card *p1Hidden = addCardToTable(p1, "Island");
    Server_Card *p2Hidden = addCardToTable(p2, "Hill Giant");
    p1Hidden->setFaceDown(true);
    p2Hidden->setFaceDown(true);

    ruled::v1::IpcResponse retained;
    retained.set_ok(true);
    auto *zoneView = retained.mutable_batch()->add_events()->mutable_zone_view();
    auto p1View = buildPerPlayerView(p1, {p1Oid}, {false});
    auto *p1Object = p1View.mutable_battlefield_objects(0);
    p1Object->set_zone_change_generation(p1Generation);
    p1Object->set_face_down(true);
    p1Object->set_phased_out(true);
    auto p2View = buildPerPlayerView(p2, {p2Oid}, {false});
    auto *p2Object = p2View.mutable_battlefield_objects(0);
    p2Object->set_zone_change_generation(p2Generation);
    p2Object->set_face_down(true);
    p2Object->set_phased_out(true);
    ASSERT_FALSE(p1Object->has_controller_player_id());
    ASSERT_FALSE(p2Object->has_controller_player_id());
    *zoneView->add_per_player() = p1View;
    *zoneView->add_per_player() = p2View;

    ASSERT_TRUE(callBatchApply(retained).zoneViewApplied);
    EXPECT_EQ(findCardByEngineOid(p1, p1Oid), p1Hidden);
    EXPECT_EQ(findCardByEngineOid(p2, p2Oid), p2Hidden);
    updatePendingResolutionChoiceCache(retained);

    // Reconnect must use the same opaque battlefield handles the live face-down snapshot used.
    // This prepares the relay's identity epochs and captures the projected ZoneView contract.
    ASSERT_TRUE(prepareIdentityBatch(retained.batch()));

    struct ExpectedProjectedObject
    {
        int serverCardId = -1;
        quint32 opaqueObjectId = 0;
        quint64 opaqueGeneration = 0;
    };

    struct ReconnectMapState
    {
        bool hasBattlefieldMap = false;
        bool hasFaceDownMap = false;
        bool hasZoneView = false;
        ruled::v1::BattlefieldObjectMap battlefieldMap;
        ruled::v1::FaceDownObjectMap faceDownMap;
        ruled::v1::ZoneViewSync zoneView;
    };

    const auto decodeRuledPayloads = [](const ResponseContainer &response) {
        QList<ruled::v1::RuledEventBatch> payloads;
        for (const auto &queued : response.getPostResponseQueue()) {
            const auto *container = dynamic_cast<const GameEventContainer *>(queued.second);
            if (!container) {
                continue;
            }
            for (const auto &gameEvent : container->event_list()) {
                if (!gameEvent.HasExtension(Event_RuledPayload::ext)) {
                    continue;
                }
                ruled::v1::RuledEventBatch batch;
                if (batch.ParseFromString(gameEvent.GetExtension(Event_RuledPayload::ext).payload())) {
                    payloads.append(std::move(batch));
                }
            }
        }
        return payloads;
    };

    // These maps are full replacements in the client. Replay every queued payload in order,
    // replacing only when that map is present so a later private-only payload cannot erase a
    // previously restored public battlefield map.
    const auto accumulateReconnectMaps = [](const QList<ruled::v1::RuledEventBatch> &payloads) {
        ReconnectMapState state;
        for (const auto &batch : payloads) {
            for (const auto &event : batch.events()) {
                if (event.has_battlefield_object_map()) {
                    state.battlefieldMap.CopyFrom(event.battlefield_object_map());
                    state.hasBattlefieldMap = true;
                }
                if (event.has_face_down_object_map()) {
                    state.faceDownMap.CopyFrom(event.face_down_object_map());
                    state.hasFaceDownMap = true;
                }
                if (event.has_zone_view()) {
                    state.zoneView.CopyFrom(event.zone_view());
                    state.hasZoneView = true;
                }
            }
        }
        return state;
    };

    for (Server_Player *viewer : {p1, p2}) {
        const quint32 ownOid = viewer == p1 ? p1Oid : p2Oid;
        const quint32 opponentOid = viewer == p1 ? p2Oid : p1Oid;
        const quint64 ownGeneration = viewer == p1 ? p1Generation : p2Generation;
        const int ownCardId = viewer == p1 ? p1Hidden->getId() : p2Hidden->getId();
        const std::string ownName = viewer == p1 ? "Island" : "Hill Giant";
        const std::string opponentName = viewer == p1 ? "Hill Giant" : "Island";

        const ruled::v1::RuledEventBatch projectedRetained = redactFor(retained.batch(), viewer);
        const auto retainedView = std::find_if(projectedRetained.events().begin(), projectedRetained.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(retainedView, projectedRetained.events().end());
        ASSERT_EQ(retainedView->zone_view().per_player_size(), 2);
        QHash<int, ExpectedProjectedObject> expectedByTablePlayerId;
        for (const auto &playerView : retainedView->zone_view().per_player()) {
            ASSERT_EQ(playerView.battlefield_objects_size(), 1);
            const auto &object = playerView.battlefield_objects(0);
            EXPECT_TRUE(object.face_down());
            EXPECT_TRUE(object.phased_out());
            EXPECT_FALSE(object.has_controller_player_id());
            if (playerView.player_id() == p1->getPlayerId()) {
                EXPECT_NE(object.object_id(), p1Oid);
                EXPECT_NE(object.zone_change_generation(), p1Generation);
                expectedByTablePlayerId.insert(
                    p1->getPlayerId(), {p1Hidden->getId(), object.object_id(), object.zone_change_generation()});
            } else {
                ASSERT_EQ(playerView.player_id(), p2->getPlayerId());
                EXPECT_NE(object.object_id(), p2Oid);
                EXPECT_NE(object.zone_change_generation(), p2Generation);
                expectedByTablePlayerId.insert(
                    p2->getPlayerId(), {p2Hidden->getId(), object.object_id(), object.zone_change_generation()});
            }
        }
        ASSERT_EQ(expectedByTablePlayerId.size(), 2);

        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(viewer, reconnect, true);

        bool sawPhysicalGameState = false;
        int ruledPayloadQueueIndex = -1;
        int physicalStateQueueIndex = -1;
        int queueIndex = 0;
        for (const auto &queued : reconnect.getPostResponseQueue()) {
            const auto *container = dynamic_cast<const GameEventContainer *>(queued.second);
            if (!container) {
                ++queueIndex;
                continue;
            }
            for (const auto &gameEvent : container->event_list()) {
                if (gameEvent.HasExtension(Event_GameStateChanged::ext)) {
                    sawPhysicalGameState = true;
                    physicalStateQueueIndex = queueIndex;
                    const auto &physicalState = gameEvent.GetExtension(Event_GameStateChanged::ext);
                    bool sawP1Card = false;
                    bool sawP2Card = false;
                    for (const auto &playerInfo : physicalState.player_list()) {
                        const int playerId = playerInfo.has_properties() && playerInfo.properties().has_player_id()
                                                 ? playerInfo.properties().player_id()
                                                 : -1;
                        for (const auto &zone : playerInfo.zone_list()) {
                            if (zone.name() != "table") {
                                continue;
                            }
                            for (const auto &card : zone.card_list()) {
                                if (playerId == p1->getPlayerId() && card.id() == p1Hidden->getId()) {
                                    sawP1Card = true;
                                    EXPECT_TRUE(card.face_down());
                                    EXPECT_TRUE(card.name().empty());
                                    EXPECT_TRUE(card.provider_id().empty());
                                }
                                if (playerId == p2->getPlayerId() && card.id() == p2Hidden->getId()) {
                                    sawP2Card = true;
                                    EXPECT_TRUE(card.face_down());
                                    EXPECT_TRUE(card.name().empty());
                                    EXPECT_TRUE(card.provider_id().empty());
                                }
                            }
                        }
                    }
                    EXPECT_TRUE(sawP1Card);
                    EXPECT_TRUE(sawP2Card);
                    const std::string physicalBytes = physicalState.SerializeAsString();
                    EXPECT_EQ(physicalBytes.find("Island"), std::string::npos);
                    EXPECT_EQ(physicalBytes.find("Hill Giant"), std::string::npos);
                }
                if (gameEvent.HasExtension(Event_RuledPayload::ext)) {
                    if (ruledPayloadQueueIndex < 0) {
                        ruledPayloadQueueIndex = queueIndex;
                    }
                }
            }
            ++queueIndex;
        }
        ASSERT_TRUE(sawPhysicalGameState);
        const QList<ruled::v1::RuledEventBatch> restoredPayloads = decodeRuledPayloads(reconnect);
        ASSERT_EQ(restoredPayloads.size(), 1)
            << "createGameJoinedEvent should queue one ruled reconnect snapshot after GameStateChanged";
        EXPECT_LT(physicalStateQueueIndex, ruledPayloadQueueIndex);
        const ReconnectMapState restored = accumulateReconnectMaps(restoredPayloads);
        ASSERT_TRUE(restored.hasFaceDownMap);

        const auto ownIdentity = expectedByTablePlayerId.value(viewer->getPlayerId());
        EXPECT_EQ(ownIdentity.serverCardId, ownCardId);
        ASSERT_EQ(restored.faceDownMap.entries_size(), 1);
        const auto &ownMapEntry = restored.faceDownMap.entries(0);
        EXPECT_EQ(ownMapEntry.viewer_player_id(), viewer->getPlayerId());
        EXPECT_EQ(ownMapEntry.engine_object_id(), ownIdentity.opaqueObjectId);
        EXPECT_EQ(ownMapEntry.zone_change_generation(), ownIdentity.opaqueGeneration);
        EXPECT_NE(ownMapEntry.engine_object_id(), ownOid);
        EXPECT_NE(ownMapEntry.zone_change_generation(), ownGeneration);
        EXPECT_EQ(ownMapEntry.server_card_id(), ownCardId);
        EXPECT_EQ(ownMapEntry.zone_player_id(), viewer->getPlayerId());
        EXPECT_EQ(ownMapEntry.card_name(), ownName);
        EXPECT_NE(ownMapEntry.engine_object_id(), opponentOid);

        std::string restoredBytes;
        for (const auto &batch : restoredPayloads) {
            restoredBytes += batch.SerializeAsString();
        }
        EXPECT_NE(restoredBytes.find(ownName), std::string::npos);
        EXPECT_EQ(restoredBytes.find(opponentName), std::string::npos);

        ASSERT_TRUE(restored.hasBattlefieldMap);
        const ruled::v1::BattlefieldObjectMap::Entry *p1Row = nullptr;
        const ruled::v1::BattlefieldObjectMap::Entry *p2Row = nullptr;
        for (const auto &entry : restored.battlefieldMap.entries()) {
            if (entry.server_card_id() == p1Hidden->getId() && entry.player_id() == p1->getPlayerId()) {
                p1Row = &entry;
            }
            if (entry.server_card_id() == p2Hidden->getId() && entry.player_id() == p2->getPlayerId()) {
                p2Row = &entry;
            }
            EXPECT_TRUE(entry.card_id().empty()) << "server-only card ids must not reach either seat";
        }
        ASSERT_NE(p1Row, nullptr);
        ASSERT_NE(p2Row, nullptr);
        const auto p1Identity = expectedByTablePlayerId.value(p1->getPlayerId());
        const auto p2Identity = expectedByTablePlayerId.value(p2->getPlayerId());
        EXPECT_EQ(p1Row->server_card_id(), p1Identity.serverCardId);
        EXPECT_EQ(p2Row->server_card_id(), p2Identity.serverCardId);
        EXPECT_EQ(p1Row->engine_object_id(), p1Identity.opaqueObjectId);
        EXPECT_EQ(p2Row->engine_object_id(), p2Identity.opaqueObjectId);
        EXPECT_NE(p1Row->engine_object_id(), p1Oid);
        EXPECT_NE(p2Row->engine_object_id(), p2Oid);
        EXPECT_TRUE(p1Row->phased_out());
        EXPECT_TRUE(p2Row->phased_out());

        // A second idle reconnect keeps the same protected handles while replacing the same maps.
        ResponseContainer repeatedReconnect(-1);
        game->createGameJoinedEvent(viewer, repeatedReconnect, true);
        const auto repeatedPayloads = decodeRuledPayloads(repeatedReconnect);
        ASSERT_EQ(repeatedPayloads.size(), 1);
        const ReconnectMapState repeated = accumulateReconnectMaps(repeatedPayloads);
        ASSERT_TRUE(repeated.hasBattlefieldMap);
        ASSERT_TRUE(repeated.hasFaceDownMap);
        EXPECT_EQ(repeated.battlefieldMap.SerializeAsString(), restored.battlefieldMap.SerializeAsString());
        EXPECT_EQ(repeated.faceDownMap.SerializeAsString(), restored.faceDownMap.SerializeAsString());
    }
}

TEST_F(RuledBatchTest, HideawayExileIdentityUsesEngineLookRightsAndHidesReconnectPrintingIdentity)
{
    Server_Card *card = addCardToExile(p1, "Island");
    const int serverId = card->getId();
    card->setFaceDown(true);

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerView = buildPerPlayerView(p1, {}, {});
    auto *hidden = ownerView.add_hideaway_exile_cards();
    hidden->set_object_id(9804u);
    hidden->set_zone_change_generation(17u);
    hidden->set_card_id("island");
    hidden->set_owner_player_id(p1->getPlayerId());
    ownerView.add_exile_object_ids(9804u);
    auto opponentView = buildPerPlayerView(p2, {}, {});
    opponentView.add_exile_object_ids(9804u);
    *zoneView->add_per_player() = ownerView;
    *zoneView->add_per_player() = opponentView;
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    updatePendingResolutionChoiceCache(seed);
    EXPECT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, 9804u), card);

    ServerInfo_Card reconnectInfo;
    card->getInfo(&reconnectInfo);
    EXPECT_TRUE(reconnectInfo.name().empty());
    EXPECT_TRUE(reconnectInfo.provider_id().empty());

    const auto maps = appendedServerMaps();
    const auto forAuthorizedViewer = redactFor(maps, p1);
    const auto forUnauthorizedViewer = redactFor(maps, p2);
    const auto findFaceMap = [](const ruled::v1::RuledEventBatch &batch) -> const ruled::v1::FaceDownObjectMap * {
        for (const auto &event : batch.events()) {
            if (event.has_face_down_object_map()) {
                return &event.face_down_object_map();
            }
        }
        return nullptr;
    };
    const auto *authorizedMap = findFaceMap(forAuthorizedViewer);
    const auto *unauthorizedMap = findFaceMap(forUnauthorizedViewer);
    ASSERT_NE(authorizedMap, nullptr);
    ASSERT_NE(unauthorizedMap, nullptr);
    ASSERT_EQ(authorizedMap->entries_size(), 1);
    EXPECT_EQ(authorizedMap->entries(0).viewer_player_id(), p1->getPlayerId());
    EXPECT_EQ(authorizedMap->entries(0).engine_object_id(), 9804u);
    EXPECT_EQ(authorizedMap->entries(0).zone_change_generation(), 17u);
    EXPECT_EQ(authorizedMap->entries(0).server_card_id(), serverId);
    EXPECT_EQ(authorizedMap->entries(0).card_name(), "Island");
    EXPECT_EQ(authorizedMap->entries(0).zone_player_id(), p1->getPlayerId());
    EXPECT_EQ(unauthorizedMap->entries_size(), 0);

    for (auto *participant : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(participant, reconnect, true);
        const auto *container =
            dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ASSERT_EQ(container->event_list_size(), 1);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(
            container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto *restoredMap = findFaceMap(restored);
        ASSERT_NE(restoredMap, nullptr);
        if (participant == p1) {
            ASSERT_EQ(restoredMap->entries_size(), 1);
            EXPECT_EQ(restoredMap->entries(0).engine_object_id(), 9804u);
            EXPECT_EQ(restoredMap->entries(0).card_name(), "Island");
        } else {
            EXPECT_EQ(restoredMap->entries_size(), 0);
        }
    }
}

TEST_F(RuledBatchTest, FaceDownLinkedCastOfferHidesItsPromptAndIdentityFromOtherPlayers)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_SPECIAL_CAST);
    choice->set_prompt_text("P1: cast Island without paying its mana cost?");
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(9805u);
    choice->add_candidate_card_ids("island");
    choice->add_candidate_names("Island");
    choice->add_candidate_selectable(true);

    auto *faceDown = batch.add_events()->mutable_face_down_object_map()->add_entries();
    faceDown->set_viewer_player_id(p1->getPlayerId());
    faceDown->set_engine_object_id(9805u);
    faceDown->set_zone_change_generation(18u);
    faceDown->set_server_card_id(5432);
    faceDown->set_card_name("Island");

    auto *log = batch.add_events()->mutable_log();
    log->set_text("P1: cast Island without paying its mana cost?");
    log->set_visible_to_player_id(p1->getPlayerId());

    const auto forDecider = redactFor(batch, p1);
    const auto forOpponent = redactFor(batch, p2);
    const auto findChoice = [](const ruled::v1::RuledEventBatch &events) -> const ruled::v1::ResolutionChoiceRequired * {
        for (const auto &event : events.events()) {
            if (event.has_resolution_choice_required()) {
                return &event.resolution_choice_required();
            }
        }
        return nullptr;
    };
    const auto *deciderChoice = findChoice(forDecider);
    const auto *opponentChoice = findChoice(forOpponent);
    ASSERT_NE(deciderChoice, nullptr);
    ASSERT_NE(opponentChoice, nullptr);
    ASSERT_EQ(deciderChoice->candidate_names_size(), 1);
    EXPECT_EQ(deciderChoice->candidate_names(0), "Island");
    EXPECT_EQ(deciderChoice->prompt_text(), "P1: cast Island without paying its mana cost?");
    EXPECT_EQ(opponentChoice->candidate_object_ids_size(), 0);
    EXPECT_EQ(opponentChoice->candidate_card_ids_size(), 0);
    EXPECT_EQ(opponentChoice->candidate_names_size(), 0);
    EXPECT_EQ(opponentChoice->candidate_server_card_ids_size(), 0);
    EXPECT_EQ(opponentChoice->prompt_text(), "Opponent is making a resolution choice.");
    EXPECT_EQ(std::count_if(forDecider.events().begin(), forDecider.events().end(), [](const auto &event) {
                  return event.has_log() && event.log().text().find("Island") != std::string::npos;
              }),
              1);
    EXPECT_EQ(std::count_if(forOpponent.events().begin(), forOpponent.events().end(), [](const auto &event) {
                  return event.has_log() && event.log().text().find("Island") != std::string::npos;
              }),
              0);
}

TEST_F(RuledBatchTest, FaceDownPermanentChoiceHidesIdentityFromANoncontrollingChooser)
{
    const auto runChoice = [&](Server_Player *decider, int controllerId) {
        ruled::v1::RuledEventBatch batch;
        auto *choice = batch.add_events()->mutable_resolution_choice_required();
        choice->set_deciding_player_id(decider->getPlayerId());
        choice->set_choice_kind(ruled::v1::CHOICE_KIND_PERMANENT_OBJECTS);
        choice->set_prompt_text("Choose a permanent.");
        choice->set_min(1);
        choice->set_max(1);
        choice->add_candidate_object_ids(9803u);
        choice->add_candidate_card_ids("secret_face_down_card");
        choice->add_candidate_names("Secret Face-Down Card");
        choice->add_candidate_server_card_ids(4321);

        auto *faceDown = batch.add_events()->mutable_face_down_object_map()->add_entries();
        faceDown->set_viewer_player_id(controllerId);
        faceDown->set_engine_object_id(9803u);
        faceDown->set_zone_change_generation(1);
        faceDown->set_server_card_id(4321);
        faceDown->set_card_name("Secret Face-Down Card");

        for (auto *recipient : {p1, p2}) {
            const auto redacted = redactFor(batch, recipient);
            const auto choiceIt = std::find_if(redacted.events().begin(), redacted.events().end(),
                                               [](const auto &event) { return event.has_resolution_choice_required(); });
            ASSERT_NE(choiceIt, redacted.events().end());
            const auto &received = choiceIt->resolution_choice_required();
            ASSERT_EQ(received.candidate_object_ids_size(), 1);
            ASSERT_EQ(received.candidate_card_ids_size(), 1);
            ASSERT_EQ(received.candidate_names_size(), 1);
            ASSERT_EQ(received.candidate_server_card_ids_size(), 1);
            EXPECT_EQ(received.candidate_object_ids(0), 9803u);
            if (recipient->getPlayerId() != controllerId) {
                EXPECT_EQ(received.candidate_card_ids(0), "");
                EXPECT_EQ(received.candidate_names(0), "Face-down permanent");
                EXPECT_EQ(received.candidate_server_card_ids(0), -1);
            } else {
                EXPECT_EQ(received.candidate_card_ids(0), "secret_face_down_card");
                EXPECT_EQ(received.candidate_names(0), "Secret Face-Down Card");
                EXPECT_EQ(received.candidate_server_card_ids(0), 4321);
            }
        }
    };

    // A live target and an 800.4g replacement chooser can both be different from the
    // face-down permanent's controller. Candidate OIDs remain selectable; only the controller
    // receives the hidden physical identity, whether or not they are the current chooser.
    runChoice(p2, p1->getPlayerId());
    runChoice(p1, p2->getPlayerId());
    runChoice(p1, p1->getPlayerId());
}

TEST_F(RuledBatchTest, GameEndingConcessionRevealsEveryRemainingFaceDownPermanent)
{
    Server_Card *aliceCard = addCardToTable(p1, "Grizzly Bears");
    Server_Card *bobCard = addCardToTable(p2, "Timber Wolves");
    aliceCard->setFaceDown(true);
    bobCard->setFaceDown(true);
    p1->setConceded(true);

    GameEventStorage events;
    game->ruled()->revealFaceDownPermanentsOnConcede(p1->getPlayerId(), events);

    EXPECT_FALSE(aliceCard->getFaceDown());
    EXPECT_FALSE(bobCard->getFaceDown());
}

TEST_F(RuledBatchTest, FullSnapshotRestoresControlledPermanentActiveFace)
{
    const QString cardId = "reckless_waif_merciless_predator";
    seedMultifaceCatalog(cardId, "Reckless Waif // Merciless Predator", {"Reckless Waif", "Merciless Predator"},
                         {"Reckless Waif", "Merciless Predator"});
    Server_Card *card = addCardToTable(p1, "Reckless Waif");
    const int serverId = card->getId();

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto controlledView = buildPerPlayerView(p1, {702u}, {false}, {2});
    auto *object = controlledView.mutable_battlefield_objects(0);
    object->set_card_id(cardId.toStdString());
    object->set_face_up_index(1);
    *zoneView->add_per_player() = controlledView;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    const BatchOutcome outcome = callBatchApply(response);
    EXPECT_TRUE(outcome.battlefieldDisplayChanged);
    EXPECT_EQ(card->getName(), QString("Merciless Predator"));
    EXPECT_EQ(card->getId(), serverId);
    EXPECT_EQ(findCardByEngineOid(p1, 702u), card);
}

TEST_F(RuledBatchTest, CopySourceChoiceAndCandidatesSurviveRedactionForEveryParticipant)
{
    ruled::v1::RuledEventBatch batch;
    auto *choice = batch.add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(1);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_COPY_SOURCE);
    choice->set_prompt_text("Choose a creature for Clone to copy, or Decline to enter as Clone.");
    choice->set_min(0);
    choice->set_max(1);
    choice->add_candidate_object_ids(101);
    choice->add_candidate_object_ids(202);
    choice->add_candidate_names("Grizzly Bears");
    choice->add_candidate_names("Serra Angel");

    for (auto *participant : {p1, p2}) {
        const auto redacted = redactFor(batch, participant);
        const auto it = std::find_if(redacted.events().begin(), redacted.events().end(),
                                     [](const auto &event) { return event.has_resolution_choice_required(); });
        ASSERT_NE(it, redacted.events().end());
        const auto &kept = it->resolution_choice_required();
        EXPECT_EQ(kept.choice_kind(), ruled::v1::CHOICE_KIND_COPY_SOURCE);
        ASSERT_EQ(kept.candidate_object_ids_size(), 2);
        EXPECT_EQ(kept.candidate_object_ids(0), 101u);
        EXPECT_EQ(kept.candidate_names(1), "Serra Angel");
    }
}

TEST_F(RuledBatchTest, CopySnapshotRepaintsAndAnnotatesTheExistingPhysicalCard)
{
    seedCardCatalog({"Clone", "Serra Angel"});
    Server_Card *card = addCardToTable(p1, "Clone");
    const int serverId = card->getId();
    card->setCoords(4, 1);
    card->setAnnotation(QStringLiteral("Keep me"));

    ruled::v1::IpcResponse copied;
    copied.set_ok(true);
    auto *zoneView = copied.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {745u}, {false}, {4});
    auto *object = view.mutable_battlefield_objects(0);
    object->set_card_id("clone");
    object->set_effective_display_name("Serra Angel");
    object->set_copy_annotation("Copy: Clone");
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    const BatchOutcome copiedOutcome = callBatchApply(copied);
    EXPECT_TRUE(copiedOutcome.battlefieldDisplayChanged);
    EXPECT_EQ(card->getName(), QStringLiteral("Serra Angel"));
    EXPECT_EQ(card->getAnnotation(), QStringLiteral("Keep me\nCopy: Clone"));
    EXPECT_EQ(card->getId(), serverId);
    EXPECT_EQ(card->getX(), 4);
    EXPECT_EQ(card->getY(), 1);
    EXPECT_EQ(findCardByEngineOid(p1, 745u), card);

    ruled::v1::IpcResponse restored;
    restored.set_ok(true);
    auto *restoredZoneView = restored.mutable_batch()->add_events()->mutable_zone_view();
    auto restoredView = buildPerPlayerView(p1, {745u}, {false}, {4});
    auto *restoredObject = restoredView.mutable_battlefield_objects(0);
    restoredObject->set_card_id("clone");
    restoredObject->set_effective_display_name("Clone");
    *restoredZoneView->add_per_player() = restoredView;
    *restoredZoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    const BatchOutcome restoredOutcome = callBatchApply(restored);
    EXPECT_TRUE(restoredOutcome.battlefieldDisplayChanged);
    EXPECT_EQ(card->getName(), QStringLiteral("Clone"));
    EXPECT_EQ(card->getAnnotation(), QStringLiteral("Keep me"));
    EXPECT_EQ(card->getId(), serverId);
}

TEST_F(RuledBatchTest, TokenCopyKeepsIndependentPhysicalIdentityAcrossResyncAndRemoval)
{
    seedCardCatalog({"Serra Angel"});
    Server_Card *original = addCardToTable(p1, "Serra Angel");
    const int originalId = original->getId();
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    *seedView->add_per_player() = buildPerPlayerView(p1, {460u}, {false});
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);

    ruled::v1::IpcResponse created;
    created.set_ok(true);
    auto *token = created.mutable_batch()->add_events()->mutable_token_created();
    token->set_object_id(461u);
    token->set_controller_player_id(p1->getPlayerId());
    token->set_card_id("serra_angel");
    token->mutable_identity()->set_name("Serra Angel");
    token->mutable_identity()->set_pt("4/4");
    token->mutable_identity()->set_color("w");
    token->mutable_identity()->set_is_creature(true);
    token->mutable_identity()->add_types("Creature");
    token->mutable_identity()->add_keywords("Flying");
    token->mutable_identity()->add_keywords("Vigilance");
    callBatchApply(created);
    Server_Card *physicalToken = findCardByEngineOid(p1, 461u);
    ASSERT_NE(physicalToken, nullptr);
    const int tokenId = physicalToken->getId();
    EXPECT_NE(tokenId, originalId);
    EXPECT_TRUE(physicalToken->getDestroyOnZoneChange());
    EXPECT_FALSE(original->getDestroyOnZoneChange());

    ruled::v1::IpcResponse resync;
    resync.set_ok(true);
    auto *sync = resync.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {460u, 461u}, {false, false});
    for (auto &object : *view.mutable_battlefield_objects()) {
        object.set_card_id("serra_angel");
        object.set_effective_display_name("Serra Angel");
    }
    *sync->add_per_player() = view;
    *sync->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(resync);
    ASSERT_EQ(findCardByEngineOid(p1, 460u)->getId(), originalId);
    ASSERT_EQ(findCardByEngineOid(p1, 461u)->getId(), tokenId);

    ruled::v1::IpcResponse removed;
    removed.set_ok(true);
    auto *move = removed.mutable_batch()->add_events()->mutable_permanent_moved();
    move->set_object_id(461u);
    move->set_card_id("serra_angel");
    move->set_owner_player_id(p1->getPlayerId());
    move->set_controller_player_id(p1->getPlayerId());
    move->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
    auto *remaining = removed.mutable_batch()->add_events()->mutable_zone_view();
    auto remainingView = buildPerPlayerView(p1, {460u}, {false});
    remainingView.mutable_battlefield_objects()->RemoveLast();
    *remaining->add_per_player() = remainingView;
    *remaining->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(removed);
    EXPECT_EQ(findCardByEngineOid(p1, 460u), original);
    EXPECT_EQ(original->getId(), originalId);
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards().size(), 1);
    EXPECT_TRUE(p1->getZones().value(ZoneNames::HAND)->getCards().isEmpty());
}

TEST_F(RuledBatchTest, PermanentSpellCopyResolutionMintsTokenWithoutMovingOriginalStackCard)
{
    seedCardCatalog({"Serra Angel"});
    Server_Card *original = addCardToHand(p1, QStringLiteral("Serra Angel"));
    Server_CardZone *hand = p1->getZones().value(ZoneNames::HAND);
    Server_CardZone *stack = p1->getZones().value(ZoneNames::STACK);
    hand->removeCard(original);
    stack->insertCard(original, -1, 0);
    bindStackObject(900u, original, p1->getPlayerId(), QStringLiteral("Serra Angel"));
    seedSyntheticStackBookkeeping(901u, 900u, true);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *token = response.mutable_batch()->add_events()->mutable_token_created();
    token->set_object_id(901u);
    token->set_controller_player_id(p1->getPlayerId());
    token->set_card_id("serra_angel");
    token->mutable_identity()->set_name("Serra Angel");
    token->mutable_identity()->set_pt("4/4");
    token->mutable_identity()->set_color("w");
    token->mutable_identity()->set_is_creature(true);
    token->mutable_identity()->add_types("Creature");
    auto *resolved = response.mutable_batch()->add_events()->mutable_stack_resolved();
    resolved->set_object_id(901u);
    resolved->set_destination(ruled::v1::STACK_RESOLVE_DESTINATION_BATTLEFIELD);
    auto *zone = response.mutable_batch()->add_events()->mutable_zone_view();
    ruled::v1::RuledPerPlayerView view;
    view.set_player_id(p1->getPlayerId());
    auto *object = view.add_battlefield_objects();
    object->set_object_id(901u);
    object->set_card_id("serra_angel");
    object->set_controller_player_id(p1->getPlayerId());
    object->set_owner_player_id(p1->getPlayerId());
    object->set_is_creature(true);
    *zone->add_per_player() = view;
    *zone->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(response);

    Server_Card *copy = findCardByEngineOid(p1, 901u);
    ASSERT_NE(copy, nullptr);
    EXPECT_NE(copy, original);
    EXPECT_EQ(copy->getName(), QStringLiteral("Serra Angel"));
    EXPECT_TRUE(copy->getDestroyOnZoneChange());
    EXPECT_EQ(original->getZone(), stack);
    EXPECT_FALSE(hasSyntheticStackBookkeeping(901u));
}

TEST_F(RuledBatchTest, GraveyardCopyEntryKeepsExactPhysicalBindingAfterDisplayChanges)
{
    seedCardCatalog({"Sculpting Steel", "Sol Ring"});
    auto *grave = p1->getZones().value(ZoneNames::GRAVE);
    auto *steel = new Server_Card({"Sculpting Steel", "sculpting_steel"}, p1->newCardId(), 0, 0);
    grave->insertCard(steel, 0, 0);
    const int steelId = steel->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *initialZones = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto initial = buildPerPlayerView(p1, {}, {});
    initial.add_graveyard_object_ids(745u);
    *initialZones->add_per_player() = initial;
    *initialZones->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *moved = response.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(745u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("sculpting_steel");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_BATTLEFIELD);
    auto *zones = response.mutable_batch()->add_events()->mutable_zone_view();
    auto final = buildPerPlayerView(p1, {}, {});
    auto *object = final.add_battlefield_objects();
    object->set_object_id(745u);
    object->set_card_id("sculpting_steel");
    object->set_effective_display_name("Sol Ring");
    object->set_copy_annotation("Copy: Sculpting Steel");
    object->set_zone_change_generation(2u);
    object->set_tapped(false);
    *zones->add_per_player() = final;
    *zones->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(response);

    EXPECT_TRUE(grave->getCards().isEmpty());
    EXPECT_EQ(p1->getZones().value(ZoneNames::TABLE)->getCards(), QList<Server_Card *>({steel}));
    EXPECT_EQ(steel->getId(), steelId);
    EXPECT_EQ(steel->getName(), QStringLiteral("Sol Ring"));
    EXPECT_EQ(findCardByEngineOid(p1, 745u), steel);
    EXPECT_TRUE(steel->getAnnotation().contains(QStringLiteral("Copy: Sculpting Steel")));
}

TEST_F(RuledBatchTest, CopiedPermanentLeavesAsItsPhysicalCardWithoutMovingTheSource)
{
    seedCardCatalog({"Clone", "Serra Angel"});
    Server_Card *clone = addCardToTable(p1, "Clone");
    Server_Card *angel = addCardToTable(p2, "Serra Angel");
    const int cloneServerId = clone->getId();

    ruled::v1::IpcResponse copied;
    copied.set_ok(true);
    auto *copiedZoneView = copied.mutable_batch()->add_events()->mutable_zone_view();
    auto cloneView = buildPerPlayerView(p1, {745u}, {false});
    auto *cloneObject = cloneView.mutable_battlefield_objects(0);
    cloneObject->set_card_id("clone");
    cloneObject->set_effective_display_name("Serra Angel");
    cloneObject->set_copy_annotation("Copy: Clone");
    auto angelView = buildPerPlayerView(p2, {846u}, {false});
    angelView.mutable_battlefield_objects(0)->set_card_id("serra_angel");
    angelView.mutable_battlefield_objects(0)->set_effective_display_name("Serra Angel");
    *copiedZoneView->add_per_player() = cloneView;
    *copiedZoneView->add_per_player() = angelView;
    callBatchApply(copied);
    ASSERT_EQ(clone->getName(), QStringLiteral("Serra Angel"));

    ruled::v1::IpcResponse movedResponse;
    movedResponse.set_ok(true);
    auto *moved = movedResponse.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(745u);
    moved->set_owner_player_id(p1->getPlayerId());
    moved->set_controller_player_id(p1->getPlayerId());
    moved->set_card_id("clone");
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);
    auto *finalZoneView = movedResponse.mutable_batch()->add_events()->mutable_zone_view();
    auto finalP1 = buildPerPlayerView(p1, {}, {});
    finalP1.add_graveyard_object_ids(745u);
    *finalZoneView->add_per_player() = finalP1;
    *finalZoneView->add_per_player() = angelView;
    callBatchApply(movedResponse);

    ASSERT_EQ(p1->getZones().value(ZoneNames::GRAVE)->getCards().size(), 1);
    EXPECT_EQ(p1->getZones().value(ZoneNames::GRAVE)->getCards().first(), clone);
    EXPECT_EQ(clone->getId(), cloneServerId);
    EXPECT_EQ(clone->getName(), QStringLiteral("Clone"));
    EXPECT_FALSE(clone->getAnnotation().contains(QStringLiteral("Copy: ")));
    ASSERT_EQ(p2->getZones().value(ZoneNames::TABLE)->getCards().size(), 1);
    EXPECT_EQ(p2->getZones().value(ZoneNames::TABLE)->getCards().first(), angel);
}

TEST_F(RuledBatchTest, LeavingBattlefieldRestoresFrontFaceDisplay)
{
    const QString cardId = "reckless_waif_merciless_predator";
    seedMultifaceCatalog(cardId, "Reckless Waif // Merciless Predator", {"Reckless Waif", "Merciless Predator"},
                         {"Reckless Waif", "Merciless Predator"});
    Server_Card *card = addCardToTable(p1, "Reckless Waif");
    const int serverId = card->getId();

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {703u}, {false});
    view.mutable_battlefield_objects(0)->set_card_id(cardId.toStdString());
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);

    ruled::v1::IpcResponse changed;
    changed.set_ok(true);
    auto *face = changed.mutable_batch()->add_events()->mutable_face_changed();
    face->set_object_id(703u);
    face->set_controller_player_id(1);
    face->set_face_up_index(1);
    callBatchApply(changed);
    ASSERT_EQ(card->getName(), QString("Merciless Predator"));

    ruled::v1::IpcResponse bounced;
    bounced.set_ok(true);
    auto *moved = bounced.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(703u);
    moved->set_owner_player_id(1);
    moved->set_controller_player_id(1);
    moved->set_card_id(cardId.toStdString());
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
    callBatchApply(bounced);

    ASSERT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards().size(), 1);
    EXPECT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards().first(), card);
    EXPECT_EQ(card->getName(), QString("Reckless Waif"));
    EXPECT_EQ(card->getId(), serverId);
}

TEST_F(RuledBatchTest, AdventurePermanentKeepsWholeCardOracleDisplayName)
{
    const QString cardId = "bonecrusher_giant_stomp";
    seedMultifaceCatalog(cardId, "Bonecrusher Giant // Stomp", {"Bonecrusher Giant", "Stomp"},
                         {"Bonecrusher Giant // Stomp", "Bonecrusher Giant // Stomp"});
    Server_Card *card = addCardToTable(p1, "Bonecrusher Giant // Stomp");
    const int serverId = card->getId();

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *zoneView = response.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {705u}, {false});
    auto *object = view.mutable_battlefield_objects(0);
    object->set_card_id(cardId.toStdString());
    object->set_face_up_index(0);
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});

    const BatchOutcome outcome = callBatchApply(response);

    EXPECT_FALSE(outcome.battlefieldDisplayChanged);
    EXPECT_EQ(card->getName(), QString("Bonecrusher Giant // Stomp"));
    EXPECT_EQ(card->getId(), serverId);
    EXPECT_EQ(findCardByEngineOid(p1, 705u), card);
}

TEST_F(RuledBatchTest, SplitCardKeepsWholeCardDisplayOutsideBattlefield)
{
    const QString cardId = "fire_ice";
    seedMultifaceCatalog(cardId, "Fire // Ice", {"Fire", "Ice"}, {"Fire // Ice", "Fire // Ice"});
    Server_Card *card = addCardToHand(p1, "Fire // Ice");

    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *zoneView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {}, {});
    auto *handCard = view.add_hand_cards();
    handCard->set_card_id(cardId.toStdString());
    handCard->set_object_id(704u);
    *zoneView->add_per_player() = view;
    *zoneView->add_per_player() = buildPerPlayerView(p2, {}, {});
    callBatchApply(seed);

    ruled::v1::IpcResponse movedResponse;
    movedResponse.set_ok(true);
    auto *moved = movedResponse.mutable_batch()->add_events()->mutable_permanent_moved();
    moved->set_object_id(704u);
    moved->set_owner_player_id(1);
    moved->set_controller_player_id(1);
    moved->set_card_id(cardId.toStdString());
    moved->set_destination(ruled::v1::PermanentMoved::DESTINATION_GRAVEYARD);
    callBatchApply(movedResponse);

    ASSERT_EQ(p1->getZones().value(ZoneNames::GRAVE)->getCards().size(), 1);
    EXPECT_EQ(p1->getZones().value(ZoneNames::GRAVE)->getCards().first(), card);
    EXPECT_EQ(card->getName(), QString("Fire // Ice"));
}

int main(int argc, char **argv)
{
    ::testing::InitGoogleTest(&argc, argv);
    return RUN_ALL_TESTS();
}

TEST(RuledResume, ValidatesPlanAndReservesNonconsecutiveRecordedSeats)
{
    QTemporaryDir root;
    ruled::diagnostics::ResumePlan plan;
    plan.set_format_version(1);
    plan.set_parent_capture_id("00000000-0000-4000-8000-000000000007");
    plan.set_engine_build("build");
    plan.set_card_data_hash("cards");
    plan.set_initial_state_sha256(std::string(32, 'x'));
    auto *start = plan.mutable_session_start();
    start->set_diagnostic_capture_enabled(true);
    start->add_player_ids(17);
    start->add_player_ids(29);
    for (const auto id : {17, 29}) {
        auto *deck = plan.add_display_decks();
        deck->set_player_id(id);
        deck->add_mainboard_card_name("Island");
    }
    QString error;
    ASSERT_TRUE(RuledGameResume::validate(plan, &error)) << error.toStdString();
    QFile file(root.filePath("resume.pb"));
    ASSERT_TRUE(file.open(QIODevice::WriteOnly));
    file.write(QByteArray::fromStdString(plan.SerializeAsString()));
    file.close();
    RuledGameResume resume(file.fileName());
    ASSERT_TRUE(resume.valid());
    EXPECT_EQ(resume.participantId(0, false, {}), 17);
    EXPECT_EQ(resume.participantId(18, false, {17}), 29);
    EXPECT_GT(resume.participantId(0, true, {17}), 29);
    start->add_player_ids(17);
    EXPECT_FALSE(RuledGameResume::validate(plan, &error));
}

TEST_F(RuledBatchTest, DiagnosticEmblemsRetainRuntimeMarkerIdentity)
{
    const auto players = diagnosticEmblemState().value("players").toArray();
    ASSERT_EQ(players.size(), 1);
    const auto markers = players.first().toObject().value("static_emblem_identities").toArray();
    ASSERT_EQ(markers.size(), 1);
    const auto marker = markers.first().toObject();
    EXPECT_EQ(marker.value("runtime_marker_id").toInt(), 42);
    EXPECT_EQ(marker.value("server_card_id").toInt(), 7);
    EXPECT_FALSE(marker.contains("engine_object_id"));
}

TEST_F(RuledBatchTest, AbilityLogPresentationFollowsWholeMessageRecipientRouting)
{
    ruled::v1::RuledEventBatch batch;
    auto addLog = [&](const char *prefix) {
        auto *log = batch.add_events()->mutable_log();
        log->set_text("Fallback");
        auto *presentation = log->mutable_ability_presentation();
        presentation->set_prefix(prefix);
        presentation->mutable_ability()->set_external_card_name("Spyglass Siren");
        presentation->mutable_ability()->set_fallback_text("Ability fallback");
        presentation->set_suffix("suffix");
        return log;
    };
    addLog("public");
    addLog("private")->set_visible_to_player_id(1);
    addLog("hidden")->set_hidden_from_player_id(1);
    for (auto *recipient : {p1, p2}) {
        const auto filtered = redactFor(batch, recipient);
        ASSERT_EQ(filtered.events_size(), 2);
        for (const auto &event : filtered.events()) {
            ASSERT_TRUE(event.has_log());
            const auto &log = event.log();
            ASSERT_TRUE(log.has_ability_presentation());
            EXPECT_EQ(log.ability_presentation().ability().external_card_name(), "Spyglass Siren");
            EXPECT_EQ(log.ability_presentation().suffix(), "suffix");
            EXPECT_FALSE(log.has_visible_to_player_id());
            EXPECT_FALSE(log.has_hidden_from_player_id());
        }
        EXPECT_EQ(filtered.events(0).log().ability_presentation().prefix(), "public");
        EXPECT_EQ(filtered.events(1).log().ability_presentation().prefix(), recipient == p1 ? "private" : "hidden");
    }
}

TEST_F(RuledBatchTest, PrivateCardLookOwnerRoutingRestoresOnlyValidatedOwnerPayload)
{
    auto *spectator = new Server_Spectator(game, 3, userA, false, nullptr);
    insertParticipant(3, spectator);

    ruled::v1::RuledEventBatch batch;
    auto *publicDecision = batch.add_events()->mutable_log();
    publicDecision->set_text("The active player keeps the pending decision.");

    auto addLook = [&](int viewer, const QString &fallback, const QString &secret, bool boundaryPayload) {
        auto *log = batch.add_events()->mutable_log();
        log->set_text(fallback.toStdString());
        log->set_visible_to_player_id(viewer);
        auto *look = log->mutable_private_card_look();
        look->set_viewer_player_id(viewer);
        if (boundaryPayload) {
            look->add_external_card_names(std::string(512, 'X'));
            look->add_external_card_names(secret.toStdString());
            for (int i = 2; i < 64; ++i) {
                look->add_external_card_names("Owner one card " + std::to_string(i));
            }
        } else {
            look->add_external_card_names(secret.toStdString());
        }
    };
    const QString p1Secret = QStringLiteral("P1 Secret Alpha");
    const QString p2Secret = QStringLiteral("P2 Secret Beta");
    addLook(p1->getPlayerId(), QStringLiteral("P1 fallback: ") + p1Secret, p1Secret, true);
    addLook(p2->getPlayerId(), QStringLiteral("P2 fallback: ") + p2Secret, p2Secret, false);

    auto *prompt = batch.add_events()->mutable_resolution_choice_required();
    prompt->set_deciding_player_id(p1->getPlayerId());
    prompt->set_choice_kind(ruled::v1::CHOICE_KIND_PRIVATE_REPLACEMENT);
    prompt->set_prompt_text("Choose whether to continue.");
    prompt->set_ordered(false);
    prompt->add_candidate_object_ids(700);
    prompt->add_candidate_object_ids(701);
    prompt->add_candidate_names("Continue");
    prompt->add_candidate_names("Stop");

    for (auto *recipient :
         {static_cast<Server_AbstractParticipant *>(p1), static_cast<Server_AbstractParticipant *>(p2),
          static_cast<Server_AbstractParticipant *>(spectator)}) {
        ruled::v1::RuledEventBatch wireBatch;
        const auto filtered = redactFor(batch, recipient);
        std::string serialized;
        ASSERT_TRUE(filtered.SerializeToString(&serialized));
        ASSERT_TRUE(wireBatch.ParseFromString(serialized));

        const int recipientId = recipient->getPlayerId();
        const QString expectedSecret = recipientId == p1->getPlayerId() ? p1Secret : p2Secret;
        const QString forbiddenSecret = recipientId == p1->getPlayerId() ? p2Secret : p1Secret;
        bool foundOwnLook = false;
        bool foundPrompt = false;
        for (const auto &event : wireBatch.events()) {
            if (event.has_log() && event.log().has_private_card_look()) {
                const auto &log = event.log();
                const auto &look = log.private_card_look();
                foundOwnLook = true;
                EXPECT_EQ(look.viewer_player_id(), recipientId);
                EXPECT_EQ(look.external_card_names_size(), recipientId == p1->getPlayerId() ? 64 : 1);
                EXPECT_FALSE(log.has_visible_to_player_id());
                EXPECT_FALSE(log.has_hidden_from_player_id());
                EXPECT_NE(serialized.find(expectedSecret.toStdString()), std::string::npos);
                EXPECT_EQ(serialized.find(forbiddenSecret.toStdString()), std::string::npos);
            }
            if (event.has_resolution_choice_required()) {
                foundPrompt = true;
                EXPECT_FALSE(event.resolution_choice_required().prompt_text().empty());
                if (recipientId == p1->getPlayerId()) {
                    EXPECT_EQ(event.resolution_choice_required().prompt_text(), "Choose whether to continue.");
                } else {
                    EXPECT_EQ(event.resolution_choice_required().prompt_text(),
                              "Opponent is making a resolution choice.");
                }
            }
        }

        EXPECT_EQ(foundOwnLook, recipientId == p1->getPlayerId() || recipientId == p2->getPlayerId());
        EXPECT_TRUE(foundPrompt);
        if (recipientId == spectator->getPlayerId()) {
            EXPECT_EQ(serialized.find(p1Secret.toStdString()), std::string::npos);
            EXPECT_EQ(serialized.find(p2Secret.toStdString()), std::string::npos);
            EXPECT_EQ(serialized.find("P1 fallback"), std::string::npos);
            EXPECT_EQ(serialized.find("P2 fallback"), std::string::npos);
        }
    }
}

TEST_F(RuledBatchTest, MalformedPrivateCardLookIsDroppedForEveryRecipient)
{
    auto *spectator = new Server_Spectator(game, 3, userA, false, nullptr);
    insertParticipant(3, spectator);
    const QVector<Server_AbstractParticipant *> recipients = {p1, p2, spectator};

    for (int malformed = 0; malformed < 9; ++malformed) {
        ruled::v1::RuledEventBatch batch;
        auto *log = batch.add_events()->mutable_log();
        log->set_text("PRIVATE LOOK FALLBACK SECRET");
        log->set_visible_to_player_id(1);
        auto *look = log->mutable_private_card_look();
        look->set_viewer_player_id(1);
        look->add_external_card_names("Private look secret name");

        switch (malformed) {
            case 0:
                look->clear_viewer_player_id();
                break;
            case 1:
                look->set_viewer_player_id(-1);
                log->set_visible_to_player_id(-1);
                break;
            case 2:
                log->clear_visible_to_player_id();
                break;
            case 3:
                log->set_visible_to_player_id(2);
                break;
            case 4:
                log->set_hidden_from_player_id(2);
                break;
            case 5:
                look->clear_external_card_names();
                break;
            case 6:
                look->set_external_card_names(0, " \t\r\n ");
                break;
            case 7:
                look->set_external_card_names(0, std::string(513, 'X'));
                break;
            case 8:
                look->clear_external_card_names();
                for (int i = 0; i < 65; ++i) {
                    look->add_external_card_names("Private look secret name");
                }
                break;
        }
        auto *publicDecision = batch.add_events()->mutable_log();
        publicDecision->set_text("Public decision remains visible.");

        for (auto *recipient : recipients) {
            const auto filtered = redactFor(batch, recipient);
            std::string serialized;
            ASSERT_TRUE(filtered.SerializeToString(&serialized));
            ruled::v1::RuledEventBatch wireBatch;
            ASSERT_TRUE(wireBatch.ParseFromString(serialized));
            ASSERT_EQ(wireBatch.events_size(), 1) << "malformed case " << malformed;
            ASSERT_TRUE(wireBatch.events(0).has_log()) << "malformed case " << malformed;
            EXPECT_EQ(wireBatch.events(0).log().text(), "Public decision remains visible.")
                << "malformed case " << malformed;
            EXPECT_EQ(serialized.find("PRIVATE LOOK FALLBACK SECRET"), std::string::npos)
                << "malformed case " << malformed;
            EXPECT_EQ(serialized.find("Private look secret name"), std::string::npos) << "malformed case " << malformed;
        }
    }
}

TEST_F(RuledBatchTest, SpectatorCannotReceiveTypedPrivateCardLookByForgedRoute)
{
    auto *spectator = new Server_Spectator(game, 3, userA, false, nullptr);
    insertParticipant(3, spectator);

    ruled::v1::RuledEventBatch batch;
    auto *typed = batch.add_events()->mutable_log();
    typed->set_text("Typed fallback must stay private.");
    typed->set_visible_to_player_id(spectator->getPlayerId());
    auto *look = typed->mutable_private_card_look();
    look->set_viewer_player_id(spectator->getPlayerId());
    look->add_external_card_names("Spectator-only forged name");

    auto *legacy = batch.add_events()->mutable_log();
    legacy->set_text("Legacy routed log remains visible.");
    legacy->set_visible_to_player_id(spectator->getPlayerId());

    for (auto *recipient :
         {static_cast<Server_AbstractParticipant *>(p1), static_cast<Server_AbstractParticipant *>(p2),
          static_cast<Server_AbstractParticipant *>(spectator)}) {
        const auto filtered = redactFor(batch, recipient);
        if (recipient == spectator) {
            ASSERT_EQ(filtered.events_size(), 1);
            ASSERT_TRUE(filtered.events(0).has_log());
            EXPECT_FALSE(filtered.events(0).log().has_private_card_look());
            EXPECT_EQ(filtered.events(0).log().text(), "Legacy routed log remains visible.");
            EXPECT_EQ(filtered.SerializeAsString().find("Typed fallback"), std::string::npos);
            EXPECT_EQ(filtered.SerializeAsString().find("Spectator-only forged name"), std::string::npos);
        } else {
            EXPECT_EQ(filtered.events_size(), 0);
        }
    }
}

TEST_F(RuledBatchTest, DiscardReplacementChoicesAndTopDeckOrderStayPrivateToTheOwner)
{
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    for (bool ordered : {false, true}) {
        ruled::v1::RuledEventBatch batch;
        auto *choice = batch.add_events()->mutable_resolution_choice_required();
        choice->set_deciding_player_id(1);
        choice->set_choice_kind(ruled::v1::CHOICE_KIND_PRIVATE_REPLACEMENT);
        choice->set_prompt_text(ordered ? "Order discarded cards, top of library first." : "Choose the discard destination.");
        choice->set_ordered(ordered);
        choice->add_candidate_object_ids(ordered ? 700 : 1);
        choice->add_candidate_object_ids(ordered ? 701 : 2);
        choice->add_candidate_names("Put Fiery Temper on the library");
        choice->add_candidate_names("Exile Fiery Temper with madness");
        const auto owner = redactFor(batch, p1);
        ASSERT_EQ(owner.events_size(), 1);
        EXPECT_EQ(owner.events(0).resolution_choice_required().candidate_object_ids_size(), 2);
        EXPECT_EQ(owner.events(0).resolution_choice_required().candidate_names_size(), 2);
        EXPECT_EQ(owner.events(0).resolution_choice_required().candidate_server_card_ids_size(), ordered ? 2 : 0);
        for (Server_AbstractParticipant *recipient : {static_cast<Server_AbstractParticipant *>(p2),
                                                     static_cast<Server_AbstractParticipant *>(spectator)}) {
            const auto other = redactFor(batch, recipient);
            ASSERT_EQ(other.events_size(), 1);
            const auto &waiting = other.events(0).resolution_choice_required();
            EXPECT_EQ(waiting.candidate_object_ids_size(), 0);
            EXPECT_EQ(waiting.candidate_names_size(), 0);
            EXPECT_EQ(waiting.candidate_card_ids_size(), 0);
            EXPECT_EQ(waiting.candidate_server_card_ids_size(), 0);
            EXPECT_EQ(waiting.prompt_text(), "Opponent is making a resolution choice.");
            EXPECT_EQ(other.SerializeAsString().find("Fiery Temper"), std::string::npos);
        }
    }
}

TEST_F(RuledBatchTest, GemstoneOpeningReconnectRestoresParkedReplacementAndPublicSource)
{
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch=response.mutable_batch();
    for (auto *player : {p1,p2}) {
        auto *opening=(*batch->mutable_legal_by_player())[player->getPlayerId()].mutable_opening();
        opening->set_stage(ruled::v1::OPENING_STAGE_HAND_ACTIONS);
        opening->set_deciding_player_id(p1->getPlayerId());
    }
    auto *choice=batch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
    choice->set_source_object_id(801);
    choice->set_prompt_text("Choose a replacement for Gemstone Caverns.");
    choice->add_candidate_object_ids(55);
    auto *reveal=batch->add_events()->mutable_active_public_reveal_snapshot()->add_reveals();
    reveal->set_reveal_id("opening:801:7:4"); reveal->set_source_object_id(801);
    reveal->set_source_zone_change_generation(7); reveal->set_zone_owner_player_id(p1->getPlayerId());
    reveal->set_source_zone(ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
    auto *card=reveal->add_cards(); card->set_object_id(801); card->set_zone_change_generation(7);
    card->set_card_id("gemstone_caverns"); card->set_card_name("Gemstone Caverns");
    updatePendingResolutionChoiceCache(response);
    for (auto *recipient : {p1,p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient,reconnect,true);
        const auto *container=dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container,nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto *pending=onlyResolutionChoice(restored);
        ASSERT_NE(pending,nullptr) << "an opening stage must not hide its parked replacement choice";
        EXPECT_EQ(pending->deciding_player_id(),p1->getPlayerId());
        // Replacement application IDs are public; private hand offers remain recipient-only.
        EXPECT_EQ(pending->candidate_object_ids_size(),1);
        ASSERT_EQ(restored.legal_by_player_size(),1);
        EXPECT_EQ(restored.legal_by_player().at(recipient->getPlayerId()).opening().stage(),ruled::v1::OPENING_STAGE_HAND_ACTIONS);
        EXPECT_TRUE(std::any_of(restored.events().begin(),restored.events().end(),[](const auto &event) {
            return event.has_active_public_reveal_snapshot() && event.active_public_reveal_snapshot().reveals_size()==1;
        }));
    }
}

TEST_F(RuledBatchTest, OpeningBattlefieldEntryPrivateReferencesRoundTripThroughPresentationIdentity)
{
    ruled::v1::RuledEventBatch batch;
    auto *opening=(*batch.mutable_legal_by_player())[p1->getPlayerId()].mutable_opening();
    opening->set_stage(ruled::v1::OPENING_STAGE_HAND_ACTIONS);
    opening->set_deciding_player_id(p1->getPlayerId()); opening->set_can_finish_hand_actions(true);
    auto *offerEntry=opening->add_battlefield_entries(); offerEntry->set_exiles_card_from_hand(true);
    auto *source=offerEntry->mutable_card(); source->set_hand_index(2);
    source->mutable_object()->set_object_id(801); source->mutable_object()->set_zone_change_generation(7);
    opening->add_exile_candidates()->CopyFrom(*source);
    auto *exile=opening->add_exile_candidates(); exile->set_hand_index(4);
    exile->mutable_object()->set_object_id(802); exile->mutable_object()->set_zone_change_generation(11);
    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto owner=redactFor(batch,p1);
    const auto other=redactFor(batch,p2);
    EXPECT_TRUE(other.legal_by_player().empty());
    const auto &offer=owner.legal_by_player().at(p1->getPlayerId()).opening();
    ASSERT_EQ(offer.battlefield_entries_size(),1);
    ASSERT_EQ(offer.exile_candidates_size(),2);
    EXPECT_EQ(offer.battlefield_entries(0).card().hand_index(),2u);
    EXPECT_TRUE(offer.battlefield_entries(0).exiles_card_from_hand());
    ruled::v1::RuledCommand command;
    command.mutable_begin_game_on_battlefield()->mutable_source()->CopyFrom(offer.battlefield_entries(0).card().object());
    command.mutable_begin_game_on_battlefield()->mutable_exile()->CopyFrom(offer.exile_candidates(1).object());
    auto unauthorized=command;
    EXPECT_FALSE(canonicalizeClientCommand(p2->getPlayerId(),unauthorized));
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(),command));
    EXPECT_EQ(command.begin_game_on_battlefield().source().object_id(),801u);
    EXPECT_EQ(command.begin_game_on_battlefield().source().zone_change_generation(),7u);
    EXPECT_EQ(command.begin_game_on_battlefield().exile().object_id(),802u);
    EXPECT_EQ(command.begin_game_on_battlefield().exile().zone_change_generation(),11u);
}

TEST_F(RuledBatchTest, CommandZoneCastSourceAndPublicBindingRoundTripThroughProjection)
{
    ruled::v1::RuledEventBatch batch;
    auto *binding = batch.add_events()->mutable_command_zone_object_map()->add_entries();
    binding->set_player_id(p1->getPlayerId());
    binding->set_engine_object_id(901);
    binding->set_server_card_id(17);
    auto *offer = (*batch.mutable_legal_by_player())[p1->getPlayerId()].add_zone_cast_actions();
    offer->set_source_zone(ruled::v1::CAST_SOURCE_ZONE_COMMAND);
    offer->set_object_id(901);
    offer->set_zone_change_generation(4);
    offer->set_card_name("Commander");
    offer->set_cost("{3}{G}");
    offer->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto projected = redactFor(batch, p1);
    ASSERT_EQ(projected.legal_by_player().at(p1->getPlayerId()).zone_cast_actions_size(), 1);
    const auto &action = projected.legal_by_player().at(p1->getPlayerId()).zone_cast_actions(0);
    const auto &mapped = projected.events(0).command_zone_object_map().entries(0);
    EXPECT_EQ(mapped.engine_object_id(), action.object_id());
    EXPECT_EQ(mapped.server_card_id(), 17);
    EXPECT_TRUE(redactFor(batch, p2).legal_by_player().empty());
    ruled::v1::RuledCommand command;
    auto *cast = command.mutable_cast_spell();
    cast->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    cast->mutable_source()->set_command_zone_object_id(action.object_id());
    cast->mutable_source()->set_expected_zone_change_generation(action.zone_change_generation());
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
    EXPECT_EQ(command.cast_spell().source().command_zone_object_id(), 901u);
    EXPECT_EQ(command.cast_spell().source().expected_zone_change_generation(), 4u);
}

TEST_F(RuledBatchTest, CommanderStaysInCommandZoneUntilTheExactCardIsCast)
{
    seedCardCatalog({"Grizzly Bears"});
    auto *zone = new Server_CardZone(p1, ZoneNames::COMMAND, false, ServerInfo_Zone::PublicZone);
    p1->addZone(zone);
    auto *first = new Server_Card({"Grizzly Bears", "print-one"}, p1->newCardId(), 0, 0);
    auto *second = new Server_Card({"Grizzly Bears", "print-two"}, p1->newCardId(), 0, 0);
    zone->insertCard(first, -1, 0);
    zone->insertCard(second, -1, 0);
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto view = buildPerPlayerView(p1, {}, {});
    view.add_command_zone_object_ids(901);
    view.add_command_zone_object_ids(902);
    *seed.mutable_batch()->add_events()->mutable_zone_view()->add_per_player() = view;
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    const auto originalOrder = zone->getCards();
    auto *stack = p1->getZones().value(ZoneNames::STACK);
    const int secondPhysicalId = second->getId();
    ruled::v1::RuledCommand begin;
    auto *announcement = begin.mutable_begin_spell_cast()->mutable_announcement();
    announcement->mutable_source()->set_command_zone_object_id(902);
    announcement->mutable_source()->set_expected_zone_change_generation(0);
    announcement->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    ruled::v1::IpcResponse begun;
    begun.set_ok(true);
    auto *pending = (*begun.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(77);
    pending->set_reserved_object_id(902);
    pending->mutable_announcement()->CopyFrom(*announcement);
    auto payingView = buildPerPlayerView(p1, {}, {});
    payingView.add_command_zone_object_ids(901);
    *begun.mutable_batch()->add_events()->mutable_zone_view()->add_per_player() = payingView;
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    ASSERT_TRUE(callBatchApply(begun).zoneViewApplied);
    EXPECT_EQ(zone->getCards(), originalOrder);
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_EQ(bindingFor(p1).commandZoneEngineOidToServerCardId.value(902, -1), secondPhysicalId);

    ruled::v1::RuledCommand cancel;
    cancel.mutable_cancel_spell_cast()->set_transaction_id(77);
    ruled::v1::IpcResponse cancelled;
    cancelled.set_ok(true);
    *cancelled.mutable_batch()->add_events()->mutable_zone_view()->add_per_player() = view;
    applyAcceptedCommandVisuals(p1->getPlayerId(), cancel, cancelled);
    ASSERT_TRUE(callBatchApply(cancelled).zoneViewApplied);
    EXPECT_EQ(zone->getCards(), originalOrder);
    EXPECT_TRUE(stack->getCards().isEmpty());
    EXPECT_EQ(second->getId(), secondPhysicalId);

    pending->set_transaction_id(78);
    applyAcceptedCommandVisuals(p1->getPlayerId(), begin, begun);
    ASSERT_TRUE(callBatchApply(begun).zoneViewApplied);
    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(78);
    ruled::v1::IpcResponse committed;
    committed.set_ok(true);
    auto *pushed = committed.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(902);
    pushed->set_card_id("grizzly_bears");
    *committed.mutable_batch()->add_events()->mutable_zone_view()->add_per_player() = payingView;
    applyAcceptedCommandVisuals(p1->getPlayerId(), commit, committed);
    ASSERT_TRUE(callBatchApply(committed).zoneViewApplied);
    EXPECT_EQ(zone->getCards(), (QList<Server_Card *>{first}));
    EXPECT_EQ(stack->getCards(), (QList<Server_Card *>{second}));
    EXPECT_EQ(boundStackServerCardId(902), second->getId());
    EXPECT_FALSE(bindingFor(p1).commandZoneEngineOidToServerCardId.contains(902));
    EXPECT_EQ(second->getCardRef().providerId, QString("print-two"));
}

TEST_F(RuledBatchTest, OpeningReconnectRestoresRemainingQuotaAndClearsOnCompletion)
{
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto &legal = (*batch->mutable_legal_by_player())[p1->getPlayerId()];
    auto *opening = legal.mutable_opening();
    opening->set_stage(ruled::v1::OPENING_STAGE_BOTTOM);
    opening->set_deciding_player_id(p1->getPlayerId());
    opening->set_mulligans_taken(2);
    opening->set_bottom_cards_remaining(1);
    legal.add_hand_actions()->set_kind(ruled::v1::HAND_ACTION_OPENING_BOTTOM);
    auto &waiting = (*batch->mutable_legal_by_player())[p2->getPlayerId()];
    waiting.mutable_opening()->set_stage(ruled::v1::OPENING_STAGE_BOTTOM);
    waiting.mutable_opening()->set_deciding_player_id(p1->getPlayerId());
    updatePendingResolutionChoiceCache(response);
    ruled::v1::IpcResponse preview;
    preview.set_ok(true);
    preview.mutable_batch()->add_events()->mutable_attackers_preview();
    game->ruled()->broadcastRuledResponse(preview, false);
    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient, reconnect, true);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        ASSERT_EQ(restored.legal_by_player_size(), 1);
        const auto &own = restored.legal_by_player().at(recipient->getPlayerId());
        EXPECT_EQ(own.SerializeAsString(), batch->legal_by_player().at(recipient->getPlayerId()).SerializeAsString());
    }
    game->ruled()->resetForNewGame();
    ResponseContainer reset(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, reset);
    expectReconnectRestoresFaceDownMap(reset, p1->getPlayerId());
    updatePendingResolutionChoiceCache(response);
    response.mutable_batch()->clear_legal_by_player();
    updatePendingResolutionChoiceCache(response);
    ResponseContainer finished(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, finished);
    expectReconnectRestoresFaceDownMap(finished, p1->getPlayerId());
}

TEST_F(RuledBatchTest, KayaMixedZoneSpecialCastProjectsPhysicalHandIdentityOnlyToDecider)
{
    seedCardCatalog({"Lightning Bolt"});
    auto *hand = addCardToHand(p1, "Lightning Bolt");
    auto *grave = addCardToGraveyard(p1, "Lightning Bolt");
    auto *exile = addCardToExile(p1, "Lightning Bolt");
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    appendP1ZoneViewWithPrivateCards(seed, {{701u, "lightning_bolt"}}, {});
    auto *view = seed.mutable_batch()->mutable_events(0)->mutable_zone_view()->mutable_per_player(0);
    view->add_graveyard_object_ids(702u);
    view->add_exile_object_ids(703u);
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_source_object_id(900u);
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_SPECIAL_CAST);
    choice->set_prompt_text("You may cast a legendary spell from your hand, graveyard, or owned exile.");
    choice->set_min(0);
    choice->set_max(1);
    for (const auto zone : {ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND,
                           ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD,
                           ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_EXILE}) {
        choice->add_candidate_object_ids(701u + choice->candidate_object_ids_size());
        choice->add_candidate_card_ids("lightning_bolt");
        choice->add_candidate_names("Lightning Bolt");
        choice->add_candidate_source_zones(zone);
        choice->add_candidate_selectable(true);
    }
    auto *legal = &(*response.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()];
    legal->add_hand_actions()->set_cast_method(ruled::v1::CAST_METHOD_WITHOUT_MANA_COST);
    updatePendingResolutionChoiceCache(response);
    const auto own = redactFor(response.batch(), p1);
    const auto *ownChoice = onlyResolutionChoice(own);
    ASSERT_NE(ownChoice, nullptr);
    ASSERT_EQ(ownChoice->candidate_server_card_ids_size(), 3);
    EXPECT_EQ(ownChoice->candidate_server_card_ids(0), hand->getId());
    EXPECT_EQ(ownChoice->candidate_server_card_ids(1), grave->getId());
    EXPECT_EQ(ownChoice->candidate_server_card_ids(2), exile->getId());
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    for (auto *recipient : {p2, spectator}) {
    const auto other = redactFor(response.batch(), recipient);
    const auto *otherChoice = onlyResolutionChoice(other);
    ASSERT_NE(otherChoice, nullptr);
    EXPECT_EQ(otherChoice->candidate_object_ids_size(), 0);
    EXPECT_EQ(otherChoice->candidate_server_card_ids_size(), 0);
    EXPECT_EQ(otherChoice->candidate_source_zones_size(), 0);
    EXPECT_EQ(otherChoice->candidate_names_size(), 0);
    EXPECT_EQ(otherChoice->min(), 0u);
    EXPECT_EQ(otherChoice->max(), 1u);
    EXPECT_TRUE(other.legal_by_player().empty());
    auto empty = response.batch();
    auto *emptyChoice = empty.mutable_events(0)->mutable_resolution_choice_required();
    emptyChoice->clear_candidate_object_ids();
    emptyChoice->clear_candidate_card_ids();
    emptyChoice->clear_candidate_names();
    emptyChoice->clear_candidate_source_zones();
    emptyChoice->clear_candidate_selectable();
    emptyChoice->clear_candidate_server_card_ids();
    empty.clear_legal_by_player();
    const auto emptyProjection = redactFor(empty, recipient);
    ASSERT_NE(onlyResolutionChoice(emptyProjection), nullptr);
    EXPECT_EQ(onlyResolutionChoice(emptyProjection)->SerializeAsString(), otherChoice->SerializeAsString())
        << "Waiting observers cannot distinguish an empty private offer";
    ResponseContainer observerReconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(recipient, observerReconnect);
    ASSERT_FALSE(observerReconnect.getPostResponseQueue().isEmpty());
    const auto *observerContainer = dynamic_cast<const GameEventContainer *>(observerReconnect.getPostResponseQueue().last().second);
    ASSERT_NE(observerContainer, nullptr);
    ruled::v1::RuledEventBatch observerRestored;
    ASSERT_TRUE(observerRestored.ParseFromString(observerContainer->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *observerChoice = onlyResolutionChoice(observerRestored);
    ASSERT_NE(observerChoice, nullptr);
    EXPECT_EQ(observerChoice->candidate_object_ids_size(), 0);
    EXPECT_EQ(observerChoice->candidate_server_card_ids_size(), 0);
    EXPECT_EQ(observerChoice->candidate_source_zones_size(), 0);
    EXPECT_TRUE(observerRestored.legal_by_player().empty());
    }
    ResponseContainer reconnect(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, reconnect);
    ASSERT_FALSE(reconnect.getPostResponseQueue().isEmpty());
    const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
    ASSERT_NE(container, nullptr);
    ruled::v1::RuledEventBatch restored;
    ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
    const auto *restoredChoice = onlyResolutionChoice(restored);
    ASSERT_NE(restoredChoice, nullptr);
    ASSERT_EQ(restoredChoice->candidate_server_card_ids_size(), 3);
    EXPECT_EQ(restoredChoice->candidate_server_card_ids(0), hand->getId());
    EXPECT_EQ(restoredChoice->candidate_source_zones(0), ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_HAND);
}

TEST_F(RuledBatchTest, KayaReservedSpellBindsItsExactPhysicalCardBesideAnOlderDuplicate)
{
    seedCardCatalog({"Lightning Bolt"});
    auto *older = addCardToStack(p1, "Lightning Bolt");
    auto *reserved = addCardToStack(p1, "Lightning Bolt");
    seedPendingCastVisualForTest(70, 702u, reserved, p1->getPlayerId(), p1->getPlayerId(),
                                ZoneNames::EXILE, 0, 0, {});
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *pushed = response.mutable_batch()->add_events()->mutable_stack_pushed();
    pushed->set_object_id(702u);
    pushed->set_card_id("lightning_bolt");
    pushed->set_description("Lightning Bolt");
    callBatchApply(response);
    EXPECT_NE(older->getId(), reserved->getId());
    EXPECT_EQ(boundStackServerCardId(702u), reserved->getId());
}

TEST_F(RuledBatchTest, SpecialCastReconnectRestoresExactOfferAndRecipientLegalActions)
{
    ruled::v1::IpcResponse seed;
    auto *view = seed.mutable_batch()->add_events()->mutable_zone_view()->add_per_player();
    view->set_player_id(p1->getPlayerId());
    auto *mountain = view->add_battlefield_objects();
    mountain->set_object_id(700); mountain->set_card_id("mountain");
    updatePendingResolutionChoiceCache(seed);
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto *choice = batch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_SPECIAL_CAST);
    choice->set_source_object_id(901);
    choice->set_prompt_text("Cast Fiery Temper for its madness cost?");
    choice->add_candidate_object_ids(501);
    auto *offer = (*batch->mutable_legal_by_player())[p1->getPlayerId()].add_zone_cast_actions();
    offer->set_object_id(501); offer->set_zone_change_generation(8);
    offer->set_cast_method(ruled::v1::CAST_METHOD_MADNESS); offer->set_casting_permission_id(901);
    offer->set_source_zone(ruled::v1::CAST_SOURCE_ZONE_EXILE); offer->set_cost("{R}");
    offer->set_needs_target(true);
    auto *unchanged = batch->add_events()->mutable_zone_view();
    unchanged->set_battlefields_unchanged(true);
    unchanged->add_per_player()->set_player_id(p1->getPlayerId());
    updatePendingResolutionChoiceCache(response);
    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient, reconnect, true);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto *restoredChoice = onlyResolutionChoice(restored);
        ASSERT_NE(restoredChoice, nullptr);
        EXPECT_EQ(restoredChoice->choice_kind(), ruled::v1::CHOICE_KIND_SPECIAL_CAST);
        const auto restoredView = std::find_if(restored.events().begin(), restored.events().end(), [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(restoredView, restored.events().end());
        EXPECT_FALSE(restoredView->zone_view().battlefields_unchanged());
        ASSERT_EQ(restoredView->zone_view().per_player(0).battlefield_objects_size(), 1);
        EXPECT_EQ(restoredView->zone_view().per_player(0).battlefield_objects(0).object_id(), 700u);
        if (recipient == p1) {
            ASSERT_TRUE(restored.legal_by_player().contains(p1->getPlayerId()));
            ASSERT_EQ(restored.legal_by_player().at(p1->getPlayerId()).zone_cast_actions_size(), 1);
            EXPECT_EQ(restored.legal_by_player().at(p1->getPlayerId()).zone_cast_actions(0).SerializeAsString(), offer->SerializeAsString());
        } else EXPECT_FALSE(restored.legal_by_player().contains(p1->getPlayerId()));
    }
}

TEST_F(RuledBatchTest, PendingSpellCastReconnectRestoresOnlyTheCastersPrivateTransaction)
{
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto p1View = buildPerPlayerView(p1, {700u}, {false});
    p1View.set_private_zones_unchanged(true);
    *seedView->add_per_player() = p1View;
    auto p2View = buildPerPlayerView(p2, {}, {});
    p2View.set_private_zones_unchanged(true);
    *seedView->add_per_player() = p2View;
    updatePendingResolutionChoiceCache(seed);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto *pending =
        (*batch->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(77u);
    pending->set_reserved_object_id(901u);
    pending->set_locked_total_cost("{1}{R}");
    pending->mutable_announcement()->mutable_source()->set_hand_index(0u);
    pending->mutable_announcement()->set_cast_method(ruled::v1::CAST_METHOD_WITHOUT_MANA_COST);
    pending->mutable_payment_preview()->set_valid(true);
    pending->mutable_payment_preview()->set_remaining_cost("{1}{R}");
    auto *mana = batch->add_events()->mutable_mana_pool_updated();
    mana->set_player_id(p1->getPlayerId());
    mana->set_r(1u);
    updatePendingResolutionChoiceCache(response);

    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient, reconnect, true);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto restoredView = std::find_if(restored.events().begin(), restored.events().end(),
                                               [](const auto &event) { return event.has_zone_view(); });
        ASSERT_NE(restoredView, restored.events().end());
        const auto restoredMana = std::find_if(restored.events().begin(), restored.events().end(),
                                               [](const auto &event) { return event.has_mana_pool_updated(); });
        ASSERT_NE(restoredMana, restored.events().end());
        EXPECT_EQ(restoredMana->mana_pool_updated().r(), 1u);
        if (recipient == p1) {
            ASSERT_TRUE(restored.legal_by_player().contains(p1->getPlayerId()));
            const auto &own = restored.legal_by_player().at(p1->getPlayerId());
            ASSERT_TRUE(own.has_pending_spell_cast());
            EXPECT_EQ(own.pending_spell_cast().transaction_id(), 77u);
            EXPECT_EQ(own.pending_spell_cast().announcement().cast_method(), ruled::v1::CAST_METHOD_WITHOUT_MANA_COST);
            EXPECT_EQ(own.pending_spell_cast().locked_total_cost(), "{1}{R}");
        } else {
            EXPECT_TRUE(restored.legal_by_player().empty());
            EXPECT_EQ(restored.SerializeAsString().find("{1}{R}"), std::string::npos);
        }
    }

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    (*completed.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()];
    updatePendingResolutionChoiceCache(completed);
    ResponseContainer afterCompletion(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, afterCompletion);
    expectReconnectRestoresFaceDownMap(afterCompletion, p1->getPlayerId());
}

TEST_F(RuledBatchTest, PendingAttackDeclarationReconnectRestoresOnlyThePayersPrivateTransaction)
{
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
    *seedView->add_per_player() = buildPerPlayerView(p1, {700u}, {false});
    *seedView->add_per_player() = buildPerPlayerView(p2, {}, {});
    updatePendingResolutionChoiceCache(seed);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto &actions = (*batch->mutable_legal_by_player())[p1->getPlayerId()];
    auto *pending = actions.mutable_pending_attack_declaration();
    pending->set_transaction_id(88u);
    pending->set_revision(3u);
    pending->set_attacking_player_id(p1->getPlayerId());
    pending->set_generic_mana_cost(2u);
    pending->mutable_payment_preview()->set_valid(true);
    pending->mutable_payment_preview()->set_remaining_cost("{2}");
    auto *receipt = pending->add_mana_ability_undo_options();
    receipt->set_activation_command_index(27u);
    receipt->set_source_object_id(700u);
    receipt->set_source_label("Mana creature");
    receipt->set_reversible(true);
    auto *mana = batch->add_events()->mutable_mana_pool_updated();
    mana->set_player_id(p1->getPlayerId());
    mana->set_g(1u);
    updatePendingResolutionChoiceCache(response);

    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient, reconnect, true);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
        const auto *container =
            dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        if (recipient == p1) {
            ASSERT_TRUE(restored.legal_by_player().contains(p1->getPlayerId()));
            const auto &own = restored.legal_by_player().at(p1->getPlayerId());
            ASSERT_TRUE(own.has_pending_attack_declaration());
            EXPECT_EQ(own.pending_attack_declaration().transaction_id(), 88u);
            EXPECT_EQ(own.pending_attack_declaration().generic_mana_cost(), 2u);
            ASSERT_EQ(own.pending_attack_declaration().mana_ability_undo_options_size(), 1);
            EXPECT_EQ(own.pending_attack_declaration().mana_ability_undo_options(0).activation_command_index(), 27u);
        } else {
            EXPECT_TRUE(restored.legal_by_player().empty());
            EXPECT_EQ(restored.SerializeAsString().find("Mana creature"), std::string::npos);
        }
    }

    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    (*completed.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()];
    updatePendingResolutionChoiceCache(completed);
    ResponseContainer afterCompletion(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, afterCompletion);
    expectReconnectRestoresFaceDownMap(afterCompletion, p1->getPlayerId());
}

TEST_F(RuledBatchTest, PendingAbilityActivationReconnectRetainsPublicStageAndOnlyEachSeatsOffers)
{
    for (const auto stage : {ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION,
                             ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT}) {
        ruled::v1::IpcResponse seed;
        seed.set_ok(true);
        auto *seedView = seed.mutable_batch()->add_events()->mutable_zone_view();
        *seedView->add_per_player() = buildPerPlayerView(p1, {700u, 701u}, {false, false});
        *seedView->add_per_player() = buildPerPlayerView(p2, {702u}, {false});
        updatePendingResolutionChoiceCache(seed);

        ruled::v1::IpcResponse response;
        response.set_ok(true);
        auto *batch = response.mutable_batch();
        for (Server_Player *seat : {p1, p2}) {
            auto *pending = (*batch->mutable_legal_by_player())[seat->getPlayerId()].mutable_pending_ability_activation();
            pending->set_transaction_id(77u);
            pending->set_can_cancel(stage == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT && seat == p1);
            pending->set_revision(2u);
            pending->set_stage(stage);
            pending->set_source_object_id(700u);
            pending->set_source_zone_change_generation(4u);
            pending->set_actor_player_id(p1->getPlayerId());
            pending->set_deciding_player_id(stage == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT
                                               ? p1->getPlayerId() : p2->getPlayerId());
            pending->set_chosen_opponent_id(p2->getPlayerId());
            pending->set_reserved_object_id(901u);
            auto *own = pending->add_announced_targets();
            own->set_object_id(701u);
            own->set_zone_change_generation(5u);
            own->set_group_index(0u);
            if (stage == ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION && seat == p2) {
                auto *candidate = pending->add_target_candidates();
                candidate->set_object_id(702u);
                candidate->set_zone_change_generation(6u);
                candidate->set_group_index(1u);
                pending->mutable_target_group()->add_valid_permanent_ids(702u);
                pending->mutable_target_group()->set_chosen_by_opponent(true);
            } else if (stage == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT && seat == p1) {
                pending->set_locked_total_cost("{3}");
                pending->mutable_payment_preview()->set_valid(true);
                pending->mutable_payment_preview()->set_remaining_cost("{3}");
                pending->add_eligible_restricted_mana_group_ids(12u);
            }
        }
        auto *mana = batch->add_events()->mutable_mana_pool_updated();
        mana->set_player_id(p1->getPlayerId());
        mana->set_c(3u);
        updatePendingResolutionChoiceCache(response);
        for (Server_Player *recipient : {p1, p2}) {
            ResponseContainer reconnect(-1);
            game->createGameJoinedEvent(recipient, reconnect, true);
            ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
            const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
            ASSERT_NE(container, nullptr);
            ruled::v1::RuledEventBatch restored;
            ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
            ASSERT_EQ(restored.legal_by_player().size(), 1u);
            const auto &pending = restored.legal_by_player().at(recipient->getPlayerId()).pending_ability_activation();
            EXPECT_EQ(pending.transaction_id(), 77u);
            EXPECT_EQ(pending.can_cancel(), stage == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT && recipient == p1);
            EXPECT_EQ(pending.stage(), stage);
            EXPECT_EQ(pending.announced_targets(0).object_id(), 701u);
            EXPECT_EQ(pending.target_candidates_size(), stage == ruled::v1::ABILITY_ACTIVATION_STAGE_TARGET_SELECTION && recipient == p2 ? 1 : 0);
            EXPECT_EQ(pending.has_payment_preview(), stage == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT && recipient == p1);
            EXPECT_EQ(pending.eligible_restricted_mana_group_ids_size(), stage == ruled::v1::ABILITY_ACTIVATION_STAGE_PAYMENT && recipient == p1 ? 1 : 0);
            EXPECT_TRUE(std::any_of(restored.events().begin(), restored.events().end(), [](const auto &event) { return event.has_zone_view(); }));
            EXPECT_TRUE(std::any_of(restored.events().begin(), restored.events().end(), [](const auto &event) { return event.has_mana_pool_updated(); }));
        }
    }
    ruled::v1::IpcResponse completed;
    completed.set_ok(true);
    (*completed.mutable_batch()->mutable_legal_by_player())[p1->getPlayerId()];
    updatePendingResolutionChoiceCache(completed);
    ResponseContainer afterCompletion(-1);
    game->ruled()->enqueuePendingResolutionChoiceForParticipant(p1, afterCompletion);
    expectReconnectRestoresFaceDownMap(afterCompletion, p1->getPlayerId());
}

TEST_F(RuledBatchTest, DamageReplacementChoiceDuringSpellPaymentRestoresAlongsideCastOnReconnect)
{
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *batch = response.mutable_batch();
    auto *choice = batch->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
    choice->set_prompt_text("Choose a damage prevention effect.");
    choice->add_candidate_object_ids(8123u);
    auto *option = choice->add_replacement_options();
    option->set_application_id(8123u);
    option->set_source_card_name("Healing Salve");
    option->set_effect_summary("Prevent the next damage");
    option->set_source_object_id(101u);
    option->set_source_zone_change_generation(9u);

    auto *pending = (*batch->mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_spell_cast();
    pending->set_transaction_id(78u);
    pending->set_reserved_object_id(902u);
    pending->set_locked_total_cost("{G}");
    pending->mutable_announcement()->mutable_source()->set_hand_index(0u);
    pending->mutable_payment_preview()->set_valid(true);
    pending->mutable_payment_preview()->set_remaining_cost("{G}");
    auto *mana = batch->add_events()->mutable_mana_pool_updated();
    mana->set_player_id(p1->getPlayerId());
    mana->set_g(1u);
    updatePendingResolutionChoiceCache(response);

    for (Server_Player *recipient : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(recipient, reconnect, true);
        ASSERT_EQ(reconnect.getPostResponseQueue().size(), 3);
        const auto *container =
            dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));

        const auto restoredChoice =
            std::find_if(restored.events().begin(), restored.events().end(),
                         [](const auto &event) { return event.has_resolution_choice_required(); });
        ASSERT_NE(restoredChoice, restored.events().end())
            << "the reconnect snapshot must restore the damage decision with spell payment";
        EXPECT_EQ(restoredChoice->resolution_choice_required().choice_kind(),
                  ruled::v1::CHOICE_KIND_REPLACEMENT_EFFECT);
        ASSERT_EQ(restoredChoice->resolution_choice_required().replacement_options_size(), 1);
        EXPECT_EQ(restoredChoice->resolution_choice_required().replacement_options(0).application_id(), 8123u);

        if (recipient == p1) {
            ASSERT_TRUE(restored.legal_by_player().contains(p1->getPlayerId()));
            const auto &own = restored.legal_by_player().at(p1->getPlayerId());
            ASSERT_TRUE(own.has_pending_spell_cast());
            EXPECT_EQ(own.pending_spell_cast().transaction_id(), 78u);
        } else {
            EXPECT_TRUE(restored.legal_by_player().empty());
            EXPECT_EQ(restored.SerializeAsString().find("{G}"), std::string::npos);
        }
    }
}

TEST_F(RuledBatchTest, ResolvingAbilityCannotBindOrMoveAnIdenticallyNamedPhysicalSpell)
{
    seedCardCatalog({"Fiery Temper"});
    Server_Card *spell = addCardToHand(p1, QStringLiteral("Fiery Temper"));
    auto *hand = p1->getZones().value(ZoneNames::HAND);
    auto *stack = p1->getZones().value(ZoneNames::STACK);
    hand->removeCard(spell); stack->insertCard(spell, -1, 0);
    bindStackObject(900u, spell, p1->getPlayerId(), QStringLiteral("Fiery Temper"));
    for (bool triggered : {true, false}) {
        ruled::v1::IpcResponse response;
        response.set_ok(true);
        auto *push = response.mutable_batch()->add_events()->mutable_stack_pushed();
        push->set_object_id(901u); push->set_description("Fiery Temper"); push->set_is_triggered(triggered);
        auto *resolved = response.mutable_batch()->add_events()->mutable_stack_resolved();
        resolved->set_object_id(901u); resolved->set_destination(ruled::v1::STACK_RESOLVE_DESTINATION_GRAVEYARD);
        callBatchApply(response);
        EXPECT_EQ(spell->getZone(), stack);
        EXPECT_EQ(stack->getCards().size(), 1);
    }
    ruled::v1::IpcResponse spellResponse;
    spellResponse.set_ok(true);
    auto *resolved = spellResponse.mutable_batch()->add_events()->mutable_stack_resolved();
    resolved->set_object_id(900u); resolved->set_destination(ruled::v1::STACK_RESOLVE_DESTINATION_GRAVEYARD);
    callBatchApply(spellResponse);
    EXPECT_EQ(spell->getZone(), p1->getZones().value(ZoneNames::GRAVE));
}

TEST_F(RuledBatchTest, PrivateLibrarySelectionDoesNotDisclosePersistentObjectIdentity)
{
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    auto projectSelection = [&](quint32 selectedOid, Server_AbstractParticipant *recipient) {
        ruled::v1::RuledEventBatch batch;
        auto *choice = batch.add_events()->mutable_resolution_choice_required();
        choice->set_deciding_player_id(p1->getPlayerId());
        choice->set_choice_kind(ruled::v1::CHOICE_KIND_LIBRARY_SEARCH);
        choice->set_min(1);
        choice->set_max(1);
        choice->add_candidate_object_ids(211u);
        choice->add_candidate_object_ids(212u);
        choice->add_candidate_card_ids("grizzly_bears");
        choice->add_candidate_card_ids("island");
        choice->add_candidate_names("Grizzly Bears");
        choice->add_candidate_names("Island");
        auto *move = batch.add_events()->mutable_permanent_moved();
        move->set_object_id(selectedOid);
        move->set_owner_player_id(p1->getPlayerId());
        move->set_controller_player_id(p1->getPlayerId());
        move->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
        move->set_card_id(selectedOid == 211u ? "grizzly_bears" : "island");
        return redactFor(batch, recipient);
    };
    for (Server_AbstractParticipant *recipient : {static_cast<Server_AbstractParticipant *>(p1),
                                                 static_cast<Server_AbstractParticipant *>(p2),
                                                 static_cast<Server_AbstractParticipant *>(spectator)}) {
        const auto bears = projectSelection(211u, recipient);
        const auto island = projectSelection(212u, recipient);
        ASSERT_EQ(bears.events_size(), 2);
        ASSERT_EQ(island.events_size(), 2);
        const int expectedCandidates = recipient == p1 ? 2 : 0;
        EXPECT_EQ(bears.events(0).resolution_choice_required().candidate_object_ids_size(), expectedCandidates);
        EXPECT_EQ(bears.events(0).resolution_choice_required().candidate_names_size(), expectedCandidates);
        EXPECT_TRUE(bears.events(1).permanent_moved().card_id().empty());
        EXPECT_EQ(bears.events(1).permanent_moved().object_id(), 0u);
        EXPECT_EQ(bears.SerializeAsString(), island.SerializeAsString())
            << "the private selected identity must not change the recipient projection";
    }
}

TEST_F(RuledBatchTest, PrivateLibraryMoveDoesNotPublishSelectedPhysicalPosition)
{
    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    p2->setUserInterface(p2Capture.get());
    auto *first = addCardToDeck(p1, "Grizzly Bears");
    auto *selected = addCardToDeck(p1, "Hill Giant");
    bindLibraryObject(p1, 211u, first);
    bindLibraryObject(p1, 212u, selected);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *move = response.mutable_batch()->add_events()->mutable_permanent_moved();
    move->set_object_id(212u);
    move->set_owner_player_id(p1->getPlayerId());
    move->set_controller_player_id(p1->getPlayerId());
    move->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
    move->set_card_id("hill_giant");
    callBatchApply(response);

    ASSERT_EQ(p1->getZones().value(ZoneNames::HAND)->getCards().last(), selected);
    EXPECT_EQ(p1->getZones().value(ZoneNames::DECK)->getCards().first(), first);
    const auto *ownerMove = lastMoveCard(*p1Capture);
    ASSERT_NE(ownerMove, nullptr);
    EXPECT_EQ(ownerMove->position(), 1);
    EXPECT_EQ(ownerMove->card_name(), "Hill Giant");
    EXPECT_EQ(ownerMove->new_card_id(), selected->getId());
    const auto *observerMove = lastMoveCard(*p2Capture);
    ASSERT_NE(observerMove, nullptr);
    EXPECT_EQ(observerMove->position(), 0)
        << "the opponent removes an anonymous library slot, not the selected physical position";
    EXPECT_FALSE(observerMove->has_card_name());
    EXPECT_EQ(observerMove->card_id(), -1);
    EXPECT_EQ(observerMove->new_card_id(), -1);
}

TEST_F(RuledBatchTest, PrivateLibraryMoveToFaceDownExileDoesNotPublishSourcePhysicalIdentity)
{
    p2Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p2->setUserInterface(p2Capture.get());
    auto *first = addCardToDeck(p1, "Grizzly Bears");
    auto *selected = addCardToDeck(p1, "Hill Giant");
    const int privateSourceId = selected->getId();
    bindLibraryObject(p1, 211u, first);
    bindLibraryObject(p1, 212u, selected);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *move = response.mutable_batch()->add_events()->mutable_permanent_moved();
    move->set_object_id(212u);
    move->set_owner_player_id(p1->getPlayerId());
    move->set_controller_player_id(p1->getPlayerId());
    move->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
    move->set_face_down(true);
    callBatchApply(response);

    ASSERT_EQ(p1->getZones().value(ZoneNames::EXILE)->getCards().first(), selected);
    const auto *observerMove = lastMoveCard(*p2Capture);
    ASSERT_NE(observerMove, nullptr);
    EXPECT_EQ(observerMove->position(), 0);
    EXPECT_EQ(observerMove->card_id(), -1);
    EXPECT_TRUE(observerMove->has_card_name());
    EXPECT_TRUE(observerMove->card_name().empty());
    EXPECT_FALSE(observerMove->has_new_card_provider_id());
    EXPECT_NE(observerMove->new_card_id(), privateSourceId);
    EXPECT_EQ(observerMove->new_card_id(), selected->getId());
}

TEST_F(RuledBatchTest, ConcealedLibraryToFaceDownExileDoesNotIdentifySourceToOwner)
{
    p1Capture = std::make_unique<CapturingTestUserInterface>(&server);
    p1->setUserInterface(p1Capture.get());
    auto *first = addCardToDeck(p1, "Grizzly Bears");
    auto *selected = addCardToDeck(p1, "Hill Giant");
    const int privateSourceId = selected->getId();
    bindLibraryObject(p1, 211u, first);
    bindLibraryObject(p1, 212u, selected);

    ruled::v1::IpcResponse response;
    response.set_ok(true);
    auto *move = response.mutable_batch()->add_events()->mutable_permanent_moved();
    move->set_object_id(212u);
    move->set_owner_player_id(p1->getPlayerId());
    move->set_controller_player_id(p2->getPlayerId());
    move->set_destination(ruled::v1::PermanentMoved::DESTINATION_EXILE);
    move->set_face_down(true);
    callBatchApply(response);

    ASSERT_EQ(p1->getZones().value(ZoneNames::EXILE)->getCards().first(), selected);
    const auto *ownerMove = lastMoveCard(*p1Capture);
    ASSERT_NE(ownerMove, nullptr);
    EXPECT_EQ(ownerMove->position(), 0);
    EXPECT_EQ(ownerMove->card_id(), -1);
    EXPECT_TRUE(ownerMove->has_card_name());
    EXPECT_TRUE(ownerMove->card_name().empty());
    EXPECT_FALSE(ownerMove->has_new_card_provider_id());
    EXPECT_NE(ownerMove->new_card_id(), privateSourceId);
    EXPECT_EQ(ownerMove->new_card_id(), selected->getId());
}

TEST_F(RuledBatchTest, ConcealedEmergenceUsesTrackableHandleAndRejectsRetiredIdentity)
{
    constexpr quint32 oid = 9802;
    ruled::v1::RuledEventBatch earlier;
    auto *before = earlier.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    before->set_object_id(oid);
    before->set_zone_change_generation(3);
    before->set_effective_display_name("Grizzly Bears");
    ASSERT_TRUE(prepareIdentityBatch(earlier));
    auto old = redactFor(earlier, p2);
    const auto oldHandle = old.events(0).zone_view().per_player(0).battlefield_objects(0).object_id();
    ASSERT_EQ(oldHandle, oid);

    ruled::v1::RuledEventBatch emerged;
    auto *departure = emerged.add_events()->mutable_permanent_moved();
    departure->set_object_id(oid);
    departure->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
    departure->set_object_id_publicly_observable(true);
    auto *boundary = emerged.add_events()->mutable_presentation_identity_break();
    boundary->set_object_id(oid);
    boundary->set_zone_change_generation(7);
    auto *after = emerged.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    after->set_object_id(oid);
    after->set_zone_change_generation(7);
    after->set_face_down(true);
    auto *map = emerged.add_events()->mutable_battlefield_object_map()->add_entries();
    map->set_engine_object_id(oid);
    map->set_server_card_id(91);
    auto *action = (*emerged.mutable_legal_by_player())[p2->getPlayerId()].add_permanent_actions();
    action->set_object_id(oid);
    action->set_zone_change_generation(7);
    ASSERT_TRUE(prepareIdentityBatch(emerged));
    const auto projected = redactFor(emerged, p2);
    ASSERT_EQ(projected.events_size(), 3);
    EXPECT_EQ(projected.events(0).permanent_moved().object_id(), oldHandle);
    const auto &faceDown = projected.events(1).zone_view().per_player(0).battlefield_objects(0);
    const quint32 newHandle = faceDown.object_id();
    EXPECT_NE(newHandle, oldHandle);
    EXPECT_NE(faceDown.zone_change_generation(), 7u);
    EXPECT_EQ(projected.events(2).battlefield_object_map().entries(0).engine_object_id(), newHandle);
    ASSERT_EQ(projected.legal_by_player().at(p2->getPlayerId()).permanent_actions_size(), 1);
    const auto &offer = projected.legal_by_player().at(p2->getPlayerId()).permanent_actions(0);
    EXPECT_EQ(offer.object_id(), newHandle);
    EXPECT_EQ(offer.zone_change_generation(), faceDown.zone_change_generation());

    ruled::v1::RuledCommand allowed;
    auto *command = allowed.mutable_execute_permanent_action();
    command->set_object_id(newHandle);
    command->set_expected_zone_change_generation(offer.zone_change_generation());
    ASSERT_TRUE(canonicalizeClientCommand(p2->getPlayerId(), allowed));
    EXPECT_EQ(allowed.execute_permanent_action().object_id(), oid);
    EXPECT_EQ(allowed.execute_permanent_action().expected_zone_change_generation(), 7u);
    ruled::v1::RuledCommand stale;
    stale.mutable_execute_permanent_action()->set_object_id(oldHandle);
    EXPECT_FALSE(canonicalizeClientCommand(p2->getPlayerId(), stale));
    ruled::v1::RuledCommand unissued;
    unissued.mutable_execute_permanent_action()->set_object_id(newHandle);
    EXPECT_FALSE(canonicalizeClientCommand(p1->getPlayerId(), unissued));

    // Historical trigger and reveal receipts retain the old incarnation, without making its
    // retired handle usable as an authenticated command again.
    ruled::v1::RuledEventBatch lki;
    auto *trigger = lki.add_events()->mutable_trigger_needs_target();
    trigger->set_source_permanent_id(oid);
    trigger->set_source_zone_change_generation(3);
    auto *reveal = lki.add_events()->mutable_cards_revealed();
    reveal->set_source_object_id(oid);
    reveal->set_source_zone_change_generation(3);
    reveal->set_reveal_id("stack:9802:cost:0");
    ASSERT_TRUE(prepareIdentityBatch(lki));
    const auto past = redactFor(lki, p2);
    ASSERT_EQ(past.events_size(), 2);
    EXPECT_EQ(past.events(0).trigger_needs_target().source_permanent_id(), oldHandle);
    EXPECT_EQ(past.events(1).cards_revealed().source_object_id(), oldHandle);
    EXPECT_NE(past.events(1).cards_revealed().reveal_id(), "stack:9802:cost:0");
    EXPECT_FALSE(canonicalizeClientCommand(p2->getPlayerId(), stale));

    // Repeated publication of a boundary preserves both sides of its original event ordering.
    ASSERT_TRUE(prepareIdentityBatch(emerged));
    const auto repeated = redactFor(emerged, p2);
    ASSERT_EQ(repeated.events_size(), 3);
    EXPECT_EQ(repeated.events(0).permanent_moved().object_id(), oldHandle);
    EXPECT_EQ(repeated.events(1).zone_view().per_player(0).battlefield_objects(0).object_id(), newHandle);

    resetPresentationIdentity();
    ruled::v1::RuledCommand afterReset;
    afterReset.mutable_execute_permanent_action()->set_object_id(newHandle);
    EXPECT_FALSE(canonicalizeClientCommand(p2->getPlayerId(), afterReset));
}

TEST_F(RuledBatchTest, FaceDownSnapshotsRequireSafeIncarnationProvenance)
{
    // Startup can contain a face-down object with no preceding marker: mint a private handle.
    ruled::v1::RuledEventBatch startup;
    auto *initial = startup.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    initial->set_object_id(11001);
    initial->set_zone_change_generation(7);
    initial->set_face_down(true);
    ASSERT_TRUE(prepareIdentityBatch(startup));
    const auto first = redactFor(startup, p2);
    const auto initialHandle = first.events(0).zone_view().per_player(0).battlefield_objects(0).object_id();
    EXPECT_NE(initialHandle, 11001u);
    ASSERT_TRUE(prepareIdentityBatch(startup));
    EXPECT_EQ(redactFor(startup, p2).events(0).zone_view().per_player(0).battlefield_objects(0).object_id(), initialHandle);

    // A visible permanent turned face down in place remains the same trackable object.
    ruled::v1::RuledEventBatch faceUp;
    auto *visible = faceUp.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    visible->set_object_id(11002);
    visible->set_zone_change_generation(2);
    ASSERT_TRUE(prepareIdentityBatch(faceUp));
    const quint32 visibleHandle = redactFor(faceUp, p2).events(0).zone_view().per_player(0).battlefield_objects(0).object_id();
    visible->set_face_down(true);
    ASSERT_TRUE(prepareIdentityBatch(faceUp));
    EXPECT_EQ(redactFor(faceUp, p2).events(0).zone_view().per_player(0).battlefield_objects(0).object_id(), visibleHandle);

    // A different incarnation without the required engine boundary is withheld.
    visible->set_zone_change_generation(3);
    EXPECT_FALSE(prepareIdentityBatch(faceUp));

    // A startup snapshot cannot retroactively associate an earlier event with its hidden card.
    ruled::v1::RuledEventBatch ambiguous;
    auto *prior = ambiguous.add_events()->mutable_permanent_moved();
    prior->set_object_id(11003);
    auto *later = ambiguous.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    later->set_object_id(11003);
    later->set_zone_change_generation(1);
    later->set_face_down(true);
    EXPECT_FALSE(prepareIdentityBatch(ambiguous));
}

TEST_F(RuledBatchTest, MultipleEmergencesInOneBatchUseEachEventTimeEpoch)
{
    constexpr quint32 oid = 11020;
    ruled::v1::RuledEventBatch initial;
    auto *first = initial.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    first->set_object_id(oid);
    first->set_zone_change_generation(1);
    ASSERT_TRUE(prepareIdentityBatch(initial));
    const quint32 original = redactFor(initial, p2).events(0).zone_view().per_player(0).battlefield_objects(0).object_id();

    ruled::v1::RuledEventBatch batch;
    auto addDeparture = [&] {
        auto *move = batch.add_events()->mutable_permanent_moved();
        move->set_object_id(oid);
        move->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
        move->set_object_id_publicly_observable(true);
    };
    auto addEmergence = [&](quint64 generation) {
        auto *boundary = batch.add_events()->mutable_presentation_identity_break();
        boundary->set_object_id(oid);
        boundary->set_zone_change_generation(generation);
        auto *object = batch.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
        object->set_object_id(oid);
        object->set_zone_change_generation(generation);
        object->set_face_down(true);
    };
    addDeparture();
    addEmergence(2);
    addDeparture();
    addEmergence(4);
    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto projected = redactFor(batch, p2);
    ASSERT_EQ(projected.events_size(), 4);
    const quint32 middle = projected.events(1).zone_view().per_player(0).battlefield_objects(0).object_id();
    const quint32 current = projected.events(3).zone_view().per_player(0).battlefield_objects(0).object_id();
    EXPECT_EQ(projected.events(0).permanent_moved().object_id(), original);
    EXPECT_EQ(projected.events(2).permanent_moved().object_id(), middle);
    EXPECT_NE(original, middle);
    EXPECT_NE(middle, current);
    EXPECT_NE(original, current);

    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto repeated = redactFor(batch, p2);
    ASSERT_EQ(repeated.events_size(), 4);
    EXPECT_EQ(repeated.events(0).permanent_moved().object_id(), original);
    EXPECT_EQ(repeated.events(1).zone_view().per_player(0).battlefield_objects(0).object_id(), middle);
    EXPECT_EQ(repeated.events(2).permanent_moved().object_id(), middle);
    EXPECT_EQ(repeated.events(3).zone_view().per_player(0).battlefield_objects(0).object_id(), current);
    ruled::v1::RuledCommand stale;
    stale.mutable_execute_permanent_action()->set_object_id(middle);
    EXPECT_FALSE(canonicalizeClientCommand(p2->getPlayerId(), stale));
}

TEST_F(RuledBatchTest, AliasedPackedMapsMixedTargetsAndCombatEdgesRoundTrip)
{
    constexpr quint32 attackerId = 11040;
    constexpr quint32 defenderId = 11041;
    constexpr quint64 attackerGeneration = 7;
    constexpr quint64 defenderGeneration = 9;
    const quint32 playerId = static_cast<quint32>(p1->getPlayerId());
    ruled::v1::RuledEventBatch batch;
    for (const auto &[id, generation] : {std::pair<quint32, quint64>{attackerId, attackerGeneration},
                                         {defenderId, defenderGeneration}}) {
        auto *marker = batch.add_events()->mutable_presentation_identity_break();
        marker->set_object_id(id);
        marker->set_zone_change_generation(generation);
    }
    auto *view = batch.add_events()->mutable_zone_view()->add_per_player();
    for (const auto &[id, generation] : {std::pair<quint32, quint64>{attackerId, attackerGeneration},
                                         {defenderId, defenderGeneration}}) {
        auto *card = view->add_battlefield_objects();
        card->set_object_id(id);
        card->set_zone_change_generation(generation);
        card->set_face_down(true);
    }
    auto &legal = (*batch.mutable_legal_by_player())[p2->getPlayerId()];
    const quint64 abilityKey = (quint64{attackerId} << 32) | 7u;
    const quint64 zoneKey = (quint64{defenderId} << 8) | 3u;
    const quint64 costKey = (quint64{attackerId} << 32) | 8u;
    const quint64 manaKey = (quint64{defenderId} << 32) | 9u;
    auto &abilityTargets = (*legal.mutable_valid_targets_by_ability())[abilityKey];
    abilityTargets.add_groups()->add_valid_permanent_ids(defenderId);
    auto *application = abilityTargets.add_targeting_cost_applications();
    auto *playerTarget = application->add_affected_targets();
    playerTarget->set_kind(ruled::v1::TARGET_REF_KIND_PLAYER);
    playerTarget->set_object_id(playerId);
    auto *objectTarget = application->add_affected_targets();
    objectTarget->set_kind(ruled::v1::TARGET_REF_KIND_PERMANENT);
    objectTarget->set_object_id(defenderId);
    (*legal.mutable_valid_targets_by_zone_object())[zoneKey].add_groups()->add_valid_stack_ids(attackerId);
    auto &costs = (*legal.mutable_cost_choices_by_ability())[costKey];
    auto *hand = costs.add_choices();
    hand->set_zone(ruled::v1::COST_CHOICE_ZONE_HAND);
    hand->add_candidate_ids(attackerId); // A numeric hand slot must never be interpreted as an object.
    auto *permanents = costs.add_choices();
    permanents->set_zone(ruled::v1::COST_CHOICE_ZONE_BATTLEFIELD);
    permanents->add_candidate_ids(defenderId);
    auto *costObject = permanents->add_candidate_objects()->mutable_object();
    costObject->set_object_id(defenderId);
    costObject->set_zone_change_generation(defenderGeneration);
    (*legal.mutable_mana_payment_by_ability())[manaKey].add_eligible_restricted_mana_group_ids(19);
    auto *objectEdge = legal.add_legal_attack_assignments();
    objectEdge->set_attacker_object_id(attackerId);
    objectEdge->set_attacker_zone_change_generation(attackerGeneration);
    objectEdge->mutable_defender()->set_kind(ruled::v1::TARGET_REF_KIND_PERMANENT);
    objectEdge->mutable_defender()->set_object_id(defenderId);
    objectEdge->mutable_defender()->set_expected_zone_change_generation(defenderGeneration);
    objectEdge->set_defender_zone_change_generation(defenderGeneration);
    objectEdge->set_defending_player_id(p1->getPlayerId());
    auto *playerEdge = legal.add_legal_attack_assignments();
    playerEdge->set_attacker_object_id(attackerId);
    playerEdge->set_attacker_zone_change_generation(attackerGeneration);
    playerEdge->mutable_defender()->set_kind(ruled::v1::TARGET_REF_KIND_PLAYER);
    playerEdge->mutable_defender()->set_object_id(playerId);
    playerEdge->set_defending_player_id(p1->getPlayerId());
    auto *sentinelEdge = legal.add_legal_attack_assignments();
    sentinelEdge->set_attacker_object_id(attackerId);
    sentinelEdge->set_attacker_zone_change_generation(attackerGeneration);
    sentinelEdge->mutable_defender()->set_kind(ruled::v1::TARGET_REF_KIND_PERMANENT);
    sentinelEdge->mutable_defender()->set_expected_zone_change_generation(0);

    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto projected = redactFor(batch, p2);
    ASSERT_EQ(projected.events_size(), 1);
    const auto &cards = projected.events(0).zone_view().per_player(0).battlefield_objects();
    ASSERT_EQ(cards.size(), 2);
    const quint32 attacker = cards.Get(0).object_id();
    const quint32 defender = cards.Get(1).object_id();
    const quint64 attackerPresentedGeneration = cards.Get(0).zone_change_generation();
    const quint64 defenderPresentedGeneration = cards.Get(1).zone_change_generation();
    ASSERT_NE(attacker, attackerId);
    ASSERT_NE(defender, defenderId);
    ASSERT_NE(attacker, defender);
    ASSERT_TRUE(projected.legal_by_player().contains(p2->getPlayerId()));
    const auto &out = projected.legal_by_player().at(p2->getPlayerId());
    const quint64 mappedAbilityKey = (quint64{attacker} << 32) | 7u;
    const quint64 mappedZoneKey = (quint64{defender} << 8) | 3u;
    const quint64 mappedCostKey = (quint64{attacker} << 32) | 8u;
    const quint64 mappedManaKey = (quint64{defender} << 32) | 9u;
    ASSERT_TRUE(out.valid_targets_by_ability().contains(mappedAbilityKey));
    EXPECT_FALSE(out.valid_targets_by_ability().contains(abilityKey));
    const auto &targets = out.valid_targets_by_ability().at(mappedAbilityKey);
    ASSERT_EQ(targets.groups_size(), 1);
    EXPECT_EQ(targets.groups(0).valid_permanent_ids(0), defender);
    ASSERT_EQ(targets.targeting_cost_applications_size(), 1);
    ASSERT_EQ(targets.targeting_cost_applications(0).affected_targets_size(), 2);
    EXPECT_EQ(targets.targeting_cost_applications(0).affected_targets(0).object_id(), playerId);
    EXPECT_EQ(targets.targeting_cost_applications(0).affected_targets(1).object_id(), defender);
    ASSERT_TRUE(out.valid_targets_by_zone_object().contains(mappedZoneKey));
    EXPECT_FALSE(out.valid_targets_by_zone_object().contains(zoneKey));
    EXPECT_EQ(out.valid_targets_by_zone_object().at(mappedZoneKey).groups(0).valid_stack_ids(0), attacker);
    ASSERT_TRUE(out.cost_choices_by_ability().contains(mappedCostKey));
    EXPECT_FALSE(out.cost_choices_by_ability().contains(costKey));
    const auto &mappedCosts = out.cost_choices_by_ability().at(mappedCostKey);
    ASSERT_EQ(mappedCosts.choices_size(), 2);
    EXPECT_EQ(mappedCosts.choices(0).candidate_ids(0), attackerId);
    EXPECT_EQ(mappedCosts.choices(1).candidate_ids(0), defender);
    EXPECT_EQ(mappedCosts.choices(1).candidate_objects(0).object().object_id(), defender);
    EXPECT_EQ(mappedCosts.choices(1).candidate_objects(0).object().zone_change_generation(), defenderPresentedGeneration);
    ASSERT_TRUE(out.mana_payment_by_ability().contains(mappedManaKey));
    EXPECT_FALSE(out.mana_payment_by_ability().contains(manaKey));
    EXPECT_EQ(out.mana_payment_by_ability().at(mappedManaKey).eligible_restricted_mana_group_ids(0), 19u);

    ASSERT_EQ(out.legal_attack_assignments_size(), 3);
    const auto &objectOut = out.legal_attack_assignments(0);
    EXPECT_EQ(objectOut.attacker_object_id(), attacker);
    EXPECT_EQ(objectOut.attacker_zone_change_generation(), attackerPresentedGeneration);
    EXPECT_EQ(objectOut.defender().object_id(), defender);
    EXPECT_EQ(objectOut.defender().expected_zone_change_generation(), defenderPresentedGeneration);
    EXPECT_EQ(objectOut.defender_zone_change_generation(), defenderPresentedGeneration);
    const auto &playerOut = out.legal_attack_assignments(1);
    EXPECT_EQ(playerOut.defender().object_id(), playerId);
    EXPECT_EQ(playerOut.defender_zone_change_generation(), 0u);
    const auto &sentinelOut = out.legal_attack_assignments(2);
    EXPECT_EQ(sentinelOut.defender().object_id(), 0u);
    EXPECT_EQ(sentinelOut.defender().expected_zone_change_generation(), 0u);
    EXPECT_EQ(sentinelOut.defender_zone_change_generation(), 0u);

    ruled::v1::RuledCommand command;
    *command.mutable_declare_attackers()->mutable_assignments() = out.legal_attack_assignments();
    ASSERT_TRUE(canonicalizeClientCommand(p2->getPlayerId(), command));
    const auto &returnedObject = command.declare_attackers().assignments(0);
    EXPECT_EQ(returnedObject.attacker_object_id(), attackerId);
    EXPECT_EQ(returnedObject.attacker_zone_change_generation(), attackerGeneration);
    EXPECT_EQ(returnedObject.defender().object_id(), defenderId);
    EXPECT_EQ(returnedObject.defender().expected_zone_change_generation(), defenderGeneration);
    EXPECT_EQ(returnedObject.defender_zone_change_generation(), defenderGeneration);
    const auto &returnedPlayer = command.declare_attackers().assignments(1);
    EXPECT_EQ(returnedPlayer.attacker_object_id(), attackerId);
    EXPECT_EQ(returnedPlayer.attacker_zone_change_generation(), attackerGeneration);
    EXPECT_EQ(returnedPlayer.defender().object_id(), playerId);
    EXPECT_EQ(returnedPlayer.defender_zone_change_generation(), 0u);
    const auto &returnedSentinel = command.declare_attackers().assignments(2);
    EXPECT_EQ(returnedSentinel.defender().object_id(), 0u);
    EXPECT_EQ(returnedSentinel.defender().expected_zone_change_generation(), 0u);
    EXPECT_EQ(returnedSentinel.defender_zone_change_generation(), 0u);
}

TEST_F(RuledBatchTest, TargetRelationKeysProjectCandidatesAndKeepPlayerKeysForTheActorOnly)
{
    constexpr quint32 firstId = 11060;
    constexpr quint32 secondId = 11061;
    constexpr quint64 generation = 23;

    ruled::v1::RuledEventBatch batch;
    for (const quint32 id : {firstId, secondId}) {
        auto *boundary = batch.add_events()->mutable_presentation_identity_break();
        boundary->set_object_id(id);
        boundary->set_zone_change_generation(generation);
    }
    auto *view = batch.add_events()->mutable_zone_view();
    for (const auto &[player, id] : {std::pair{p1, firstId}, std::pair{p2, secondId}}) {
        auto *playerView = view->add_per_player();
        playerView->set_player_id(player->getPlayerId());
        auto *object = playerView->add_battlefield_objects();
        object->set_object_id(id);
        object->set_zone_change_generation(generation);
    }

    auto &legal = (*batch.mutable_legal_by_player())[p1->getPlayerId()];
    auto &targets = (*legal.mutable_valid_targets_by_hand_slot())[0];
    auto *group = targets.add_groups();
    group->set_min(2);
    group->set_max(2);
    auto *relation = group->mutable_relation();
    relation->set_mode(ruled::v1::TARGET_RELATION_MODE_ALL_DISTINCT);
    for (const auto &[player, id] : {std::pair{p1, firstId}, std::pair{p2, secondId}}) {
        group->add_valid_permanent_ids(id);
        auto *key = relation->add_keys();
        key->mutable_candidate()->set_kind(ruled::v1::TARGET_REF_KIND_PERMANENT);
        key->mutable_candidate()->set_object_id(id);
        key->set_key(static_cast<quint32>(player->getPlayerId()));
    }

    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto actorProjection = redactFor(batch, p1);
    ASSERT_TRUE(actorProjection.legal_by_player().contains(p1->getPlayerId()));
    const auto &projectedTargets =
        actorProjection.legal_by_player().at(p1->getPlayerId()).valid_targets_by_hand_slot().at(0);
    ASSERT_EQ(projectedTargets.groups_size(), 1);
    const auto &projected = projectedTargets.groups(0);
    ASSERT_TRUE(projected.has_relation());
    EXPECT_EQ(projected.relation().mode(), ruled::v1::TARGET_RELATION_MODE_ALL_DISTINCT);
    ASSERT_EQ(projected.relation().keys_size(), 2);
    ASSERT_EQ(projected.valid_permanent_ids_size(), 2);
    for (int i = 0; i < 2; ++i) {
        const auto &key = projected.relation().keys(i);
        EXPECT_EQ(key.candidate().object_id(), projected.valid_permanent_ids(i))
            << "a key names the same presented handle as the candidate it describes";
        EXPECT_NE(key.candidate().object_id(), i == 0 ? firstId : secondId);
        EXPECT_EQ(key.key(), static_cast<quint32>((i == 0 ? p1 : p2)->getPlayerId()))
            << "player keys are not object identities";
    }

    const auto observerProjection = redactFor(batch, p2);
    EXPECT_FALSE(observerProjection.legal_by_player().contains(p1->getPlayerId()));
}

TEST_F(RuledBatchTest, CombatDamageOffersNamePresentedCreaturesForTheirAssignerOnly)
{
    constexpr quint32 firstId = 11060;
    constexpr quint32 secondId = 11061;
    constexpr quint64 generation = 23;

    ruled::v1::RuledEventBatch batch;
    for (const quint32 id : {firstId, secondId}) {
        auto *boundary = batch.add_events()->mutable_presentation_identity_break();
        boundary->set_object_id(id);
        boundary->set_zone_change_generation(generation);
    }
    auto *view = batch.add_events()->mutable_zone_view();
    for (const auto &[player, id] : {std::pair{p1, firstId}, std::pair{p2, secondId}}) {
        auto *playerView = view->add_per_player();
        playerView->set_player_id(player->getPlayerId());
        auto *object = playerView->add_battlefield_objects();
        object->set_object_id(id);
        object->set_zone_change_generation(generation);
    }

    auto &legal = (*batch.mutable_legal_by_player())[p1->getPlayerId()];
    legal.add_selectable_attacker_ids(firstId);
    legal.add_banding_attacker_ids(firstId);
    legal.add_required_blocker_ids(secondId);
    auto *offer = legal.add_combat_damage_offers();
    offer->set_source_id(firstId);
    offer->set_total_damage(3);
    auto *recipient = offer->add_recipients();
    recipient->set_object_id(secondId);
    recipient->set_lethal_damage(2);

    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto actorProjection = redactFor(batch, p1);
    const auto &projected = actorProjection.legal_by_player().at(p1->getPlayerId());
    ASSERT_EQ(projected.combat_damage_offers_size(), 1);
    const auto &projectedOffer = projected.combat_damage_offers(0);
    EXPECT_EQ(projectedOffer.source_id(), projected.selectable_attacker_ids(0));
    EXPECT_EQ(projected.banding_attacker_ids(0), projected.selectable_attacker_ids(0));
    ASSERT_EQ(projectedOffer.recipients_size(), 1);
    EXPECT_EQ(projectedOffer.recipients(0).object_id(), projected.required_blocker_ids(0));
    EXPECT_EQ(projectedOffer.recipients(0).lethal_damage(), 2u);

    const auto otherProjection = redactFor(batch, p2);
    for (const auto &[player, actions] : otherProjection.legal_by_player()) {
        EXPECT_EQ(actions.combat_damage_offers_size(), 0) << player;
        EXPECT_EQ(actions.banding_attacker_ids_size(), 0) << player;
    }
}

TEST_F(RuledBatchTest, ActivatedAbilityModeOffersProjectPackedKeyAndTargetGenerationForActorOnly)
{
    constexpr quint32 sourceId = 11050;
    constexpr quint32 actorTargetId = 11051;
    constexpr quint32 opponentTargetId = 11052;
    constexpr quint64 sourceGeneration = 13;
    constexpr quint64 actorTargetGeneration = 17;
    constexpr quint64 opponentTargetGeneration = 19;
    const quint64 engineKey = (quint64{sourceId} << 32) | 1u;

    ruled::v1::RuledEventBatch batch;
    for (const auto &[id, generation] : {
             std::pair<quint32, quint64>{sourceId, sourceGeneration},
             {actorTargetId, actorTargetGeneration},
             {opponentTargetId, opponentTargetGeneration}}) {
        auto *boundary = batch.add_events()->mutable_presentation_identity_break();
        boundary->set_object_id(id);
        boundary->set_zone_change_generation(generation);
    }

    auto *view = batch.add_events()->mutable_zone_view();
    auto *actorView = view->add_per_player();
    actorView->set_player_id(p1->getPlayerId());
    auto *source = actorView->add_battlefield_objects();
    source->set_object_id(sourceId);
    source->set_zone_change_generation(sourceGeneration);
    auto *actorTarget = actorView->add_battlefield_objects();
    actorTarget->set_object_id(actorTargetId);
    actorTarget->set_zone_change_generation(actorTargetGeneration);
    auto *opponentView = view->add_per_player();
    opponentView->set_player_id(p2->getPlayerId());
    auto *opponentTarget = opponentView->add_battlefield_objects();
    opponentTarget->set_object_id(opponentTargetId);
    opponentTarget->set_zone_change_generation(opponentTargetGeneration);

    auto &legal = (*batch.mutable_legal_by_player())[p1->getPlayerId()];
    auto &modeOffers = (*legal.mutable_activated_ability_modes())[engineKey];
    modeOffers.set_min_modes(1);
    modeOffers.set_max_modes(1);
    auto *targetMode = modeOffers.add_modes();
    targetMode->set_mode_index(0);
    targetMode->set_selectable(true);
    targetMode->set_needs_target(true);
    auto *group = targetMode->mutable_targets()->add_groups();
    group->set_group_index(0);
    group->set_min(1);
    group->set_max(1);
    for (const auto &[id, generation] : {
             std::pair<quint32, quint64>{actorTargetId, actorTargetGeneration},
             {opponentTargetId, opponentTargetGeneration}}) {
        group->add_valid_permanent_ids(id);
        auto *candidate = group->add_valid_permanent_targets();
        candidate->set_object_id(id);
        candidate->set_zone_change_generation(generation);
    }
    auto *selfMode = modeOffers.add_modes();
    selfMode->set_mode_index(1);
    selfMode->set_selectable(true);

    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto actorProjection = redactFor(batch, p1);
    ASSERT_EQ(actorProjection.legal_by_player_size(), 1);
    ASSERT_TRUE(actorProjection.legal_by_player().contains(p1->getPlayerId()));
    const auto &actorLegal = actorProjection.legal_by_player().at(p1->getPlayerId());

    auto zoneViewEvent = std::find_if(actorProjection.events().begin(), actorProjection.events().end(),
                                      [](const auto &event) { return event.has_zone_view(); });
    ASSERT_NE(zoneViewEvent, actorProjection.events().end());
    const auto findPlayerView = [&](int playerId) -> const ruled::v1::RuledPerPlayerView * {
        for (const auto &playerView : zoneViewEvent->zone_view().per_player())
            if (playerView.player_id() == playerId)
                return &playerView;
        return nullptr;
    };
    const auto *projectedActorView = findPlayerView(p1->getPlayerId());
    const auto *projectedOpponentView = findPlayerView(p2->getPlayerId());
    ASSERT_NE(projectedActorView, nullptr);
    ASSERT_NE(projectedOpponentView, nullptr);
    ASSERT_EQ(projectedActorView->battlefield_objects_size(), 2);
    ASSERT_EQ(projectedOpponentView->battlefield_objects_size(), 1);
    const auto &projectedSource = projectedActorView->battlefield_objects(0);
    const auto &projectedActorTarget = projectedActorView->battlefield_objects(1);
    const auto &projectedOpponentTarget = projectedOpponentView->battlefield_objects(0);
    EXPECT_NE(projectedSource.object_id(), sourceId);
    EXPECT_NE(projectedActorTarget.object_id(), actorTargetId);
    EXPECT_NE(projectedOpponentTarget.object_id(), opponentTargetId);
    EXPECT_NE(projectedSource.zone_change_generation(), sourceGeneration);
    EXPECT_NE(projectedActorTarget.zone_change_generation(), actorTargetGeneration);
    EXPECT_NE(projectedOpponentTarget.zone_change_generation(), opponentTargetGeneration);

    const quint64 presentedKey = (quint64{projectedSource.object_id()} << 32) | 1u;
    EXPECT_TRUE(actorLegal.activated_ability_modes().contains(presentedKey))
        << "the activated-mode map key must use the same presented source handle as the battlefield view";
    EXPECT_FALSE(actorLegal.activated_ability_modes().contains(engineKey));
    const quint64 inspectKey = actorLegal.activated_ability_modes().contains(presentedKey) ? presentedKey : engineKey;
    ASSERT_TRUE(actorLegal.activated_ability_modes().contains(inspectKey));
    const auto &projectedModes = actorLegal.activated_ability_modes().at(inspectKey);
    ASSERT_EQ(projectedModes.min_modes(), 1u);
    ASSERT_EQ(projectedModes.max_modes(), 1u);
    ASSERT_EQ(projectedModes.modes_size(), 2);
    ASSERT_EQ(projectedModes.modes(0).targets().groups_size(), 1);
    const auto &projectedGroup = projectedModes.modes(0).targets().groups(0);
    ASSERT_EQ(projectedGroup.valid_permanent_ids_size(), 2);
    ASSERT_EQ(projectedGroup.valid_permanent_targets_size(), 2);
    for (int i = 0; i < projectedGroup.valid_permanent_targets_size(); ++i) {
        const auto &candidate = projectedGroup.valid_permanent_targets(i);
        const auto &expected = i == 0 ? projectedActorTarget : projectedOpponentTarget;
        EXPECT_EQ(projectedGroup.valid_permanent_ids(i), expected.object_id());
        EXPECT_EQ(candidate.object_id(), expected.object_id());
        EXPECT_EQ(candidate.zone_change_generation(), expected.zone_change_generation());
    }
    EXPECT_FALSE(projectedModes.modes(1).needs_target());
    EXPECT_EQ(projectedModes.modes(1).targets().groups_size(), 0);

    // The target receipt is copied from the actor's projected legal offer, then canonicalized
    // through the same relay path used for an inbound ActivateAbility command.
    ruled::v1::RuledCommand command;
    auto *activation = command.mutable_activate_ability();
    activation->set_source_object_id(projectedSource.object_id());
    activation->set_ability_index(1);
    activation->set_expected_zone_change_generation(projectedSource.zone_change_generation());
    auto *selectedMode = activation->add_selected_modes();
    selectedMode->set_mode_index(0);
    auto *selectedTarget = selectedMode->add_targets();
    selectedTarget->set_object_id(projectedGroup.valid_permanent_targets(0).object_id());
    selectedTarget->set_group_index(0);
    selectedTarget->set_kind(ruled::v1::TARGET_REF_KIND_PERMANENT);
    selectedTarget->set_expected_zone_change_generation(
        projectedGroup.valid_permanent_targets(0).zone_change_generation());
    EXPECT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
    EXPECT_EQ(command.activate_ability().source_object_id(), sourceId);
    EXPECT_EQ(command.activate_ability().expected_zone_change_generation(), sourceGeneration);
    ASSERT_EQ(command.activate_ability().selected_modes_size(), 1);
    ASSERT_EQ(command.activate_ability().selected_modes(0).targets_size(), 1);
    EXPECT_EQ(command.activate_ability().selected_modes(0).targets(0).object_id(), actorTargetId);
    EXPECT_EQ(command.activate_ability().selected_modes(0).targets(0).expected_zone_change_generation(),
              actorTargetGeneration);

    const auto opponentProjection = redactFor(batch, p2);
    EXPECT_TRUE(opponentProjection.legal_by_player().empty());
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    const auto spectatorProjection = redactFor(batch, spectator);
    EXPECT_TRUE(spectatorProjection.legal_by_player().empty());
}

TEST_F(RuledBatchTest, FaceDownExileSnapshotMustMatchPhysicalAndEngineProvenance)
{
    ruled::v1::RuledEventBatch batch;
    auto *player = batch.add_events()->mutable_zone_view()->add_per_player();
    player->add_exile_object_ids(11010);
    auto *physical = batch.add_events()->mutable_exile_object_map()->add_entries();
    physical->set_engine_object_id(11010);
    physical->set_server_card_id(12);
    physical->set_face_down(true);
    EXPECT_FALSE(prepareIdentityBatch(batch));
    auto *identity = player->add_presentation_face_down_exiles();
    identity->set_object_id(11010);
    identity->set_zone_change_generation(8);
    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto view = redactFor(batch, p2);
    ASSERT_EQ(view.events_size(), 2);
    const auto handle = view.events(0).zone_view().per_player(0).exile_object_ids(0);
    EXPECT_NE(handle, 11010u);
    EXPECT_EQ(view.events(1).exile_object_map().entries(0).engine_object_id(), handle);
    EXPECT_FALSE(view.events(1).exile_object_map().entries(0).face_down());
    EXPECT_EQ(view.events(0).zone_view().per_player(0).presentation_face_down_exiles_size(), 0);
}

TEST_F(RuledBatchTest, FaceDownExileHandlePreservesFormerControllerLookRightsButNotOwnerKnowledge)
{
    constexpr quint32 oid = 11025;
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    ruled::v1::RuledEventBatch publicBefore;
    auto *old = publicBefore.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    old->set_object_id(oid);
    old->set_zone_change_generation(2);
    ASSERT_TRUE(prepareIdentityBatch(publicBefore));
    for (Server_AbstractParticipant *viewer : {static_cast<Server_AbstractParticipant *>(p1),
                                               static_cast<Server_AbstractParticipant *>(p2),
                                               static_cast<Server_AbstractParticipant *>(spectator)}) {
        const auto projected = redactFor(publicBefore, viewer);
        EXPECT_EQ(projected.events(0).zone_view().per_player(0).battlefield_objects(0).object_id(), oid);
    }

    Server_Card *physical = addCardToExile(p1, "Island");
    physical->setFaceDown(true);
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *boundary = seed.mutable_batch()->add_events()->mutable_presentation_identity_break();
    boundary->set_object_id(oid);
    boundary->set_zone_change_generation(17);
    auto *view = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto ownerView = buildPerPlayerView(p1, {}, {});
    ownerView.add_exile_object_ids(oid);
    auto *provenance = ownerView.add_presentation_face_down_exiles();
    provenance->set_object_id(oid);
    provenance->set_zone_change_generation(17);
    auto viewerView = buildPerPlayerView(p2, {}, {});
    auto *hidden = viewerView.add_hideaway_exile_cards();
    hidden->set_object_id(oid);
    hidden->set_zone_change_generation(17);
    hidden->set_card_id("island");
    hidden->set_owner_player_id(p1->getPlayerId());
    *view->add_per_player() = ownerView;
    *view->add_per_player() = viewerView;
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    updatePendingResolutionChoiceCache(seed);
    ASSERT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, oid), physical);
    auto batch = seed.batch();
    const auto maps = appendedServerMaps();
    for (const auto &event : maps.events())
        batch.add_events()->CopyFrom(event);
    ASSERT_TRUE(prepareIdentityBatch(batch));
    quint32 newHandle = 0;
    for (Server_AbstractParticipant *viewer : {static_cast<Server_AbstractParticipant *>(p1),
                                               static_cast<Server_AbstractParticipant *>(p2),
                                               static_cast<Server_AbstractParticipant *>(spectator)}) {
        const auto projected = redactFor(batch, viewer);
        const ruled::v1::FaceDownObjectMap *faceMap = nullptr;
        const ruled::v1::ExileObjectMap *publicMap = nullptr;
        for (const auto &event : projected.events()) {
            if (event.has_face_down_object_map()) faceMap = &event.face_down_object_map();
            if (event.has_exile_object_map()) publicMap = &event.exile_object_map();
        }
        ASSERT_NE(faceMap, nullptr);
        ASSERT_NE(publicMap, nullptr);
        ASSERT_EQ(publicMap->entries_size(), 1);
        const quint32 handle = publicMap->entries(0).engine_object_id();
        EXPECT_NE(handle, oid);
        if (!newHandle) newHandle = handle;
        EXPECT_EQ(handle, newHandle);
        if (viewer == p2) {
            ASSERT_EQ(faceMap->entries_size(), 1);
            EXPECT_EQ(faceMap->entries(0).engine_object_id(), handle);
            EXPECT_NE(faceMap->entries(0).zone_change_generation(), 17u);
            EXPECT_EQ(faceMap->entries(0).server_card_id(), physical->getId());
            EXPECT_EQ(faceMap->entries(0).card_name(), "Island");
        } else {
            EXPECT_EQ(faceMap->entries_size(), 0);
        }
    }

    // A reconnect restores the former controller's same handle and look right, not the owner's.
    for (Server_Player *viewer : {p1, p2}) {
        ResponseContainer reconnect(-1);
        game->createGameJoinedEvent(viewer, reconnect, true);
        const auto *container = dynamic_cast<const GameEventContainer *>(reconnect.getPostResponseQueue().last().second);
        ASSERT_NE(container, nullptr);
        ruled::v1::RuledEventBatch restored;
        ASSERT_TRUE(restored.ParseFromString(container->event_list(0).GetExtension(Event_RuledPayload::ext).payload()));
        const auto faceMap = std::find_if(restored.events().begin(), restored.events().end(),
                                         [](const auto &event) { return event.has_face_down_object_map(); });
        ASSERT_NE(faceMap, restored.events().end());
        if (viewer == p2) {
            ASSERT_EQ(faceMap->face_down_object_map().entries_size(), 1);
            EXPECT_EQ(faceMap->face_down_object_map().entries(0).engine_object_id(), newHandle);
            EXPECT_EQ(faceMap->face_down_object_map().entries(0).card_name(), "Island");
        } else {
            EXPECT_EQ(faceMap->face_down_object_map().entries_size(), 0);
        }
    }
    EXPECT_EQ(bindingFor(p1).findExileCardByEngineOid(p1, oid), physical);
}

TEST_F(RuledBatchTest, UnvalidatedFaceDownMapAndUnknownFieldsFailClosedWithoutIssuingHandles)
{
    ruled::v1::RuledEventBatch unvalidated;
    auto *map = unvalidated.add_events()->mutable_face_down_object_map()->add_entries();
    map->set_engine_object_id(11030);
    map->set_zone_change_generation(3);
    EXPECT_FALSE(prepareIdentityBatch(unvalidated));

    ruled::v1::RuledEventBatch malformed;
    auto *object = malformed.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    object->set_object_id(11031);
    object->set_zone_change_generation(3);
    auto *later = malformed.add_events();
    later->mutable_phase_changed();
    later->GetReflection()->MutableUnknownFields(later)->AddVarint(500, 1);
    ASSERT_TRUE(prepareIdentityBatch(malformed));
    EXPECT_EQ(redactFor(malformed, p2).events_size(), 0);
    ruled::v1::RuledCommand guessed;
    guessed.mutable_execute_permanent_action()->set_object_id(11031);
    EXPECT_FALSE(canonicalizeClientCommand(p2->getPlayerId(), guessed));

    ruled::v1::RuledEventBatch unknownRoot;
    unknownRoot.GetReflection()->MutableUnknownFields(&unknownRoot)->AddVarint(500, 1);
    EXPECT_EQ(redactFor(unknownRoot, p2).events_size(), 0);
    ruled::v1::RuledEventBatch unknownPrompt;
    auto *prompt = unknownPrompt.mutable_resolution_prompt_state();
    prompt->set_active(true);
    prompt->GetReflection()->MutableUnknownFields(prompt)->AddVarint(500, 1);
    EXPECT_FALSE(redactFor(unknownPrompt, p2).has_resolution_prompt_state());
}

TEST_F(RuledBatchTest, PreparationStateCopyIdentityRequiresPairedOidAndGenerationPresence)
{
    constexpr quint32 copyOid = 11050u;
    constexpr quint32 subjectOid = 11051u;
    ruled::v1::RuledEventBatch seed;
    auto *knownCopy = seed.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    knownCopy->set_object_id(copyOid);
    knownCopy->set_zone_change_generation(0u);
    ASSERT_TRUE(prepareIdentityBatch(seed));
    const auto projectedSeed = redactFor(seed, p2);
    ASSERT_EQ(projectedSeed.events_size(), 1);
    ASSERT_TRUE(projectedSeed.events(0).has_zone_view());
    const quint32 knownCopyHandle =
        projectedSeed.events(0).zone_view().per_player(0).battlefield_objects(0).object_id();

    const auto makeBatch = [&](bool includeCopyOid, bool includeCopyGeneration) {
        ruled::v1::RuledEventBatch batch;
        auto *subject = batch.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
        subject->set_object_id(subjectOid);
        subject->set_zone_change_generation(1u);
        auto *preparation = subject->mutable_preparation();
        if (includeCopyOid)
            preparation->set_copy_object_id(copyOid);
        if (includeCopyGeneration)
            preparation->set_copy_zone_change_generation(0u);
        return batch;
    };

    auto absent = makeBatch(false, false);
    ASSERT_TRUE(prepareIdentityBatch(absent));
    const auto projectedAbsent = redactFor(absent, p2);
    ASSERT_EQ(projectedAbsent.events_size(), 1);
    const auto &absentPreparation = projectedAbsent.events(0).zone_view().per_player(0).battlefield_objects(0).preparation();
    EXPECT_FALSE(absentPreparation.has_copy_object_id());
    EXPECT_FALSE(absentPreparation.has_copy_zone_change_generation());

    auto bothPresent = makeBatch(true, true);
    ASSERT_TRUE(prepareIdentityBatch(bothPresent));
    const auto projectedBothPresent = redactFor(bothPresent, p2);
    ASSERT_EQ(projectedBothPresent.events_size(), 1);
    const auto &completePreparation =
        projectedBothPresent.events(0).zone_view().per_player(0).battlefield_objects(0).preparation();
    ASSERT_TRUE(completePreparation.has_copy_object_id());
    ASSERT_TRUE(completePreparation.has_copy_zone_change_generation());
    EXPECT_EQ(completePreparation.copy_object_id(), knownCopyHandle);
    EXPECT_EQ(completePreparation.copy_zone_change_generation(), 0u);

    auto oidOnly = makeBatch(true, false);
    ASSERT_TRUE(prepareIdentityBatch(oidOnly));
    const auto rejectedOidOnly = redactFor(oidOnly, p2);
    EXPECT_EQ(rejectedOidOnly.events_size(), 0)
        << "a copied-object id without its paired generation is malformed metadata";

    auto generationOnly = makeBatch(false, true);
    ASSERT_TRUE(prepareIdentityBatch(generationOnly));
    const auto rejectedGenerationOnly = redactFor(generationOnly, p2);
    EXPECT_EQ(rejectedGenerationOnly.events_size(), 0)
        << "a copied-object generation without its paired id is malformed metadata";
}

TEST_F(RuledBatchTest, IdentityHandlesAvoidPlayerAndLaterObjectCollisions)
{
    ruled::v1::RuledEventBatch first;
    auto *object = first.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    object->set_object_id(static_cast<quint32>(p1->getPlayerId()));
    object->set_zone_change_generation(1);
    ASSERT_TRUE(prepareIdentityBatch(first));
    const quint32 firstHandle = redactFor(first, p2).events(0).zone_view().per_player(0).battlefield_objects(0).object_id();
    EXPECT_NE(firstHandle, static_cast<quint32>(p1->getPlayerId()));
    ruled::v1::RuledEventBatch later;
    auto *action = (*later.mutable_legal_by_player())[p2->getPlayerId()].add_permanent_actions();
    action->set_object_id(firstHandle);
    action->set_zone_change_generation(2);
    ASSERT_TRUE(prepareIdentityBatch(later));
    const auto mapped = redactFor(later, p2).legal_by_player().at(p2->getPlayerId()).permanent_actions(0);
    EXPECT_NE(mapped.object_id(), firstHandle);
    ruled::v1::RuledCommand command;
    command.mutable_execute_permanent_action()->set_object_id(mapped.object_id());
    command.mutable_execute_permanent_action()->set_expected_zone_change_generation(mapped.zone_change_generation());
    ASSERT_TRUE(canonicalizeClientCommand(p2->getPlayerId(), command));
    EXPECT_EQ(command.execute_permanent_action().object_id(), firstHandle);
    EXPECT_EQ(command.execute_permanent_action().expected_zone_change_generation(), 2u);
}

TEST_F(RuledBatchTest, IdentityTranslationUsesExactActiveChoiceDomain)
{
    ruled::v1::IpcResponse response;
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p2->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_AURA_PLAYER);
    choice->set_resolution_prompt_id(40);
    choice->add_candidate_object_ids(p1->getPlayerId());
    auto *prompt = response.mutable_batch()->mutable_resolution_prompt_state();
    prompt->set_active(true);
    prompt->set_deciding_player_id(p2->getPlayerId());
    prompt->set_resolution_prompt_id(40);
    updatePendingResolutionChoiceCache(response);
    ruled::v1::RuledCommand command;
    auto *submit = command.mutable_submit_resolution_choice();
    submit->set_resolution_prompt_id(39);
    submit->add_chosen_object_ids(p1->getPlayerId());
    EXPECT_FALSE(canonicalizeClientCommand(p2->getPlayerId(), command));
    submit->set_resolution_prompt_id(40);
    ASSERT_TRUE(canonicalizeClientCommand(p2->getPlayerId(), command));
    EXPECT_EQ(submit->chosen_object_ids(0), static_cast<quint32>(p1->getPlayerId()));
}

TEST_F(RuledBatchTest, PublicMovementIdentityIsRestoredOnlyWhenEngineAuthorizesIt)
{
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    ruled::v1::RuledEventBatch batch;
    for (auto destination : {ruled::v1::PermanentMoved::DESTINATION_HAND,
                             ruled::v1::PermanentMoved::DESTINATION_LIBRARY}) {
        auto *movement = batch.add_events()->mutable_permanent_moved();
        movement->set_object_id(destination == ruled::v1::PermanentMoved::DESTINATION_HAND ? 301u : 302u);
        movement->set_owner_player_id(p1->getPlayerId());
        movement->set_destination(destination);
        movement->set_card_id("grizzly_bears");
        movement->set_object_id_publicly_observable(true);
    }
    auto *unclassified = batch.add_events()->mutable_permanent_moved();
    unclassified->set_object_id(303u);
    unclassified->set_owner_player_id(p1->getPlayerId());
    unclassified->set_destination(ruled::v1::PermanentMoved::DESTINATION_HAND);
    for (Server_AbstractParticipant *recipient : {static_cast<Server_AbstractParticipant *>(p1),
                                                 static_cast<Server_AbstractParticipant *>(p2),
                                                 static_cast<Server_AbstractParticipant *>(spectator)}) {
        const auto projected = redactFor(batch, recipient);
        ASSERT_EQ(projected.events_size(), 3);
        EXPECT_EQ(projected.events(0).permanent_moved().object_id(), 301u);
        EXPECT_EQ(projected.events(1).permanent_moved().object_id(), 302u);
        EXPECT_EQ(projected.events(2).permanent_moved().object_id(), 0u);
        for (const auto &event : projected.events()) {
            EXPECT_TRUE(event.permanent_moved().card_id().empty());
            EXPECT_FALSE(event.permanent_moved().object_id_publicly_observable());
        }
    }
}

TEST(RuledProtocolVisibilityTest, AsForetoldOffersAndAnnouncementHavePrivateFieldClassification)
{
    for (const auto *descriptor : {ruled::v1::AlternativeCostOption::descriptor()}) {
        for (int i = 0; i < descriptor->field_count(); ++i)
            EXPECT_EQ(descriptor->field(i)->options().GetExtension(ruled::v1::field_visibility),
                      ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    }
    for (const auto *descriptor : {ruled::v1::LegalHandAction::descriptor(), ruled::v1::LegalZoneCastAction::descriptor()}) {
        for (const auto *name : {"alternative_costs", "base_cost_unpayable"}) {
            const auto *field = descriptor->FindFieldByName(name);
            ASSERT_NE(field, nullptr);
            EXPECT_EQ(field->options().GetExtension(ruled::v1::field_visibility), ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
        }
    }
    const auto *field = ruled::v1::SpellCastAnnouncement::descriptor()->FindFieldByName("alternative_cost_source");
    ASSERT_NE(field, nullptr);
    EXPECT_EQ(field->options().GetExtension(ruled::v1::field_visibility), ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
}

TEST_F(RuledBatchTest, AsForetoldOffersAndPendingSourceArePrivateToCaster)
{
    constexpr quint32 sourceId = 731u;
    constexpr quint64 generation = 8u;
    seedCardCatalog({"As Foretold"});
    ASSERT_NE(addCardToTable(p1, QStringLiteral("As Foretold")), nullptr);
    ruled::v1::IpcResponse seed;
    seed.set_ok(true);
    auto *seedZone = seed.mutable_batch()->add_events()->mutable_zone_view();
    auto view = buildPerPlayerView(p1, {sourceId}, {false});
    view.mutable_battlefield_objects(0)->set_zone_change_generation(generation);
    // Artificial hidden identity forces remapping. This fixture tests the relay, not card legality.
    view.mutable_battlefield_objects(0)->set_face_down(true);
    *seedZone->add_per_player() = view;
    *seedZone->add_per_player() = buildPerPlayerView(p2, {}, {});
    ASSERT_TRUE(callBatchApply(seed).zoneViewApplied);
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    ruled::v1::RuledEventBatch batch = seed.batch();
    auto &legal = (*batch.mutable_legal_by_player())[p1->getPlayerId()];
    auto *hand = legal.add_hand_actions();
    hand->set_kind(ruled::v1::HAND_ACTION_CAST_SPELL);
    hand->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    hand->set_card_name("Private As Foretold spell");
    auto *cost = hand->add_alternative_costs();
    cost->set_label("private exact source selection");
    cost->set_cost("{0}");
    cost->mutable_source()->set_object_id(sourceId);
    cost->mutable_source()->set_zone_change_generation(generation);
    auto *zone = legal.add_zone_cast_actions();
    *zone->add_alternative_costs() = *cost;
    auto *pending = legal.mutable_pending_spell_cast();
    pending->set_transaction_id(91);
    pending->mutable_announcement()->set_cast_method(ruled::v1::CAST_METHOD_NORMAL);
    *pending->mutable_announcement()->mutable_alternative_cost_source() = cost->source();
    ASSERT_TRUE(prepareIdentityBatch(batch));
    ruled::v1::CostObjectRef receipt;
    for (Server_AbstractParticipant *recipient : {static_cast<Server_AbstractParticipant *>(p1),
                                                 static_cast<Server_AbstractParticipant *>(p2),
                                                 static_cast<Server_AbstractParticipant *>(spectator)}) {
        const auto projected = redactFor(batch, recipient);
        if (recipient == p1) {
            ASSERT_TRUE(projected.legal_by_player().contains(p1->getPlayerId()));
            const auto &own = projected.legal_by_player().at(p1->getPlayerId());
            receipt = own.hand_actions(0).alternative_costs(0).source();
            EXPECT_NE(receipt.object_id(), sourceId);
            EXPECT_NE(receipt.zone_change_generation(), generation);
            EXPECT_EQ(own.zone_cast_actions(0).alternative_costs(0).source().SerializeAsString(), receipt.SerializeAsString());
            EXPECT_EQ(own.pending_spell_cast().announcement().alternative_cost_source().SerializeAsString(), receipt.SerializeAsString());
        } else {
            EXPECT_TRUE(projected.legal_by_player().empty());
            EXPECT_EQ(projected.SerializeAsString().find("private exact source selection"), std::string::npos);
        }
    }
    const auto commandFor = [&](bool begin) {
        ruled::v1::RuledCommand command;
        if (begin)
            *command.mutable_begin_spell_cast()->mutable_announcement()->mutable_alternative_cost_source() = receipt;
        else
            *command.mutable_cast_spell()->mutable_alternative_cost_source() = receipt;
        return command;
    };
    for (const bool begin : {false, true}) {
        auto command = commandFor(begin);
        ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
        const auto &canonical = begin ? command.begin_spell_cast().announcement().alternative_cost_source()
                                      : command.cast_spell().alternative_cost_source();
        EXPECT_EQ(canonical.object_id(), sourceId);
        EXPECT_EQ(canonical.zone_change_generation(), generation);
        auto unissued = commandFor(begin);
        auto *source = begin ? unissued.mutable_begin_spell_cast()->mutable_announcement()->mutable_alternative_cost_source()
                             : unissued.mutable_cast_spell()->mutable_alternative_cost_source();
        source->set_object_id(0xfffffff0u);
        EXPECT_FALSE(canonicalizeClientCommand(p1->getPlayerId(), unissued));
    }
    // Retire the hidden identity; both old command forms must fail before reaching the engine.
    ruled::v1::RuledEventBatch replacement;
    auto *departure = replacement.add_events()->mutable_permanent_moved();
    departure->set_object_id(sourceId);
    departure->set_destination(ruled::v1::PermanentMoved::DESTINATION_LIBRARY);
    departure->set_object_id_publicly_observable(true);
    auto *identityBreak = replacement.add_events()->mutable_presentation_identity_break();
    identityBreak->set_object_id(sourceId);
    identityBreak->set_zone_change_generation(generation + 1);
    auto *newZone = replacement.add_events()->mutable_zone_view();
    view.mutable_battlefield_objects(0)->set_zone_change_generation(generation + 1);
    *newZone->add_per_player() = view;
    *newZone->add_per_player() = buildPerPlayerView(p2, {}, {});
    ASSERT_TRUE(prepareIdentityBatch(replacement));
    redactFor(replacement, p1);
    for (const bool begin : {false, true}) {
        auto stale = commandFor(begin);
        EXPECT_FALSE(canonicalizeClientCommand(p1->getPlayerId(), stale));
    }
}

TEST(RuledProtocolVisibilityTest, HybridPhyrexianColorHasAnAppendedPrivateTagAndOldMonoWireCompatibility)
{
    const auto *field = ruled::v1::FlexPipPayment::descriptor()->FindFieldByName("mana_color");
    ASSERT_NE(field, nullptr);
    EXPECT_EQ(field->number(), 3);
    EXPECT_EQ(field->type(), google::protobuf::FieldDescriptor::TYPE_ENUM);
    EXPECT_EQ(field->options().GetExtension(ruled::v1::field_visibility), ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    ASSERT_NE(field->enum_type(), nullptr);
    EXPECT_EQ(field->enum_type()->value_count(), 6);
    EXPECT_EQ(field->enum_type()->FindValueByName("MANA_COLOR_WHITE")->number(), 1);
    EXPECT_EQ(field->enum_type()->FindValueByName("MANA_COLOR_GREEN")->number(), 5);
    const std::string oldBytes("\x08\x02\x10\x01", 4);
    ruled::v1::FlexPipPayment mono;
    ASSERT_TRUE(mono.ParseFromString(oldBytes));
    EXPECT_EQ(mono.mana_color(), ruled::v1::MANA_COLOR_UNSPECIFIED);
    EXPECT_TRUE(mono.pay_life());
    EXPECT_EQ(mono.SerializeAsString(), oldBytes);
    const std::string newBytes("\x08\x02\x18\x05", 4);
    ruled::v1::FlexPipPayment hybrid;
    ASSERT_TRUE(hybrid.ParseFromString(newBytes));
    EXPECT_EQ(hybrid.mana_color(), ruled::v1::MANA_COLOR_GREEN);
    EXPECT_FALSE(hybrid.pay_life());
    EXPECT_EQ(hybrid.SerializeAsString(), newBytes);
    clearRuledFieldsByVisibility(&hybrid, ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    EXPECT_TRUE(hybrid.SerializeAsString().empty());
}

TEST(RuledProtocolVisibilityTest, CounterAllocationUsesPublicTargetQuantityAndPrivateOfferTags)
{
    const auto *quantity = ruled::v1::TargetRef::descriptor()->FindFieldByName("counter_amount");
    const auto *offer = ruled::v1::SpellTargets::descriptor()->FindFieldByName("counter_allocation");
    ASSERT_NE(quantity, nullptr);
    ASSERT_NE(offer, nullptr);
    EXPECT_EQ(quantity->number(), 6);
    EXPECT_EQ(quantity->type(), google::protobuf::FieldDescriptor::TYPE_UINT32);
    EXPECT_EQ(quantity->options().GetExtension(ruled::v1::field_visibility), ruled::v1::FIELD_VISIBILITY_PUBLIC);
    EXPECT_EQ(offer->number(), 15);
    EXPECT_EQ(offer->options().GetExtension(ruled::v1::field_visibility), ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    const auto *metadata = ruled::v1::CounterAllocation::descriptor();
    ASSERT_EQ(metadata->field_count(), 2);
    for (int i = 0; i < metadata->field_count(); ++i) {
        EXPECT_EQ(metadata->field(i)->number(), i + 1);
        EXPECT_EQ(metadata->field(i)->type(), google::protobuf::FieldDescriptor::TYPE_UINT32);
        EXPECT_EQ(metadata->field(i)->options().GetExtension(ruled::v1::field_visibility),
                  ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    }
    const std::string oldBytes("\x08\x11\x18\x02\x20\x02\x28\x07", 8);
    ruled::v1::TargetRef target;
    ASSERT_TRUE(target.ParseFromString(oldBytes));
    EXPECT_EQ(target.counter_amount(), 0u);
    EXPECT_EQ(target.SerializeAsString(), oldBytes);
    target.set_counter_amount(3u);
    EXPECT_EQ(target.SerializeAsString(), oldBytes + std::string("\x30\x03", 2));
    clearRuledFieldsByVisibility(&target, ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    EXPECT_EQ(target.counter_amount(), 3u);
    ruled::v1::SpellTargets offered;
    offered.mutable_counter_allocation()->set_fixed_total(3u);
    offered.mutable_counter_allocation()->set_group_index(2u);
    EXPECT_EQ(offered.SerializeAsString(), std::string("\x7a\x04\x08\x03\x10\x02", 6));
    clearRuledFieldsByVisibility(&offered, ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    EXPECT_FALSE(offered.has_counter_allocation());
}

TEST_F(RuledBatchTest, AutomationContinuationIsNeverAcceptedFromAClient)
{
    ruled::v1::RuledCommand command;
    command.mutable_continue_automation()->set_expected_command_index(42);
    command.mutable_continue_automation()->set_expected_revision(3);
    Command_RuledPayload payload;
    payload.set_payload(command.SerializeAsString());
    GameEventStorage events;
    EXPECT_EQ(game->ruled()->processRuledPayload(p1->getPlayerId(), payload, events), Response::RespInvalidCommand);
}

TEST_F(RuledBatchTest, AutomationOffersArePrivateAndRoundTripExactStackReferences)
{
    auto *spectator = new Server_Player(game, 3, userA, true, nullptr);
    insertParticipant(3, spectator);
    ruled::v1::RuledEventBatch batch;
    auto *state = (*batch.mutable_legal_by_player())[p1->getPlayerId()].mutable_automation();
    state->set_revision(7);
    state->set_auto_pass(true);
    state->set_stop_reason(ruled::v1::AUTOMATION_STOP_REASON_SPELL);
    auto *rule = state->add_rules();
    rule->set_rule_id(11);
    rule->set_description("private preference");
    auto *reference = state->add_stack_offers()->mutable_stack();
    reference->set_object_id(4567);
    reference->set_zone_change_generation(4);
    auto *boundary = batch.add_events()->mutable_presentation_identity_break();
    boundary->set_object_id(4567);
    boundary->set_zone_change_generation(4);
    auto *token = batch.mutable_automation_continuation();
    token->set_player_id(p1->getPlayerId());
    token->set_expected_command_index(123);
    token->set_expected_revision(7);
    ASSERT_TRUE(prepareIdentityBatch(batch));
    auto mine = redactFor(batch, p1);
    ASSERT_TRUE(mine.legal_by_player().contains(p1->getPlayerId()));
    ASSERT_TRUE(mine.legal_by_player().at(p1->getPlayerId()).has_automation());
    const auto &offer = mine.legal_by_player().at(p1->getPlayerId()).automation().stack_offers(0);
    EXPECT_FALSE(mine.has_automation_continuation());
    EXPECT_NE(offer.stack().object_id(), reference->object_id());
    EXPECT_EQ(mine.legal_by_player().at(p1->getPlayerId()).automation().rules(0).rule_id(), 11u);
    EXPECT_EQ(mine.legal_by_player().at(p1->getPlayerId()).automation().stop_reason(),
              ruled::v1::AUTOMATION_STOP_REASON_SPELL);
    ruled::v1::RuledCommand command;
    auto *yield = command.mutable_update_automation()->mutable_yield_to();
    yield->set_mode(ruled::v1::AUTOMATION_YIELD_MODE_STACK_ITEM);
    yield->mutable_stack()->CopyFrom(offer.stack());
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
    EXPECT_EQ(command.update_automation().yield_to().stack().SerializeAsString(), reference->SerializeAsString());
    for (auto *recipient : {p2, spectator}) {
        const auto other = redactFor(batch, recipient);
        EXPECT_FALSE(other.has_automation_continuation());
        EXPECT_TRUE(other.legal_by_player().empty());
    }
}

TEST(RuledProtocolVisibilityTest, HybridPhyrexianResolutionChoiceUsesPrivateAppendedTag)
{
    const auto *field = ruled::v1::SubmitResolutionChoice::descriptor()->FindFieldByName("flex_payments");
    ASSERT_NE(field, nullptr);
    EXPECT_EQ(field->number(), 11);
    EXPECT_EQ(field->options().GetExtension(ruled::v1::field_visibility), ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    ruled::v1::SubmitResolutionChoice answer;
    answer.set_resolution_prompt_id(81);
    answer.set_decision(ruled::v1::RESOLUTION_CHOICE_DECISION_PAY_MANA);
    answer.add_flex_payments()->set_mana_color(ruled::v1::MANA_COLOR_GREEN);
    clearRuledFieldsByVisibility(&answer, ruled::v1::FIELD_VISIBILITY_PER_PLAYER);
    EXPECT_EQ(answer.flex_payments_size(), 0);
}

TEST_F(RuledBatchTest, HybridPhyrexianResolutionReceiptSurvivesRelayWithoutIdentityTranslation)
{
    ruled::v1::IpcResponse response;
    auto *choice = response.mutable_batch()->add_events()->mutable_resolution_choice_required();
    choice->set_deciding_player_id(p1->getPlayerId());
    choice->set_choice_kind(ruled::v1::CHOICE_KIND_MANA_PAYMENT);
    choice->set_resolution_prompt_id(841);
    auto *prompt = response.mutable_batch()->mutable_resolution_prompt_state();
    prompt->set_active(true);
    prompt->set_deciding_player_id(p1->getPlayerId());
    prompt->set_resolution_prompt_id(841);
    updatePendingResolutionChoiceCache(response);
    ruled::v1::RuledCommand command;
    auto *answer = command.mutable_submit_resolution_choice();
    answer->set_resolution_prompt_id(841);
    answer->set_decision(ruled::v1::RESOLUTION_CHOICE_DECISION_PAY_MANA);
    auto *receipt = answer->add_flex_payments();
    receipt->set_pip_index(2);
    receipt->set_mana_color(ruled::v1::MANA_COLOR_WHITE);
    const auto original = receipt->SerializeAsString();
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
    EXPECT_EQ(command.submit_resolution_choice().flex_payments(0).SerializeAsString(), original);
    command.mutable_submit_resolution_choice()->set_resolution_prompt_id(842);
    EXPECT_FALSE(canonicalizeClientCommand(p1->getPlayerId(), command));
}

TEST_F(RuledBatchTest, StagedActivationTargetsKeepPlayerAndPermanentIdentityDomains)
{
    const quint32 collision = static_cast<quint32>(p2->getPlayerId());
    ruled::v1::RuledEventBatch batch;
    auto *object = batch.add_events()->mutable_zone_view()->add_per_player()->add_battlefield_objects();
    object->set_object_id(collision);
    object->set_zone_change_generation(7);
    auto *pending = (*batch.mutable_legal_by_player())[p1->getPlayerId()].mutable_pending_ability_activation();
    pending->set_transaction_id(913);
    pending->set_revision(5);
    pending->set_actor_player_id(p2->getPlayerId());
    pending->set_deciding_player_id(p1->getPlayerId());
    pending->set_active_target_group_index(2);
    pending->set_target_group_count(3);
    for (const auto kind : {ruled::v1::TARGET_REF_KIND_PLAYER, ruled::v1::TARGET_REF_KIND_PERMANENT}) {
        auto *target = pending->add_target_candidates();
        target->set_kind(kind);
        target->set_object_id(collision);
        target->set_group_index(2);
        target->set_zone_change_generation(kind == ruled::v1::TARGET_REF_KIND_PLAYER ? 0 : 7);
        *pending->add_announced_targets() = *target;
    }
    ASSERT_TRUE(prepareIdentityBatch(batch));
    const auto projected = redactFor(batch, p1);
    ASSERT_EQ(projected.legal_by_player().count(p1->getPlayerId()), 1u);
    const auto &offer = projected.legal_by_player().at(p1->getPlayerId()).pending_ability_activation();
    ASSERT_EQ(offer.target_candidates_size(), 2);
    EXPECT_EQ(offer.target_candidates(0).object_id(), collision);
    EXPECT_EQ(offer.target_candidates(0).zone_change_generation(), 0u);
    EXPECT_NE(offer.target_candidates(1).object_id(), collision);
    EXPECT_NE(offer.target_candidates(1).zone_change_generation(), 7u);
    EXPECT_EQ(offer.announced_targets(0).kind(), ruled::v1::TARGET_REF_KIND_PLAYER);
    EXPECT_EQ(offer.announced_targets(0).object_id(), collision);
    EXPECT_EQ(offer.active_target_group_index(), 2u);
    EXPECT_EQ(offer.target_group_count(), 3u);
    ruled::v1::RuledCommand command;
    auto *reply = command.mutable_submit_ability_activation_choice();
    reply->set_transaction_id(913);
    reply->set_expected_revision(5);
    for (const auto &target : offer.target_candidates())
        *reply->add_targets() = target;
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
    EXPECT_EQ(reply->targets(0).object_id(), collision);
    EXPECT_EQ(reply->targets(0).zone_change_generation(), 0u);
    EXPECT_EQ(reply->targets(1).object_id(), collision);
    EXPECT_EQ(reply->targets(1).zone_change_generation(), 7u);
    const auto otherSeat = redactFor(batch, p2);
    EXPECT_EQ(otherSeat.legal_by_player().count(p1->getPlayerId()), 0u);
    reply->mutable_targets(0)->set_zone_change_generation(1);
    EXPECT_FALSE(canonicalizeClientCommand(p1->getPlayerId(), command));
}

// Announced graveyard and exile cast-cost objects reach only the caster, under relay identities that
// their reply translates back.
TEST_F(RuledBatchTest, CastCostGraveyardAndExileObjectsArePrivateAndRoundTrip)
{
    // An object id that collides with a player id always gets another identity.
    const quint32 graveyardId = static_cast<quint32>(p2->getPlayerId());
    const quint32 exileId = static_cast<quint32>(p1->getPlayerId());
    ruled::v1::RuledEventBatch batch;
    auto *action = (*batch.mutable_legal_by_player())[p1->getPlayerId()].add_hand_actions();
    auto *group = action->mutable_cost_choices()->add_cast_cost_groups();
    auto *evidence = group->add_options();
    evidence->set_kind(ruled::v1::CAST_COST_OPTION_KIND_EXILE_GRAVEYARD_CARDS);
    evidence->set_maximum_x(3);
    auto *candidate = evidence->add_candidate_objects();
    candidate->mutable_object()->set_object_id(graveyardId);
    candidate->mutable_object()->set_zone_change_generation(4);
    auto *chosen = group->add_options();
    chosen->set_kind(ruled::v1::CAST_COST_OPTION_KIND_CHOOSE_OBJECT);
    auto *exiled = chosen->add_valid_exile_objects()->mutable_object();
    exiled->set_object_id(exileId);
    exiled->set_zone_change_generation(6);
    // Craft materials: one choice over the battlefield and graveyard.
    auto *materials = action->mutable_cost_choices()->add_choices();
    materials->set_zone(ruled::v1::COST_CHOICE_ZONE_BATTLEFIELD_OR_GRAVEYARD);
    materials->add_candidate_ids(graveyardId);
    *materials->add_candidate_objects() = *candidate;
    ASSERT_TRUE(prepareIdentityBatch(batch));
    EXPECT_EQ(redactFor(batch, p2).legal_by_player().count(p1->getPlayerId()), 0u);

    const auto projected = redactFor(batch, p1);
    const auto &offer = projected.legal_by_player()
                            .at(p1->getPlayerId())
                            .hand_actions(0)
                            .cost_choices()
                            .cast_cost_groups(0);
    EXPECT_EQ(offer.options(0).maximum_x(), 3u);
    EXPECT_NE(offer.options(0).candidate_objects(0).object().object_id(), graveyardId);
    EXPECT_NE(offer.options(1).valid_exile_objects(0).object().object_id(), exileId);
    const auto &material =
        projected.legal_by_player().at(p1->getPlayerId()).hand_actions(0).cost_choices().choices(0);
    EXPECT_NE(material.candidate_ids(0), graveyardId);
    EXPECT_EQ(material.candidate_ids(0), material.candidate_objects(0).object().object_id());

    ruled::v1::RuledCommand command;
    auto *cast = command.mutable_cast_spell();
    cast->mutable_source()->set_hand_index(0);
    *cast->add_cast_cost_group_selections()->mutable_graveyard_objects()->add_objects() =
        offer.options(0).candidate_objects(0).object();
    *cast->add_cast_cost_group_selections()->mutable_exile_object() = offer.options(1).valid_exile_objects(0).object();
    *cast->add_cost_selections()->mutable_public_objects()->add_objects() = material.candidate_objects(0).object();
    ASSERT_TRUE(canonicalizeClientCommand(p1->getPlayerId(), command));
    EXPECT_EQ(cast->cost_selections(0).public_objects().objects(0).object_id(), graveyardId);
    EXPECT_EQ(cast->cost_selections(0).public_objects().objects(0).zone_change_generation(), 4u);
    const auto &graveyard = cast->cast_cost_group_selections(0).graveyard_objects().objects(0);
    EXPECT_EQ(graveyard.object_id(), graveyardId);
    EXPECT_EQ(graveyard.zone_change_generation(), 4u);
    EXPECT_EQ(cast->cast_cost_group_selections(1).exile_object().object_id(), exileId);
    EXPECT_EQ(cast->cast_cost_group_selections(1).exile_object().zone_change_generation(), 6u);
}
