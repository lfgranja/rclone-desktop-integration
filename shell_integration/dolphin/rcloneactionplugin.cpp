// SPDX-License-Identifier: MIT
// Dolphin file-item action plugin for rclone-desktop-integration (spec 005).
//
// Offers the broker-gated lite actions ("Atualizar listagem" refresh,
// "Copiar link público" public link and "Baixar cópia para…" download-copy,
// whose destination is picked inside the app) in Dolphin's context menu. The plugin
// runs in Dolphin's process and therefore holds no credential and never
// talks to rclone: it asks the app-side broker over a per-user Unix socket
// (verb + canonical paths only), builds the menu from that cached reply
// within a bounded wait, and sends the chosen verb on activation. When
// the app is closed there is no socket and no menu items appear — the
// same lifetime rule the overlay badges already follow via the projection
// TTL. A same-UID process could forge socket requests, exactly as it
// could forge the projection file (ADR 0005 threat model): the defence
// is accident containment (verb allow-list + root checks app-side), not
// protection from the account owner.

#include <KAbstractFileItemActionPlugin>
#include <KFileItem>
#include <KPluginFactory>
#include <KFileItemListProperties>

#include <QAction>
#include <QClipboard>
#include <QElapsedTimer>
#include <QGuiApplication>
#include <QLocalSocket>
#include <QStringList>
#include <QWidget>

#include <cstdio>

namespace {

constexpr int kMenuQueryTimeoutMs = 100;
constexpr int kActivationTimeoutMs = 10000;
constexpr int kMaxReplyBytes = 64 * 1024;

// Milliseconds left before `deadline` (started `budgetMs` ago), clamped
// at zero: every stage of a socket round-trip shares ONE total budget,
// mirroring the Python broker client's overall deadline.
int remainingMs(const QElapsedTimer &timer, int budgetMs)
{
    const qint64 left = static_cast<qint64>(budgetMs) - timer.elapsed();
    return left > 0 ? static_cast<int>(left) : 0;
}

bool brokerDebug()
{
    static const bool enabled = qEnvironmentVariableIsSet("RCLONE_BROKER_DEBUG");
    return enabled;
}

QString brokerSocketPath()
{
    const QByteArray runtime = qgetenv("XDG_RUNTIME_DIR");
    if (runtime.isEmpty()) {
        return {};
    }
    return QString::fromLocal8Bit(runtime) + QStringLiteral("/rclone-desktop-integration/broker.sock");
}

struct MenuReplyItem {
    QString verb;
    bool enabled = false;
};

// One bounded MENU_ITEMS round-trip. Any failure (no socket, timeout,
// malformed reply) yields no items: the menu simply gains nothing.
QList<MenuReplyItem> queryMenuItems(const QStringList &paths)
{
    const QString socketPath = brokerSocketPath();
    if (socketPath.isEmpty() || paths.isEmpty()) {
        return {};
    }
    QElapsedTimer timer;
    timer.start();
    QLocalSocket socket;
    socket.connectToServer(socketPath);
    if (!socket.waitForConnected(remainingMs(timer, kMenuQueryTimeoutMs))) {
        if (brokerDebug()) {
            std::fprintf(stderr, "rcloneaction: connect failed path=%s error=%s\n",
                         qPrintable(socketPath), qPrintable(socket.errorString()));
        }
        return {};
    }
    const QString line = QStringLiteral("MENU_ITEMS\t") + paths.join(QLatin1Char('\t')) + QLatin1Char('\n');
    socket.write(line.toUtf8());
    if (!socket.waitForBytesWritten(remainingMs(timer, kMenuQueryTimeoutMs))) {
        if (brokerDebug()) {
            std::fprintf(stderr, "rcloneaction: write failed error=%s\n", qPrintable(socket.errorString()));
        }
        return {};
    }
    if (!socket.waitForReadyRead(remainingMs(timer, kMenuQueryTimeoutMs))) {
        if (brokerDebug()) {
            std::fprintf(stderr, "rcloneaction: readyRead timed out after %lld ms error=%s\n",
                         static_cast<long long>(timer.elapsed()), qPrintable(socket.errorString()));
        }
        return {};
    }
    const QString reply = QString::fromUtf8(socket.readAll());
    if (brokerDebug()) {
        std::fprintf(stderr, "rcloneaction: reply=[%s]\n", qPrintable(reply));
    }
    QList<MenuReplyItem> items;
    const QStringList lines = reply.split(QLatin1Char('\n'));
    for (const QString &entry : lines) {
        const QStringList fields = entry.split(QLatin1Char('\t'));
        if (fields.size() != 3 || fields.at(0) != QLatin1String("ITEM")) {
            continue;
        }
        const QString &verb = fields.at(1);
        if (verb != QLatin1String("REFRESH") && verb != QLatin1String("PUBLICLINK")
            && verb != QLatin1String("DOWNLOAD_COPY")) {
            continue;
        }
        if (fields.at(2) != QLatin1String("enabled") && fields.at(2) != QLatin1String("disabled")) {
            continue;
        }
        items.append({verb, fields.at(2) == QLatin1String("enabled")});
    }
    return items;
}

QString labelForVerb(const QString &verb)
{
    if (verb == QLatin1String("REFRESH")) {
        return QStringLiteral("Atualizar listagem");
    }
    if (verb == QLatin1String("DOWNLOAD_COPY")) {
        return QStringLiteral("Baixar cópia para…");
    }
    return QStringLiteral("Copiar link público");
}

// Sends one activation verb. PUBLICLINK reads the reply line and puts the
// URL on the clipboard; the URL is public by design and is never labelled
// with any expiry (spec 005, FR-006).
void activateVerb(const QString &verb, const QStringList &paths)
{
    const QString socketPath = brokerSocketPath();
    if (socketPath.isEmpty()) {
        return;
    }
    QElapsedTimer timer;
    timer.start();
    QLocalSocket socket;
    socket.connectToServer(socketPath);
    if (!socket.waitForConnected(remainingMs(timer, kActivationTimeoutMs))) {
        return;
    }
    const QString line = verb + QLatin1Char('\t') + paths.join(QLatin1Char('\t')) + QLatin1Char('\n');
    socket.write(line.toUtf8());
    if (!socket.waitForBytesWritten(remainingMs(timer, kActivationTimeoutMs))) {
        return;
    }
    if (verb == QLatin1String("PUBLICLINK")) {
        QByteArray reply;
        while (reply.size() <= kMaxReplyBytes && remainingMs(timer, kActivationTimeoutMs) > 0) {
            if (!socket.waitForReadyRead(remainingMs(timer, kActivationTimeoutMs))) {
                break;
            }
            reply.append(socket.readAll());
        }
        const QString firstLine = QString::fromUtf8(reply).trimmed();
        if (firstLine.startsWith(QLatin1String("OK\t"))) {
            QGuiApplication::clipboard()->setText(firstLine.mid(3));
        }
    }
}

} // namespace

