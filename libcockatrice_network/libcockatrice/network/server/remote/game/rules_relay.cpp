#include "rules_relay.h"

#include "ruled_server_diagnostics.h"
#include "version_string.h"

#include <QDebug>
#include <QElapsedTimer>
#include <QHostAddress>
#include <QTcpSocket>
#include <QtEndian>
#include <google/protobuf/message.h>
#include <libcockatrice/protocol/pb/ruled_v1.pb.h>

namespace
{
/// The response limit before a session exists, when giving up costs only a retry. In a session it
/// is the point at which a working engine is logged as slow.
constexpr int RESPONSE_LIMIT_MS = 5000;
} // namespace

RulesRelay::RulesRelay(QObject *parent) : QObject(parent), socket(new QTcpSocket(this))
{
}

RulesRelay::~RulesRelay()
{
    disconnectRelay();
}

QString RulesRelay::engineHost() const
{
    const QByteArray env = qgetenv("TRICERULES_HOST");
    return env.isEmpty() ? QStringLiteral("127.0.0.1") : QString::fromLocal8Bit(env);
}

quint16 RulesRelay::enginePort() const
{
    const QByteArray env = qgetenv("TRICERULES_PORT");
    bool ok = false;
    const int p = env.isEmpty() ? 17381 : QString::fromLocal8Bit(env).toInt(&ok);
    return ok && p > 0 && p < 65536 ? static_cast<quint16>(p) : static_cast<quint16>(17381);
}

bool RulesRelay::connectIfNeeded()
{
    if (socket->state() == QAbstractSocket::ConnectedState) {
        return true;
    }
    // A session lives in the sidecar keyed to *this* connection, so reconnecting cannot bring it
    // back: the fresh connection has no engine and answers every command "no session" — an ok=false
    // the caller reports as a plain context error, which the client renders as nothing. That is a
    // silently frozen game. Fail instead, so the callers run handleRuledEngineConnectionLost() and
    // players are told the game cannot continue.
    if (sessionActive) {
        qWarning() << "RulesRelay: engine connection lost mid-session; not reconnecting (the engine "
                      "state cannot be recovered)";
        sessionActive = false;
        return false;
    }
    socket->connectToHost(QHostAddress(engineHost()), enginePort());
    if (!socket->waitForConnected(3000)) {
        qWarning() << "RulesRelay: failed to connect to tricerules-server:" << socket->errorString();
        return false;
    }
    return true;
}

void RulesRelay::disconnectRelay()
{
    if (socket->state() == QAbstractSocket::ConnectedState) {
        ruled::v1::IpcEnvelope endEnv;
        endEnv.mutable_session_end();
        (void)writeFrame(endEnv);
    }
    sessionActive = false;
    socket->abort();
}

bool RulesRelay::writeFrame(const google::protobuf::Message &msg)
{
    std::string data;
    if (!msg.SerializeToString(&data)) {
        return false;
    }
    const quint32 len = qToBigEndian<quint32>(static_cast<quint32>(data.size()));
    if (socket->write(reinterpret_cast<const char *>(&len), sizeof(len)) != sizeof(len)) {
        return false;
    }
    if (socket->write(data.data(), static_cast<qint64>(data.size())) != static_cast<qint64>(data.size())) {
        return false;
    }
    if (!socket->waitForBytesWritten(3000)) {
        return false;
    }
    return true;
}

bool RulesRelay::readFrame(QByteArray &out, QString &failure)
{
    QElapsedTimer elapsed;
    elapsed.start();
    const int limitMs = sessionActive ? sessionResponseLimitMs : RESPONSE_LIMIT_MS;
    bool reportedSlow = false;
    // QIODevice::read may return fewer than requested; always loop until the length prefix
    // and the payload are complete. A partial length read produced truncated frames and
    // short/garbled zone-view data.
    const auto readExactly = [&](char *data, qint64 size) {
        qint64 got = 0;
        while (got < size) {
            if (socket->bytesAvailable() <= 0) {
                // The sidecar process closes its socket when it dies, so silence on an open
                // connection means it is still computing. Losing the session there would end a
                // healthy game, because the engine state lives only in that session.
                const qint64 waited = elapsed.elapsed();
                if (waited >= limitMs) {
                    failure = QStringLiteral("The rules engine did not answer within %1 ms").arg(limitMs);
                    return false;
                }
                if (!reportedSlow && waited >= RESPONSE_LIMIT_MS) {
                    qWarning() << "RulesRelay: the rules engine is still working after" << waited << "ms";
                    reportedSlow = true;
                }
                const qint64 nextStop = reportedSlow ? limitMs : qMin(limitMs, RESPONSE_LIMIT_MS);
                if (!socket->waitForReadyRead(static_cast<int>(nextStop - waited)) &&
                    socket->state() != QAbstractSocket::ConnectedState && socket->bytesAvailable() <= 0) {
                    failure = socket->errorString();
                    return false;
                }
                continue;
            }
            const qint64 n = socket->read(data + got, size - got);
            if (n <= 0) {
                failure = socket->errorString();
                return false;
            }
            got += n;
        }
        return true;
    };
    quint32 bigEndianLength = 0;
    if (!readExactly(reinterpret_cast<char *>(&bigEndianLength), sizeof(bigEndianLength))) {
        return false;
    }
    const quint32 len = qFromBigEndian(bigEndianLength);
    // Sane cap (full zone sync for two 60-card decks is a few KB).
    if (len == 0 || len > 16U * 1024U * 1024U) {
        failure = QStringLiteral("Invalid frame length from the rules engine");
        return false;
    }
    out.resize(static_cast<int>(len));
    return readExactly(out.data(), len);
}

