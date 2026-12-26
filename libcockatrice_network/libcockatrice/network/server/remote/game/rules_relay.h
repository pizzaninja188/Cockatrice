#ifndef RULES_RELAY_H
#define RULES_RELAY_H

#include <libcockatrice/protocol/pb/ruled_v1.pb.h>

#include <QByteArray>
#include <QList>
#include <QObject>
#include <QStringList>
#include <QtGlobal>

class QTcpSocket;
class RuledServerDiagnostics;

/**
 * TCP client to the tricerules-server sidecar (length-prefixed protobuf frames).
 */
class RulesRelay : public QObject
{
    Q_OBJECT
public:
    explicit RulesRelay(QObject *parent = nullptr);
    ~RulesRelay() override;

    bool connectIfNeeded();
    void disconnectRelay();

    /// @param playerDecks optional: one entry per player with mainboard and an explicit Commander setup
    /// (the engine resolves every Oracle name to its card id); nullptr = use engine default
    /// @param devCommandsEnabled ask the sidecar to accept debug cheat commands. Only half the
    /// gate: the sidecar grants it solely if its own TRICERULES_DEV_COMMANDS env var is also set.
    bool sessionStart(quint64 gameId,
                      quint64 seed,
                      const QList<int> &playerIds,
                      const QList<ruled::v1::PlayerDeck> *playerDecks,
                      bool devCommandsEnabled,
                      ruled::v1::IpcResponse &out,
                      ruled::v1::GameFormat format = ruled::v1::GAME_FORMAT_UNSPECIFIED,
                      const QString &catalogHash = {},
                      const QString &catalogDate = {});
    bool playerCommand(int playerId, const QByteArray &ruledCommandBytes, ruled::v1::IpcResponse &out);
    bool sessionStart(const ruled::v1::SessionStart &start, ruled::v1::IpcResponse &out);
    /// Stateless implemented-card check (no engine session): out.ok() iff every Oracle
    /// name resolves; otherwise out.missing_card_names() lists them sorted, deduplicated.
    /// Returns false only on transport failure (sidecar unreachable / bad frame).
    bool validateDeck(const QStringList &cardNames, ruled::v1::IpcResponse &out);
    bool validateDeck(const ruled::v1::PlayerDeck &deck, ruled::v1::GameFormat format, ruled::v1::IpcResponse &out);
    bool previewPayment(int playerId, const ruled::v1::PreviewPayment &preview, ruled::v1::IpcResponse &out);
    bool sessionEnd();
    /// How long a live game waits for a connected engine that has not answered yet. A closed
    /// connection is reported at once, whatever this is.
    void setSessionResponseLimit(int milliseconds)
    {
        sessionResponseLimitMs = milliseconds;
    }
    void setDiagnostics(RuledServerDiagnostics *value)
    {
        diagnostics = value;
    }

private:
    bool writeFrame(const google::protobuf::Message &msg);
    bool readFrame(QByteArray &out, QString &failure);
    bool exchange(const ruled::v1::IpcEnvelope &request, ruled::v1::IpcResponse &response);
    QString engineHost() const;
    quint16 enginePort() const;

    QTcpSocket *socket;
    /// True once sessionStart succeeded on the current socket. The sidecar keys the engine session
    /// to the connection, so after this a dropped socket is unrecoverable and must not be silently
    /// reconnected — see connectIfNeeded().
    bool sessionActive = false;
    int sessionResponseLimitMs = 60000;
    RuledServerDiagnostics *diagnostics = nullptr;
};

#endif