class RcloneActionPlugin : public KAbstractFileItemActionPlugin
{
    Q_OBJECT

public:
    explicit RcloneActionPlugin(QObject *parent = nullptr)
        : KAbstractFileItemActionPlugin(parent)
    {
    }

    QList<QAction *> actions(const KFileItemListProperties &properties, QWidget *parentWidget) override
    {
        QStringList paths;
        for (const KFileItem &item : properties.items()) {
            const QString localPath = item.localPath();
            // Tab/newline cannot be represented in the line protocol;
            // such names simply get no actions (fail closed).
            if (!localPath.isEmpty() && !localPath.contains(QLatin1Char('\t'))
                && !localPath.contains(QLatin1Char('\n'))) {
                paths.append(localPath);
            }
        }
        if (paths.isEmpty()) {
            return {};
        }
        const QList<MenuReplyItem> reply = queryMenuItems(paths);
        QList<QAction *> actions;
        for (const MenuReplyItem &entry : reply) {
            auto *action = new QAction(parentWidget);
            action->setText(labelForVerb(entry.verb));
            action->setEnabled(entry.enabled);
            const QString verb = entry.verb;
            connect(action, &QAction::triggered, this, [verb, paths] {
                activateVerb(verb, paths);
            });
            actions.append(action);
        }
        return actions;
    }
};

K_PLUGIN_FACTORY_WITH_JSON(RcloneActionFactory, "rcloneactionplugin.json", registerPlugin<RcloneActionPlugin>();)

#include "rcloneactionplugin.moc"
