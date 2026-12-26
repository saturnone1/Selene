// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include <QtTest>
#include <QJsonDocument>
#include <QJsonObject>
#include <QProcess>
#include <QSettings>
#include <QSslSocket>
#include <QTcpServer>
#include <QTemporaryDir>
#include "streaming/clipboardstate.h"
#include "workspace/workspaceclipboard.h"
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


class ClipboardTestBroker {
public:
    void attach(ClipboardSync& sync, const QString& id) {
        peers.append(&sync);
        sources[id]=&sync;
        sync.setCopyRetryHandler([this] {if(auto* source=sources.value(state.source()))source->flushCopy();});
        sync.setCopyResultHandler([this,id](const ClipboardCopyUpdate& update) {
            if(update.pending) state.begin(id,update);
            else {
                std::optional<std::string> current;
                if(SDL_HasClipboardText()) {char* text=SDL_GetClipboardText();if(text){current=std::string(text);SDL_free(text);}}
                state.complete(id,update,current,[](const std::string& text){return SDL_SetClipboardText(text.c_str())==0;});
            }
            for(auto* pane:peers)pane->setCopyBarrier(state.pending(),state.succeeded());
        });
    }
    WorkspaceClipboard state;
    QList<ClipboardSync*> peers;
    QMap<QString,ClipboardSync*> sources;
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