bool RulesRelay::sessionStart(quint64 gameId,
                              quint64 seed,
                              const QList<int> &playerIds,
                              const QList<ruled::v1::PlayerDeck> *playerDecks,
                              bool devCommandsEnabled,
                              ruled::v1::IpcResponse &out,
                              ruled::v1::GameFormat format,
                              const QString &catalogHash,
                              const QString &catalogDate)
{
    if (!connectIfNeeded()) {
        return false;
    }
    ruled::v1::IpcEnvelope env;
    ruled::v1::SessionStart *ss = env.mutable_session_start();
    ss->set_game_id(gameId);
    ss->set_seed(seed);
    ss->set_servatrice_build(VERSION_STRING); // version handshake (logged by the sidecar)
    ss->set_dev_commands_enabled(devCommandsEnabled);
    ss->set_diagnostic_capture_enabled(diagnostics != nullptr);
    for (int pid : playerIds) {
        ss->add_player_ids(pid);
    }
    if (playerDecks) {
        for (const ruled::v1::PlayerDeck &row : *playerDecks) {
            ss->add_player_decks()->CopyFrom(row);
        }
    }
    ss->set_format(format);
    ss->set_format_catalog_hash(catalogHash.toStdString());
    ss->set_format_catalog_source_date(catalogDate.toStdString());
    return sessionStart(*ss, out);
}

bool RulesRelay::sessionStart(const ruled::v1::SessionStart &start, ruled::v1::IpcResponse &out)
{
    if (!connectIfNeeded())
        return false;
    ruled::v1::IpcEnvelope env;
    env.mutable_session_start()->CopyFrom(start);
    if (!exchange(env, out)) {
        return false;
    }
    // From here on this connection carries engine state that no reconnect can rebuild.
    sessionActive = out.ok();
    return true;
}

bool RulesRelay::playerCommand(int playerId, const QByteArray &ruledCommandBytes, ruled::v1::IpcResponse &out)
{
    if (!connectIfNeeded()) {
        return false;
    }
    ruled::v1::IpcEnvelope env;
    ruled::v1::PlayerCommand *pc = env.mutable_player_command();
    pc->set_player_id(playerId);
    pc->set_ruled_command(ruledCommandBytes.data(), static_cast<int>(ruledCommandBytes.size()));
    return exchange(env, out);
}

bool RulesRelay::previewPayment(int playerId, const ruled::v1::PreviewPayment &preview, ruled::v1::IpcResponse &out)
{
    if (!sessionActive || !connectIfNeeded()) return false;
    ruled::v1::IpcEnvelope env;
    auto *query = env.mutable_payment_query();
    query->set_player_id(playerId);
    *query->mutable_preview() = preview;
    return exchange(env, out);
}

bool RulesRelay::validateDeck(const QStringList &cardNames, ruled::v1::IpcResponse &out)
{
    if (!connectIfNeeded()) {
        return false;
    }
    ruled::v1::IpcEnvelope env;
    ruled::v1::ValidateDeck *vd = env.mutable_validate_deck();
    for (const QString &name : cardNames) {
        vd->add_card_names(name.toStdString());
    }
    return exchange(env, out);
}

bool RulesRelay::validateDeck(const ruled::v1::PlayerDeck &deck,
                              ruled::v1::GameFormat format,
                              ruled::v1::IpcResponse &out)
{
    if (!connectIfNeeded()) {
        return false;
    }
    ruled::v1::IpcEnvelope envelope;
    auto *query = envelope.mutable_validate_deck();
    query->set_format(format);
    *query->mutable_deck() = deck;
    return exchange(envelope, out);
}

bool RulesRelay::sessionEnd()
{
    sessionActive = false;
    if (socket->state() != QAbstractSocket::ConnectedState) {
        return true;
    }
    ruled::v1::IpcEnvelope env;
    env.mutable_session_end();
    return writeFrame(env);
}

bool RulesRelay::exchange(const ruled::v1::IpcEnvelope &request, ruled::v1::IpcResponse &response)
{
    if (diagnostics)
        diagnostics->engineRequest(request);
    QByteArray frame;
    QString failure;
    bool succeeded = writeFrame(request);
    if (!succeeded) {
        failure = socket->errorString();
    } else if (readFrame(frame, failure)) {
        succeeded = response.ParseFromArray(frame.constData(), frame.size());
        if (!succeeded)
            failure = QStringLiteral("Unreadable response from the rules engine");
    } else {
        succeeded = false;
    }
    if (!succeeded) {
        qWarning() << "RulesRelay: engine exchange failed:" << failure;
        if (diagnostics)
            diagnostics->transportError(failure);
        // A late or partial answer must never be read as the answer to a later request.
        socket->abort();
        return false;
    }
    if (diagnostics)
        diagnostics->engineResponse(response);
    return true;
}
