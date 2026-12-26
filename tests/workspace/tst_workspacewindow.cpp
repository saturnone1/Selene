// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#define SDL_MAIN_HANDLED
#include <QtTest>
#include "workspace/workspacewindow.h"
#include "workspace/workspacestate.h"
#include "backend/computermanager.h"
#include <QApplication>
#include <QClipboard>
#include <QInputDialog>
#include "workspace/workspacecontrols.h"
#include "workspace/workspacepanedrag.h"
#include <QCheckBox>
#include <QComboBox>
#include <QDockWidget>
#include <QFrame>
#include <QJsonArray>
#include <QJsonDocument>
#include <QPushButton>
#include <QSaveFile>
#include <QSettings>
#include <QTabWidget>
#include <QTemporaryDir>
#include <QVBoxLayout>
#include <memory>
#include <QMessageBox>
#include <QTimer>
#include <QMenu>
#include <QSpinBox>
#include <QToolBar>
#include <QToolButton>
#include <QSplitter>
#include <QSplitterHandle>
#include <QSlider>
#include <QScrollBar>
#include <QLabel>
#include <QDir>
#include <QFileInfo>
#include <QDialog>
#include <QTableWidget>
#include <QLineEdit>
#include <QListWidget>
#include <QThreadPool>
#include <QTcpServer>
#include <QSslServer>
#include <Limelight.h>
#include <QTcpSocket>
#include <QLocalServer>
#include <QLocalSocket>
#include "workspace/workspaceworker.h"
#include "backend/identitymanager.h"
#include <qmdnsengine/abstractserver.h>
#include <qmdnsengine/browser.h>
#include <qmdnsengine/record.h>
#include <qmdnsengine/message.h>
#include <qmdnsengine/dns.h>
#include <qmdnsengine/service.h>
#include "workspace/workspaceappearance.h"
#include "workspace/workspacesplitter.h"

// The production main owns this flag; UI tests use synchronous logging.
QAtomicInt g_AsyncLoggingEnabled{0};

class FixtureDnsServer : public QMdnsEngine::AbstractServer {
public:
    int queries=0;
    void sendMessage(const QMdnsEngine::Message&) override {++queries;}
    void sendMessageToAll(const QMdnsEngine::Message&) override {++queries;}
    void deliver(const QMdnsEngine::Message& message) {emit messageReceived(message);}
};

