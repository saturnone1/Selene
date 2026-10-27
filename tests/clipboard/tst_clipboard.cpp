#include <QtTest>
#include <QJsonDocument>
#include <QJsonObject>
#include <QProcess>
#include <QSettings>
#include <QSslSocket>
#include <QTcpServer>
#include <QTemporaryDir>
#include "streaming/clipboardstate.h"
#include "streaming/clipboardsync.h"
#include "backend/nvcomputer.h"

// A real TLS peer exercises certificate pinning, bounded JSON, asynchronous
// shutdown and the same SDL clipboard calls used during a streaming session.
class ClipboardHost : public QTcpServer {
public:
    QSslCertificate certificate;
    QSslKey key;
    QString text = "host before connection";
    int revision = 1;
    int requests = 0;
    int writes = 0;
    int status = 200;
    bool stall = false;

protected:
    void incomingConnection(qintptr descriptor) override {
        auto* socket = new QSslSocket(this);
        socket->setSocketDescriptor(descriptor);
        socket->setLocalCertificate(certificate);
        socket->setPrivateKey(key);
        socket->setPeerVerifyMode(QSslSocket::QueryPeer);
        auto bytes = std::make_shared<QByteArray>();
        auto handled = std::make_shared<bool>(false);
        connect(socket, &QSslSocket::readyRead, socket, [this, socket, bytes, handled] {
            *bytes += socket->readAll();
            const auto split = bytes->indexOf("\r\n\r\n");
            if (*handled || split < 0) return;
            int length = 0;
            for (const auto& line : bytes->left(split).split('\n')) {
                if (line.toLower().startsWith("content-length:")) length = line.mid(15).trimmed().toInt();
            }
            if (bytes->size() < split + 4 + length) return;
            *handled = true;
            ++requests;
            if (stall) return;
            const auto request = QJsonDocument::fromJson(bytes->mid(split + 4, length)).object();
            int code = status;
            if (code == 200 && request.contains("text")) {
                if (request["version"].toString() != QString::number(revision)) code = 409;
                else { text = request["text"].toString(); ++revision; ++writes; }
            }
            const bool changed = request["version"].toString() != QString::number(revision) || request.contains("text");
            const auto body = QJsonDocument(QJsonObject{{"protocol", 1}, {"version", QString::number(revision)},
                                                       {"text", changed ? QJsonValue(text) : QJsonValue(QJsonValue::Null)}}).toJson(QJsonDocument::Compact);
            socket->write("HTTP/1.1 " + QByteArray::number(code) + " Result\r\nContent-Type: application/json\r\nContent-Length: " + QByteArray::number(body.size()) + "\r\nConnection: close\r\n\r\n" + body);
            socket->disconnectFromHost();
        });
        socket->startServerEncryption();
    }
};

class ClipboardTests : public QObject {
    Q_OBJECT
    QTemporaryDir m_Settings;
    QTemporaryDir m_Credentials;
    QSslCertificate m_Certificate;
    QSslKey m_Key;

