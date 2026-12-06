// SPDX-License-Identifier: MIT
// Diagnostic oracle for the Dolphin overlay spike: loads the built plugin
// through QPluginLoader and prints getOverlays() for a fixed scenario.
// It never queries rclone; it only exercises the plugin's cache contract.

#include <KOverlayIconPlugin>

#include <QCoreApplication>
#include <QElapsedTimer>
#include <QPluginLoader>
#include <QUrl>
#include <cstdio>

namespace {
constexpr const char *kDemoRoot = "/tmp/opencode/dolphin-spike/demo";
}

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    if (argc < 2) {
        std::fprintf(stderr, "usage: plugin_probe <path-to-rcloneoverlay.so>\n");
        return 64;
    }
    QPluginLoader loader(QString::fromLocal8Bit(argv[1]));
    QObject *instance = loader.instance();
    if (instance == nullptr) {
        std::fprintf(stderr, "load failed: %s\n", qPrintable(loader.errorString()));
        return 2;
    }
    auto *plugin = qobject_cast<KOverlayIconPlugin *>(instance);
    if (plugin == nullptr) {
        std::fprintf(stderr, "loaded object is not a KOverlayIconPlugin\n");
        return 3;
    }
    struct Case {
        const char *path;
        const char *expected;
    };
    const Case cases[] = {
        {"/tmp/opencode/dolphin-spike/demo/a-local.txt", "rclone-ok"},
        {"/tmp/opencode/dolphin-spike/demo/b-syncing.txt", "rclone-syncing"},
        {"/tmp/opencode/dolphin-spike/demo/c-error.txt", "rclone-error"},
        {"/tmp/opencode/dolphin-spike/demo/e-no-badge.txt", ""},
        {"/tmp/opencode/dolphin-spike/demo/subdir/d-remote.txt", "rclone-remote"},
        {"/tmp/opencode/dolphin-spike/outside.txt", ""},
    };
    int failures = 0;
    for (const Case &test_case : cases) {
        const QStringList overlays = plugin->getOverlays(QUrl::fromLocalFile(QString::fromLocal8Bit(test_case.path)));
        const QString observed = overlays.join(QLatin1Char(','));
        const bool pass = observed == QLatin1String(test_case.expected);
        if (!pass) {
            ++failures;
        }
        std::printf("%s %s -> [%s] (expected [%s])\n",
                    pass ? "PASS" : "FAIL",
                    test_case.path,
                    qPrintable(observed),
                    test_case.expected);
    }
    std::printf("PROBE: %s (%d failures)\n", failures == 0 ? "PASS" : "FAIL", failures);

    if (argc > 2 && QByteArray(argv[2]) == "--bench") {
        constexpr int kIterations = 100000;
        const QUrl target = QUrl::fromLocalFile(QString::fromLocal8Bit(cases[0].path));
        QElapsedTimer timer;
        timer.start();
        int hits = 0;
        for (int i = 0; i < kIterations; ++i) {
            hits += plugin->getOverlays(target).isEmpty() ? 0 : 1;
        }
        const qint64 elapsedUs = timer.nsecsElapsed() / 1000;
        std::printf("BENCH: %d getOverlays em %lld us (%.2f us/chamada, %d hits)\n",
                    kIterations,
                    static_cast<long long>(elapsedUs),
                    static_cast<double>(elapsedUs) / kIterations,
                    hits);
    }
    return failures == 0 ? 0 : 1;
}