    void auditManualCopyEqualToPreviousRemoteMustWin() {
        WorkspaceClipboard c;
        std::optional<std::string> local="initial";
        auto publish=[&](const std::string& text){local=text;return true;};
        ClipboardCopyUpdate first{1,10,true,false,{},local}; c.begin("one",first);
        first.pending=false; first.success=true; first.text="previous remote text";
        QVERIFY(c.complete("one",first,local,publish));
        local="intermediate PC copy";c.localChanged(15);
        ClipboardCopyUpdate pending{1,20,true,false,{},local}; c.begin("four",pending);
        // A new PC copy happens while the remote read is still pending. Its
        // contents happen to match the earlier remote publication.
        local="previous remote text";c.localChanged(21);
        pending.pending=false;pending.success=true;pending.text="late remote text";
        c.complete("four",pending,local,publish);
        QCOMPARE(local.value(),std::string("previous remote text"));
    }
    void auditFreshLocalCopyMustNotRetryFailedRemoteSource() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        int retries=0;sync.setCopyRetryHandler([&]{++retries;});
        sync.setCopyBarrier(true);sync.setCopyBarrier(false,false);
        SDL_SetClipboardText("new PC copy after failed remote copy");
        sync.tick(true);
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));
        QCOMPARE(retries,0);
    }
    void auditRapidReturnMustNotReplacePendingExplicitCopyWithOldDestination() {
        ClipboardHost source,destination;NvComputer a,b;configure(source,a);configure(destination,b);
        ClipboardSync one(&a),four(&b);ClipboardTestBroker broker;broker.attach(one,"one");broker.attach(four,"four");
        QVERIFY(pump(one,[&]{return source.requests>=2;}));
        SDL_Event copy{};copy.type=SDL_KEYDOWN;copy.key.keysym.sym=SDLK_c;copy.key.keysym.mod=KMOD_CTRL;
        one.notifyInputDelivered(copy);
        source.text="new explicit copy from one";++source.revision;
        one.flushCopy();one.tick(false);four.tick(true);
        // Return immediately, before either host has replied. Nothing was
        // copied on the briefly selected destination.
        four.flushCopy();four.tick(false);one.tick(true);
        QElapsedTimer timer;timer.start();
        while(timer.elapsed()<1800 && (broker.state.pending() || local()!=source.text)) {
            one.tick(true);four.tick(false);QTest::qWait(10);
        }
        QCOMPARE(local(),QString("new explicit copy from one"));
    }
    void newLocalClipboardEventClearsFailedSourceEvenForIdenticalText() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        int retries=0;sync.setCopyRetryHandler([&]{++retries;});
        sync.setCopyBarrier(true);sync.setCopyBarrier(false,false);
        sync.localClipboardChanged();
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));QCOMPARE(retries,0);
        SDL_Event replay{};QVERIFY(pump(sync,[&]{return sync.takeEvent(replay);}));
    }
    void manualCopyDuringFailedCaptureSupersedesItsFailure() {
        WorkspaceClipboard c;std::optional<std::string> local="before";
        ClipboardCopyUpdate copy{1,10,true,false,{},local};c.begin("one",copy);
        local="manual";c.localChanged(11);copy.pending=false;
        int writes=0;c.complete("one",copy,local,[&](const std::string&){++writes;return true;});
        QVERIFY(c.succeeded());QVERIFY(c.source().isEmpty());QCOMPARE(writes,0);
    }
    void ownPublicationDoesNotCountAsManualCopy() {
        WorkspaceClipboard c;std::optional<std::string> local="before";
        ClipboardCopyUpdate copy{1,10,true,false,{},local};c.begin("one",copy);
        copy.pending=false;copy.success=true;copy.text="first";
        QVERIFY(c.complete("one",copy,local,[&](const std::string& text){local=text;c.localChanged(100);return true;}));
        ClipboardCopyUpdate next{1,20,true,false,{},local};c.begin("four",next);
        next.pending=false;next.success=true;next.text="second";
        QVERIFY(c.complete("four",next,local,[&](const std::string& text){local=text;return true;}));
        QCOMPARE(local.value(),std::string("second"));
    }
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

    void coordinatorOrdersIntentsInsteadOfReplyArrival() {
        for(bool newestReplyFirst:{false,true}) {
            WorkspaceClipboard coordinator;std::optional<std::string> local="local";
            ClipboardCopyUpdate a{1,10,true,false,{},local},b{1,20,true,false,{},local};
            coordinator.begin("one",a);coordinator.begin("four",b);
            auto publish=[&](const std::string& text){local=text;return true;};
            a.pending=b.pending=false;a.success=b.success=true;a.text="older";b.text="newer";
            if(newestReplyFirst){
                QVERIFY(coordinator.complete("four",b,local,publish));QVERIFY(!coordinator.pending());
                QVERIFY(!coordinator.complete("one",a,local,publish));
            }else{
                QVERIFY(!coordinator.complete("one",a,local,publish));QCOMPARE(local.value(),std::string("local"));
                QVERIFY(coordinator.complete("four",b,local,publish));
            }
            QCOMPARE(local.value(),std::string("newer"));QVERIFY(!coordinator.pending());
        }
    }
    void coordinatorHandlesLateStartAndDuplicateCompletions() {
        WorkspaceClipboard coordinator;std::optional<std::string> local="local";
        ClipboardCopyUpdate a{1,10,true,false,{},local},b{1,20,true,false,{},local};
        auto publish=[&](const std::string& text){local=text;return true;};
        coordinator.begin("one",a);a.pending=false;a.success=true;a.text="older";
        QVERIFY(coordinator.complete("one",a,local,publish));
        // Newer copy started before the old result arrived, but its IPC start
        // arrived later. Its original baseline must recognize the old publication.
        coordinator.begin("four",b);b.pending=false;b.success=true;b.text="newer";
        QVERIFY(coordinator.complete("four",b,local,publish));QCOMPARE(local.value(),std::string("newer"));
        coordinator.begin("one",ClipboardCopyUpdate{2,30,true,false,{},local});
        QVERIFY(!coordinator.complete("one",a,local,publish));QVERIFY(coordinator.pending());
        coordinator.cancel("one");QVERIFY(!coordinator.pending());QVERIFY(!coordinator.succeeded());
    }
    void coordinatorPreservesManualCopyAndReportsPublicationFailure() {
        WorkspaceClipboard coordinator;std::optional<std::string> local="baseline";
        ClipboardCopyUpdate update{1,10,true,false,{},local};coordinator.begin("one",update);
        local="manual copy";update.pending=false;update.success=true;update.text="remote";
        int writes=0;QVERIFY(coordinator.complete("one",update,local,[&](const std::string&){++writes;return true;}));
        QCOMPARE(writes,0);QCOMPARE(local.value(),std::string("manual copy"));
        update.operation=2;update.order=20;update.pending=true;update.baseline=local;coordinator.begin("one",update);
        update.pending=false;QVERIFY(coordinator.complete("one",update,local,[](const std::string&){return false;}));
        QVERIFY(!coordinator.succeeded());
    }
    void failedPasteKeepsModifierReleasesAndCanBeRetried() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        int failures=0;sync.setFailureHandler([&]{++failures;});sync.setCopyBarrier(true);
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));SDL_Event release{};release.type=SDL_KEYUP;release.key.keysym.sym=SDLK_LCTRL;
        QVERIFY(sync.filterInput(release));sync.setCopyBarrier(false,false);
        SDL_Event replay{};QVERIFY(sync.takeEvent(replay));QCOMPARE(replay.type,Uint32(SDL_KEYUP));
        QVERIFY(!sync.takeEvent(replay));QCOMPARE(failures,1);
        SDL_SetClipboardText("retry succeeds");QVERIFY(sync.filterInput(paste));
        QVERIFY(pump(sync,[&]{return sync.takeEvent(replay);}));QCOMPARE(host.text,QString("retry succeeds"));
    }
    void unsupportedSourceCompletesHandoffWithoutStrandingBarrier() {
        ClipboardHost host;host.status=404;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>0;}));pump(sync,[]{return false;},300);
        ClipboardTestBroker broker;broker.attach(sync,"one");sync.flushCopy();
        QVERIFY(!broker.state.pending());QVERIFY(!broker.state.succeeded());
    }
    void failedSourceCaptureCancelsDestinationPaste() {
        QSettings().setValue("clipboard/pollIntervalMs",50);QSettings().setValue("clipboard/networkTimeoutMs",500);QSettings().setValue("clipboard/transferTimeoutMs",650);
        ClipboardHost source,destination;NvComputer a,b;configure(source,a);configure(destination,b);
        ClipboardSync one(&a),four(&b);
        QSettings().remove("clipboard/pollIntervalMs");QSettings().remove("clipboard/networkTimeoutMs");QSettings().remove("clipboard/transferTimeoutMs");
        ClipboardTestBroker broker;broker.attach(one,"one");broker.attach(four,"four");
        QVERIFY(pump(one,[&]{return source.requests>=2;}));source.status=503;
        one.flushCopy();four.tick(true);
        int failures=0;four.setFailureHandler([&]{++failures;});
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(four.filterInput(paste));
        QElapsedTimer timer;timer.start();
        while(timer.elapsed()<1500 && failures==0){one.tick(false);four.tick(true);QTest::qWait(10);}
        QCOMPARE(failures,1);SDL_Event replay{};QVERIFY(!four.takeEvent(replay));QCOMPARE(destination.writes,0);
        source.status=200;source.text="fresh source after retry";++source.revision;
        QVERIFY(four.filterInput(paste));QVERIFY(!four.takeEvent(replay));timer.restart();bool delivered=false;
        while(timer.elapsed()<3000&&!delivered){one.tick(false);four.tick(true);delivered=four.takeEvent(replay);QTest::qWait(10);}
        QVERIFY(delivered);QCOMPARE(destination.text,QString("fresh source after retry"));
    }
    void queuedPasteCopyPasteMaintainsRemoteInputOrder() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));SDL_SetClipboardText("first paste");
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        SDL_Event copy=paste;copy.key.keysym.sym=SDLK_c;
        QVERIFY(sync.filterInput(paste));QVERIFY(sync.filterInput(copy));QVERIFY(sync.filterInput(paste));
        SDL_Event replay{};QVERIFY(pump(sync,[&]{return sync.takeEvent(replay);}));
        QCOMPARE(replay.key.keysym.sym,SDLK_v);QCOMPARE(host.text,QString("first paste"));
        QVERIFY(sync.takeEvent(replay));QCOMPARE(replay.key.keysym.sym,SDLK_c);
        sync.notifyInputDelivered(replay);host.text="new text copied after first paste";++host.revision;
        QVERIFY(!sync.takeEvent(replay)); // The second paste must wait for this new copy.
        QVERIFY(pump(sync,[&]{return sync.takeEvent(replay);}));
        QCOMPARE(replay.key.keysym.sym,SDLK_v);QCOMPARE(local(),QString("new text copied after first paste"));
        QCOMPARE(host.text,local());
    }
    void conflictedWriteKeepsLocalCopyForRetry() {
        ClipboardState state;
        state.activate("old local");
        state.complete(state.request(), "1", "old host", false);
        state.copy("new local");
        const auto request = state.request();
        QVERIFY(!state.complete(request, "2", "concurrent host copy", true));
        QCOMPARE(state.request().text.value(), std::string("new local"));
        QCOMPARE(state.request().version, std::string("2"));
        state.complete(state.request(), "3", "new local", false);
        QVERIFY(!state.request().text);
    }
    void firstPaneCopyCanBePastedIntoFourthPaneDuringHandoff() {
        ClipboardHost hosts[4];
        NvComputer computers[4];
        for (int i = 0; i < 4; ++i) configure(hosts[i], computers[i]);
        ClipboardSync one(&computers[0]), two(&computers[1]), three(&computers[2]), four(&computers[3]);
        ClipboardSync* panes[]{&one, &two, &three, &four};
        QSet<ClipboardSync*> pending;
        for (auto* pane : panes) pane->setCopyHandler([&, pane](bool copying) {
            if (copying) pending.insert(pane); else pending.remove(pane);
            for (auto* receiver : panes) receiver->setCopyBarrier(!pending.isEmpty());
        });
        QVERIFY(pump(one, [&] { return hosts[0].requests >= 2; }));
        SDL_Event copy{};copy.type=SDL_KEYDOWN;copy.key.keysym.sym=SDLK_c;copy.key.keysym.mod=KMOD_CTRL;
        QVERIFY(!one.filterInput(copy));one.notifyInputDelivered(copy);
        const auto text=QString::fromUtf8("화면 1 → 화면 4\n한글 😀");
        hosts[0].text=text;++hosts[0].revision;
        one.flushCopy(); // The controller flushes before releasing the old pane.
        one.tick(false);four.tick(true);
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(four.filterInput(paste));
        SDL_Event release{};release.type=SDL_KEYUP;release.key.keysym.sym=SDLK_LCTRL;
        QVERIFY(four.filterInput(release));
        SDL_Event replay{};QVERIFY(!four.takeEvent(replay));
        QElapsedTimer timer;timer.start();bool delivered=false;
        while(timer.elapsed()<5000 && !delivered) {
            one.tick(false);two.tick(false);three.tick(false);four.tick(true);
            delivered=four.takeEvent(replay);QTest::qWait(10);
        }
        QVERIFY(delivered);QCOMPARE(replay.key.keysym.sym,SDLK_v);
        QCOMPARE(hosts[3].text,text);QCOMPARE(local(),text);QVERIFY(pending.isEmpty());
        QVERIFY(four.takeEvent(replay));QCOMPARE(replay.type,Uint32(SDL_KEYUP));
        QCOMPARE(hosts[1].requests,0);QCOMPARE(hosts[2].requests,0);QCOMPARE(hosts[0].writes,0);
    }
    void handoffFlushCapturesCopyMadeWithRemoteContextMenu() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        host.text="remote context menu copy";++host.revision;
        bool pending=false;sync.setCopyHandler([&](bool value){pending=value;});
        sync.flushCopy();QVERIFY(pending);
        QVERIFY(pump(sync,[&]{return !pending;},5000,false));
        QCOMPARE(local(),host.text);QCOMPARE(host.writes,0);
    }
    void pasteRetriesTemporaryHostFailureWithoutReplayingEarly() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        host.status=503;
        SDL_SetClipboardText("copy during transient failure");
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));SDL_Event replay{};
        pump(sync,[]{return false;},700);QVERIFY(!sync.takeEvent(replay));
        host.status=200;QVERIFY(pump(sync,[&]{return sync.takeEvent(replay);}));
        QCOMPARE(host.text,QString("copy during transient failure"));
    }
    void newerLocalCopyWinsOverSourceCompletingAfterHandoff() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        host.text="remote copy";++host.revision;bool pending=false;
        sync.setCopyHandler([&](bool value){pending=value;});sync.flushCopy();
        SDL_SetClipboardText("newer local copy");
        QVERIFY(pump(sync,[&]{return !pending;},5000,false));
        QCOMPARE(local(),QString("newer local copy"));QCOMPARE(host.writes,0);
    }
    void handoffUpdatesDestinationBeforeContextMenuPaste() {
        ClipboardHost source,destination;NvComputer a,b;configure(source,a);configure(destination,b);
        ClipboardSync one(&a),four(&b);
        one.setCopyHandler([&](bool pending){four.setCopyBarrier(pending);});
        QVERIFY(pump(one,[&]{return source.requests>=2;}));
        source.text="copied through context menu";++source.revision;one.flushCopy();four.tick(true);
        QElapsedTimer timer;timer.start();
        while(timer.elapsed()<5000 && destination.text!=source.text) {
            one.tick(false);four.tick(true);QTest::qWait(10);
        }
        QCOMPARE(destination.text,source.text);QCOMPARE(source.writes,0);
    }
    void handoffWithIdenticalTextCompletesAtConfiguredDeadline() {
        QSettings().setValue("clipboard/pollIntervalMs",50);
        QSettings().setValue("clipboard/networkTimeoutMs",500);
        QSettings().setValue("clipboard/transferTimeoutMs",650);
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QSettings().remove("clipboard/pollIntervalMs");QSettings().remove("clipboard/networkTimeoutMs");QSettings().remove("clipboard/transferTimeoutMs");
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        bool pending=false;sync.setCopyHandler([&](bool value){pending=value;});
        SDL_Event copy{};copy.type=SDL_KEYDOWN;copy.key.keysym.sym=SDLK_c;copy.key.keysym.mod=KMOD_CTRL;
        sync.filterInput(copy);sync.notifyInputDelivered(copy);QVERIFY(pending);
        QVERIFY(pump(sync,[&]{return !pending;},2000,false));
        QCOMPARE(local(),host.text);QCOMPARE(host.writes,0);
    }
    void alternatingFirstAndFourthPanesPasteTheLatestCopy() {
        ClipboardHost hosts[2];NvComputer computers[2];
        for(int i=0;i<2;++i)configure(hosts[i],computers[i]);
        ClipboardSync one(&computers[0]),four(&computers[1]);ClipboardSync* panes[]{&one,&four};
        QSet<ClipboardSync*> pending;
        for(auto* pane:panes)pane->setCopyHandler([&,pane](bool value){
            if(value)pending.insert(pane);else pending.remove(pane);
            for(auto* receiver:panes)receiver->setCopyBarrier(!pending.isEmpty());
        });
        QVERIFY(pump(one,[&]{return hosts[0].requests>=2;}));
        for(int round=0;round<6;++round){
            const int source=round%2,target=1-source;
            panes[source]->tick(true);
            SDL_Event copy{};copy.type=SDL_KEYDOWN;copy.key.keysym.sym=SDLK_c;copy.key.keysym.mod=KMOD_CTRL;
            panes[source]->filterInput(copy);panes[source]->notifyInputDelivered(copy);
            const auto text=QString::fromUtf8("최신 복사 %1 😀").arg(round);
            hosts[source].text=text;++hosts[source].revision;const int writes=hosts[source].writes;
            panes[source]->flushCopy();panes[source]->tick(false);panes[target]->tick(true);
            SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
            QVERIFY(panes[target]->filterInput(paste));SDL_Event replay{};
            QElapsedTimer timer;timer.start();bool delivered=false;
            while(timer.elapsed()<5000&&!delivered){
                panes[source]->tick(false);panes[target]->tick(true);
                delivered=panes[target]->takeEvent(replay);QTest::qWait(10);
            }
            QVERIFY(delivered);QCOMPARE(hosts[target].text,text);QCOMPARE(hosts[source].writes,writes);
        }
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
    void reviewInitialContextMenuCopyIsNotLost() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        sync.tick(true); // First baseline reply has not arrived.
        host.text="copied before first baseline";++host.revision;
        bool pending=false;sync.setCopyHandler([&](bool value){pending=value;});sync.flushCopy();
        QVERIFY(pending);QVERIFY(pump(sync,[&]{return !pending;},3000,false));
        QCOMPARE(local(),host.text);
    }
    void reviewLatestCopyIntentWinsAcrossOverlappingSources() {
        ClipboardHost hosts[2];NvComputer computers[2];for(int i=0;i<2;++i)configure(hosts[i],computers[i]);
        ClipboardSync one(&computers[0]),four(&computers[1]);ClipboardSync* panes[]{&one,&four};
        QVERIFY(pump(one,[&]{return hosts[0].requests>=2;}));
        QVERIFY(pump(four,[&]{return hosts[1].requests>=2;}));
        QSet<ClipboardSync*> pending;
        ClipboardTestBroker broker;broker.attach(one,"one");broker.attach(four,"four");
        for(auto* pane:panes)pane->setCopyHandler([&,pane](bool value){
            if(value)pending.insert(pane);else pending.remove(pane);
            for(auto* receiver:panes)receiver->setCopyBarrier(!pending.isEmpty());
        });
        SDL_Event copy{};copy.type=SDL_KEYDOWN;copy.key.keysym.sym=SDLK_c;copy.key.keysym.mod=KMOD_CTRL;
        one.filterInput(copy);one.notifyInputDelivered(copy);hosts[0].text="older copy from pane 1";++hosts[0].revision;
        hosts[1].status=503;
        four.filterInput(copy);four.notifyInputDelivered(copy);hosts[1].text="newer copy from pane 4";++hosts[1].revision;
        QVERIFY(pump(one,[&]{return !pending.contains(&one);},3000,false));
        QVERIFY(local()!=hosts[0].text); // Older response cannot publish while a newer intent exists.
        hosts[1].status=200;
        QVERIFY(pump(four,[&]{return pending.isEmpty();},3000,false));
        QCOMPARE(local(),hosts[1].text);
    }
    void reviewFailedTransferDoesNotPasteStaleHostText() {
        QSettings().setValue("clipboard/pollIntervalMs",50);QSettings().setValue("clipboard/networkTimeoutMs",500);QSettings().setValue("clipboard/transferTimeoutMs",650);
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QSettings().remove("clipboard/pollIntervalMs");QSettings().remove("clipboard/networkTimeoutMs");QSettings().remove("clipboard/transferTimeoutMs");
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));host.status=503;
        SDL_SetClipboardText("intended new text");
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));pump(sync,[]{return false;},900);
        SDL_Event replay{};const bool replayed=sync.takeEvent(replay);
        QCOMPARE(host.text,QString("host before connection"));
        QVERIFY2(!replayed,"Ctrl+V was replayed even though host still contains different stale text");
    }


    void reviewBufferedCopyDoesNotStartBeforePasteIsDelivered() {
        ClipboardHost host;NvComputer computer;configure(host,computer);ClipboardSync sync(&computer);
        QVERIFY(pump(sync,[&]{return host.requests>=2;}));
        int started=0;sync.setCopyHandler([&](bool pending){if(pending)++started;});
        SDL_SetClipboardText("intended paste before queued copy");
        SDL_Event paste{};paste.type=SDL_KEYDOWN;paste.key.keysym.sym=SDLK_v;paste.key.keysym.mod=KMOD_CTRL;
        QVERIFY(sync.filterInput(paste));SDL_Event copy=paste;copy.key.keysym.sym=SDLK_c;
        QVERIFY(sync.filterInput(copy));QCOMPARE(started,0);
        SDL_Event replay{};QVERIFY(pump(sync,[&]{return sync.takeEvent(replay);}));
        QCOMPARE(replay.key.keysym.sym,SDLK_v);
        QCOMPARE(local(),QString("intended paste before queued copy"));QCOMPARE(host.text,local());
        QVERIFY(sync.takeEvent(replay));QCOMPARE(replay.key.keysym.sym,SDLK_c);QCOMPARE(started,0);
        sync.notifyInputDelivered(replay);QCOMPARE(started,1);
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
