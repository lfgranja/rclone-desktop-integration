// SPDX-License-Identifier: MIT
// Dolphin overlay plugin for rclone-desktop-integration (spike).
//
// Thin shell extension: it only reads the ephemeral projection published by
// the app (ADR 0005) and answers O(1) from an in-memory cache. It never
// queries rclone, never spawns a process and never blocks in getOverlays().
//
// Trust boundary: the projection is written by the same user in a 0700
// runtime directory as a 0600 file. It carries display-only badge names; this
// plugin still whitelists them and validates the snapshot contract (schema,
// freshness, roots, monotonic generation) so a stale or forged file cannot
// paint anything outside the managed roots.

#include <KOverlayIconPlugin>

#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QFileSystemWatcher>
#include <QHash>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QStringList>
#include <QTimer>
#include <QUrl>

#include <climits>

namespace {

constexpr qint64 kMaxProjectionBytes = 4 * 1024 * 1024;
constexpr qint64 kSchemaVersion = 1;
constexpr int kReloadDebounceMs = 150;

QString projectionPath()
{
    const QByteArray runtime = qgetenv("XDG_RUNTIME_DIR");
    if (runtime.isEmpty()) {
        return {};
    }
    return QString::fromLocal8Bit(runtime)
        + QStringLiteral("/rclone-desktop-integration/overlay-projection.json");
}

bool isKnownBadge(const QString &badge)
{
    return badge == QLatin1String("ok") || badge == QLatin1String("remote")
        || badge == QLatin1String("partial") || badge == QLatin1String("syncing")
        || badge == QLatin1String("error") || badge == QLatin1String("unavailable");
}

bool isInsideRoots(const QString &path, const QStringList &roots)
{
    for (const QString &root : roots) {
        const QString trimmed = root.endsWith(QLatin1Char('/')) ? root.chopped(1) : root;
        if (!trimmed.isEmpty()
            && (path == trimmed || path.startsWith(trimmed + QLatin1Char('/')))) {
            return true;
        }
    }
    return false;
}

qint64 integerField(const QJsonObject &object, const char *key)
{
    return static_cast<qint64>(object.value(QLatin1String(key)).toDouble(0));
}

QStringList stringArray(const QJsonValue &value)
{
    QStringList out;
    const QJsonArray array = value.toArray();
    for (const QJsonValue &item : array) {
        if (item.isString()) {
            out.append(item.toString());
        }
    }
    return out;
}

} // namespace

class RcloneOverlayPlugin : public KOverlayIconPlugin
{
    Q_OBJECT
    Q_PLUGIN_METADATA(IID "org.kde.overlayicon.rclone" FILE "rcloneoverlayplugin.json")

public:
    RcloneOverlayPlugin()
        : m_path(projectionPath())
    {
        m_watcher = new QFileSystemWatcher(this);
        watchLocation();
        connect(m_watcher, &QFileSystemWatcher::fileChanged, this, &RcloneOverlayPlugin::scheduleReload);
        connect(m_watcher, &QFileSystemWatcher::directoryChanged, this, &RcloneOverlayPlugin::scheduleReload);

        m_reloadTimer = new QTimer(this);
        m_reloadTimer->setSingleShot(true);
        m_reloadTimer->setInterval(kReloadDebounceMs);
        connect(m_reloadTimer, &QTimer::timeout, this, &RcloneOverlayPlugin::reload);

        m_expiryTimer = new QTimer(this);
        m_expiryTimer->setSingleShot(true);
        connect(m_expiryTimer, &QTimer::timeout, this, &RcloneOverlayPlugin::expire);

        reload();
    }

    // Called from Dolphin's main thread for every visible file: O(1) only.
    QStringList getOverlays(const QUrl &item) override
    {
        if (!item.isLocalFile()) {
            return {};
        }
        const qint64 now = QDateTime::currentMSecsSinceEpoch();
        if (now < m_generatedAtMs || now > m_expiresAtMs) {
            return {};
        }
        const QString badge = m_badges.value(item.toLocalFile());
        if (badge.isEmpty()) {
            return {};
        }
        return {QStringLiteral("rclone-") + badge};
    }

private Q_SLOTS:
    void scheduleReload()
    {
        m_reloadTimer->start();
    }

    void expire()
    {
        emitCleared(m_badges);
        m_badges.clear();
        m_generatedAtMs = 0;
        m_expiresAtMs = 0;
    }

