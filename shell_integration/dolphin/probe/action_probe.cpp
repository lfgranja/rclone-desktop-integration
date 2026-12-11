// SPDX-License-Identifier: MIT
// Diagnostic probe for the Dolphin lite-actions plugin (spec 005, T010).
//
// Loads the built rcloneaction.so through QPluginLoader, instantiates it
// through its KPluginFactory, calls actions() against an in-process fake
// broker (a QLocalServer speaking the canned protocol), asserts the
// offered items and their enabled states, then triggers the REFRESH
// action and asserts the verb reached the fake broker. Prints
// ACTION_PROBE_OK and exits 0 only when every check passed.
//
// Usage: rclone-action-probe <path-to-rcloneaction.so> [runtime-dir]
// Requires QT_QPA_PLATFORM=offscreen (or any platform plugin) at runtime.

#include <KAbstractFileItemActionPlugin>
#include <KFileItem>
#include <KFileItemListProperties>
#include <KPluginFactory>

#include <QAction>
#include <QApplication>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QLocalServer>
#include <QLocalSocket>
#include <QMutex>
#include <QMutexLocker>
#include <QTimer>
#include <QPluginLoader>
#include <QTemporaryDir>
#include <QThread>
#include <QUrl>
#include <QWidget>

#include <cstdio>

namespace {

int fail(const char *what, int code)
{
    std::fprintf(stderr, "ACTION_PROBE_FAIL %s\n", what);
    return code;
}

} // namespace

