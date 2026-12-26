// RulesRelay against a scripted sidecar: a slow engine keeps its game, a dead one is reported.
#include "game/rules_relay.h"

#include <QElapsedTimer>
#include <QHostAddress>
#include <QTcpServer>
#include <QTcpSocket>
#include <QThread>
#include <QtEndian>
#include <functional>
#include <future>
#include <gtest/gtest.h>
#include <libcockatrice/protocol/pb/ruled_v1.pb.h>
#include <memory>
#include <thread>

namespace
{
bool readRequest(QTcpSocket &socket)
{
    const auto fill = [&](qint64 size) {
        while (socket.bytesAvailable() < size) {
            if (!socket.waitForReadyRead(20000))
                return false;
        }
        return true;
    };
    quint32 length = 0;
    if (!fill(sizeof(length)))
        return false;
    socket.read(reinterpret_cast<char *>(&length), sizeof(length));
    length = qFromBigEndian(length);
    return fill(length) && socket.read(length).size() == static_cast<qsizetype>(length);
}

void respond(QTcpSocket &socket, const std::string &error)
{
    ruled::v1::IpcResponse response;
    response.set_ok(true);
    response.set_error(error); // a marker for which request this answers
    const std::string data = response.SerializeAsString();
    const quint32 length = qToBigEndian(static_cast<quint32>(data.size()));
    socket.write(reinterpret_cast<const char *>(&length), sizeof(length));
    socket.write(data.data(), static_cast<qint64>(data.size()));
    socket.waitForBytesWritten(3000);
}

/// Accepts one connection, answers its SessionStart, then runs the script.
class ScriptedSidecar
{
public:
    explicit ScriptedSidecar(std::function<void(QTcpSocket &)> script)
    {
        std::promise<quint16> listening;
        auto port = listening.get_future();
        thread = std::thread([&listening, script = std::move(script)] {
            QTcpServer server;
            server.listen(QHostAddress::LocalHost);
            listening.set_value(server.serverPort());
            if (!server.waitForNewConnection(10000))
                return;
            std::unique_ptr<QTcpSocket> socket(server.nextPendingConnection());
            if (!readRequest(*socket))
                return;
            respond(*socket, "start");
            script(*socket);
        });
        qputenv("TRICERULES_PORT", QByteArray::number(port.get()));
    }
    ~ScriptedSidecar()
    {
        thread.join();
        qunsetenv("TRICERULES_PORT");
    }

private:
    std::thread thread;
};

bool startSession(RulesRelay &relay)
{
    ruled::v1::IpcResponse response;
    return relay.sessionStart(ruled::v1::SessionStart(), response) && response.ok();
}
} // namespace

TEST(RulesRelayTest, EngineSlowerThanFiveSecondsKeepsTheSession)
{
    ScriptedSidecar sidecar([](QTcpSocket &socket) {
        if (!readRequest(socket))
            return;
        QThread::msleep(5500);
        respond(socket, "slow");
        if (readRequest(socket))
            respond(socket, "next");
    });
    RulesRelay relay;
    ASSERT_TRUE(startSession(relay));
    ruled::v1::IpcResponse response;
    ASSERT_TRUE(relay.playerCommand(0, QByteArrayLiteral("a"), response));
    EXPECT_EQ(response.error(), "slow");
    ASSERT_TRUE(relay.playerCommand(0, QByteArrayLiteral("b"), response));
    EXPECT_EQ(response.error(), "next");
}

TEST(RulesRelayTest, ClosedConnectionIsReportedWithoutWaitingForTheLimit)
{
    ScriptedSidecar sidecar([](QTcpSocket &socket) {
        if (readRequest(socket))
            socket.abort();
    });
    RulesRelay relay;
    ASSERT_TRUE(startSession(relay));
    QElapsedTimer elapsed;
    elapsed.start();
    ruled::v1::IpcResponse response;
    EXPECT_FALSE(relay.playerCommand(0, QByteArrayLiteral("a"), response));
    EXPECT_LT(elapsed.elapsed(), 4000);
    EXPECT_FALSE(relay.playerCommand(0, QByteArrayLiteral("b"), response));
}

TEST(RulesRelayTest, AnswerAfterTheLimitIsNeverReadAsALaterOne)
{
    ScriptedSidecar sidecar([](QTcpSocket &socket) {
        if (!readRequest(socket))
            return;
        QThread::msleep(400);
        respond(socket, "late");
    });
    RulesRelay relay;
    ASSERT_TRUE(startSession(relay));
    relay.setSessionResponseLimit(100);
    ruled::v1::IpcResponse response;
    EXPECT_FALSE(relay.playerCommand(0, QByteArrayLiteral("a"), response));
    QThread::msleep(600);
    EXPECT_FALSE(relay.playerCommand(0, QByteArrayLiteral("b"), response));
}