    void reload()
    {
        const QHash<QString, QString> previous = m_badges;
        QHash<QString, QString> next;
        qint64 generatedAt = 0;
        qint64 expiresAt = 0;
        bool valid = false;

        if (!m_path.isEmpty()) {
            QFile file(m_path);
            if (file.open(QIODevice::ReadOnly)) {
                // Read at most cap+1 bytes so a growing file cannot bypass the cap.
                const QByteArray payload = file.read(kMaxProjectionBytes + 1);
                if (payload.size() <= kMaxProjectionBytes) {
                    const QJsonObject root = QJsonDocument::fromJson(payload).object();
                    const qint64 now = QDateTime::currentMSecsSinceEpoch();
                    const qint64 candidateGenerated = integerField(root, "generatedAtMs");
                    const qint64 candidateExpires = integerField(root, "expiresAtMs");
                    const qint64 generation = integerField(root, "generation");
                    const QStringList roots = stringArray(root.value(QStringLiteral("roots")));
                    const bool schemaOk =
                        integerField(root, "schemaVersion") == kSchemaVersion;
                    const bool fresh = candidateGenerated <= now && now <= candidateExpires;
                    const bool monotonic = generation >= m_lastGeneration;
                    if (schemaOk && fresh && monotonic) {
                        const QJsonArray entries = root.value(QStringLiteral("entries")).toArray();
                        for (const QJsonValue &entry : entries) {
                            const QJsonObject object = entry.toObject();
                            const QString path = object.value(QStringLiteral("path")).toString();
                            const QString badge = object.value(QStringLiteral("badge")).toString();
                            if (path.isEmpty() || !isKnownBadge(badge)
                                || !isInsideRoots(path, roots)) {
                                continue;
                            }
                            next.insert(path, badge);
                        }
                        m_lastGeneration = generation;
                        generatedAt = candidateGenerated;
                        expiresAt = candidateExpires;
                        valid = true;
                    }
                }
            }
        }

        m_badges = next;
        m_generatedAtMs = valid ? generatedAt : 0;
        m_expiresAtMs = valid ? expiresAt : 0;

        // Emit only real changes; removals clear the cached badge.
        for (auto it = m_badges.constBegin(); it != m_badges.constEnd(); ++it) {
            if (previous.value(it.key()) != it.value()) {
                Q_EMIT overlaysChanged(QUrl::fromLocalFile(it.key()),
                                      {QStringLiteral("rclone-") + it.value()});
            }
        }
        for (auto it = previous.constBegin(); it != previous.constEnd(); ++it) {
            if (!m_badges.contains(it.key())) {
                Q_EMIT overlaysChanged(QUrl::fromLocalFile(it.key()), {});
            }
        }

        // Atomic replacement drops the file watch: re-add what exists now.
        watchLocation();

        if (m_expiresAtMs > 0) {
            const qint64 remaining = m_expiresAtMs - QDateTime::currentMSecsSinceEpoch();
            if (remaining <= 0) {
                expire();
            } else {
                m_expiryTimer->start(static_cast<int>(qMin<qint64>(remaining, INT_MAX)));
            }
        } else {
            m_expiryTimer->stop();
        }
    }

private:
    void watchLocation()
    {
        if (m_path.isEmpty()) {
            return;
        }
        if (QFile::exists(m_path) && !m_watcher->files().contains(m_path)) {
            m_watcher->addPath(m_path);
        }
        // Watch the nearest existing ancestor so a runtime directory created
        // after Dolphin starts is still noticed (retry on directoryChanged).
        QString directory = QFileInfo(m_path).absolutePath();
        while (!directory.isEmpty() && !QDir(directory).exists()
               && directory != QLatin1String("/")) {
            directory = QFileInfo(directory).absolutePath();
        }
        if (!directory.isEmpty() && !m_watcher->directories().contains(directory)) {
            m_watcher->addPath(directory);
        }
    }

    void emitCleared(const QHash<QString, QString> &badges)
    {
        for (auto it = badges.constBegin(); it != badges.constEnd(); ++it) {
            Q_EMIT overlaysChanged(QUrl::fromLocalFile(it.key()), {});
        }
    }

    QString m_path;
    QFileSystemWatcher *m_watcher = nullptr;
    QTimer *m_reloadTimer = nullptr;
    QTimer *m_expiryTimer = nullptr;
    QHash<QString, QString> m_badges;
    qint64 m_generatedAtMs = 0;
    qint64 m_expiresAtMs = 0;
    qint64 m_lastGeneration = 0;
};

#include "rcloneoverlayplugin.moc"