class WorkspaceWindowTests : public QObject {
    Q_OBJECT
    std::unique_ptr<QTemporaryDir> m_Directory;
    std::unique_ptr<ComputerManager> m_Manager;
    std::unique_ptr<WorkspaceWindow> m_Window;
    QString m_First;
    QSharedPointer<NvComputer> fixtureHost(const QString& id,const QString& address,bool registered=true,bool discovered=false,bool online=true,bool paired=true) {
        QSettings values(m_Directory->filePath(id+".ini"),QSettings::IniFormat);
        values.setValue("hostname","MSS");values.setValue("uuid",id);
        auto host=QSharedPointer<NvComputer>::create(values);
        host->activeAddress=NvAddress(address,47989);host->localAddress=host->activeAddress;
        host->state=online?NvComputer::CS_ONLINE:NvComputer::CS_OFFLINE;
        host->pairState=paired?NvComputer::PS_PAIRED:NvComputer::PS_NOT_PAIRED;
        host->registered=registered;
        if(discovered) host->discoveryServices.insert("fixture._nvstream._tcp.local.");
        host->serverCert=QSslCertificate(IdentityManager::get()->getCertificate());
        {QWriteLocker lock(&m_Manager->m_Lock);m_Manager->m_KnownHosts.insert(id,host);}
        return host;
    }
    void settle() { QCoreApplication::processEvents(); QTest::qWait(20); }
    QStringList selectedFrames() {
        QStringList result;
        for (auto* frame : m_Window->findChildren<QFrame*>("pane"))
            if (frame->property("selected").toBool() && frame->isVisible())
                result.append(frame->property("workspacePane").toString());
        return result;
    }
  private slots:
    void controllerTracksManualCopiesWithoutConfusingOwnPublications() {
        if (QGuiApplication::platformName() != "offscreen")
            QSKIP("Use the disposable offscreen clipboard; never change the user's clipboard");
        auto* clipboard=QGuiApplication::clipboard();
        auto* runtime=m_Window->m_Runtimes.value(m_First);QVERIFY(runtime);
        clipboard->setText("initial");
        auto start=[&](int operation) {
            m_Window->handleMessage(runtime,{{"event","clipboardCopy"},{"pending",true},
                {"operation",QString::number(operation)},{"order",QString::number(ClipboardCopyUpdate::timestamp())},
                {"baseline",clipboard->text()},{"explicitCopy",true}});
        };
        auto finish=[&](int operation,const QString& text) {
            m_Window->handleMessage(runtime,{{"event","clipboardCopy"},{"pending",false},
                {"operation",QString::number(operation)},{"success",true},{"text",text}});
        };
        start(1);finish(1,"previous remote");QCOMPARE(clipboard->text(),QString("previous remote"));
        clipboard->setText("intermediate PC copy");start(2);
        clipboard->setText("previous remote");finish(2,"late remote");
        QCOMPARE(clipboard->text(),QString("previous remote"));
        start(3);finish(3,"next legitimate remote");
        QCOMPARE(clipboard->text(),QString("next legitimate remote"));
    }
    void missingClipboardRetrySourceShowsRecoveryNotice() {
        auto* runtime=m_Window->m_Runtimes.value(m_First);QVERIFY(runtime);
        m_Window->handleMessage(runtime,{{"event","clipboardRetry"}});
        QVERIFY(m_Window->m_Status->text().contains(tr("원본 화면")));
        QVERIFY(m_Window->m_ClipboardCopies.isEmpty());
    }
    void disabledSharingRejectsLateCopyResultsAndClearsPending() {
        auto* choice=m_Window->findChild<QCheckBox*>("clipboardSharing");QVERIFY(choice);
        choice->setChecked(true);
        auto* runtime=m_Window->m_Runtimes.value(m_First);QVERIFY(runtime);
        const QString large(1024*1024,QChar('a'));
        m_Window->handleMessage(runtime,{{"event","clipboardCopy"},{"pending",true},
            {"operation","1"},{"order","10"},{"baseline",large}});
        QVERIFY(m_Window->m_ClipboardCoordinator.pending());
        choice->setChecked(false);QVERIFY(m_Window->m_ClipboardCopies.isEmpty());
        QVERIFY(!m_Window->m_ClipboardCoordinator.pending());
        m_Window->handleMessage(runtime,{{"event","clipboardCopy"},{"pending",false},
            {"operation","1"},{"order","10"},{"success",true},{"text",large}});
        m_Window->handleMessage(runtime,{{"event","clipboardCopy"},{"pending",true},
            {"operation","2"},{"order","20"},{"baseline",large}});
        QVERIFY(!m_Window->m_ClipboardCoordinator.pending());QVERIFY(m_Window->m_ClipboardCopies.isEmpty());
    }
    void clipboardHandoffCommandsAndMultipleSourcesStayCoordinated() {
        WorkspaceWorker worker(nullptr);
        QStringList commands;
        worker.setClipboardCommandHandler([&](const QJsonObject& message){commands.append(message["command"].toString());});
        worker.m_Commands.enqueue({{"command","clipboardBarrier"},{"pending",true}});
        worker.m_Commands.enqueue({{"command","clipboardFlush"}});
        worker.m_Commands.enqueue({{"command","clipboardLocalChange"}});
        worker.m_Commands.enqueue({{"command","clipboard"},{"enabled",false}});
        bool audio=false,clipboard=true;worker.dispatch(nullptr,audio,&clipboard);
        QCOMPARE(commands,(QStringList{"clipboardBarrier","clipboardFlush","clipboardLocalChange","clipboard"}));QVERIFY(!clipboard);
        m_Window->setClipboardCopyPending("first",true);m_Window->setClipboardCopyPending("fourth",true);
        m_Window->setClipboardCopyPending("first",false);QVERIFY(m_Window->m_ClipboardCopies.contains("fourth"));
        m_Window->setClipboardCopyPending("fourth",false);QVERIFY(m_Window->m_ClipboardCopies.isEmpty());
        auto* poll=m_Window->findChild<QSpinBox*>("clipboard/pollIntervalMs");
        auto* network=m_Window->findChild<QSpinBox*>("clipboard/networkTimeoutMs");
        auto* transfer=m_Window->findChild<QSpinBox*>("clipboard/transferTimeoutMs");
        QVERIFY(poll);QVERIFY(network);QVERIFY(transfer);
        network->setValue(7000);QVERIFY(transfer->value()>=network->value()+poll->value());
        QCOMPARE(QSettings().value("clipboard/networkTimeoutMs").toInt(),7000);
    }
    void init() {
        m_Directory = std::make_unique<QTemporaryDir>();
        QVERIFY(m_Directory->isValid());
        QSettings::setDefaultFormat(QSettings::IniFormat);
        QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, m_Directory->path());
        QSettings().setValue("workspace/appearance/font", "noto-sans-kr");
        auto* preferences = StreamingPreferences::get();
        preferences->enableMdns = false;
        auto state = WorkspaceState::create(*preferences);
        state["connectOnOpen"] = false;
        m_First = state["panes"].toArray()[0].toObject()["id"].toString();
        const auto path = m_Directory->filePath("workspace.json");
        QSaveFile file(path);
        QVERIFY(file.open(QIODevice::WriteOnly));
        QVERIFY(file.write(QJsonDocument(state).toJson()) > 0);
        QVERIFY(file.commit());
        qputenv("MOONLIGHT_WORKSPACE_FILE", path.toUtf8());
        m_Manager = std::make_unique<ComputerManager>(preferences);
        m_Window = std::make_unique<WorkspaceWindow>(m_Manager.get(), preferences, nullptr);
        m_Window->show();
        settle();
    }
    void cleanup() {
        m_Window.reset();
        m_Manager.reset();
        m_Directory.reset();
        qunsetenv("MOONLIGHT_WORKSPACE_FILE");
    }
    void unreadableWorkspace_data() {
        QTest::addColumn<QByteArray>("contents");
        QTest::newRow("malformed") << QByteArray("{");
        QTest::newRow("invalid") << QByteArray("{}");
        QTest::newRow("oversize") << QByteArray(1024 * 1024 + 1, ' ');
    }
    void unreadableWorkspace() {
        QFETCH(QByteArray, contents);
        const auto path = m_Window->m_FileName;
        m_Window.reset();
        QFile original(path);
        QVERIFY(original.open(QIODevice::WriteOnly));
        QCOMPARE(original.write(contents), qint64(contents.size()));
        original.close();
        m_Window = std::make_unique<WorkspaceWindow>(m_Manager.get(), StreamingPreferences::get(), nullptr);
        m_Window->show();
        settle();
        QVERIFY(m_Window->m_Toast && m_Window->m_Toast->text().contains("백업"));
        const auto backups = QDir(m_Directory->path()).entryList({"workspace.json.*.bak"}, QDir::Files);
        QCOMPARE(backups.size(), 1);
        QFile backup(m_Directory->filePath(backups.first()));
        QVERIFY(backup.open(QIODevice::ReadOnly));
        QCOMPARE(backup.readAll(), contents);
        QVERIFY(!m_Window->writeState(m_Window->m_Applied));
        m_Window->m_FileName = m_Directory->filePath("new.json");
        QVERIFY(m_Window->writeState(m_Window->m_Applied));
        QVERIFY(original.open(QIODevice::ReadOnly));
        QCOMPARE(original.readAll(), contents);
    }
    void unreadableWorkspaceCannotBeBackedUp() {
        m_Window.reset();
        qputenv("MOONLIGHT_WORKSPACE_FILE", m_Directory->path().toUtf8());
        m_Window = std::make_unique<WorkspaceWindow>(m_Manager.get(), StreamingPreferences::get(), nullptr);
        settle();
        QVERIFY(m_Window->m_Toast && m_Window->m_Toast->text().contains("백업하지 못해"));
        QVERIFY(!m_Window->writeState(m_Window->m_Applied));
        QVERIFY(QFileInfo(m_Directory->path()).isDir());
    }
    void reviewNewPresetBecomesSelected() {
        auto original=m_Window->m_Draft;
        original["presets"]=QJsonArray{QJsonObject{{"id","existing"},{"name","Existing"},{"shortcut",""},
            {"layout",original["layout"]},{"panes",original["panes"]},{"defaults",original["defaults"]},
            {"audioPolicy",original["audioPolicy"]}}};
        QVERIFY(m_Window->commitState(original));
        QTimer::singleShot(0, [] {
            auto* dialog=qobject_cast<QInputDialog*>(QApplication::activeModalWidget());
            QVERIFY(dialog);dialog->setTextValue("New preset");dialog->accept();
        });
        m_Window->savePreset();
        QCOMPARE(m_Window->m_Draft["presets"].toArray().size(),2);
        QCOMPARE(m_Window->m_Presets->currentData().toString(),m_Window->m_Draft["presets"].toArray().last().toObject()["id"].toString());
    }
    void reviewFullscreenRestoresMaximizedWindow() {
        m_Window->showMaximized();settle();QVERIFY(m_Window->isMaximized());
        m_Window->toggleFullscreen();QTest::qWait(300);QVERIFY(m_Window->isFullScreen());
        m_Window->toggleFullscreen();QTest::qWait(300);
        QVERIFY2(m_Window->isMaximized(),"Exiting fullscreen must restore the previous maximized window");
    }


    void windowedPresentationAlwaysExposesManagementReturn() {
        auto* manage=m_Window->m_Reveal->findChild<QPushButton*>("returnToManagement");
        auto* exit=m_Window->m_Reveal->findChild<QPushButton*>("exitFullscreen");
        QVERIFY(manage);QVERIFY(exit);
        m_Window->setImmersive(true);
        m_Window->updateReveal();
        QVERIFY(m_Window->m_Reveal->isVisible());QVERIFY(manage->isVisible());QVERIFY(!exit->isVisible());
        m_Window->resize(1100,700);m_Window->updateReveal();
        QVERIFY(m_Window->rect().contains(m_Window->mapFromGlobal(m_Window->m_Reveal->pos())));
        manage->click();
        QVERIFY(!m_Window->m_Immersive);QVERIFY(!m_Window->m_Reveal->isVisible());QVERIFY(m_Window->m_Panel->isVisible());
        m_Window->setImmersive(true);m_Window->showMinimized();m_Window->updateReveal();
        QVERIFY(!m_Window->m_Reveal->isVisible());
    }
    void managementReturnIsOwnedWithoutGlobalTopmost() {
        QCOMPARE(m_Window->m_Reveal->parentWidget(),m_Window.get());
        QVERIFY(m_Window->m_Reveal->isWindow());
        QVERIFY(!(m_Window->m_Reveal->windowFlags() & Qt::WindowStaysOnTopHint));
        QVERIFY(m_Window->m_Reveal->windowFlags() & Qt::WindowDoesNotAcceptFocus);
        m_Window->setImmersive(true);m_Window->updateReveal();
        QVERIFY(m_Window->m_Reveal->isVisible());
        m_Window->hide();m_Window->updateReveal();
        QVERIFY(!m_Window->m_Reveal->isVisible());
    }


    void paneTitleHighlightClearsWhenSelectionMoves() {
        m_Window->chooseTemplate("quad");QVERIFY(m_Window->apply());
        const auto ids=WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        for(const auto& theme:{QString("dark"),QString("light")}) {
            QSettings().setValue("workspace/appearance/theme",theme);m_Window->applyAppearance();
            m_Window->selectPane(ids.first());settle();
            QPushButton* title=nullptr;
            for(auto* button:m_Window->findChildren<QPushButton*>("paneTitle"))
                if(button->property("workspacePane").toString()==ids.first()) title=button;
            QVERIFY(title);
            title->grab(); // Populate the selected descendant stylesheet cache.
            m_Window->selectPane(ids.last());settle();
            const auto before=title->grab().toImage();
            title->style()->unpolish(title);title->style()->polish(title);title->update();settle();
            const auto after=title->grab().toImage();
            QVERIFY2(before==after,"Deselected pane title kept a stale selected stylesheet");
        }
    }

    void reviewDropTitleStyleUpdatesImmediately() {
        m_Window->chooseTemplate("quad");QVERIFY(m_Window->apply());m_Window->setEditing(true);settle();
        const auto ids=WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        for(const auto& theme:{QString("dark"),QString("light")}) {
            QSettings().setValue("workspace/appearance/theme",theme);m_Window->applyAppearance();settle();
            QPushButton* title=nullptr;
            for(auto* b:m_Window->findChildren<QPushButton*>("paneTitle"))
                if(b->property("workspacePane").toString()==ids.last())title=b;
            QVERIFY(title);title->grab();
            QScopedPointer<QMimeData> mime(m_Window->m_PaneDrag->mimeFor(ids.first()));
            QDragEnterEvent enter(QPoint(5,5),Qt::MoveAction,mime.data(),Qt::LeftButton,Qt::NoModifier);
            QApplication::sendEvent(title,&enter);QVERIFY(enter.isAccepted());settle();
            const auto before=title->grab().toImage();
            title->style()->unpolish(title);title->style()->polish(title);title->update();settle();
            QVERIFY2(before==title->grab().toImage(),"Drop target title did not update with its frame");
            m_Window->m_PaneDrag->clearHighlight();settle();
            const auto cleared=title->grab().toImage();
            title->style()->unpolish(title);title->style()->polish(title);title->update();settle();
            QVERIFY2(cleared==title->grab().toImage(),"Drop target title retained highlight after cancellation");
        }
    }
    void reviewInheritedFieldShowsEffectiveCommonValue() {
        auto state=m_Window->m_Applied;auto defaults=state["defaults"].toObject();defaults["fps"]="30";state["defaults"]=defaults;
        auto panes=state["panes"].toArray();auto pane=panes[0].toObject();pane["overrides"]=QJsonObject{{"fps","60"}};panes[0]=pane;state["panes"]=panes;
        QVERIFY(m_Window->commitState(state));
        auto* control=static_cast<WorkspaceControls::OptionControl*>(m_Window->m_OptionEditors["fps"]);
        QCOMPARE(control->value(),QString("60"));
        auto* inherit=control->findChild<QCheckBox*>();QVERIFY(inherit);inherit->setChecked(true);settle();
        QVERIFY(!m_Window->selectedConfig()["overrides"].toObject().contains("fps"));
        control=static_cast<WorkspaceControls::OptionControl*>(m_Window->m_OptionEditors["fps"]);
        QCOMPARE(control->value(),QString("30"));
    }
    void reviewPaneCaptionReflectsEditedFps() {
        auto state=m_Window->m_Applied;auto defaults=state["defaults"].toObject();defaults["fps"]="30";state["defaults"]=defaults;
        auto panes=state["panes"].toArray();auto pane=panes[0].toObject();pane["overrides"]=QJsonObject{};panes[0]=pane;state["panes"]=panes;
        QVERIFY(m_Window->commitState(state));
        auto* control=static_cast<WorkspaceControls::OptionControl*>(m_Window->m_OptionEditors["fps"]);
        auto* inherit=control->findChild<QCheckBox*>();QVERIFY(inherit);inherit->setChecked(false);
        auto* combo=control->findChild<QComboBox*>();QVERIFY(combo);const int index=combo->findData("60");QVERIFY(index>=0);
        combo->setCurrentIndex(index);QMetaObject::invokeMethod(combo,"activated",Qt::DirectConnection,Q_ARG(int,index));
        QCOMPARE(m_Window->selectedConfig()["overrides"].toObject()["fps"].toString(),QString("60"));
        bool found=false;
        for(auto* label:m_Window->findChildren<QLabel*>("muted"))
            if(label->property("workspacePane").toString()==m_Window->m_Selected && label->text().contains("60 FPS"))found=true;
        QVERIFY2(found,"Pane caption still shows the old FPS after editing");
    }



    void inheritedControlsStayConsistentAcrossSaveCancelAndScopeChanges() {
        auto state=m_Window->m_Applied;auto defaults=state["defaults"].toObject();
        const QJsonObject expected{{"resolution","2330x1300"},{"fps","37"},{"bitrate","12345"},
            {"packet-size","1200"},{"video-codec","AV1"},{"video-decoder","software"},{"vsync","false"}};
        for(auto it=expected.begin();it!=expected.end();++it)defaults[it.key()]=it.value();state["defaults"]=defaults;
        const QJsonObject overrides{{"resolution","1280x720"},{"fps","60"},{"bitrate","20000"},
            {"packet-size","1392"},{"video-codec","H.264"},{"video-decoder","hardware"},{"vsync","true"}};
        auto panes=state["panes"].toArray();auto pane=panes[0].toObject();pane["overrides"]=overrides;panes[0]=pane;state["panes"]=panes;
        QVERIFY(m_Window->commitState(state));
        for(auto it=expected.begin();it!=expected.end();++it) {
            auto* control=static_cast<WorkspaceControls::OptionControl*>(m_Window->m_OptionEditors[it.key()]);
            auto* inherit=control->findChild<QCheckBox*>();QVERIFY(inherit);inherit->setChecked(true);
            QCOMPARE(control->value(),it.value().toString());
            inherit->setChecked(false);QCOMPARE(control->value(),it.value().toString());inherit->setChecked(true);
        }
        QVERIFY(m_Window->selectedConfig()["overrides"].toObject().isEmpty());
        m_Window->cancelChanges();QCOMPARE(m_Window->selectedConfig()["overrides"].toObject(),overrides);
        for(auto it=expected.begin();it!=expected.end();++it)
            m_Window->m_OptionEditors[it.key()]->findChild<QCheckBox*>()->setChecked(true);
        QVERIFY(m_Window->apply());
        for(int tab:{1,2,0,1,0}){m_Window->m_Tabs->setCurrentIndex(tab);settle();}
        for(auto it=expected.begin();it!=expected.end();++it) {
            auto* control=static_cast<WorkspaceControls::OptionControl*>(m_Window->m_OptionEditors[it.key()]);
            QCOMPARE(control->value(),it.value().toString());QVERIFY(control->inherited());
        }
        QCOMPARE(m_Window->m_Applied["defaults"].toObject(),defaults);
        QVERIFY(m_Window->m_Applied["panes"].toArray()[0].toObject()["overrides"].toObject().isEmpty());
    }
    void editingCaptionsFollowChangesAndCancel() {
        auto state=m_Window->m_Applied;auto defaults=state["defaults"].toObject();defaults["fps"]="30";defaults["bitrate"]="10000";state["defaults"]=defaults;
        auto panes=state["panes"].toArray();auto pane=panes[0].toObject();pane["overrides"]=QJsonObject{};panes[0]=pane;state["panes"]=panes;
        QVERIFY(m_Window->commitState(state));m_Window->m_Tabs->setCurrentIndex(1);
        auto* fps=m_Window->m_OptionEditors["fps"]->findChild<QComboBox*>();QVERIFY(fps);
        int index=fps->findData("90");fps->setCurrentIndex(index);QMetaObject::invokeMethod(fps,"activated",Qt::DirectConnection,Q_ARG(int,index));
        auto* bitrate=m_Window->m_OptionEditors["bitrate"]->findChild<QDoubleSpinBox*>();QVERIFY(bitrate);bitrate->setValue(20);
        auto caption=[&]{for(auto* label:m_Window->findChildren<QLabel*>("muted"))
            if(label->property("workspacePane").toString()==m_Window->m_Selected)return label->text();return QString();};
        QVERIFY(caption().contains("90 FPS"));QVERIFY(caption().contains("20 Mbps"));
        m_Window->cancelChanges();QVERIFY(caption().contains("30 FPS"));QVERIFY(caption().contains("10 Mbps"));
    }

    void quadTemplateResetsUnequalColumnsAndKeepsEqualGeometry() {
        m_Window->chooseTemplate("quad");
        const auto panes = m_Window->m_Draft["panes"];
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto leaf = [&](int i) { return QJsonObject{{"pane", ids[i]}}; };
        auto column = [&](int i) { return QJsonObject{{"direction", "vertical"}, {"sizes", QJsonArray{1, 1}},
                                                     {"children", QJsonArray{leaf(i), leaf(i + 1)}}}; };
        m_Window->m_Draft["layout"] = QJsonObject{{"direction", "horizontal"}, {"sizes", QJsonArray{602, 299}},
                                                 {"children", QJsonArray{column(0), column(2)}}};
        m_Window->rebuildLayout();
        settle();
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        for (int width : {800, 1714, 2560}) for (bool editing : {true, false}) {
            m_Window->resize(width, 1100);
            m_Window->setEditing(editing);
            settle();
            auto* root = qobject_cast<QSplitter*>(m_Window->m_Root);
            QVERIFY(root);
            QVERIFY(qAbs(root->sizes()[0] - root->sizes()[1]) <= 1);
            for (int i = 0; i < 2; ++i) {
                auto* row = qobject_cast<QSplitter*>(root->widget(i));
                QVERIFY(row);
                QVERIFY2(qAbs(row->sizes()[0] - row->sizes()[1]) <= 1,
                         qPrintable(QString("Unequal panes at width %1: %2/%3").arg(width).arg(row->sizes()[0]).arg(row->sizes()[1])));
            }
            QCOMPARE(m_Window->m_Draft["panes"], panes);
        }
    }
    void balancingFourPanesIncludesOuterColumnsWithoutRebuildingFrames() {
        m_Window->chooseTemplate("quad");
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto leaf = [&](int i) { return QJsonObject{{"pane", ids[i]}}; };
        auto column = [&](int i) { return QJsonObject{{"direction", "vertical"}, {"sizes", QJsonArray{3, 2}},
                                                     {"children", QJsonArray{leaf(i), leaf(i + 1)}}}; };
        m_Window->m_Draft["layout"] = QJsonObject{{"direction", "horizontal"}, {"sizes", QJsonArray{602, 299}},
                                                 {"children", QJsonArray{column(0), column(2)}}};
        m_Window->rebuildLayout();
        QVERIFY(m_Window->apply());
        const auto before = m_Window->m_Applied;
        m_Window->setEditing(true);
        settle();
        const auto frames = m_Window->findChildren<QFrame*>("pane");
        m_Window->m_LayoutTools->findChild<QPushButton*>("balanceLayout")->click();
        settle();
        for (auto* split : m_Window->m_Canvas->findChildren<QSplitter*>())
            QVERIFY(qAbs(split->sizes()[0] - split->sizes()[1]) <= 1);
        QCOMPARE(m_Window->findChildren<QFrame*>("pane"), frames);
        QCOMPARE(m_Window->m_Draft["panes"], before["panes"]);
        QCOMPARE(m_Window->m_Draft["defaults"], before["defaults"]);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), before["layout"].toObject());
        m_Window->setEditing(true);
        m_Window->m_LayoutTools->findChild<QPushButton*>("balanceLayout")->click();
        QVERIFY(m_Window->apply());
        m_Window->rebuildLayout();
        settle();
        for (auto* split : m_Window->m_Canvas->findChildren<QSplitter*>())
            QVERIFY(qAbs(split->sizes()[0] - split->sizes()[1]) <= 1);
    }
    void managementSelectionIgnoresHoverButAcceptsClicks() {
        m_Window->m_Applied["focusFollowsMouse"] = true;
        m_Window->m_Pinned->setChecked(true);
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        QVERIFY(ids.size() >= 2);
        auto* other = m_Window->m_Runtimes.value(ids[1]);
        QVERIFY(other);
        QVERIFY(!m_Window->followsMouse());
        for (auto* frame : m_Window->findChildren<QFrame*>("pane"))
            if (frame->property("workspacePane").toString() == ids[1]) QTest::mouseClick(frame,Qt::LeftButton);
        QCOMPARE(m_Window->m_Selected, ids[1]);
        m_Window->selectPane(ids[0]);
        m_Window->requestInput(other, "1", false, true);
        QCOMPARE(m_Window->m_Selected, ids[0]);
        m_Window->requestInput(other, "2", false, false);
        QCOMPARE(m_Window->m_Selected, ids[1]);
        m_Window->selectPane(ids[0]);
        m_Window->showFullScreen();
        m_Window->setImmersive(true);
        settle();
        QVERIFY(m_Window->followsMouse());
        m_Window->showPanel();
        settle();
        QVERIFY(m_Window->isFullScreen());
        QVERIFY(!m_Window->followsMouse());
        // Reject delayed hover requests, including a handoff already in flight.
        m_Window->requestInput(other, "3", false, true);
        m_Window->requestInput(other, "4", true, true);
        QCOMPARE(m_Window->m_Selected, ids[0]);
        m_Window->requestInput(other, "5", false, false);
        QCOMPARE(m_Window->m_Selected, ids[1]);
        m_Window->setImmersive(true);
        QVERIFY(m_Window->followsMouse());
        m_Window->m_Applied["focusFollowsMouse"] = false;
        QVERIFY(!m_Window->followsMouse());
        m_Window->showNormal();
    }
    void dividerSelectionIsIndependentAndGridMovesAsOneBoundary() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        m_Window->setEditing(true);
        settle();
        const auto selectedPane = m_Window->m_Selected;
        const auto panes = m_Window->m_Draft["panes"];
        auto* root = qobject_cast<QSplitter*>(m_Window->m_Root);
        auto* top = qobject_cast<QSplitter*>(root->widget(0));
        auto* bottom = qobject_cast<QSplitter*>(root->widget(1));
        QVERIFY(root->property("workspaceGrid").toBool());
        QVERIFY(!m_Window->m_Ratio->isEnabled());
        QVERIFY(m_Window->m_SelectionLabel->text().contains(tr("4분할 격자")));
        QEvent enter(QEvent::Enter);
        m_Window->eventFilter(top->handle(1),&enter);
        QVERIFY(top->property("boundaryHovered").toBool());
        QVERIFY(bottom->property("boundaryHovered").toBool());
        QVERIFY(!root->property("boundaryHovered").toBool());
        QVERIFY(!m_Window->selectedSplitter());
        QEvent leave(QEvent::Leave);
        m_Window->eventFilter(top->handle(1),&leave);
        QVERIFY(!bottom->property("boundaryHovered").toBool());
        QTest::mouseClick(top->handle(1), Qt::LeftButton);
        settle();
        QCOMPARE(m_Window->selectedSplitter(), top);
        QCOMPARE(m_Window->m_Selected, selectedPane);
        QVERIFY(top->property("editScope").toBool());
        QVERIFY(bottom->property("editScope").toBool());
        QVERIFY(!root->property("editScope").toBool());
        m_Window->m_Ratio->setValue(63);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(top), (QList<int>{63,37}));
        QCOMPARE(WorkspaceSplitter::proportions(bottom), (QList<int>{63,37}));
        QTest::mouseClick(root->handle(1), Qt::LeftButton);
        m_Window->m_Ratio->setValue(42);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(root), (QList<int>{42,58}));
        QVERIFY(root->property("editScope").toBool());
        QVERIFY(!top->property("editScope").toBool());
        QCOMPARE(m_Window->m_Draft["panes"], panes);
        QVERIFY(m_Window->apply());
        m_Window->setEditing(true);
        QVERIFY(!m_Window->m_Ratio->isEnabled());
        m_Window->rebuildLayout();
        settle();
        root = qobject_cast<QSplitter*>(m_Window->m_Root);
        QCOMPARE(WorkspaceSplitter::proportions(root), (QList<int>{42,58}));
        QCOMPARE(WorkspaceSplitter::proportions(qobject_cast<QSplitter*>(root->widget(1))), (QList<int>{63,37}));
    }
    void freeDividersMoveOnlyTheirOwnRegionAndCancelRestoresRatios() {
        m_Window->chooseTemplate("quad");
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto column = [&](int i) { return QJsonObject{{"direction", "vertical"}, {"sizes", QJsonArray{1,1}},
            {"children", QJsonArray{QJsonObject{{"pane",ids[i]}}, QJsonObject{{"pane",ids[i+1]}}}}}; };
        m_Window->m_Draft["layout"] = QJsonObject{{"direction","horizontal"},{"sizes",QJsonArray{1,1}},
            {"children",QJsonArray{column(0),column(2)}}};
        m_Window->rebuildLayout();
        QVERIFY(m_Window->apply());
        const auto before = m_Window->m_Applied;
        m_Window->setEditing(true);
        settle();
        QVERIFY(m_Window->m_SelectionLabel->text().contains(tr("자유 분할")));
        auto* root = qobject_cast<QSplitter*>(m_Window->m_Root);
        auto* left = qobject_cast<QSplitter*>(root->widget(0));
        auto* right = qobject_cast<QSplitter*>(root->widget(1));
        const auto frames = m_Window->findChildren<QFrame*>("pane");
        QTest::mouseClick(left->handle(1),Qt::LeftButton);
        m_Window->m_Ratio->setValue(67);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(left),(QList<int>{67,33}));
        QCOMPARE(WorkspaceSplitter::proportions(right),(QList<int>{1,1}));
        QCOMPARE(WorkspaceSplitter::proportions(root),(QList<int>{1,1}));
        QVERIFY(left->property("editScope").toBool());
        QVERIFY(!right->property("editScope").toBool());
        QCOMPARE(m_Window->findChildren<QFrame*>("pane"),frames);
        QCOMPARE(m_Window->m_Draft["panes"],before["panes"]);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),before["layout"].toObject());
        QVERIFY(!m_Window->m_SelectedBoundary);
        // Splitting an individual pane leaves grid mode and its coupling.
        m_Window->chooseTemplate("quad");
        m_Window->splitSelected(Qt::Horizontal);
        QVERIFY(!qobject_cast<QSplitter*>(m_Window->m_Root)->property("workspaceGrid").toBool());
        QVERIFY(m_Window->m_SelectionLabel->text().contains(tr("자유 분할")));
    }
    void paneHighlightIsVisibleInBothThemesWithoutChangingContentSize() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        m_Window->resize(1500,950);
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        for (const auto& theme : {QString("dark"),QString("light")}) for (bool editing : {false,true}) {
            m_Window->m_ThemeChoice->setCurrentIndex(m_Window->m_ThemeChoice->findData(theme));
            m_Window->setEditing(editing);
            m_Window->selectPane(ids[0]);
            settle();
            QFrame* frame = nullptr;
            for (auto* candidate : m_Window->findChildren<QFrame*>("pane"))
                if(candidate->property("workspacePane").toString()==ids[0]) frame=candidate;
            QVERIFY(frame);
            auto* title=frame->findChild<QPushButton*>("paneTitle");
            QVERIFY(title->text().contains(tr("선택됨")));
            const auto content=frame->contentsRect();
            const auto rendered=frame->grab().toImage();
            const auto expected=QColor(WorkspaceAppearance::paneHighlight(theme=="dark"));
            QCOMPARE(rendered.pixelColor(qRound(rendered.devicePixelRatio()),rendered.height()/2),expected);
            m_Window->selectPane(ids[1]);
            settle();
            QCOMPARE(frame->contentsRect(),content);
            QVERIFY(!title->text().contains(tr("선택됨")));
            m_Window->selectPane(ids[0]);
            if (editing) {
                auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
                QTest::mouseClick(qobject_cast<QSplitter*>(root->widget(0))->handle(1),Qt::LeftButton);
                settle();
                const auto ratioImage=m_Window->m_Ratio->grab().toImage();
                QCOMPARE(ratioImage.pixelColor(ratioImage.width()/4,ratioImage.height()/2),
                         QColor(WorkspaceAppearance::boundaryHighlight(theme=="dark")));
                QVERIFY(m_Window->m_BoundaryLabel->width() >= m_Window->m_BoundaryLabel->minimumSizeHint().width());
            }
            const auto directory=qEnvironmentVariable("MOONLIGHT_UI_TEST_ARTIFACTS",
                QDir::temp().absoluteFilePath("moonlight-workspace-ui-tests"));
            QVERIFY(QDir().mkpath(directory));
            QVERIFY(m_Window->grab().save(directory+"/boundary-"+theme+(editing?"-edit":"-manage")+".png"));
        }
    }
    void rowsCanHaveDifferentWidthsWithPositionsSettingsAndUndoPreserved() {
        m_Window->chooseTemplate("quad");
        const auto ids=WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto column=[&](int i) {return QJsonObject{{"direction","vertical"},{"sizes",QJsonArray{1,1}},
            {"children",QJsonArray{QJsonObject{{"pane",ids[i]}},QJsonObject{{"pane",ids[i+1]}}}}};};
        m_Window->m_Draft["layout"]=QJsonObject{{"direction","horizontal"},{"sizes",QJsonArray{52,48}},
            {"children",QJsonArray{column(0),column(2)}}};
        m_Window->rebuildLayout();
        QVERIFY(m_Window->apply());
        const auto before=m_Window->m_Applied;
        const auto runtimes=m_Window->m_Runtimes;
        m_Window->selectPane(ids[1]);
        m_Window->setEditing(true);
        m_Window->m_LayoutPanel->findChild<QPushButton*>("independentRows")->click();
        settle();
        auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
        QCOMPARE(root->orientation(),Qt::Vertical);
        QVERIFY(!root->property("workspaceGrid").toBool());
        auto* top=qobject_cast<QSplitter*>(root->widget(0));
        auto* bottom=qobject_cast<QSplitter*>(root->widget(1));
        QCOMPARE(top->widget(0)->property("workspacePane").toString(),ids[0]);
        QCOMPARE(top->widget(1)->property("workspacePane").toString(),ids[2]);
        QCOMPARE(bottom->widget(0)->property("workspacePane").toString(),ids[1]);
        QCOMPARE(bottom->widget(1)->property("workspacePane").toString(),ids[3]);
        QCOMPARE(m_Window->selectedSplitter(),bottom);
        const auto topWidth=top->widget(0)->width();
        m_Window->m_Ratio->setValue(70);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(top),(QList<int>{52,48}));
        QCOMPARE(WorkspaceSplitter::proportions(bottom),(QList<int>{70,30}));
        QCOMPARE(top->widget(0)->width(),topWidth);
        QVERIFY(bottom->widget(0)->width()>topWidth);
        QCOMPARE(m_Window->m_Draft["panes"],before["panes"]);
        QCOMPARE(m_Window->m_Draft["defaults"],before["defaults"]);
        QCOMPARE(m_Window->m_Runtimes,runtimes);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),before["layout"].toObject());
        m_Window->setEditing(true);
        m_Window->m_LayoutPanel->findChild<QPushButton*>("independentRows")->click();
        m_Window->m_Ratio->setValue(70);
        QVERIFY(m_Window->apply());
        const auto saved=m_Window->m_Applied;
        m_Window->rebuildLayout();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),saved["layout"].toObject());
        // Presets preserve the independently sized rows as well.
        auto preset=[](const QJsonObject& state,const QString& id) {return QJsonObject{{"id",id},{"name",id},
            {"layout",state["layout"]},{"panes",state["panes"]},{"defaults",state["defaults"]},{"shortcut",""}};};
        auto candidate=saved;
        candidate["presets"]=QJsonArray{preset(before,"columns"),preset(saved,"rows")};
        QVERIFY(m_Window->commitState(candidate));
        m_Window->activatePreset("columns");
        m_Window->activatePreset("rows");
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),saved["layout"].toObject());
        m_Window->setEditing(true);
        m_Window->m_LayoutPanel->findChild<QPushButton*>("independentColumns")->click();
        settle();
        root=qobject_cast<QSplitter*>(m_Window->m_Root);
        QCOMPARE(root->orientation(),Qt::Horizontal);
        auto* left=qobject_cast<QSplitter*>(root->widget(0));
        auto* right=qobject_cast<QSplitter*>(root->widget(1));
        QCOMPARE(left->widget(0)->property("workspacePane").toString(),ids[0]);
        QCOMPARE(left->widget(1)->property("workspacePane").toString(),ids[1]);
        const auto rightHeight=right->widget(0)->height();
        m_Window->m_Ratio->setValue(35);
        settle();
        QCOMPARE(right->widget(0)->height(),rightHeight);
        QVERIFY(left->widget(0)->height()<rightHeight);
        QCOMPARE(m_Window->m_Runtimes,runtimes);
    }
    void foreignDialogDividerCannotBecomeWorkspaceSelection() {
        m_Window->chooseTemplate("quad");
        m_Window->setEditing(true);
        QDialog dialog(m_Window.get());
        auto* layout=new QVBoxLayout(&dialog);
        auto* split=new QSplitter(Qt::Horizontal,&dialog);
        split->addWidget(new QWidget);
        split->addWidget(new QWidget);
        layout->addWidget(split);
        dialog.resize(400,200);
        dialog.show();
        settle();
        QTest::mouseClick(split->handle(1),Qt::LeftButton);
        QVERIFY(!m_Window->selectedSplitter());
        QVERIFY(!m_Window->m_Ratio->isEnabled());
        dialog.close();
    }
    void dividerRatioReflectsNarrowAndWideSavedRegions() {
        m_Window->resize(1800,1000);
        m_Window->chooseTemplate("quad");
        auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
        auto* row=qobject_cast<QSplitter*>(root->widget(0));
        for (int percent : {5,95}) {
            WorkspaceSplitter::setProportions(row,{percent,100-percent});
            settle();
            QTest::mouseClick(row->handle(1),Qt::LeftButton);
            const auto sizes=row->sizes();
            const auto actual=qRound(100.0*sizes[0]/(sizes[0]+sizes[1]));
            QCOMPARE(m_Window->m_Ratio->value(),actual);
            m_Window->m_Ratio->setValue(percent==5 ? 6 : 94);
            QCOMPARE(WorkspaceSplitter::proportions(row),(percent==5 ? QList<int>{6,94} : QList<int>{94,6}));
        }
    }
    void immersiveRoundTripRestoresSelectionAndBoundaryPresentation() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto original=m_Window->m_Applied;
        for (const auto& theme : {QString("dark"),QString("light")}) {
            m_Window->m_ThemeChoice->setCurrentIndex(m_Window->m_ThemeChoice->findData(theme));
            m_Window->setEditing(true);
            auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
            QTest::mouseClick(root->handle(1),Qt::LeftButton);
            m_Window->setImmersive(true);
            settle();
            QVERIFY(!m_Window->m_LayoutTools->isVisible());
            for(auto* frame:m_Window->findChildren<QFrame*>("pane")) if(frame->isVisible())
                QCOMPARE(frame->contentsRect(),frame->rect());
            m_Window->setImmersive(false);
            settle();
            QCOMPARE(m_Window->selectedSplitter(),root);
            QVERIFY(root->property("editScope").toBool());
            m_Window->cancelChanges();
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),original["layout"].toObject());
        }
    }
    void repeatedSplitCancelDoesNotAccumulatePreviewRuntimes() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto baseline=m_Window->m_Applied;
        const auto runtimes=m_Window->m_Runtimes;
        const int frameCount=m_Window->findChildren<QFrame*>("pane").size();
        for(int cycle=0;cycle<8;++cycle) {
            m_Window->setEditing(true);
            m_Window->independentFour(cycle%2==0);
            m_Window->m_Ratio->setValue(35+cycle*4);
            m_Window->splitSelected(cycle%2 ? Qt::Horizontal : Qt::Vertical);
            settle();
            m_Window->cancelChanges();
            settle();
            QCOMPARE(m_Window->m_Runtimes,runtimes);
            QCOMPARE(m_Window->findChildren<QFrame*>("pane").size(),frameCount);
            QCOMPARE(m_Window->m_Draft,baseline);
            QCOMPARE(selectedFrames(),(QStringList{m_Window->m_Selected}));
        }
    }
    void onlyLeftDoubleClickBalancesDivider() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        m_Window->setEditing(true);
        auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
        WorkspaceSplitter::setProportions(root,{35,65});
        settle();
        QTest::mouseDClick(root->handle(1),Qt::RightButton);
        QCOMPARE(WorkspaceSplitter::proportions(root),(QList<int>{35,65}));
        QTest::mouseDClick(root->handle(1),Qt::LeftButton);
        QCOMPARE(WorkspaceSplitter::proportions(root),(QList<int>{1,1}));
    }
    void sameNameHostsShowDistinctAddressesAndKeepRealNameAfterAlias() {
        auto first=fixtureHost("host-a","10.90.0.21");
        fixtureHost("host-b","10.90.0.22");
        m_Window->refreshHosts();
        QCOMPARE(m_Window->m_HostList->count(),2);
        QVERIFY(m_Window->m_HostList->item(0)->text().contains("10.90.0.21"));
        QVERIFY(m_Window->m_HostList->item(1)->text().contains("10.90.0.22"));
        QVERIFY(m_Window->m_HostSelector->itemText(1)!=m_Window->m_HostSelector->itemText(2));
        m_Manager->renameHost(first,tr("업무 A"));
        QCOMPARE(first->reportedName,QString("MSS"));
        bool aliasFound=false;
        for(const auto& row:m_Window->hostRows())
            if(row.toObject()["id"]=="host-a") aliasFound=row.toObject()["name"].toString()==tr("업무 A");
        QVERIFY(aliasFound);
        QVERIFY(m_Window->m_HostList->item(0)->toolTip().contains("MSS"));
    }
    void unregisterCancelsEarlierManualAddButAllowsLaterExplicitRegistration() {
        // Manual adds verify the TLS identity before committing a registration.
        // Serve both endpoints locally and pin the same identity in the existing host.
        auto host=fixtureHost("cancelled-add","127.0.0.1");
        QSslServer https;
        auto config = IdentityManager::get()->getSslConfig();
        config.setPeerVerifyMode(QSslSocket::VerifyNone);
        https.setSslConfiguration(config);
        QVERIFY(https.listen(QHostAddress::LocalHost));
        PSERVER_IDENTITY identity = nullptr;
        QCOMPARE(LiComputeServerIdentityFromCert(host->serverCert.toPem().constData(), nullptr, 0, &identity), LI_SID_OK);
        QVERIFY(identity && identity->serverId);
        {
            QWriteLocker lock(&m_Manager->m_Lock);
            m_Manager->m_KnownHosts.remove(host->uuid);
            host->serverId = host->uuid = QString::fromUtf8(identity->serverId);
            m_Manager->m_KnownHosts.insert(host->uuid,host);
        }
        LiFreeServerIdentity(identity);
        QTcpServer server;
        QVERIFY(server.listen(QHostAddress::LocalHost));
        int requests = 0;
        int httpsRequests = 0;
        auto serve = [&](QTcpServer& endpoint) {
            while (auto* socket = endpoint.nextPendingConnection()) {
                auto reply = [&, socket] {
                    if (!socket->canReadLine() || !socket->readLine().startsWith("GET "))
                        return;
                    if (++requests == 1)
                        m_Manager->deleteHost(host);
                    if (socket->localPort() == https.serverPort())
                        ++httpsRequests;
                    const QByteArray body="<root status_code=\"200\"><hostname>MSS</hostname><uniqueid>cancelled-add</uniqueid><appversion>7.1.0.0</appversion><GfeVersion>3.26.0.0</GfeVersion><HttpsPort>"+QByteArray::number(https.serverPort())+"</HttpsPort><LocalIP>127.0.0.1</LocalIP><PairStatus>0</PairStatus><state>SUNSHINE_SERVER_FREE</state><currentgame>0</currentgame></root>";
                    socket->write("HTTP/1.1 200 OK\r\nContent-Length: " + QByteArray::number(body.size()) +
                                  "\r\nConnection: close\r\n\r\n" + body);
                    socket->disconnectFromHost();
                };
                connect(socket, &QTcpSocket::readyRead, socket, reply);
                connect(socket, &QTcpSocket::disconnected, socket, &QObject::deleteLater);
                if (socket->bytesAvailable())
                    reply();
            }
        };
        connect(&server, &QTcpServer::pendingConnectionAvailable, this, [&]{ serve(server); });
        connect(&https, &QTcpServer::pendingConnectionAvailable, this, [&]{ serve(https); });
        QSignalSpy cancelled(m_Manager.get(),&ComputerManager::computerAddCompleted);
        m_Manager->addNewHostManually("127.0.0.1:"+QString::number(server.serverPort()));
        QTRY_VERIFY(requests>=2);QTest::qWait(40);
        QTRY_COMPARE(cancelled.count(),1);QVERIFY(!cancelled.first().first().toBool());
        QVERIFY(!host->registered);QCOMPARE(m_Window->m_HostList->count(),0);
        QSignalSpy completed(m_Manager.get(),&ComputerManager::computerAddCompleted);
        m_Manager->addNewHostManually("127.0.0.1:"+QString::number(server.serverPort()));
        QTRY_VERIFY(completed.count()>0);QVERIFY(host->registered);
        QVERIFY(completed.first().first().toBool());
        QVERIFY(httpsRequests >= 2);
    }
    void stoppingDiscoveryClearsCandidateMembershipAndRejectsOldVersion() {
        auto candidate=fixtureHost("candidate","10.90.0.23",false,true);
        QMdnsEngine::Service service;service.setName("old");service.setType("_nvstream._tcp.local.");service.setHostname("missing.invalid.");service.setPort(47989);
        m_Manager->m_MdnsServer.reset(new QMdnsEngine::Server);
        m_Manager->discoveryServiceChanged(service);
        QVERIFY(!m_Manager->m_DiscoveryVersions.isEmpty());
        m_Manager->stopPollingAsync();
        QVERIFY(candidate->discoveryServices.isEmpty());QVERIFY(m_Manager->m_DiscoveryVersions.isEmpty());QVERIFY(m_Manager->m_DiscoveryServices.isEmpty());
        QCOMPARE(m_Manager->getComputers().size(),0);
        m_Manager->startPolling();QCOMPARE(m_Manager->getComputers().size(),0);
    }
    void nativeStreamHostFitsNegotiatedAspectInsteadOfRequestedAspect() {
#ifdef Q_OS_WIN32
        QWidget window;window.setAttribute(Qt::WA_NativeWindow);
        m_Window->handleMessage(m_Window->m_Runtimes.value(m_First),{{"event","window"},{"nativeId",QString::number(window.winId())},{"videoWidth",1024},{"videoHeight",768}});
        for(const QSize size:{QSize(900,900),QSize(1500,800)}) {
            m_Window->resize(size);settle();
            auto* surface=m_Window->findChild<QWidget*>("streamSurface");QVERIFY(surface);
            auto* native=surface->findChild<QWidget*>("streamNativeHost");QVERIFY(native);
            QCOMPARE(native->size(),QSize(1024,768).scaled(surface->size(),Qt::KeepAspectRatio));
        }
#endif
    }
    void eventDrivenIpcPreservesBurstOrderAndStopsWithoutPolling() {
        QLocalServer server;QVERIFY(server.listen("ipc-review-"+QUuid::createUuid().toString(QUuid::WithoutBraces)));
        WorkspaceWorker worker(nullptr);worker.m_Server=server.serverName();worker.m_Token="fixture";worker.start();
        QTRY_VERIFY(server.hasPendingConnections());auto* socket=server.nextPendingConnection();
        QTRY_VERIFY(socket->canReadLine());QCOMPARE(QJsonDocument::fromJson(socket->readLine()).object()["event"].toString(),QString("hello"));
        for(int i=0;i<100;++i)worker.send({{"sequence",i}});
        QByteArray received;
        QTRY_VERIFY_WITH_TIMEOUT(([&]{received+=socket->readAll();return received.count('\n')==100;})(),3000);
        const auto messages=received.trimmed().split('\n');QCOMPARE(messages.size(),100);
        for(int i=0;i<100;++i)QCOMPARE(QJsonDocument::fromJson(messages[i]).object()["sequence"].toInt(),i);
        worker.stop();QVERIFY(!worker.isRunning());socket->deleteLater();
    }
    void unregisterUpdatesListOnceAndDropsStalePollingNotifications() {
        auto first=fixtureHost("host-a","10.90.0.21");fixtureHost("host-b","10.90.0.22");
        m_Window->refreshHosts();
        QSignalSpy removed(m_Manager.get(),&ComputerManager::hostUnregistered);
        m_Manager->deleteHost(first);m_Manager->deleteHost(first);
        QCOMPARE(removed.count(),1);
        QCOMPARE(m_Window->m_HostList->count(),1);
        QSignalSpy changed(m_Manager.get(),&ComputerManager::computerStateChanged);
        m_Manager->handleComputerStateChanged(first);
        QCOMPARE(changed.count(),0);
        QTRY_COMPARE(QSettings().value("hosts/size").toInt(),1);
        QCOMPARE(m_Manager->m_KnownHosts.value("host-a"),first);
    }
    void unregisterDiscoveredHostMovesToCandidateListAndCanBeRegisteredAgain() {
        auto host=fixtureHost("host-a","10.90.0.21",true,true);
        const auto certificate=host->serverCert;
        m_Window->refreshHosts();
        m_Manager->deleteHost(host);
        QCOMPARE(m_Window->m_HostList->count(),0);
        QCOMPARE(m_Window->m_DiscoveredHostList->count(),1);
        QCOMPARE(m_Manager->getComputers().size(),1);
        QCOMPARE(host->serverCert,certificate);
        m_Window->m_DiscoveredHostList->setCurrentRow(0);
        QVERIFY(m_Window->m_HostAction->isEnabled());
        m_Manager->registerHost(host->uuid);
        QCOMPARE(m_Window->m_HostList->count(),1);
        QCOMPARE(m_Window->m_DiscoveredHostList->count(),0);
        QTRY_COMPARE(QSettings().value("hosts/size").toInt(),1);
    }
    void candidatesAreNotPersistedAndVerifiedTrustSurvivesUnregisterRestart() {
        auto saved=fixtureHost("host-a","10.90.0.21");fixtureHost("host-b","10.90.0.22",false,true);
        m_Window->refreshHosts();
        m_Manager->renameHost(saved,"Alias");
        QTRY_COMPARE(QSettings().value("hosts/size").toInt(),1);
        const auto certificate=saved->serverCert;
        m_Manager->deleteHost(saved);
        QTRY_COMPARE(QSettings().value("hosts/size").toInt(),0);
        m_Window.reset();m_Manager.reset();
        m_Manager=std::make_unique<ComputerManager>(StreamingPreferences::get());
        QCOMPARE(m_Manager->getComputers().size(),0);
        QCOMPARE(m_Manager->m_TrustedCertificates.value("host-a"),certificate);
    }
    void hostCardsKeepLongEndpointsWithinSidebar() {
        auto registered = fixtureHost("long-host", "2001:db8:1234:5678:9abc:def0:1234:5678");
        registered->name = QString(120, QChar('W'));
        auto discovered = fixtureHost("long-candidate", "2001:db8:abcd:5678:9abc:def0:1234:5678", false, true);
        discovered->name = QString(120, QChar('M'));
        m_Window->refreshHosts();
        settle();
        for (auto* list : {m_Window->m_HostList, m_Window->m_DiscoveredHostList}) {
            QCOMPARE(list->count(), 1);
            QCOMPARE(list->horizontalScrollBarPolicy(), Qt::ScrollBarAlwaysOff);
            QCOMPARE(list->textElideMode(), Qt::ElideRight);
            QVERIFY(!list->horizontalScrollBar()->isVisible());
            QVERIFY(list->item(0)->toolTip().contains("2001:db8:"));
        }
    }
    void hostSearchFiltersAndFavoritesDoNotChangePaneTargets() {
        for(int i=1;i<=40;++i) fixtureHost(QString("host-%1").arg(i,2,10,QChar('0')),QString("10.90.0.%1").arg(i),true,false,i%3!=0,i%3==1);
        m_Window->refreshHosts();const auto panes=m_Window->m_Draft["panes"];
        QCOMPARE(m_Window->m_HostList->count(),40);
        m_Window->m_HostSearch->setText("10.90.0.35:");
        QCOMPARE(m_Window->m_HostList->count(),1);
        m_Window->m_HostSearch->clear();
        m_Window->toggleHostFavorite("host-35");
        m_Window->m_HostFilter->setCurrentIndex(m_Window->m_HostFilter->findData("favorites"));
        QCOMPARE(m_Window->m_HostList->count(),1);
        QCOMPARE(m_Window->m_HostList->item(0)->data(Qt::UserRole).toString(),QString("host-35"));
        QVERIFY(QSettings().value("workspace/hostFavorites").toStringList().contains("host-35"));
        m_Window->m_HostFilter->setCurrentIndex(m_Window->m_HostFilter->findData("offline"));
        QCOMPARE(m_Window->m_HostList->count(),13);
        m_Window->m_HostFilter->setCurrentIndex(m_Window->m_HostFilter->findData("all"));
        auto* item=m_Window->m_HostList->item(0);m_Window->refreshHosts();
        QCOMPARE(m_Window->m_HostList->item(0),item);
        QCOMPARE(m_Window->m_Draft["panes"],panes);
    }
    void discoverySettingsApplyWithoutRestartAndIgnoreRetiredCandidates() {
        fixtureHost("host-a","10.90.0.21");fixtureHost("host-b","10.90.0.22",false,true);
        m_Window->refreshHosts();
        m_Manager->configureDiscovery(false,7);
        QCOMPARE(m_Manager->discoveryInterval(),7);
        QVERIFY(!StreamingPreferences::get()->enableMdns);
        QCOMPARE(m_Window->m_HostList->count(),1);
        QCOMPARE(m_Window->m_DiscoveredHostList->count(),0);
    }
    void clipboardSharingIsEditableAndWorkerReceivesLiveChanges() {
        auto* choice=m_Window->findChild<QCheckBox*>("clipboardSharing");QVERIFY(choice);
        choice->setChecked(false);
        QVERIFY(!QSettings().value("clipboardsync",true).toBool());
        WorkspaceWorker worker(nullptr);
        bool audio=false,clipboard=true;
        worker.m_Commands.enqueue({{"command","clipboard"},{"enabled",false}});
        worker.dispatch(nullptr,audio,&clipboard);QVERIFY(!clipboard);
        choice->setChecked(true);
        worker.m_Commands.enqueue({{"command","clipboard"},{"enabled",true}});
        worker.dispatch(nullptr,audio,&clipboard);QVERIFY(clipboard);
        QVERIFY(QSettings().value("clipboardsync",false).toBool());
    }
    void activationReplayPassesPasteAndReleaseThroughClipboardFilter() {
        WorkspaceWorker worker(nullptr);
        QList<Uint32> observed;
        worker.setActivationKeyFilter([&](const SDL_Event& event) { observed.append(event.type);return true; });
        const auto request=worker.m_Activation.begin();
        SDL_Event key{};key.type=SDL_KEYDOWN;key.key.keysym.sym=SDLK_v;
        QVERIFY(worker.m_Activation.append(key));
        key.type=SDL_KEYUP;QVERIFY(worker.m_Activation.append(key));
        const auto events=worker.m_Activation.confirm(request,true);QVERIFY(events);
        for(const auto& event:*events)worker.replayActivationEvent(event,nullptr);
        QCOMPARE(observed,(QList<Uint32>{SDL_KEYDOWN,SDL_KEYUP}));
    }
    void hostManagerShowsAddressesAndFiltersWithoutChangingWorkspace() {
        fixtureHost("host-a","10.90.0.21");fixtureHost("host-b","10.90.0.22",false,true);
        const auto state=m_Window->m_Draft;
        for(const QString theme:{QString("light"),QString("dark")}) {
        QSettings().setValue("workspace/appearance/theme",theme);m_Window->applyAppearance();
        QTimer::singleShot(0,[this,theme]{
            auto* dialog=m_Window->findChild<QDialog*>("hostManagerDialog");QVERIFY(dialog);
            QTimer::singleShot(1000,dialog,&QDialog::accept);
            auto* table=dialog->findChild<QTableWidget*>("hostTable");QVERIFY(table);QCOMPARE(table->rowCount(),2);
            table->ensurePolished();
            QCOMPARE(table->palette().color(QPalette::Text),QColor(WorkspaceAppearance::colors(theme=="dark").text));
            QCOMPARE(table->palette().color(QPalette::Base),QColor(WorkspaceAppearance::colors(theme=="dark").surface));
            table->selectRow(0);
            auto* originalItem=table->item(0,0);
            const auto selectedId=originalItem->data(Qt::UserRole).toString();
            QSharedPointer<NvComputer> selectedHost;
            for(const auto& host:m_Manager->getComputers())if(host->uuid==selectedId)selectedHost=host;
            QVERIFY(selectedHost);
            {QWriteLocker lock(&selectedHost->lock);selectedHost->state=NvComputer::CS_OFFLINE;}
            emit m_Manager->computerStateChanged(selectedHost);
            QTRY_VERIFY(table->item(0,4)->text().contains(tr("오프라인")));
            QCOMPARE(table->item(0,0),originalItem);
            QCOMPARE(table->currentRow(),0);
            auto* search=dialog->findChild<QLineEdit*>();QVERIFY(search);search->setText("10.90.0.22");QCOMPARE(table->rowCount(),1);
            QCOMPARE(table->item(0,3)->text(),QString("10.90.0.22:47989"));dialog->accept();
        });
        m_Window->showHostManager();
        QCOMPARE(m_Window->m_Draft,state);
        }
    }
    void streamWorkersCannotRewriteHostRegistry() {
        auto host=fixtureHost("host-a","10.90.0.21");
        qputenv("MOONLIGHT_WORKSPACE_SERVER","isolated-test");
        m_Manager->deleteHost(host);m_Manager->registerHost(host->uuid);
        qunsetenv("MOONLIGHT_WORKSPACE_SERVER");
        QVERIFY(!QSettings().contains("hosts/size"));
    }
    void discoveryRefreshReconcilesCachedAdvertisementsAndUsesConfiguredInterval() {
        FixtureDnsServer server;
        const QByteArray type="_nvstream._tcp.local.",fqdn="MSS."+type;
        QMdnsEngine::Browser browser(&server,type);
        int added=0,updated=0;
        connect(&browser,&QMdnsEngine::Browser::serviceAdded,this,[&]{++added;});
        connect(&browser,&QMdnsEngine::Browser::serviceUpdated,this,[&]{++updated;});
        QMdnsEngine::Record ptr;ptr.setName(type);ptr.setType(QMdnsEngine::PTR);ptr.setTarget(fqdn);ptr.setTtl(120);
        QMdnsEngine::Record srv;srv.setName(fqdn);srv.setType(QMdnsEngine::SRV);srv.setTarget("MSS.local.");srv.setPort(47989);srv.setTtl(120);
        QMdnsEngine::Message message;message.setResponse(true);message.addRecord(ptr);message.addRecord(srv);
        server.deliver(message);server.deliver(message);
        QCOMPARE(added,1);QCOMPARE(updated,0);
        browser.refresh();QCOMPARE(added,1);QCOMPARE(updated,1);
        browser.setQueryInterval(1000);
        const int queries=server.queries;
        QTRY_VERIFY_WITH_TIMEOUT(server.queries>queries,1600);
    }
    void workerLoadsVerifiedTargetWithoutWaitingForSharedRegistry() {
        auto host=fixtureHost("snapshot-only","10.90.0.22");
        const auto file=m_Directory->filePath("worker.ini");
        {QSettings snapshot(file,QSettings::IniFormat);snapshot.beginWriteArray("hosts",1);snapshot.setArrayIndex(0);host->serialize(snapshot,true);snapshot.endArray();snapshot.sync();}
        qputenv("MOONLIGHT_WORKSPACE_HOST_FILE",file.toUtf8());
        qputenv("MOONLIGHT_WORKSPACE_SERVER","isolated-test");
        auto worker=std::make_unique<ComputerManager>(StreamingPreferences::get());
        qunsetenv("MOONLIGHT_WORKSPACE_HOST_FILE");
        qunsetenv("MOONLIGHT_WORKSPACE_SERVER");
        QCOMPARE(worker->getComputers().size(),1);
        QCOMPARE(worker->getComputers()[0]->uuid,QString("snapshot-only"));
        QCOMPARE(worker->getComputers()[0]->serverCert,host->serverCert);
        QVERIFY(!QSettings().contains("hosts/size"));
    }
    void failedDiscoveryResolutionCanRetryAndChangedEndpointsReplacePendingWork() {
        m_Manager->m_MdnsServer.reset(new QMdnsEngine::Server);
        QMdnsEngine::Service service;service.setName("fixture");service.setType("_nvstream._tcp.local.");
        service.setHostname("missing.invalid.");service.setPort(47989);
        m_Manager->discoveryServiceChanged(service);
        QCOMPARE(m_Manager->m_PendingResolution.size(),1);
        m_Manager->discoveryServiceChanged(service);
        QCOMPARE(m_Manager->m_PendingResolution.size(),1);
        service.setPort(48000);m_Manager->discoveryServiceChanged(service);
        QCOMPARE(m_Manager->m_PendingResolution.size(),1);
        QCOMPARE(m_Manager->m_PendingResolution[0]->port(),quint16(48000));
        auto* pending=m_Manager->m_PendingResolution[0];
        for(int i=0;i<11;++i) QVERIFY(QMetaObject::invokeMethod(pending,"handleResolvedTimeout",Qt::DirectConnection));
        QCOMPARE(m_Manager->m_PendingResolution.size(),0);
        m_Manager->discoveryServiceChanged(service);
        QCOMPARE(m_Manager->m_PendingResolution.size(),1);
        m_Manager->discoveryServiceRemoved(service);
        QCOMPARE(m_Manager->m_PendingResolution.size(),0);
    }
    void cancelNewPaneRestoresSelection() {
        m_Window->splitSelected(Qt::Horizontal);
        settle();
        QVERIFY(m_Window->m_Selected != m_First);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->m_Selected, m_First);
        QCOMPARE(selectedFrames(), (QStringList{m_First}));
    }
    void clearingHiddenSelectionRestoresHighlight() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        m_Window->selectPane(ids.last());
        m_Window->setEditing(true);
        m_Window->hideSelected();
        m_Window->selectPane(ids.last()); // Hidden panes are selectable in the settings selector.
        QTimer::singleShot(0, [] {
            if (auto* box = qobject_cast<QMessageBox*>(QApplication::activeModalWidget()))
                box->button(QMessageBox::Yes)->click();
        });
        m_Window->clearHiddenPanes();
        settle();
        QCOMPARE(m_Window->m_Draft["panes"].toArray().size(), 3);
        QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
    }
    void enteringEditFromHiddenSelectionRestoresHighlight() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        m_Window->selectPane(ids.last());
        m_Window->setEditing(true);
        m_Window->hideSelected();
        m_Window->selectPane(ids.last());
        m_Window->setEditing(false);
        m_Window->setEditing(true);
        settle();
        QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
    }
    void settingsSurviveScopeTabCycles() {
        const auto defaults = m_Window->m_Draft["defaults"];
        const auto panes = m_Window->m_Draft["panes"];
        for (int cycle = 0; cycle < 4; ++cycle) for (int tab : {1, 2, 0, 2, 1, 0}) {
            m_Window->m_Tabs->setCurrentIndex(tab);
            settle();
            m_Window->readEditor();
            QCOMPARE(m_Window->m_Draft["defaults"], defaults);
            QCOMPARE(m_Window->m_Draft["panes"], panes);
        }
    }
    void panelReopensAfterAlreadyLeavingImmersiveMode() {
        m_Window->m_InspectorVisible = false;
        m_Window->updateChrome();
        m_Window->setImmersive(true);
        m_Window->setImmersive(false);
        QVERIFY(!m_Window->m_Panel->isVisible());
        m_Window->showPanel();
        settle();
        QVERIFY(m_Window->m_Panel->isVisible());
    }
    void menusBlockLateKeyboardActions() {
        QMenu menu(m_Window.get());
        menu.addAction(tr("선택 중"));
        menu.popup(m_Window->mapToGlobal(QPoint(80, 80)));
        settle();
        const auto selected = m_Window->m_Selected;
        m_Window->keyboardAction("fullscreen", true);
        QVERIFY(!m_Window->isFullScreen());
        QCOMPARE(m_Window->m_Selected, selected);
        menu.hide();
    }
    void hiddenMenuTracksPaneRenumbering() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        m_Window->selectPane(ids.last());
        m_Window->setEditing(true);
        m_Window->hideSelected();
        QVERIFY(m_Window->m_HiddenPanes->menu()->actions().first()->text().contains(tr("화면 4")));
        const auto panes = m_Window->m_Draft["panes"].toArray();
        m_Window->m_Draft["panes"] = QJsonArray{panes[0], panes[3], panes[1], panes[2]};
        m_Window->refreshEditor();
        QVERIFY(m_Window->m_HiddenPanes->menu()->actions().first()->text().contains(tr("화면 2")));
    }
    void presetsRestoreAfterEditCancelAndViewChanges() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto original = m_Window->m_Applied;
        const auto ids = WorkspaceState::leafIds(original["layout"].toObject());
        const auto moved = WorkspaceState::swapPanePositions(original, ids.first(), ids.last());
        auto preset = [](const QJsonObject& state, const QString& id) {
            return QJsonObject{{"id", id}, {"name", id}, {"layout", state["layout"]},
                               {"defaults", state["defaults"]}, {"panes", state["panes"]}, {"shortcut", ""}};
        };
        auto candidate = original;
        candidate["presets"] = QJsonArray{preset(original, "original"), preset(moved, "moved")};
        QVERIFY(m_Window->commitState(candidate));
        for (int cycle = 0; cycle < 3; ++cycle) {
            m_Window->activatePreset("moved");
            settle();
            QCOMPARE(WorkspaceState::leafIds(m_Window->snapshotLayout(m_Window->m_Root)),
                     WorkspaceState::leafIds(moved["layout"].toObject()));
            m_Window->setEditing(true);
            m_Window->swapPanePositions(ids.first(), ids[1]);
            m_Window->cancelChanges();
            m_Window->setImmersive(true);
            m_Window->setImmersive(false);
            m_Window->activatePreset("original");
            settle();
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), original["layout"].toObject());
            QCOMPARE(m_Window->m_Applied["panes"], original["panes"]);
            QCOMPARE(m_Window->m_Applied["defaults"], original["defaults"]);
            QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
        }
    }
    void realWindowLayoutSurvivesAppearanceAndEditCycles() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto baseline = m_Window->snapshotLayout(m_Window->m_Root);
        const auto panes = m_Window->m_Applied["panes"];
        for (int pixels : {20, 12, 14}) for (const auto& theme : {QString("dark"), QString("light")}) for (int width : {800, 1760}) {
            m_Window->m_UiFontSize->setValue(pixels);
            m_Window->m_ThemeChoice->setCurrentIndex(m_Window->m_ThemeChoice->findData(theme));
            m_Window->resize(width, 900);
            settle();
            m_Window->setEditing(true);
            settle();
            QCOMPARE(m_Window->width(), width);
            m_Window->cancelChanges();
            m_Window->setImmersive(true);
            settle();
            QVERIFY(!m_Window->m_Panel->isVisible());
            m_Window->setImmersive(false);
            settle();
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), baseline);
            QCOMPARE(m_Window->m_Applied["panes"], panes);
            QVERIFY(m_Window->m_Footer->height() < 3 * m_Window->fontMetrics().height() + 30);
            QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
            for (auto* frame : m_Window->findChildren<QFrame*>("pane")) if (frame->isVisible()) {
                const QRect rect(frame->mapTo(m_Window->m_Canvas, QPoint()), frame->size());
                QVERIFY2(m_Window->m_Canvas->rect().contains(rect), "A pane extends beyond the real workspace canvas");
            }
        }
        for (int cycle = 0; cycle < 2; ++cycle) {
            m_Window->toggleFullscreen();
            QTest::qWait(300);
            QVERIFY(m_Window->isFullScreen());
            m_Window->toggleFullscreen();
            QTest::qWait(300);
            QVERIFY(!m_Window->isFullScreen());
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), baseline);
        }
    }
};

int main(int argc, char** argv) {
    QApplication app(argc, argv);
    app.setOrganizationName("MoonlightWorkspaceUITests");
    app.setApplicationName("IsolatedStateTransitions");
    app.setQuitOnLastWindowClosed(false);
    WorkspaceWindowTests tests;
    return QTest::qExec(&tests, argc, argv);
}
#include "tst_workspacewindow.moc"