int main(int argc, char *argv[])
{
    QApplication app(argc, argv);
    if (argc < 2) {
        return fail("usage: rclone-action-probe <plugin.so> [runtime-dir]", 2);
    }
    const QString pluginPath = QString::fromLocal8Bit(argv[1]);

    QTemporaryDir ownedRuntime;
    QString runtimeDir = argc > 2 ? QString::fromLocal8Bit(argv[2]) : ownedRuntime.path();
    if (runtimeDir.isEmpty() || !QDir().mkpath(runtimeDir + QStringLiteral("/rclone-desktop-integration"))) {
        return fail("runtime dir unavailable", 3);
    }
    qputenv("XDG_RUNTIME_DIR", runtimeDir.toUtf8());
    const QString socketPath =
        runtimeDir + QStringLiteral("/rclone-desktop-integration/broker.sock");
    QFile::remove(socketPath);

    // Fake broker: canned protocol replies, every request line recorded.
    // It lives on its own thread with its own event loop: the plugin's
    // synchronous socket waits (waitForConnected/waitForReadyRead) poll
    // only their own fd and would starve a same-thread server.
    QStringList brokerLog;
    QMutex brokerLogMutex;
    QLocalServer server;
    QThread brokerThread;
    server.moveToThread(&brokerThread);
    QObject::connect(&server, &QLocalServer::newConnection, [&] {
        QLocalSocket *socket = server.nextPendingConnection();
        std::fprintf(stderr, "fakebroker: connection accepted\n");
        QObject::connect(socket, &QLocalSocket::readyRead, [&brokerLog, &brokerLogMutex, socket] {
            const QString data = QString::fromUtf8(socket->readAll());
            std::fprintf(stderr, "fakebroker: read [%s]\n", qPrintable(data));
            for (const QString &line : data.split(QLatin1Char('\n'))) {
                if (line.isEmpty()) {
                    continue;
                }
                {
                    QMutexLocker locker(&brokerLogMutex);
                    brokerLog.append(line);
                }
                if (line.startsWith(QLatin1String("MENU_ITEMS"))) {
                    socket->write("ITEM\tREFRESH\tenabled\nITEM\tPUBLICLINK\tdisabled\n");
                } else if (line.startsWith(QLatin1String("REFRESH"))) {
                    socket->write("OK\n");
                } else if (line.startsWith(QLatin1String("PUBLICLINK"))) {
                    socket->write("OK\thttps://example.invalid/probe\n");
                } else {
                    socket->write("ERR\tinvalid\n");
                }
                socket->flush();
            }
        });
    });
    brokerThread.start();
    QTimer::singleShot(0, &server, [&server, socketPath] {
        server.listen(socketPath);
    });
    for (int attempt = 0; attempt < 200 && !server.isListening(); ++attempt) {
        QThread::msleep(10);
    }
    if (!server.isListening()) {
        brokerThread.quit();
        brokerThread.wait();
        return fail("fake broker listen failed", 4);
    }
    // Every failure path past this point must stop the broker thread
    // before returning: its lambdas capture stack references above.
    auto bail = [&brokerThread](int code) {
        brokerThread.quit();
        brokerThread.wait();
        return code;
    };

    QPluginLoader loader(pluginPath);
    QObject *instance = loader.instance();
    if (instance == nullptr) {
        std::fprintf(stderr, "loader error: %s\n", qPrintable(loader.errorString()));
        return bail(fail("plugin load failed", 5));
    }
    KAbstractFileItemActionPlugin *plugin = qobject_cast<KAbstractFileItemActionPlugin *>(instance);
    if (plugin == nullptr) {
        if (auto *factory = qobject_cast<KPluginFactory *>(instance)) {
            plugin = factory->create<KAbstractFileItemActionPlugin>();
        }
    }
    if (plugin == nullptr) {
        return bail(fail("plugin does not provide KAbstractFileItemActionPlugin", 6));
    }

    const QString target =
        QDir::temp().filePath(QStringLiteral("rclone-action-probe-target.txt"));
    const KFileItemList items{KFileItem(QUrl::fromLocalFile(target))};
    for (const KFileItem &item : items) {
        std::fprintf(stderr, "item url=[%s] localPath=[%s] isLocalFile=%d\n",
                     qPrintable(item.url().toString()), qPrintable(item.localPath()),
                     item.isLocalFile() ? 1 : 0);
    }
    const KFileItemListProperties properties(items);
    QWidget parent;
    const QList<QAction *> actions = plugin->actions(properties, &parent);
    if (actions.size() != 2) {
        QStringList logSnapshot;
        {
            QMutexLocker locker(&brokerLogMutex);
            logSnapshot = brokerLog;
        }
        std::fprintf(stderr, "actions=%d broker-log=%d\n", actions.size(), logSnapshot.size());
        for (QAction *action : actions) {
            std::fprintf(stderr, "  action text=[%s] enabled=%d\n", qPrintable(action->text()), action->isEnabled() ? 1 : 0);
        }
        for (const QString &line : logSnapshot) {
            std::fprintf(stderr, "  broker: %s\n", qPrintable(line));
        }
        return bail(fail("expected exactly 2 actions from the fake broker", 7));
    }
    bool sawRefresh = false;
    bool sawPublicLinkDisabled = false;
    for (QAction *action : actions) {
        std::fprintf(stderr, "  action text=[%s] enabled=%d\n", qPrintable(action->text()), action->isEnabled() ? 1 : 0);
    }
    for (QAction *action : actions) {
        if (action->text() == QLatin1String("Atualizar listagem")) {
            sawRefresh = action->isEnabled();
        }
        if (action->text() == QStringLiteral("Copiar link público")) {
            sawPublicLinkDisabled = !action->isEnabled();
        }
    }
    if (!sawRefresh) {
        return bail(fail("REFRESH item missing or disabled", 8));
    }
    if (!sawPublicLinkDisabled) {
        return bail(fail("PUBLICLINK item missing or wrongly enabled", 9));
    }

    // Trigger REFRESH and wait (bounded) for the verb to reach the broker.
    for (QAction *action : actions) {
        if (action->text() == QLatin1String("Atualizar listagem")) {
            action->trigger();
        }
    }
    bool sawRefreshVerb = false;
    for (int attempt = 0; attempt < 100 && !sawRefreshVerb; ++attempt) {
        app.processEvents();
        {
            QMutexLocker locker(&brokerLogMutex);
            sawRefreshVerb = brokerLog.contains(QStringLiteral("REFRESH\t") + target);
        }
        if (!sawRefreshVerb) {
            QThread::msleep(10);
        }
    }
    if (!sawRefreshVerb) {
        return bail(fail("REFRESH verb never reached the fake broker", 10));
    }

    brokerThread.quit();
    brokerThread.wait();
    std::printf("ACTION_PROBE_OK actions=2 refresh-verb-seen broker-log=%d-lines\n", brokerLog.size());
    return 0;
}
