// SPDX-License-Identifier: MIT
// Dolphin overlay plugin for rclone-desktop-integration (spike).
//
// Thin shell extension: it only reads the ephemeral projection published by
// the app (ADR 0005) and answers O(1) from an in-memory cache. It never
// queries rclone, never spawns a process and never blocks in getOverlays().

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
#include <QUrl>

namespace {

constexpr qint64 kMaxProjectionBytes = 4 * 1024 * 1024;

QString projectionPath()
{
    const QByteArray runtime = qgetenv("XDG_RUNTIME_DIR");
    if (runtime.isEmpty()) {
        return {};
    }
    return QString::fromLocal8Bit(runtime)
        + QStringLiteral("/rclone-desktop-integration/overlay-projection.json");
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
        connect(m_watcher, &QFileSystemWatcher::fileChanged, this, &RcloneOverlayPlugin::reload);
        connect(m_watcher, &QFileSystemWatcher::directoryChanged, this, &RcloneOverlayPlugin::reload);
        reload();
    }

    // Called from Dolphin's main thread for every visible file: cache lookup only.
    QStringList getOverlays(const QUrl &item) override
    {
        if (!item.isLocalFile()) {
            return {};
        }
        const qint64 now = QDateTime::currentMSecsSinceEpoch();
        if (now > m_expiresAtMs) {
            return {};
        }
        const QString badge = m_badges.value(item.toLocalFile());
        if (badge.isEmpty()) {
            return {};
        }
        return {QStringLiteral("rclone-") + badge};
    }

private Q_SLOTS:
    void reload()
    {
        m_badges.clear();
        m_expiresAtMs = 0;
        if (!m_path.isEmpty()) {
            QFile file(m_path);
            if (file.open(QIODevice::ReadOnly) && file.size() <= kMaxProjectionBytes) {
                const QJsonObject root = QJsonDocument::fromJson(file.readAll()).object();
                m_expiresAtMs = static_cast<qint64>(root.value(QStringLiteral("expiresAtMs")).toDouble(0));
                const QJsonArray entries = root.value(QStringLiteral("entries")).toArray();
                for (const QJsonValue &entry : entries) {
                    const QJsonObject object = entry.toObject();
                    const QString path = object.value(QStringLiteral("path")).toString();
                    const QString badge = object.value(QStringLiteral("badge")).toString();
                    if (!path.isEmpty() && !badge.isEmpty()) {
                        m_badges.insert(path, badge);
                    }
                }
            }
        }
        // Atomic replacement drops the file watch: re-add it.
        watchLocation();
        for (auto it = m_badges.constBegin(); it != m_badges.constEnd(); ++it) {
            Q_EMIT overlaysChanged(QUrl::fromLocalFile(it.key()),
                                  {QStringLiteral("rclone-") + it.value()});
        }
    }

private:
    void watchLocation()
    {
        if (m_path.isEmpty()) {
            return;
        }
        if (!m_watcher->files().contains(m_path)) {
            m_watcher->addPath(m_path);
        }
        const QString directory = QFileInfo(m_path).absolutePath();
        if (!m_watcher->directories().contains(directory)) {
            m_watcher->addPath(directory);
        }
    }

    QString m_path;
    QFileSystemWatcher *m_watcher = nullptr;
    QHash<QString, QString> m_badges;
    qint64 m_expiresAtMs = 0;
};

#include "rcloneoverlayplugin.moc"