    static bool pump(ClipboardSync& sync, const std::function<bool()>& done, int timeout = 5000, bool active = true) {
        QElapsedTimer timer;
        timer.start();
        while (timer.elapsed() < timeout) {
            sync.tick(active);
            if (done()) return true;
            QTest::qWait(10);
        }
        return false;
    }
    static QString local() {
        char* text = SDL_GetClipboardText();
        const auto result = QString::fromUtf8(text ? text : "");
        SDL_free(text);
        return result;
    }
    void configure(ClipboardHost& host, NvComputer& computer) {
        host.certificate = m_Certificate;
        host.key = m_Key;
        QVERIFY(host.listen(QHostAddress::LocalHost, 0));
        computer.activeAddress = NvAddress("127.0.0.1", DEFAULT_HTTP_PORT);
        computer.activeHttpsPort = host.serverPort();
        computer.serverCert = m_Certificate;
        computer.isNvidiaServerSoftware = false;
    }

private slots:
    void initTestCase() {
        QVERIFY(m_Settings.isValid());
        QCoreApplication::setOrganizationName("MoonlightClipboardTests");
        QCoreApplication::setApplicationName("isolated");
        QSettings::setDefaultFormat(QSettings::IniFormat);
        QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, m_Settings.path());
        QVERIFY(SDL_setenv("SDL_VIDEODRIVER", "dummy", 1) == 0);
        QVERIFY(SDL_Init(SDL_INIT_VIDEO) == 0);
        const auto keyPath = m_Credentials.filePath("key.pem");
        const auto certPath = m_Credentials.filePath("cert.pem");
        QProcess openssl;
        openssl.start("openssl", {"req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", keyPath,
                                 "-out", certPath, "-days", "1", "-subj", "/CN=localhost"});
        QVERIFY(openssl.waitForFinished(10000));
        QCOMPARE(openssl.exitCode(), 0);
        QFile certificate(certPath), key(keyPath);
        QVERIFY(certificate.open(QIODevice::ReadOnly));
        QVERIFY(key.open(QIODevice::ReadOnly));
        m_Certificate = QSslCertificate(certificate.readAll());
        m_Key = QSslKey(key.readAll(), QSsl::Rsa);
        QVERIFY(!m_Certificate.isNull());
    }
    void cleanupTestCase() { SDL_Quit(); }
    void init() { SDL_SetClipboardText("local before connection"); }

    void activationPreservesExistingClipboards() {
        ClipboardState state;
        state.activate("local");
        QVERIFY(!state.request().text);
        QVERIFY(!state.complete(state.request(), "host:1", "host", false));
        QVERIFY(!state.request().text);
    }
    void copiesDuringInitialPollAreRetained() {
        ClipboardState state;
        state.activate("initial");
        const auto initial = state.request();
        state.observe("new copy");
        QVERIFY(!state.complete(initial, "host:1", "host", false));
        QCOMPARE(state.request().text.value(), std::string("new copy"));
    }
    void delayedPollCannotOverwriteNewLocalCopy() {
        ClipboardState state;
        state.activate("initial");
        state.complete(state.request(), "host:1", "host", false);
        const auto poll = state.request();
        state.observe("new local");
        QVERIFY(!state.complete(poll, "host:2", "new remote", false));
        QCOMPARE(state.request().text.value(), std::string("new local"));
    }
    void lateWriteAcknowledgementKeepsNewerCopyPending() {
        ClipboardState state;
        state.activate("initial");
        state.complete(state.request(), "host:1", "host", false);
        state.observe("one");
        const auto write = state.request();
        state.observe("two");
        QVERIFY(!state.complete(write, "host:2", "one", false));
        QCOMPARE(state.request().text.value(), std::string("two"));
    }
    void switchingPaneRejectsItsOldResponses() {
        ClipboardState state;
        state.activate("local");
        const auto old = state.request();
        state.deactivate();
        state.activate("local");
        QVERIFY(!state.complete(old, "old:9", "stale", false));
        QVERIFY(state.request().version.empty());
    }
    void remoteCopyDoesNotEchoBack() {
        ClipboardState state;
        state.activate("local");
        state.complete(state.request(), "host:1", "host", false);
        const auto text = state.complete(state.request(), "host:2", "remote", false);
        QVERIFY(text);
        state.applied(*text);
        state.observe("remote");
        QVERIFY(!state.request().text);
    }
    void nonTextDoesNotBecomeAnEmptyCopy() {
        ClipboardState state;
        state.activate("local");
        state.complete(state.request(), "host:1", "host", false);
        state.observe(std::nullopt);
        QVERIFY(!state.request().text);
        QVERIFY(!state.complete(state.request(), "host:2", std::nullopt, false));
    }
    void temporaryLocalClipboardFailureRetriesRemoteCopy() {
        ClipboardState state;
        state.activate("local");
        state.complete(state.request(), "host:1", "host", false);
        const auto poll = state.request();
        QVERIFY(state.complete(poll, "host:2", "new remote", false));
        state.retryRemote(poll);
        QCOMPARE(state.request().version, std::string("host:1"));
        QCOMPARE(state.complete(state.request(), "host:2", "new remote", false).value(), std::string("new remote"));
        state.applied("new remote");
        QVERIFY(!state.request().text);
    }
    void explicitPasteUsesTextCopiedBeforeActivation() {
        ClipboardState state;
        state.activate("local");
        state.copy("local");
        state.complete(state.request(), "host:1", "host", false);
        QCOMPARE(state.request().text.value(), std::string("local"));
    }
    void bidirectionalUnicodeOverPinnedTls() {
        ClipboardHost host;
        NvComputer computer;
        configure(host, computer);
        ClipboardSync sync(&computer);
        QVERIFY(pump(sync, [&] { return host.requests >= 2; }));
        QCOMPARE(local(), QString("local before connection"));
        QCOMPARE(host.text, QString("host before connection"));
        const auto text = QString::fromUtf8("로컬 😀\r\n두 번째 줄\n");
        SDL_SetClipboardText(text.toUtf8().constData());
        QVERIFY(pump(sync, [&] { return host.text == text; }));
        host.text = QString::fromUtf8("원격 → 로컬\n🌙");
        ++host.revision;
        QVERIFY(pump(sync, [&] { return local() == host.text; }));
        QCOMPARE(host.writes, 1);
    }
    void pasteWaitsForRemoteClipboardAndReplaysKeyUps() {
        ClipboardHost host;
        NvComputer computer;
        configure(host, computer);
        ClipboardSync sync(&computer);
        sync.tick(true);
        SDL_Event paste{};
        paste.type = SDL_KEYDOWN;
        paste.key.keysym.sym = SDLK_v;
        paste.key.keysym.mod = KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));
        SDL_Event release{};
        release.type = SDL_KEYUP;
        release.key.keysym.sym = SDLK_LCTRL;
        QVERIFY(sync.filterInput(release));
        SDL_Event replay{};
        QVERIFY(!sync.takeEvent(replay));
        QVERIFY(pump(sync, [&] { return sync.takeEvent(replay); }));
        QCOMPARE(host.text, QString("local before connection"));
        QCOMPARE(replay.key.keysym.sym, SDLK_v);
        QVERIFY(sync.takeEvent(replay));
        QCOMPARE(replay.type, Uint32(SDL_KEYUP));
        QCOMPARE(replay.key.keysym.sym, SDLK_LCTRL);
    }
    void inactivePaneNeitherPollsNorCopies() {
        ClipboardHost host;
        NvComputer computer;
        configure(host, computer);
        ClipboardSync sync(&computer);
        QVERIFY(!pump(sync, [&] { return host.requests != 0; }, 600, false));
        QCOMPARE(host.requests, 0);
    }
    void oldHostFallsBackWithoutHoldingPaste() {
        ClipboardHost host;
        host.status = 404;
        NvComputer computer;
        configure(host, computer);
        ClipboardSync sync(&computer);
        QVERIFY(pump(sync, [&] { return host.requests > 0; }));
        pump(sync, [] { return false; }, 300);
        SDL_Event paste{};
        paste.type = SDL_KEYDOWN;
        paste.key.keysym.sym = SDLK_v;
        paste.key.keysym.mod = KMOD_CTRL;
        QVERIFY(!sync.filterInput(paste));
    }
    void shutdownAbortsStalledRequests() {
        ClipboardHost host;
        host.stall = true;
        NvComputer computer;
        configure(host, computer);
        ClipboardSync sync(&computer);
        QVERIFY(pump(sync, [&] { return host.requests > 0; }));
        QElapsedTimer elapsed;
        elapsed.start();
        sync.stop();
        QVERIFY(elapsed.elapsed() < 1000);
    }
    void oversizedLocalTextIsNotUploaded() {
        ClipboardHost host;
        NvComputer computer;
        configure(host, computer);
        ClipboardSync sync(&computer);
        QVERIFY(pump(sync, [&] { return host.requests >= 2; }));
        const QByteArray oversized(int(ClipboardState::MaxTextBytes + 1), 'a');
        SDL_SetClipboardText(oversized.constData());
        pump(sync, [] { return false; }, 500);
        QCOMPARE(host.writes, 0);
    }
    void certificateMismatchNeverReceivesClipboardText() {
        ClipboardHost host;
        NvComputer computer;
        configure(host, computer);
        const auto path = m_Credentials.filePath("different.pem");
        QProcess openssl;
        openssl.start("openssl", {"req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", m_Credentials.filePath("different.key"),
                                 "-out", path, "-days", "1", "-subj", "/CN=different"});
        QVERIFY(openssl.waitForFinished(10000));
        QCOMPARE(openssl.exitCode(), 0);
        QFile certificate(path);
        QVERIFY(certificate.open(QIODevice::ReadOnly));
        computer.serverCert = QSslCertificate(certificate.readAll());
        QVERIFY(computer.serverCert != host.certificate);
        ClipboardSync sync(&computer);
        pump(sync, [] { return false; }, 600);
        QCOMPARE(host.requests, 0);
        QCOMPARE(local(), QString("local before connection"));
    }
    void deactivatingPaneDropsBufferedPasteKeys() {
        ClipboardHost host;
        NvComputer computer;
        configure(host, computer);
        ClipboardSync sync(&computer);
        sync.tick(true);
        SDL_Event paste{};
        paste.type = SDL_KEYDOWN;
        paste.key.keysym.sym = SDLK_v;
        paste.key.keysym.mod = KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));
        sync.tick(false);
        QVERIFY(!sync.takeEvent(paste));
        // A canceled request that had not started must not strand m_InFlight.
        QVERIFY(pump(sync, [&] { return host.requests > 0; }));
    }
};

QTEST_GUILESS_MAIN(ClipboardTests)
#include "tst_clipboard.moc"
