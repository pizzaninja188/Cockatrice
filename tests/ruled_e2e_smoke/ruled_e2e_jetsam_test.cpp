#include "ruled_e2e_opening_driver.h"
#include "ruled_e2e_session.h"

namespace ruled_e2e
{
namespace
{
// A resolving effect may cast a card that sits in another player's graveyard. The relay must bind
// each offered id to the physical card there, move that card, and exile it to its owner's pile.
TEST_F(RuledE2ESmokeTest, JetsamCastsTheExactPhysicalCardFromAnOpponentsGraveyard)
{
    const auto started = startServers();
    ASSERT_TRUE(started) << started.message();
    if (std::string(started.message()).rfind("SKIP:", 0) == 0)
        GTEST_SKIP() << std::string(started.message()).substr(5);
    OpeningDriver p1(true, QStringLiteral("jetsamp1"), &transcript);
    OpeningDriver p2(false, QStringLiteral("jetsamp2"), &transcript);
    ASSERT_TRUE(p1.loginAndJoinRoom());
    ASSERT_TRUE(p2.loginAndJoinRoom());
    ASSERT_TRUE(p1.createRuledGame());
    ASSERT_TRUE(p2.joinRuledGame(p1.gameId));
    ASSERT_TRUE(p1.selectDeck(deckXml({{40, QStringLiteral("Island")}})));
    ASSERT_TRUE(p2.selectDeck(deckXml({{40, QStringLiteral("Forest")}})));
    p1.sendReady();
    p2.sendReady();
    ASSERT_TRUE(p1.pumpUntil([&] { return p1.gameStarted && p1.stateVersion > 0; }, 20000, "Jetsam start P1"));
    ASSERT_TRUE(p2.pumpUntil([&] { return p2.gameStarted && p2.stateVersion > 0; }, 20000, "Jetsam start P2"));
    ASSERT_TRUE(p1.publishMain1Stops());
    ASSERT_TRUE(p2.publishMain1Stops());
    QElapsedTimer opening;
    opening.start();
    while (opening.elapsed() < 30000) {
        p1.pump(25);
        p2.pump(25);
        if (p1.phase == ruled::v1::PHASE_ID_MAIN1 && p2.phase == ruled::v1::PHASE_ID_MAIN1 &&
            p1.priorityPlayer == p1.myId && p2.priorityPlayer == p1.myId)
            break;
        p1.act();
        p2.act();
    }
    ASSERT_EQ(p1.phase, ruled::v1::PHASE_ID_MAIN1);
    auto waitBoth = [&](const std::function<bool()> &done) {
        QElapsedTimer wait;
        wait.start();
        while (!done() && wait.elapsed() < 10000) {
            p1.pump(25);
            p2.pump(25);
        }
        return done();
    };
    auto send = [&](OpeningDriver &sender, const ruled::v1::RuledCommand &command, const QString &description) {
        const auto before1 = p1.stateVersion;
        const auto before2 = p2.stateVersion;
        sender.sendRuled(command, description);
        return waitBoth([&] { return p1.stateVersion > before1 && p2.stateVersion > before2; });
    };
    auto dev = [&](int player, const std::function<void(ruled::v1::DevCommand *)> &fill) {
        ruled::v1::RuledCommand command;
        command.mutable_dev_command()->set_target_player_id(player);
        fill(command.mutable_dev_command());
        return send(p1, command, QStringLiteral("Jetsam setup"));
    };
    auto conjure = [&](int player, const char *name) {
        return dev(player, [&](ruled::v1::DevCommand *command) {
            command->mutable_put_card_in_zone()->set_card_name(name);
            command->mutable_put_card_in_zone()->set_zone(ruled::v1::DEV_ZONE_HAND);
        });
    };
    auto pass = [&](OpeningDriver &client) {
        ruled::v1::RuledCommand command;
        command.mutable_pass_priority();
        return send(client, command, QStringLiteral("Jetsam pass"));
    };
    for (int copy = 0; copy < 2; ++copy) {
        ASSERT_TRUE(conjure(p2.myId, "Divination"));
        ASSERT_TRUE(dev(p2.myId, [](ruled::v1::DevCommand *command) {
            command->mutable_move_card()->set_card_name("Divination");
            command->mutable_move_card()->set_zone(ruled::v1::DEV_ZONE_GRAVEYARD);
        }));
    }
    ASSERT_TRUE(conjure(p1.myId, "Flotsam // Jetsam"));
    ASSERT_TRUE(dev(p1.myId, [](ruled::v1::DevCommand *command) {
        command->mutable_add_mana()->set_u(2);
        command->mutable_add_mana()->set_c(4);
    }));

    const auto &handActions = p1.latestLegal.hand_actions();
    const auto jetsam = std::find_if(handActions.begin(), handActions.end(), [](const auto &action) {
        return action.kind() == ruled::v1::HAND_ACTION_CAST_SPELL && action.card_name() == "Jetsam";
    });
    ASSERT_NE(jetsam, handActions.end());
    ruled::v1::RuledCommand cast;
    cast.mutable_cast_spell()->mutable_source()->set_hand_index(jetsam->hand_index());
    cast.mutable_cast_spell()->set_face_index(jetsam->face_index());
    p1.sendRuled(cast, QStringLiteral("cast Jetsam"));
    ASSERT_TRUE(waitBoth([&] { return p1.stackDepth == 1 && p2.stackDepth == 1; }));
    ASSERT_TRUE(pass(p1));
    ASSERT_TRUE(pass(p2));

    ASSERT_TRUE(waitBoth([&] {
        return p1.resolutionPromptActive && p1.pendingChoice &&
               p1.pendingChoice->choice_kind() == ruled::v1::CHOICE_KIND_SPECIAL_CAST;
    }));
    const auto offer = *p1.pendingChoice;
    ASSERT_EQ(offer.candidate_object_ids_size(), 2);
    ASSERT_EQ(offer.candidate_server_card_ids_size(), 2);
    ASSERT_EQ(offer.candidate_holder_player_ids_size(), 2);
    for (int i = 0; i < 2; ++i) {
        EXPECT_GE(offer.candidate_server_card_ids(i), 0);
        EXPECT_EQ(offer.candidate_holder_player_ids(i), p2.myId);
        EXPECT_EQ(offer.candidate_source_zones(i), ruled::v1::CHOICE_CANDIDATE_SOURCE_ZONE_GRAVEYARD);
    }
    EXPECT_NE(offer.candidate_server_card_ids(0), offer.candidate_server_card_ids(1));
    ASSERT_TRUE(p2.lastResolutionChoice);
    EXPECT_EQ(p2.lastResolutionChoice->candidate_object_ids_size(), 0);
    EXPECT_EQ(p2.lastResolutionChoice->candidate_holder_player_ids_size(), 0);

    const auto oid = offer.candidate_object_ids(1);
    const int physical = offer.candidate_server_card_ids(1);
    const auto &zoneActions = p1.latestLegal.zone_cast_actions();
    const auto action = std::find_if(zoneActions.begin(), zoneActions.end(),
                                     [&](const auto &candidate) { return candidate.object_id() == oid; });
    ASSERT_NE(action, zoneActions.end());
    const auto movesBefore = p2.physicalMoveEvents.size();
    ruled::v1::RuledCommand begin;
    auto *choice = begin.mutable_submit_resolution_choice();
    choice->set_resolution_prompt_id(p1.currentResolutionPromptId);
    choice->set_decision(ruled::v1::RESOLUTION_CHOICE_DECISION_CAST_SPELL);
    auto *announcement = choice->mutable_spell_cast_announcement();
    announcement->set_cast_method(ruled::v1::CAST_METHOD_WITHOUT_MANA_COST);
    announcement->mutable_source()->set_graveyard_object_id(oid);
    announcement->mutable_source()->set_expected_zone_change_generation(action->zone_change_generation());
    p1.sendRuled(begin, QStringLiteral("begin Divination from the opponent's graveyard"));
    ASSERT_TRUE(waitBoth([&] { return p1.latestLegal.has_pending_spell_cast(); }));
    ruled::v1::RuledCommand commit;
    commit.mutable_commit_spell_cast()->set_transaction_id(p1.latestLegal.pending_spell_cast().transaction_id());
    ASSERT_TRUE(send(p1, commit, QStringLiteral("commit Divination")));
    EXPECT_EQ(p1.stackDepth, 1);
    for (auto *client : {&p1, &p2}) {
        ASSERT_NE(client->serverCardByEngineOid.find(oid), client->serverCardByEngineOid.end());
        EXPECT_EQ(client->serverCardByEngineOid.at(oid), physical);
    }
    ASSERT_TRUE(pass(p1));
    ASSERT_TRUE(pass(p2));
    EXPECT_EQ(p1.stackDepth, 0);
    const auto moved = [&](const char *from, const char *to) {
        return std::count_if(p2.physicalMoveEvents.begin() + movesBefore, p2.physicalMoveEvents.end(),
                             [&](const auto &move) { return move.start_zone() == from && move.target_zone() == to; });
    };
    EXPECT_EQ(moved(ZoneNames::GRAVE, ZoneNames::STACK), 1);
    EXPECT_EQ(moved(ZoneNames::STACK, ZoneNames::EXILE), 1);
    EXPECT_EQ(moved(ZoneNames::STACK, ZoneNames::GRAVE), 1) << "only Jetsam itself";
    EXPECT_EQ(p2.physicalMoveEvents.back().target_player_id(), p2.myId);
}
} // namespace
} // namespace ruled_e2e
