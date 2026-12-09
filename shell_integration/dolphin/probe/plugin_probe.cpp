// SPDX-License-Identifier: MIT
// Diagnostic oracle for the Dolphin overlay spike: loads the built plugin
// through QPluginLoader and prints getOverlays() for a fixed scenario.
// It never queries rclone; it only exercises the plugin's cache contract.
//
// Modes:
//   plugin_probe <plugin.so>                 assert the fresh-projection mapping
//   plugin_probe <plugin.so> --expect-expired assert that nothing is painted
//   plugin_probe <plugin.so> --bench          time 100k calls (3 repetitions)

#include <KOverlayIconPlugin>

#include <QCoreApplication>
#include <QElapsedTimer>
#include <QFileInfo>
#include <QPluginLoader>
#include <QUrl>
#include <algorithm>
#include <cstdio>

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    if (argc < 2) {
        std::fprintf(stderr, "usage: plugin_probe <path-to-rcloneoverlay.so> [--expect-expired|--bench]\n");
        return 64;
    }
    const QByteArray mode = argc > 2 ? QByteArray(argv[2]) : QByteArray();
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
    // Fixed scenario, configurable root so the probe is not tied to one
    // machine path. DOLPHIN_PROBE_ROOT must contain the demo tree.
    const QByteArray rootEnv = qgetenv("DOLPHIN_PROBE_ROOT");
    const QString root = rootEnv.isEmpty()
        ? QStringLiteral("/tmp/opencode/dolphin-spike/demo")
        : QString::fromLocal8Bit(rootEnv);
    struct Case {
        QString path;
        const char *expected;
    };
    const Case cases[] = {
        {root + QStringLiteral("/a-local.txt"), "rclone-ok"},
        {root + QStringLiteral("/b-syncing.txt"), "rclone-syncing"},
        {root + QStringLiteral("/c-error.txt"), "rclone-error"},
        {root + QStringLiteral("/e-no-badge.txt"), ""},
        {root + QStringLiteral("/subdir/d-remote.txt"), "rclone-remote"},
        {QFileInfo(root).absolutePath() + QStringLiteral("/outside.txt"), ""},
    };
    const bool expectExpired = mode == "--expect-expired";
    int failures = 0;
    for (const Case &test_case : cases) {
        const QStringList overlays = plugin->getOverlays(QUrl::fromLocalFile(test_case.path));
        const QString observed = overlays.join(QLatin1Char(','));
        const QString expected = expectExpired ? QString() : QLatin1String(test_case.expected);
        const bool pass = observed == expected;
        if (!pass) {
            ++failures;
        }
        std::printf("%s %s -> [%s] (expected [%s])\n",
                    pass ? "PASS" : "FAIL",
                    test_case.path.toLocal8Bit().constData(),
                    qPrintable(observed),
                    qPrintable(expected));
    }
    std::printf("PROBE%s: %s (%d failures)\n",
                expectExpired ? " (expired)" : "",
                failures == 0 ? "PASS" : "FAIL",
                failures);

    if (mode == "--bench") {
        constexpr int kIterations = 100000;
        const QUrl target = QUrl::fromLocalFile(cases[0].path);
        double samples[3] = {0.0, 0.0, 0.0};
        for (double &sample : samples) {
            QElapsedTimer timer;
            timer.start();
            int hits = 0;
            for (int i = 0; i < kIterations; ++i) {
                hits += plugin->getOverlays(target).isEmpty() ? 0 : 1;
            }
            const qint64 elapsedUs = timer.nsecsElapsed() / 1000;
            sample = static_cast<double>(elapsedUs) / kIterations;
            std::printf("BENCH run: %.2f us/chamada (%d hits)\n", sample, hits);
        }
        std::sort(samples, samples + 3);
        std::printf("BENCH: min %.2f / mediana %.2f / max %.2f us por getOverlays\n",
                    samples[0], samples[1], samples[2]);
    }
    return failures == 0 ? 0 : 1;
}
