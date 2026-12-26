// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include "workspacewindow.h"
#include <QTemporaryDir>
#include "workspacestate.h"
#include "workspacesplitter.h"
#include "workspacepanedrag.h"
#include "workspacereconnect.h"
#include "workspaceinteraction.h"
#include "backend/computermanager.h"
#include "settings/streamingpreferences.h"
#include "path.h"

#include <QApplication>
#include <QClipboard>
#include <QCursor>
#include <QCryptographicHash>
#include <QCheckBox>
#include <QCloseEvent>
#include <QComboBox>
#include <QDockWidget>
#include <QDir>
#include <QFile>
#include <QFileDialog>
#include <QFileInfo>
#include <QFormLayout>
#include <QFrame>
#include <QHeaderView>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonDocument>
#include <QKeySequenceEdit>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QLocalServer>
#include <QLocalSocket>
#include <QMessageBox>
#include <QMouseEvent>
#include <QMenu>
#include <QToolButton>
#include <QSignalBlocker>
#include <QProcess>
#include <QProcessEnvironment>
#include <QStyle>
#include <QPushButton>
#include <QResizeEvent>
#include <QSaveFile>
#include <QScrollArea>
#include <QScreen>
#include <QSettings>
#include <QShortcut>
#include <QSplitter>
#include <QSplitterHandle>
#include <QAbstractSpinBox>
#include <QWheelEvent>
#include <QStandardPaths>
#include <QTableWidget>
#include <QTimer>
#include <QToolBar>
#include <QUuid>
#include <QVBoxLayout>
#include <QWindow>
#include <functional>
#include <stdexcept>
#include <memory>

namespace {
// All network work stays off the UI thread. Reuse normal certificate validation,
// host identity checks and pairing status rather than assuming an open port is ready.
class RecoveryProbe : public QThread {
  public:
    explicit RecoveryProbe(const NvComputer& computer) : m_Computer(computer) {}
    std::unique_ptr<NvComputer> ready;
  protected:
    void run() override {
        try {
            NvHTTP http(&m_Computer);
            auto verified = std::make_unique<NvComputer>(http, http.getServerInfo(NvHTTP::NVLL_NONE, true));
            if (verified->uuid == m_Computer.uuid && verified->pairState == NvComputer::PS_PAIRED)
                ready = std::move(verified);
        } catch (...) {
            // A restarting or unreachable host is retried without launching a stream.
        }
    }
  private:
    NvComputer m_Computer;
};

class StreamSurface : public QWidget {
  public:
    StreamSurface(quintptr nativeId, const QSize& videoSize, QWidget* parent,
                  const std::function<void(quintptr, const QSize&)>& embed)
        : QWidget(parent), m_Source(videoSize), m_Embed(embed) {
        setObjectName("streamSurface");
        setStyleSheet("background: black;");
#ifdef Q_OS_WIN32
        Q_UNUSED(nativeId);
        // Qt owns only this local host window. Never wrap a HWND owned by the
        // worker in QWindow: synchronous cross-process SetWindowPos/activation
        // during fullscreen can deadlock both UI threads (AppHangXProcB1).
        m_Child = new QWidget(this);
        m_Child->setAttribute(Qt::WA_NativeWindow);
#else
        auto* window = QWindow::fromWinId(static_cast<WId>(nativeId));
        m_Child = QWidget::createWindowContainer(window, this);
#endif
        m_Child->setFocusPolicy(Qt::StrongFocus);
        m_Child->setObjectName("streamNativeHost");
        setFocusProxy(m_Child);
    }

  protected:
    void resizeEvent(QResizeEvent* event) override {
        QWidget::resizeEvent(event);
        // Use negotiated video dimensions, never the requested resolution.
        // This also preserves the fixed DXGI surface's aspect without resizing it.
        const auto target=m_Source.isValid()?m_Source.scaled(size(),Qt::KeepAspectRatio):size();
        m_Child->setGeometry(QRect(QPoint((width()-target.width())/2,(height()-target.height())/2),target));
        synchronize();
    }
    void showEvent(QShowEvent* event) override {
        QWidget::showEvent(event);
        synchronize();
    }
    bool event(QEvent* event) override {
        const bool result = QWidget::event(event);
        if ((event->type() == QEvent::WinIdChange || event->type() == QEvent::ScreenChangeInternal
#if QT_VERSION >= QT_VERSION_CHECK(6, 6, 0)
             || event->type() == QEvent::DevicePixelRatioChange
#endif
             ) &&
            m_Child)
            synchronize();
        return result;
    }

  private:
    void synchronize() {
#ifdef Q_OS_WIN32
        if (m_Scheduled)
            return;
        m_Scheduled = true;
        // Collapse a burst of inspector/fullscreen geometry changes into one
        // native resize instead of repeatedly resetting the GPU swapchain.
        QTimer::singleShot(m_LastParent ? 60 : 0, this, [this] {
            m_Scheduled = false;
            if (m_Child && isVisible() && m_Child->width() > 0 && m_Child->height() > 0) {
                const auto parent = static_cast<quintptr>(m_Child->winId());
                const auto pixels = m_Child->size() * m_Child->devicePixelRatioF();
                if (parent != m_LastParent || pixels != m_LastPixels) {
                    m_Embed(parent, m_Child->size());
                    m_LastParent = parent;
                    m_LastPixels = pixels;
                }
            }
        });
#endif
    }
    QWidget* m_Child = nullptr;
    QSize m_Source;
    std::function<void(quintptr, const QSize&)> m_Embed;
    bool m_Scheduled = false;
    quintptr m_LastParent = 0;
    QSize m_LastPixels;
};
} // namespace

struct WorkspaceWindow::Runtime {
    std::unique_ptr<QTemporaryDir> hostSnapshot;
    bool previewOnly = true;
    WorkspaceReconnect reconnect;
    bool connectionPoor = false;
    bool stopping = false;
    quint64 generation = 0;
    QString id;
    QString token;
    QString activeKey;
    QProcess* process = nullptr;
    QPointer<QLocalSocket> socket;
    QFrame* frame = nullptr;
    QVBoxLayout* layout = nullptr;
    QLabel* status = nullptr;
    QLabel* details = nullptr;
    QPushButton* title = nullptr;
    QWidget* video = nullptr;
    bool wanted = false;
    bool restart = false;
    QByteArray log;
    QString failure;
};

WorkspaceWindow::WorkspaceWindow(ComputerManager* manager, StreamingPreferences* preferences, QWindow* legacy)
    : m_Manager(manager), m_Legacy(legacy) {
    setAttribute(Qt::WA_DeleteOnClose);
    setWindowTitle(tr("Selene · 작업 공간"));
    connect(QGuiApplication::clipboard(), &QClipboard::dataChanged, this, [this] {
        if (m_ClipboardCoordinator.publishing()) return;
        m_ClipboardCoordinator.localChanged(ClipboardCopyUpdate::timestamp());
        for (auto* runtime : m_Runtimes) send(runtime, {{"command", "clipboardLocalChange"}});
    });
    qApp->installEventFilter(this);
    resize(1280, 800);
    m_Applied = WorkspaceState::create(*preferences);
    m_FileName = qEnvironmentVariable("MOONLIGHT_WORKSPACE_FILE");
    if (m_FileName.isEmpty())
        m_FileName = QSettings()
                         .value("workspace/file",
                                QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation) + "/workspace.json")
                         .toString();
    QString recoveryNotice;
    if (QFile::exists(m_FileName) && !loadState(m_FileName)) {
        m_UnreadableFile = m_FileName;
        const auto backup = m_FileName + "." + QUuid::createUuid().toString(QUuid::WithoutBraces) + ".bak";
        recoveryNotice = QFile::copy(m_FileName, backup)
            ? tr("작업 공간을 읽지 못해 원본을 보존했습니다. 백업: %1").arg(backup)
            : tr("작업 공간을 읽거나 백업하지 못해 원본을 보호합니다: %1").arg(m_FileName);
        recoveryNotice += tr(" 저장 위치 변경에서 새 파일을 선택해 주세요.");
    }
    m_InspectorVisible = QSettings().value("workspace/inspectorVisible", true).toBool();
    m_AppliedFileName = m_FileName;
    m_Applied = WorkspaceState::normalizePresets(m_Applied);
    m_Draft = m_Applied;
    m_Server = new QLocalServer(this);
    m_Server->setSocketOptions(QLocalServer::UserAccessOption);
    connect(m_Server, &QLocalServer::newConnection, this, &WorkspaceWindow::acceptWorker);
    if (!m_Server->listen("moonlight-workspace-" + QUuid::createUuid().toString(QUuid::WithoutBraces)))
        throw std::runtime_error("Unable to create workspace IPC server");
    buildUi();
    const auto savedGeometry = QSettings().value("workspace/windowGeometry").toByteArray();
    if (!savedGeometry.isEmpty())
        restoreGeometry(savedGeometry);
    if (isFullScreen())
        setImmersive(true);
    for (auto* screen : QGuiApplication::screens()) {
        qInfo() << "Workspace monitor logical size" << screen->geometry().size()
                << "DPI scale" << screen->devicePixelRatio()
                << "physical pixels" << screen->geometry().size() * screen->devicePixelRatio();
        connect(screen, &QScreen::availableGeometryChanged, this,
                [this] { QTimer::singleShot(100, this, &WorkspaceWindow::fitToScreen); });
    }
    QTimer::singleShot(0, this, &WorkspaceWindow::fitToScreen);
    auto* revealTimer = new QTimer(this);
    revealTimer->setInterval(100);
    connect(revealTimer, &QTimer::timeout, this, &WorkspaceWindow::updateReveal);
    revealTimer->start();
    m_Manager->startPolling();
    connect(m_Manager,&ComputerManager::hostsChanged,this,[this]{refreshHosts();connectPending();});
    connect(m_Manager,&ComputerManager::hostPersistenceError,this,[this](const QString& error){showNotice(error);});
    connect(m_Manager,&ComputerManager::hostUnregistered,this,[this](const QString& uuid){
        disconnectHost(uuid);
        if(m_PairHost==uuid) {if(m_PairDialog)m_PairDialog->close();m_PairHost.clear();}
        refreshHosts();
        m_Status->setText(tr("호스트 등록을 해제했습니다. 온라인 호스트는 네트워크 발견 목록에서 다시 등록할 수 있습니다."));
    });
    connect(m_Manager, &ComputerManager::computerStateChanged, this, [this] {
        if(!m_HostRefreshScheduled) {
            m_HostRefreshScheduled=true;
            QTimer::singleShot(0,this,[this]{m_HostRefreshScheduled=false;refreshHosts();});
        }
        connectPending();
    });
    rebuildLayout();
    selectPane(WorkspaceState::leafIds(m_Draft["layout"].toObject()).value(0));
    updateShortcuts();
    QTimer::singleShot(0, this, [this, recoveryNotice] {
        if (recoveryNotice.isEmpty() && m_Draft["connectOnOpen"].toBool())
            connectVisible();
        updateUiState();
        if (!recoveryNotice.isEmpty())
            showNotice(recoveryNotice);
    });
}

WorkspaceWindow::~WorkspaceWindow() {
    m_Closing = true;
    for (auto* runtime : m_Runtimes) {
        runtime->wanted = false;
        send(runtime, {{"command", "stop"}});
    }
    for (auto* runtime : m_Runtimes) {
        if (runtime->process && runtime->process->state() != QProcess::NotRunning) {
            if (!runtime->process->waitForFinished(3000)) {
                runtime->process->kill();
                runtime->process->waitForFinished(1000);
            }
        }
    }
    for (auto* runtime : m_Runtimes) {
        runtime->process->disconnect(this);
        delete runtime->process;
        delete runtime;
    }
    m_Runtimes.clear();
    m_Manager->stopPollingAsync();
}

int WorkspaceWindow::paneIndex(const QString& id) const {
    const auto panes = m_Draft["panes"].toArray();
    for (int i = 0; i < panes.size(); ++i)
        if (panes[i].toObject()["id"].toString() == id)
            return i;
    return -1;
}

int WorkspaceWindow::paneNumber(const QString& id) const {
    const int position = WorkspaceState::leafIds(m_Draft["layout"].toObject()).indexOf(id);
    return position >= 0 ? position + 1 : paneIndex(id) + 1;
}

QJsonObject WorkspaceWindow::selectedConfig() const {
    const auto panes = m_Draft["panes"].toArray();
    const int index = paneIndex(m_Selected);
    return index >= 0 && index < panes.size() ? panes.at(index).toObject() : QJsonObject{};
}

QString WorkspaceWindow::hostName(const QString& uuid) const {
    for (const auto& host : m_Manager->getComputers()) {
        QReadLocker lock(&host->lock);
        if (host->uuid == uuid)
            return host->name;
    }
    return uuid.isEmpty() ? tr("대상 없음") : tr("등록 대상 확인 필요");
}

void WorkspaceWindow::ensurePane(const QString& id) {
    if (m_Runtimes.contains(id))
        return;
    if (!m_PaneDrag) {
        m_PaneDrag = new WorkspacePaneDrag(this);
        m_PaneDrag->enabled = [this] { return m_Editing && !m_Closing && !m_Rebuilding && !workspaceModalBlocksInput(); };
        m_PaneDrag->canDrop = [this](const QString& source, const QString& target) {
            const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
            return source != target && visible.contains(source) && visible.contains(target) &&
                   m_Runtimes.contains(source) && m_Runtimes.contains(target);
        };
        m_PaneDrag->describe = [this](const QString&, const QString& target) {
            const auto pane = m_Draft["panes"].toArray().at(paneIndex(target)).toObject();
            return pane["host"].toString().isEmpty() ? tr("빈 화면으로 이동")
                                                    : tr("%1 화면과 위치 바꾸기").arg(hostName(pane["host"].toString()));
        };
        m_PaneDrag->dropped = [this](const QString& source, const QString& target) { swapPanePositions(source, target); };
    }
    auto* runtime = new Runtime;
    runtime->id = id;
    for (const auto& value : m_Applied["panes"].toArray())
        if (value.toObject()["id"].toString() == id) runtime->previewOnly = false;
    runtime->frame = new QFrame(m_Parking);
    runtime->frame->setObjectName("pane");
    runtime->frame->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Ignored);
    runtime->layout = new QVBoxLayout(runtime->frame);
    runtime->layout->setContentsMargins(3, 3, 3, 3);
    runtime->layout->setSpacing(0);
    runtime->title = new QPushButton;
    runtime->title->setObjectName("paneTitle");
    runtime->title->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Fixed);
    runtime->layout->addWidget(runtime->title);
    runtime->status = new QLabel(tr("호스트를 선택하거나 ‘이 화면 연결’을 누르세요."));
    runtime->status->setTextFormat(Qt::PlainText);
    runtime->status->setWordWrap(true);
    runtime->status->setAlignment(Qt::AlignCenter);
    runtime->status->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Ignored);
    runtime->layout->addWidget(runtime->status, 1);
    runtime->details = new QLabel;
    runtime->details->setTextFormat(Qt::PlainText);
    runtime->details->setObjectName("muted");
    runtime->details->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Fixed);
    runtime->details->setContentsMargins(8, 5, 8, 5);
    runtime->layout->addWidget(runtime->details);
    for (auto* widget : QList<QWidget*>{runtime->frame, runtime->title, runtime->status, runtime->details}) {
        widget->setProperty("workspacePane", id);
        widget->installEventFilter(this);
        m_PaneDrag->attach(widget, id, runtime->frame, widget == runtime->title);
    }
    connect(runtime->title, &QPushButton::clicked, this, [this, id] {
        readEditor();
        selectPane(id);
        if (!m_Editing)
            showPanel();
    });
    runtime->process = new QProcess(this);
    runtime->process->setProcessChannelMode(QProcess::MergedChannels);
    connect(runtime->process, &QProcess::readyReadStandardOutput, this, [this, runtime] {
        const auto output = runtime->process->readAllStandardOutput();
        runtime->log += output;
        // Keep the detector's result visible in the workspace as well as in
        // the native video overlay. Do not treat every interruption as network loss.
        const int quality = runtime->log.lastIndexOf("Connection status update: ");
        if (quality >= 0) {
            const auto value = runtime->log.mid(quality + 26, 1);
            if (value == "0" || value == "1") {
                const bool poor = value == "1";
                if (poor != runtime->connectionPoor) {
                    runtime->connectionPoor = poor;
                    qInfo() << "Workspace connection quality" << runtime->id << (poor ? "poor" : "okay");
                    refreshPaneLabels();
                }
            }
        }
        if (qEnvironmentVariableIsSet("MOONLIGHT_WORKSPACE_TRACE")) {
            for (const auto& line : output.split('\n'))
                if (line.contains("renderer") || line.contains("window event") || line.contains("SDL Error") ||
                    line.contains("Qt Critical") || line.contains("Reinit context") || line.contains("failed:") ||
                    line.contains("Connection status update:") || line.contains("FPS") ||
                    line.contains("Frames dropped") || line.contains("Average") ||
                    line.contains("Workspace keyboard focus:") || line.contains("Workspace system key capture:"))
                    qInfo().noquote() << runtime->id << line;
        }
        if (runtime->log.size() > 65536)
            runtime->log = runtime->log.right(65536);
    });
    connect(
        runtime->process, QOverload<int, QProcess::ExitStatus>::of(&QProcess::finished), this,
        [this, runtime](int code, QProcess::ExitStatus) {
            setClipboardCopyPending(runtime->id, false);
            const bool intentional = runtime->stopping;
            if (runtime->socket) {
                runtime->socket->disconnectFromServer();
                runtime->socket.clear();
            }
            if (runtime->video) {
                delete runtime->video;
                runtime->video = nullptr;
            }
            runtime->stopping = false;
            runtime->connectionPoor = false;
            runtime->status->show();
            if (runtime->failure.isEmpty()) {
                const auto lines = QString::fromUtf8(runtime->log).split('\n');
                for (const auto& line : lines)
                    if (line.contains("Workspace error:"))
                        runtime->failure = line.section("Workspace error:", 1).trimmed();
                if (runtime->failure.isEmpty() && code != 0)
                    runtime->failure =
                        tr("연결 프로세스가 종료되었습니다 (코드 %1). 설정과 호스트 상태를 확인한 뒤 다시 연결하세요.")
                            .arg(code);
            }
            // Preserve bounded diagnostics even on a normal disconnect, so a
            // transient quality problem can be investigated after reconnecting.
            {
                const auto directory = Path::getLogDir() + "/workspace";
                QDir().mkpath(directory);
                const auto name = QString::fromLatin1(
                    QCryptographicHash::hash(runtime->id.toUtf8(), QCryptographicHash::Sha256).toHex().left(16));
                QFile log(directory + "/pane-" + name + ".log");
                if (log.open(QIODevice::WriteOnly))
                    log.write(runtime->log);
                runtime->status->setToolTip(log.fileName());
            }
            runtime->status->setText(
                runtime->failure.isEmpty() ? tr("연결 종료") : tr("연결 실패 · 재연결 가능\n%1").arg(runtime->failure));
            const bool restart = runtime->restart && runtime->wanted && !m_Closing;
            runtime->restart = false;
            if (restart)
                QTimer::singleShot(0, this, [this, runtime] { startWorker(runtime); });
            else {
                const auto retry = runtime->reconnect.disconnected(m_Applied["autoReconnect"].toBool(true),
                                                                   runtime->wanted && !m_Closing, intentional);
                if (retry) {
                    m_PendingConnections.insert(runtime->id);
                    runtime->status->setText(tr("연결 복구 대기 · 호스트가 준비되면 다시 연결합니다."));
                    recoverWhenReady(runtime, retry);
                } else runtime->wanted = false;
            }
            refreshPaneLabels();refreshHosts();
        });
    connect(runtime->process, &QProcess::errorOccurred, this, [this,runtime](QProcess::ProcessError error) {
        if (error == QProcess::FailedToStart) {
            runtime->wanted = false;
            runtime->status->setText(QObject::tr("연결 실행 실패: %1").arg(runtime->process->errorString()));
            refreshPaneLabels();
        }
    });
    m_Runtimes[id] = runtime;
}

void WorkspaceWindow::discardPreviewRuntimes() {
    QSet<QString> retained;
    for (const auto& value : m_Draft["panes"].toArray()) retained.insert(value.toObject()["id"].toString());
    for (auto it=m_Runtimes.begin();it!=m_Runtimes.end();) {
        auto* runtime=it.value();
        // A never-committed preview cannot have started a worker or scheduled
        // recovery callbacks. Keep committed/connected panes for preset reuse.
        if (!retained.contains(it.key()) && runtime->previewOnly && !runtime->wanted &&
            runtime->generation == 0 && !runtime->socket && runtime->process->state() == QProcess::NotRunning) {
            m_PendingConnections.remove(it.key());
            m_ConnectOnApply.remove(it.key());
            runtime->process->disconnect(this);
            delete runtime->frame;
            delete runtime->process;
            delete runtime;
            it=m_Runtimes.erase(it);
        } else ++it;
    }
}

QWidget* WorkspaceWindow::buildNode(const QJsonObject& node) {
    if (node.contains("pane")) {
        const auto id = node["pane"].toString();
        ensurePane(id);
        return m_Runtimes[id]->frame;
    }
    auto* split = new WorkspaceSplitter(node["direction"].toString() == "vertical" ? Qt::Vertical : Qt::Horizontal);
    split->setChildrenCollapsible(false);
    for (const auto& child : node["children"].toArray())
        split->addWidget(buildNode(child.toObject()));
    QList<int> sizes;
    for (const auto& size : node["sizes"].toArray())
        sizes << qMax(1, size.toInt());
    if (sizes.isEmpty())
        for (int i = 0; i < split->count(); ++i)
            sizes << 1;
    WorkspaceSplitter::setProportions(split, sizes);
    const auto rows = node["children"].toArray();
    const auto isLeafPair = [](const QJsonObject& row) {
        const auto children = row["children"].toArray();
        return children.size() == 2 && children[0].toObject().contains("pane") &&
               children[1].toObject().contains("pane");
    };
    if (node["grid"].toBool() && split->orientation() == Qt::Vertical && rows.size() == 2 &&
        rows[0].toObject()["direction"] == "horizontal" && rows[1].toObject()["direction"] == "horizontal" &&
        isLeafPair(rows[0].toObject()) && isLeafPair(rows[1].toObject())) {
        split->setProperty("workspaceGrid", true);
        auto* first = qobject_cast<QSplitter*>(split->widget(0));
        WorkspaceSplitter::setProportions(first, WorkspaceSplitter::proportions(first));
    }
    connect(split, &QSplitter::splitterMoved, this, [this] {
        if (m_Rebuilding || !m_Editing)
            return;
        m_Draft["layout"] = snapshotLayout(m_Root);
        updateLayoutEditor();
        markDirty();
    });
    for (int i = 1; i < split->count(); ++i) {
        split->handle(i)->installEventFilter(this);
        split->handle(i)->setToolTip(tr("끌어서 크기 조정 · 두 번 클릭하면 반반 맞춤"));
    }
    return split;
}

QJsonObject WorkspaceWindow::snapshotLayout(QWidget* widget) const {
    for (auto* runtime : m_Runtimes)
        if (runtime->frame == widget)
            return {{"pane", runtime->id}};
    auto* split = qobject_cast<QSplitter*>(widget);
    if (!split)
        return m_Draft["layout"].toObject();
    QJsonArray children, sizes;
    for (int i = 0; i < split->count(); ++i)
        children.append(snapshotLayout(split->widget(i)));
    for (int size : WorkspaceSplitter::proportions(split))
        sizes.append(size);
    QJsonObject result{{"direction", split->orientation() == Qt::Vertical ? "vertical" : "horizontal"},
            {"children", children},
            {"sizes", sizes}};
    if (split->property("workspaceGrid").toBool())
        result["grid"] = true;
    return result;
}

void WorkspaceWindow::rebuildLayout() {
    m_SelectedBoundary.clear();
    m_HoveredBoundary.clear();
    // Reparenting live panes mutates the old splitter tree. Never read that
    // intermediate tree back into the user's layout from synchronous signals.
    const auto desired = m_Draft["layout"].toObject();
    m_Rebuilding = true;
    auto* oldRoot = m_Root;
    m_Root = nullptr;
    for (auto* runtime : m_Runtimes) {
        runtime->frame->hide();
        runtime->frame->setParent(m_Parking);
    }
    if (oldRoot) {
        m_CanvasLayout->removeWidget(oldRoot);
        if (qobject_cast<QSplitter*>(oldRoot))
            delete oldRoot;
    }
    m_Root = buildNode(desired);
    m_CanvasLayout->addWidget(m_Root, 1);
    m_Root->show();
    updateChrome();
    for (const auto& id : WorkspaceState::leafIds(m_Draft["layout"].toObject()))
        m_Runtimes[id]->frame->show();
    m_Rebuilding = false;
}

void WorkspaceWindow::selectPane(const QString& id, bool fromRemote) {
    if (!m_Runtimes.contains(id))
        return;
    if (fromRemote && (m_Editing || !WorkspaceState::leafIds(m_Draft["layout"].toObject()).contains(id)))
        return;
    if (fromRemote) {
        readEditor();
        if (m_Selected == id) {
            if (!m_Pinned->isChecked() && !m_Editing && !m_Transitioning)
                setImmersive(true);
            updateRouting();
            return;
        }
    }
    if (m_Selected != id && QSettings().value("clipboardsync", true).toBool()) {
        auto* previous = m_Runtimes.value(m_Selected);
        if (previous && previous->socket && !previous->stopping) {
            setClipboardCopyPending(previous->id, true);
            send(previous, {{"command", "clipboardFlush"}});
        }
    }
    m_Selected = id;
    for (auto* r : m_Runtimes) {
        const bool selected = r->id == id;
        if (r->frame->property("selected").toBool() != selected) {
            r->frame->setProperty("selected", selected);
            r->frame->style()->unpolish(r->frame);
            r->frame->style()->polish(r->frame);
            r->frame->update();
            // The title's stylesheet depends on its ancestor's selected
            // property. Qt does not invalidate that descendant cache when
            // only the frame is repolished.
            r->title->style()->unpolish(r->title);
            r->title->style()->polish(r->title);
            r->title->update();
        }
    }
    if (fromRemote && !m_Pinned->isChecked() && !m_Editing && !m_Transitioning)
        setImmersive(true);
    refreshPaneLabels();
    refreshEditor();
    updateLayoutEditor();
    updateRouting();
}

void WorkspaceWindow::markDirty() {
    if (m_Updating)
        return;
    m_Apply->setEnabled(true);
    m_Apply->setText(m_Editing ? tr("저장하고 마침") : tr("저장 및 적용"));
    m_Status->setText(
        m_Editing ? tr("미리보기 중 · 저장 전까지 접속 대상은 바뀌지 않습니다. 취소하면 원래 배치로 돌아갑니다.")
                  : tr("변경 미리보기 · 배치는 연결 유지 / 전송 설정은 해당 화면만 재접속"));
    refreshPaneLabels();
}

bool WorkspaceWindow::writeState(const QJsonObject& state) {
    if (!m_UnreadableFile.isEmpty() && (m_FileName == m_UnreadableFile ||
                                        QFileInfo(m_FileName) == QFileInfo(m_UnreadableFile))) {
        showNotice(tr("읽지 못한 작업 공간은 덮어쓸 수 없습니다. 저장 위치 변경에서 새 파일을 선택해 주세요."));
        return false;
    }
    QDir().mkpath(QFileInfo(m_FileName).absolutePath());
    QSaveFile file(m_FileName);
    const auto data = QJsonDocument(state).toJson();
    if (!file.open(QIODevice::WriteOnly) || file.write(data) != data.size() || !file.commit()) {
        m_Status->setText(tr("저장 실패: %1").arg(file.errorString()));
        return false;
    }
    QSettings().setValue("workspace/file", m_FileName);
    m_AppliedFileName = m_FileName;
    return true;
}

bool WorkspaceWindow::loadState(const QString& fileName) {
    QFile file(fileName);
    if (!file.open(QIODevice::ReadOnly) || file.size() > 1024 * 1024)
        return false;
    const auto data = file.read(1024 * 1024 + 1);
    if (file.error() != QFileDevice::NoError || data.size() > 1024 * 1024 || !file.atEnd())
        return false;
    auto state = QJsonDocument::fromJson(data).object();
    if (!WorkspaceState::validate(state).isEmpty())
        return false;
    state["defaults"] = WorkspaceState::effective(m_Applied["defaults"].toObject(), state["defaults"].toObject());
    m_Applied = WorkspaceState::normalizePresets(state);
    return true;
}

bool WorkspaceWindow::apply() {
    readEditor();
    m_Draft["layout"] = snapshotLayout(m_Root);
    return commitState(m_Draft);
}

bool WorkspaceWindow::commitState(const QJsonObject& state, bool activate) {
    const auto candidate = WorkspaceState::normalizePresets(state);
    const auto error = WorkspaceState::validate(candidate);
    if (!error.isEmpty()) {
        showNotice(error);
        return false;
    }
    const auto visible = WorkspaceState::leafIds(candidate["layout"].toObject());
    QMap<QString, QJsonObject> configs;
    for (const auto& value : candidate["panes"].toArray()) {
        const auto pane = value.toObject();
        configs[pane["id"].toString()] = pane;
    }
    QSet<QString> targets;
    for (const auto& id : visible) {
        const auto host = configs[id]["host"].toString();
        const auto* runtime = m_Runtimes.value(id);
        if (host.isEmpty() || (!activate && (!runtime || !runtime->wanted) && !m_ConnectOnApply.contains(id)))
            continue;
        if (targets.contains(host)) {
            showNotice(tr("같은 호스트는 한 화면에서만 연결할 수 있습니다. 기존 연결을 유지했습니다."));
            return false;
        }
        targets.insert(host);
    }
    if (!writeState(candidate)) {
        showNotice(m_Status->text());
        return false;
    }
    const bool rebuild = candidate["layout"].toObject() != snapshotLayout(m_Root);
    m_Draft = m_Applied = candidate;
    for (auto* runtime : m_Runtimes)
        if (configs.contains(runtime->id)) runtime->previewOnly = false;
    // Offline waits from the previous preset must not reconnect after switching.
    if (activate)
        m_PendingConnections.clear();
    else {
        const auto pending = m_PendingConnections;
        for (const auto& id : pending)
            if (!configs.contains(id) || configs[id]["host"].toString().isEmpty())
                m_PendingConnections.remove(id);
    }
    int reconnected = 0;
    for (auto* runtime : m_Runtimes) {
        if (!candidate["autoReconnect"].toBool(true) && runtime->reconnect.pending()) {
            runtime->reconnect.cancel();
            runtime->wanted = false;
            m_PendingConnections.remove(runtime->id);
        }
        if (!runtime->wanted)
            continue;
        const auto pane = configs.value(runtime->id);
        const bool hidden = !visible.contains(runtime->id);
        const auto activeHost = QJsonDocument::fromJson(runtime->activeKey.toUtf8()).object()["host"].toString();
        if (pane.isEmpty() || (activate && hidden &&
                               (!candidate["presetKeepConnections"].toBool(true) || targets.contains(activeHost)))) {
            stopWorker(runtime, false);
            continue;
        }
        const auto key = WorkspaceState::connectionKey(pane, candidate["defaults"].toObject(),
                                                     candidate["connectionTimeoutSeconds"].toInt(3));
        if (runtime->activeKey != key) {
            stopWorker(runtime, !pane["host"].toString().isEmpty() && (!activate || !hidden));
            ++reconnected;
        }
    }
    if (rebuild)
        rebuildLayout();
    if (!visible.contains(m_Selected))
        m_Selected = visible.first();
    refreshEditor();
    setEditing(false);
    selectPane(m_Selected);
    updateShortcuts();
    m_Apply->setEnabled(false);
    m_Status->setText(reconnected ? tr("변경 사항을 적용했습니다. 설정이 바뀐 %1개 화면을 다시 연결합니다.").arg(reconnected)
                                : tr("변경 사항을 적용했습니다."));
    const auto requested = m_ConnectOnApply;
    m_ConnectOnApply.clear();
    for (const auto& id : requested)
        if (visible.contains(id) && !configs[id]["host"].toString().isEmpty())
            connectPane(id);
    if (activate)
        for (const auto& id : visible)
            if (!configs[id]["host"].toString().isEmpty())
                connectPane(id);
    updateUiState();
    traceWorkspaceState("commit");
    return true;
}

void WorkspaceWindow::showNotice(const QString& text) {
    m_Status->setText(text);
    if (!m_Toast) {
        m_Toast = new QLabel(this, Qt::Tool | Qt::FramelessWindowHint | Qt::WindowStaysOnTopHint |
                                       Qt::WindowDoesNotAcceptFocus | Qt::WindowTransparentForInput);
        m_Toast->setAttribute(Qt::WA_ShowWithoutActivating);
        m_Toast->setTextFormat(Qt::PlainText);
        m_Toast->setObjectName("workspaceToast");
        m_Toast->setWordWrap(true);
    }
    m_Toast->setText(text);
    m_Toast->setMaximumWidth(qMax(240, width() - 40));
    m_Toast->adjustSize();
    m_Toast->move(mapToGlobal(QPoint((width() - m_Toast->width()) / 2, 20)));
    m_Toast->show();
    // Reusing one timer prevents an earlier notification from hiding a newer one.
    auto* timer = m_Toast->findChild<QTimer*>();
    if (!timer) {
        timer = new QTimer(m_Toast);
        timer->setSingleShot(true);
        connect(timer, &QTimer::timeout, m_Toast, &QLabel::hide);
    }
    timer->start(2500);
}

void WorkspaceWindow::updateShortcuts() {
    m_MenuShortcut->setEnabled(false);
    m_Keyboard.bindings.clear();
    m_Keyboard.presets.clear();
    const auto hostKey = QKeySequence::fromString(m_Applied["hostKey"].toString("F12"), QKeySequence::PortableText);
#if QT_VERSION >= QT_VERSION_CHECK(6, 0, 0)
    m_Keyboard.hostKey = hostKey[0].key();
#else
    m_Keyboard.hostKey = hostKey[0];
#endif
    m_Keyboard.bindings["menu"] = m_Applied["menuShortcut"].toString();
    m_Keyboard.bindings["fullscreen"] = m_Applied["fullscreenShortcut"].toString("Ctrl+Alt+Shift+F");
    for (auto* shortcut : m_PresetShortcuts) {
        shortcut->setEnabled(false);
        shortcut->deleteLater();
    }
    m_PresetShortcuts.clear();
    QJsonArray bindings;
    for (const auto& value : m_Applied["presets"].toArray()) {
        const auto preset = value.toObject();
        const auto id = preset["id"].toString(), key = preset["shortcut"].toString();
        m_Keyboard.presets.append(id);
        if (!key.isEmpty()) m_Keyboard.bindings["preset:" + id] = key;
        bindings.append(QJsonObject{{"id", id}, {"shortcut", key}});
    }
    if (auto* previous = m_QuickPresets->menu())
        previous->deleteLater();
    auto* menu = new QMenu(m_QuickPresets);
    int presetNumber = 0;
    for (const auto& value : m_Applied["presets"].toArray()) {
        const auto preset = value.toObject();
        const auto id = preset["id"].toString();
        QString label = tr("%1 · %2 화면")
                            .arg(preset["name"].toString())
                            .arg(WorkspaceState::leafIds(preset["layout"].toObject()).size());
        if (++presetNumber <= 9)
            label += tr("  [%1 + %2]").arg(m_Applied["hostKey"].toString("F12")).arg(presetNumber);
        if (!preset["shortcut"].toString().isEmpty())
            label += "  (" + preset["shortcut"].toString() + ")";
        auto* action = menu->addAction(label);
        connect(action, &QAction::triggered, this, [this, id] { activatePreset(id); });
    }
    if (!menu->actions().isEmpty())
        menu->addSeparator();
    auto* manage = menu->addAction(tr("프리셋 저장 · 단축키 관리…"));
    connect(manage, &QAction::triggered, this, [this] {
        showPanel();
        m_Tabs->setCurrentIndex(2);
    });
    m_QuickPresets->setMenu(menu);
    for (auto* runtime : m_Runtimes)
        send(runtime, {{"command", "shortcuts"}, {"menu", m_Applied["menuShortcut"]}, {"presets", bindings},
                       {"hostKey", m_Applied["hostKey"].toString("F12")},
                       {"fullscreenShortcut", m_Applied["fullscreenShortcut"].toString("Ctrl+Alt+Shift+F")}});
}

void WorkspaceWindow::keyboardAction(const QString& action, bool fromWorker) {
    if (workspaceModalBlocksInput()) return;
    if (action == "menu" || action == "release") {
        showPanel();
        m_Panel->setFocus();
        if (action == "release") showNotice(tr("원격 키보드 제어를 해제했습니다. 화면을 다시 선택하면 복귀합니다."));
    } else if (action == "fullscreen") toggleFullscreen();
    else if (action.startsWith("preset:")) activatePreset(action.mid(7));
    else if (action == "hint") {
        QString hint = tr("%1 + M: 메뉴 · F: 전체화면 · P: 다음 키 원격 전달 · Esc: 제어 해제")
                           .arg(m_Applied["hostKey"].toString("F12"));
        int number = 0;
        for (const auto& value : m_Applied["presets"].toArray()) {
            if (++number > 9) break;
            hint += tr("\n%1: %2").arg(number).arg(value.toObject()["name"].toString());
        }
        showNotice(hint);
    } else if (action == "pass") {
        if (!fromWorker)
            if (auto* runtime = m_Runtimes.value(m_Selected)) send(runtime, {{"command", "pass"}});
        showNotice(tr("관리 키를 놓은 뒤 다음 키 조합을 원격으로 보냅니다."));
    }
}

bool WorkspaceWindow::followsMouse() const {
    return m_Immersive && isFullScreen() && !m_Editing && m_Applied["focusFollowsMouse"].toBool();
}

void WorkspaceWindow::requestInput(Runtime* runtime, const QJsonValue& request, bool yielded, bool hover) {
    // IPC continues to arrive inside a modal dialog's nested event loop. Do not
    // change selection and destroy the option control that owns that dialog.
    if (workspaceModalBlocksInput() || m_Transitioning || (hover && !followsMouse())) {
        send(runtime, {{"command", "activate"}, {"request", request}, {"enabled", false}});
        return;
    }
    const bool visible = WorkspaceState::leafIds(m_Draft["layout"].toObject()).contains(runtime->id);
    const bool pointerHere = runtime->frame->rect().contains(runtime->frame->mapFromGlobal(QCursor::pos()));
    const bool eligible = visible && (!hover || pointerHere);
    auto* owner = m_Runtimes.value(m_Selected);
    if (eligible && !m_Editing && !yielded && owner && owner != runtime && owner->socket &&
        owner->process->state() == QProcess::Running) {
        send(owner, {{"command", "handoff"}, {"target", runtime->id}, {"request", request}, {"hover", hover}});
        return;
    }
    if (eligible) {
        if (m_Editing) readEditor();
        selectPane(runtime->id, !m_Editing);
        if (qEnvironmentVariableIsSet("MOONLIGHT_WORKSPACE_TRACE"))
            qInfo() << "Workspace input target" << runtime->id << "editing" << m_Editing;
    } else updateRouting();
    send(runtime, {{"command", "activate"}, {"request", request}, {"enabled", eligible && !m_Editing}});
}

void WorkspaceWindow::activatePreset(const QString& id) {
    if (m_Closing || workspaceModalBlocksInput())
        return;
    if (m_Apply->isEnabled()) {
        showNotice(tr("미저장 변경이 있습니다. 저장 및 적용하거나 취소한 뒤 프리셋을 전환해 주세요."));
        return;
    }
    const auto candidate = WorkspaceState::presetState(m_Applied, id);
    if (candidate.isEmpty()) {
        showNotice(tr("프리셋을 찾을 수 없습니다."));
        return;
    }
    if (!commitState(candidate, true))
        return;
    for (const auto& value : m_Applied["presets"].toArray()) {
        const auto preset = value.toObject();
        if (preset["id"].toString() == id) {
            showNotice(tr("프리셋: %1 · %2분할")
                           .arg(preset["name"].toString())
                           .arg(WorkspaceState::leafIds(candidate["layout"].toObject()).size()));
            qInfo() << "Workspace preset activated" << id << "panes"
                    << WorkspaceState::leafIds(candidate["layout"].toObject()).size();
            break;
        }
    }
}

void WorkspaceWindow::setEditing(bool editing) {
    if (m_Editing != editing) {
        m_SelectedBoundary.clear();
        m_HoveredBoundary.clear();
    }
    if (m_PaneDrag)
        m_PaneDrag->clearHighlight();
    m_Editing = editing;
    m_Edit->setText(editing ? tr("저장하고 마침") : tr("화면 배치 편집"));
    m_LayoutPanel->setVisible(editing && !m_Immersive);
    if (editing) {
        const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
        if (!visible.contains(m_Selected)) {
            selectPane(visible.first());
        }
        setImmersive(false);
        m_Status->setText(tr("화면 제목을 끌어 위치 교환 · 빈 화면으로 이동 · 저장하고 마침 / 변경 취소"));
    }
    m_Apply->setText(editing ? tr("저장하고 마침") : tr("저장 및 적용"));
    updateChrome();
    refreshPaneLabels();
    updateLayoutEditor();
    updateRouting();
}

void WorkspaceWindow::showPanel() {
    m_InspectorVisible = true;
    setImmersive(false);
    m_Reveal->hide();
    m_Panel->setVisible(!m_Editing);
    if (!m_Editing)
        m_Panel->raise();
    activateWindow();
    m_KeyEdit->clearFocus();
    for (auto* runtime : m_Runtimes)
        send(runtime, {{"command", "input"}, {"enabled", false}});
}

void WorkspaceWindow::refreshPaneLabels() {
    const auto panes = m_Draft["panes"].toArray();
    for (int i = 0; i < panes.size(); ++i) {
        const auto p = panes[i].toObject();
        const auto id = p["id"].toString();
        if (!m_Runtimes.contains(id))
            continue;
        auto* r = m_Runtimes[id];
        r->title->setText(tr("화면 %1 · %2%3").arg(paneNumber(id)).arg(hostName(p["host"].toString()))
                             .arg(id == m_Selected ? tr(" · 선택됨") : QString()));
        const auto options = WorkspaceState::effective(m_Draft["defaults"].toObject(), p["overrides"].toObject());
        r->details->setText(tr("%1 · %2 FPS · %3 Mbps")
                                .arg(options["resolution"].toString(), options["fps"].toString(),
                                     QString::number(options["bitrate"].toString().toDouble() / 1000.0, 'g', 4)));
        if (m_Editing && r->process->state() != QProcess::NotRunning) {
            const auto activeHost = QJsonDocument::fromJson(r->activeKey.toUtf8()).object()["host"].toString();
            if (activeHost != p["host"].toString())
                r->details->setText(
                    tr("현재 영상: %1 → 저장 후: %2").arg(hostName(activeHost), hostName(p["host"].toString())));
        }
        if (r->connectionPoor)
            r->details->setText(r->details->text() + tr(" · 수신 손실 감지"));
    }
    const int number = paneNumber(m_Selected);
    const auto* rootSplit = qobject_cast<QSplitter*>(m_Root);
    const bool four = !WorkspaceState::independentFour(m_Draft["layout"].toObject(), true, m_Selected).isEmpty();
    const auto layoutName = rootSplit && rootSplit->property("workspaceGrid").toBool() ? tr("4분할 격자") :
        (four && rootSplit ? (rootSplit->orientation() == Qt::Vertical ? tr("자유 분할 · 행별 너비 조절") : tr("자유 분할 · 열별 높이 조절")) : tr("자유 분할"));
    m_SelectionLabel->setText(m_Editing ? tr("%3 · 선택: 화면 %1 · %2 — 화면은 클릭해 선택, 구분선은 따로 클릭해 크기 조정 · 원격 입력 일시 중지")
                                              .arg(number)
                                              .arg(hostName(selectedConfig()["host"].toString()))
                                              .arg(layoutName)
                                        : (m_Applied["focusFollowsMouse"].toBool()
                                               ? tr("클릭해 화면 선택 · 관리 메뉴를 숨긴 전체화면에서는 마우스로 자동 전환 · %1개 화면")
                                               : tr("화면을 클릭해 입력 대상을 선택하세요 · %1개 화면"))
                                              .arg(WorkspaceState::leafIds(m_Draft["layout"].toObject()).size()));
    updateLayoutEditor();
    updateUiState();
}

void WorkspaceWindow::cancelChanges() {
    m_ConnectOnApply.clear();
    m_FileName = m_AppliedFileName;
    const bool rebuild = m_Applied["layout"].toObject() != snapshotLayout(m_Root);
    m_Draft = m_Applied;
    if (rebuild)
        rebuildLayout();
    if (!WorkspaceState::leafIds(m_Draft["layout"].toObject()).contains(m_Selected))
        m_Selected = WorkspaceState::leafIds(m_Draft["layout"].toObject()).first();
    selectPane(m_Selected);
    setEditing(false);
    discardPreviewRuntimes();
    m_Apply->setEnabled(false);
    m_Status->setText(tr("적용하지 않은 변경을 취소했습니다."));
    updateUiState();
    traceWorkspaceState("cancel");
}

void WorkspaceWindow::updateChrome() {
    if (!m_Bar)
        return;
    m_Bar->setVisible(!m_Immersive);
    m_HostsPanel->setVisible(!m_Immersive);
    m_LayoutPanel->setVisible(!m_Immersive && m_Editing);
    m_Panel->setVisible(!m_Immersive && !m_Editing && m_InspectorVisible);
    m_LayoutTools->setVisible(!m_Immersive && m_Editing);
    m_HostTitle->setText(m_Editing ? tr("화면에 넣을 호스트") : tr("연결 대상"));
    m_HostHelp->setText(m_Editing ? tr("먼저 배치에서 화면을 클릭하세요.\n호스트를 두 번 클릭하면 그 화면에 "
                                       "지정됩니다. 저장 전에는 연결이 바뀌지 않습니다.")
                                  : tr("호스트를 선택해 연결하거나\n오른쪽 연결 대상을 바꾸세요."));
    for (auto* button : m_HostsPanel->findChildren<QPushButton*>())
        if (button->property("hideWhenEditing").toBool())
            button->setVisible(!m_Editing);

    m_HostAction->setToolTip(m_Editing ? tr("대상을 미리 지정합니다. 저장하고 마침을 눌러 연결하세요.")
                                       : tr("선택한 화면으로 연결합니다."));
    for (auto* action : m_Bar->actions()) {
        auto* widget = m_Bar->widgetForAction(action);
        if ((qobject_cast<QPushButton*>(widget) || qobject_cast<QToolButton*>(widget)) && widget != m_Edit)
            action->setVisible(!m_Editing);
    }
    if (auto* footer = findChild<QToolBar*>("workspaceFooter"))
        footer->setVisible(!m_Immersive);
    m_SelectionLabel->setVisible(!m_Immersive);
    const int margin = m_Immersive ? 0 : 14;
    m_CanvasLayout->setContentsMargins(margin, m_Immersive ? 0 : 12, margin, m_Immersive ? 0 : 12);
    m_CanvasLayout->setSpacing(m_Immersive ? 0 : 10);
    for (auto* r : m_Runtimes) {
        r->title->setVisible(!m_Immersive);
        r->title->setCursor(m_Editing ? Qt::OpenHandCursor : Qt::ArrowCursor);
        r->title->setToolTip(m_Editing ? tr("제목을 끌어 다른 화면에 놓으면 위치를 바꿉니다. Esc로 드래그를 취소합니다.") : QString());
        r->frame->setProperty("editing", m_Editing);
        r->details->setVisible(!m_Immersive);
        r->frame->setProperty("immersive", m_Immersive);
        // Clear the styled frame's cached content insets as well as its paint.
        // Otherwise its previous border can shrink the native video by a few
        // pixels even after switching to an edge-to-edge presentation.
        r->frame->setStyleSheet(m_Immersive ? "QFrame#pane { border:0; border-radius:0; background:black; }" : "");
        r->frame->style()->unpolish(r->frame);
        r->frame->style()->polish(r->frame);
        const int inset = m_Immersive ? 0 : 3;
        r->layout->setContentsMargins(inset, inset, inset, inset);
    }
    for (auto* split : m_Canvas->findChildren<QSplitter*>()) {
        WorkspaceSplitter::setEditorVisible(split, m_Editing && !m_Immersive);
    }
    updateUiState();
    if (m_Immersive && qEnvironmentVariableIsSet("MOONLIGHT_WORKSPACE_TRACE"))
        QTimer::singleShot(200, this, [this] {
            if (!m_Immersive)
                return;
            for (auto* runtime : m_Runtimes)
                if (runtime->video && runtime->frame->isVisible()) {
                    const auto* child = runtime->video->findChild<QWidget*>();
                    qInfo() << "Workspace presentation pixels" << runtime->id
                            << "pane" << runtime->frame->size() * runtime->frame->devicePixelRatioF()
                            << "frame inset" << runtime->frame->frameWidth()
                            << "video" << (child ? child->size() * child->devicePixelRatioF() : QSize());
                }
        });
}

void WorkspaceWindow::setImmersive(bool immersive) {
    if (m_Immersive == immersive)
        return;
    m_Immersive = immersive;
    updateChrome();
    if (!immersive)
        m_Reveal->hide();
    updateRouting();
    updateReveal();
}

void WorkspaceWindow::updateReveal() {
    if (!m_Immersive || !isVisible() || isMinimized()) {
        m_Reveal->hide();
        return;
    }
    if (auto* exit = m_Reveal->findChild<QPushButton*>("exitFullscreen"))
        exit->setVisible(isFullScreen());
    const auto bounds = QRect(mapToGlobal(QPoint(0, 0)), size());
    const auto cursor = QCursor::pos();
    // Windowed presentation always exposes a return path. Fullscreen keeps
    // the edge reveal so the remote display can occupy the entire monitor.
    if (!isFullScreen() || (bounds.contains(cursor) && cursor.y() <= bounds.top() + 5)) {
        m_Reveal->adjustSize();
        m_Reveal->move(bounds.center().x() - m_Reveal->width() / 2, bounds.top() + 2);
        if (!m_Reveal->isVisible()) {
            m_Reveal->show();
            m_Reveal->raise();
        }
    } else if (!m_Reveal->frameGeometry().adjusted(-10, -10, 10, 10).contains(cursor))
        m_Reveal->hide();
}

void WorkspaceWindow::toggleFullscreen() {
    if (m_Transitioning)
        return;
    m_Transitioning = true;
    for (auto* r : m_Runtimes)
        send(r, {{"command", "input"}, {"enabled", false}});
    const bool enter = !isFullScreen();
    if (enter)
        m_RestoreMaximized = isMaximized();
    setImmersive(enter);
    if (enter)
        showFullScreen();
    else if (m_RestoreMaximized)
        showMaximized();
    else
        showNormal();
    updateReveal();
    QTimer::singleShot(250, this, [this] {
        m_Transitioning = false;
        fitToScreen();
        updateRouting();
    });
}

void WorkspaceWindow::fitToScreen() {
    if (isFullScreen() || isMaximized())
        return;
    auto* display = windowHandle() ? windowHandle()->screen() : QGuiApplication::primaryScreen();
    if (!display)
        return;
    const auto area = display->availableGeometry();
    const auto frame = frameGeometry();
    const int borderW = qMax(0, frame.width() - width()), borderH = qMax(0, frame.height() - height());
    resize(qMin(width(), qMax(1, area.width() - borderW)), qMin(height(), qMax(1, area.height() - borderH)));
    const auto actual = frameGeometry();
    move(qBound(area.left(), actual.left(), qMax(area.left(), area.right() - actual.width() + 1)),
         qBound(area.top(), actual.top(), qMax(area.top(), area.bottom() - actual.height() + 1)));
}

bool WorkspaceWindow::eventFilter(QObject* object, QEvent* event) {
    if (m_Editing) {
        if (auto* handle = qobject_cast<QSplitterHandle*>(object)) {
            // The application-wide filter also sees splitters in dialogs.
            // They must never become layout targets or affect saved ratios.
            if (m_Rebuilding || m_Closing || !m_Canvas->isAncestorOf(handle) || workspaceModalBlocksInput())
                return false;
            if (event->type() == QEvent::Enter) {
                m_HoveredBoundary = handle->splitter();
                updateLayoutEditor();
            } else if (event->type() == QEvent::Leave) {
                if (m_HoveredBoundary == handle->splitter()) m_HoveredBoundary.clear();
                updateLayoutEditor();
            } else if ((event->type() == QEvent::MouseButtonPress || event->type() == QEvent::MouseButtonDblClick) &&
                       static_cast<QMouseEvent*>(event)->button() == Qt::LeftButton) {
                m_SelectedBoundary = handle->splitter();
                updateLayoutEditor();
            }
        }
    }
    if (object == this && event->type() == QEvent::WindowDeactivate) m_Keyboard.reset();
    auto* widget = qobject_cast<QWidget*>(object);
    const bool ownWidget = widget && (widget == this || isAncestorOf(widget));
    if (!m_ReplayingKey && ownWidget && !workspaceModalBlocksInput() &&
        !qobject_cast<QKeySequenceEdit*>(widget) &&
        !(widget->parentWidget() && qobject_cast<QKeySequenceEdit*>(widget->parentWidget())) &&
        (event->type() == QEvent::KeyPress || event->type() == QEvent::KeyRelease)) {
        auto* key = static_cast<QKeyEvent*>(event);
        const auto copy = QSharedPointer<QKeyEvent>::create(key->type(), key->key(), key->modifiers(),
                              key->nativeScanCode(), key->nativeVirtualKey(), key->nativeModifiers(),
                              key->text(), key->isAutoRepeat(), key->count());
        const auto result = m_Keyboard.process(key->key(), int(key->modifiers()),
                                                event->type() == QEvent::KeyPress, key->isAutoRepeat(), copy,
                                                int(key->nativeScanCode()));
        if (!result.action.isEmpty()) keyboardAction(result.action);
        m_ReplayingKey = true;
        for (const auto& replay : result.remote) QCoreApplication::sendEvent(object, replay.data());
        m_ReplayingKey = false;
        return true;
    }
    if ((!m_Immersive || m_Editing) && event->type() == QEvent::MouseButtonPress &&
        static_cast<QMouseEvent*>(event)->button() == Qt::LeftButton) {
        const auto id = object->property("workspacePane").toString();
        if (!id.isEmpty()) {
            // Let the title receive its press and acquire Qt's mouse grab.
            // This application-wide filter runs before the pane drag filter;
            // consuming the press here prevents drag tracking from starting.
            if (object->property("workspaceDragHandle").toBool())
                return false;
            readEditor();
            selectPane(id);
            return true;
        }
    }
    if (m_Editing && event->type() == QEvent::MouseButtonDblClick &&
        static_cast<QMouseEvent*>(event)->button() == Qt::LeftButton) {
        if (auto* handle = qobject_cast<QSplitterHandle*>(object)) {
            auto* split = handle->splitter();
            QList<int> sizes;
            for (int i = 0; i < split->count(); ++i)
                sizes << 1;
            WorkspaceSplitter::setProportions(split, sizes);
            m_Draft["layout"] = snapshotLayout(m_Root);
            updateLayoutEditor();
            markDirty();
            return true;
        }
    }
    if (object == m_Reveal && event->type() == QEvent::WindowDeactivate && !m_Immersive)
        m_Reveal->hide();
    return QMainWindow::eventFilter(object, event);
}

void WorkspaceWindow::updateRouting() {
    const auto policy = m_Draft["audioPolicy"].toString();
    const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
    for (auto* runtime : m_Runtimes) {
        const bool selected = runtime->id == m_Selected && visible.contains(runtime->id);
        send(runtime, {{"command", "input"}, {"enabled", selected && !m_Editing && !m_Transitioning},
                       {"followMouse", followsMouse()},
                       {"holdTarget", m_Applied["holdTargetWhileKeysDown"].toBool(true)},
                       {"systemKeys", m_Applied["systemKeys"].toString("remote") == "remote" ||
                                          (m_Applied["systemKeys"].toString() == "fullscreen" && isFullScreen())}});
        send(runtime,
             {{"command", "mute"},
              {"enabled", !visible.contains(runtime->id) || policy == "muted" || (policy != "all" && !selected)}});
    }
}

QSet<QString> WorkspaceWindow::activeHostIds() const {
    QSet<QString> ids;
    for(auto* runtime:m_Runtimes) if(runtime->process->state()!=QProcess::NotRunning && !runtime->stopping)
        ids.insert(QJsonDocument::fromJson(runtime->activeKey.toUtf8()).object()["host"].toString());
    return ids;
}

void WorkspaceWindow::disconnectHost(const QString& uuid) {
    for(auto* runtime:m_Runtimes) {
        for(const auto& value:m_Applied["panes"].toArray())
            if(value.toObject()["id"].toString()==runtime->id && value.toObject()["host"].toString()==uuid)
                m_PendingConnections.remove(runtime->id);
        if(QJsonDocument::fromJson(runtime->activeKey.toUtf8()).object()["host"].toString()==uuid)
            stopWorker(runtime,false);
    }
    refreshHosts();updateUiState();
}

void WorkspaceWindow::connectPane(const QString& id) {
    // Persist/apply is explicit: connecting does not consume an uncommitted target edit.
    const auto panes = m_Applied["panes"].toArray();
    QJsonObject pane;
    for (const auto& value : panes)
        if (value.toObject()["id"].toString() == id)
            pane = value.toObject();
    if (pane.isEmpty() || pane["host"].toString().isEmpty()) {
        m_PendingConnections.remove(id);
        m_Status->setText(tr("대상을 지정하고 저장 및 적용한 뒤 연결해 주세요."));
        return;
    }
    ensurePane(id);
    auto* runtime = m_Runtimes[id];
    if (runtime->process->state() != QProcess::NotRunning) {
        if (runtime->stopping) {
            runtime->wanted = true;
            runtime->restart = true;
        }
        return;
    }
    bool ready = false;
    bool online = false;
    bool registered = false;
    for (const auto& host : m_Manager->getComputers()) {
        QReadLocker lock(&host->lock);
        if (host->uuid == pane["host"].toString()) {
            registered=host->registered;
            online = host->state == NvComputer::CS_ONLINE;
            ready = host->state == NvComputer::CS_ONLINE && host->pairState == NvComputer::PS_PAIRED;
        }
    }
    if(!registered) {
        m_PendingConnections.remove(id);
        runtime->status->setText(tr("등록되지 않은 호스트입니다. 네트워크 발견 목록에서 선택해 등록해 주세요."));
        return;
    }
    if (!ready) {
        m_PendingConnections.insert(id);
        updateUiState();
        runtime->status->setText(online ? tr("PIN 인증 대기 · 왼쪽에서 호스트를 선택하고 인증하세요.")
                                       : tr("호스트 응답 대기 · 온라인이 되면 자동으로 연결합니다."));
        return;
    }
    m_PendingConnections.remove(id);
    runtime->wanted = true;
    startWorker(runtime);
}

void WorkspaceWindow::connectPending() {
    const auto pending = m_PendingConnections;
    for (const auto& id : pending)
        if (!m_Runtimes.contains(id) || !m_Runtimes[id]->reconnect.pending()) connectPane(id);
}

void WorkspaceWindow::recoverWhenReady(Runtime* runtime, quint64 retry) {
    if (m_Closing || !runtime->reconnect.current(retry) || !runtime->wanted ||
        !m_Applied["autoReconnect"].toBool(true) || runtime->process->state() != QProcess::NotRunning)
        return;
    auto again = [this, runtime, retry] {
        const int interval = qBound(1, m_Applied["reconnectDelaySeconds"].toInt(1), 60) * 1000;
        QTimer::singleShot(interval, this, [this, runtime, retry] { recoverWhenReady(runtime, retry); });
    };
    const auto hostId = QJsonDocument::fromJson(runtime->activeKey.toUtf8()).object()["host"].toString();
    RecoveryProbe* probe = nullptr;
    for (const auto& host : m_Manager->getComputers()) {
        QReadLocker lock(&host->lock);
        if (host->uuid == hostId) { probe = new RecoveryProbe(*host); break; }
    }
    if (!probe) { again(); return; }
    connect(probe, &QThread::finished, this, [this, runtime, retry, probe, again, hostId] {
        if (m_Closing || !runtime->reconnect.current(retry) || !runtime->wanted ||
            !m_Applied["autoReconnect"].toBool(true)) return;
        if (!probe->ready) { again(); return; }
        for (const auto& host : m_Manager->getComputers()) {
            if (host->uuid == hostId) {
                host->update(*probe->ready);
                if (runtime->reconnect.consume(retry)) {
                    m_PendingConnections.remove(runtime->id);
                    qInfo() << "Workspace host ready; reconnecting immediately" << runtime->id;
                    startWorker(runtime);
                    refreshHosts();
                }
                return;
            }
        }
        again();
    });
    connect(probe, &QThread::finished, probe, &QObject::deleteLater);
    probe->start();
}

void WorkspaceWindow::startWorker(Runtime* runtime) {
    if (m_Closing || !runtime->wanted || runtime->process->state() != QProcess::NotRunning)
        return;
    QJsonObject pane;
    for (const auto& value : m_Applied["panes"].toArray())
        if (value.toObject()["id"].toString() == runtime->id)
            pane = value.toObject();
    if (pane["host"].toString().isEmpty()) {
        runtime->wanted = false;
        return;
    }
    for (auto* other : m_Runtimes)
        if (other != runtime && other->process->state() != QProcess::NotRunning) {
            const auto active = QJsonDocument::fromJson(other->activeKey.toUtf8()).object();
            if (active["host"] == pane["host"]) {
                if (!WorkspaceState::leafIds(m_Applied["layout"].toObject()).contains(other->id) && !other->stopping)
                    stopWorker(other, false);
                if (other->stopping) {
                    QTimer::singleShot(100, this, [this, runtime] { startWorker(runtime); });
                    return;
                }
                runtime->status->setText(
                    tr("이 호스트는 다른 화면에서 연결 중입니다. 같은 연결의 중복 요청은 지원하지 않습니다."));
                runtime->wanted = false;
                return;
            }
        }
    bool paired = false;
    QSharedPointer<NvComputer> selectedHost;
    for (const auto& host : m_Manager->getComputers()) {
        QReadLocker lock(&host->lock);
        if (host->uuid == pane["host"].toString()) {
            selectedHost=host;
            paired = host->registered && host->pairState == NvComputer::PS_PAIRED && host->state == NvComputer::CS_ONLINE;
        }
    }
    if (!paired) {
        m_PendingConnections.insert(runtime->id);
        runtime->wanted = false;
        runtime->status->setText(tr("호스트 연결 준비 중 · 왼쪽 목록에서 상태를 확인하세요."));
        return;
    }
    runtime->stopping = false;
    ++runtime->generation;
    runtime->token = QUuid::createUuid().toString(QUuid::WithoutBraces);
    runtime->log.clear();
    runtime->connectionPoor = false;
    runtime->failure.clear();
    auto environment = QProcessEnvironment::systemEnvironment();
    // Pass the verified target directly; registration persistence is async and
    // a just-started worker must not read an older shared host list.
    runtime->hostSnapshot=std::make_unique<QTemporaryDir>();
    if(!runtime->hostSnapshot->isValid()) {
        runtime->wanted=false;runtime->status->setText(tr("연결 대상 정보를 준비하지 못했습니다."));return;
    }
    const auto hostSnapshotFile=runtime->hostSnapshot->filePath("host.ini");
    {
        QSettings snapshot(hostSnapshotFile,QSettings::IniFormat);
        snapshot.beginWriteArray("hosts",1);snapshot.setArrayIndex(0);
        selectedHost->serialize(snapshot,true);
        snapshot.endArray();snapshot.sync();
        if(snapshot.status()!=QSettings::NoError) {
            runtime->wanted=false;runtime->status->setText(tr("연결 대상 정보를 저장하지 못했습니다."));return;
        }
    }
    environment.insert("MOONLIGHT_WORKSPACE_HOST_FILE",hostSnapshotFile);
    environment.insert("MOONLIGHT_WORKSPACE_SERVER", m_Server->serverName());
    environment.insert("MOONLIGHT_WORKSPACE_TOKEN", runtime->token);
    environment.insert("MOONLIGHT_WORKSPACE_SHORTCUT", m_Applied["menuShortcut"].toString());
    environment.insert("MOONLIGHT_WORKSPACE_CONNECTION_TIMEOUT_MS",
                       QString::number(qBound(1, m_Applied["connectionTimeoutSeconds"].toInt(3), 60) * 1000));
    runtime->process->setProcessEnvironment(environment);
    runtime->process->setProgram(QCoreApplication::applicationFilePath());
    runtime->process->setArguments(WorkspaceState::arguments(pane, m_Applied["defaults"].toObject()));
    runtime->activeKey = WorkspaceState::connectionKey(pane, m_Applied["defaults"].toObject(),
                                                     m_Applied["connectionTimeoutSeconds"].toInt(3));
    runtime->status->setText(tr("%1 연결 중…").arg(hostName(pane["host"].toString())));
    qInfo()<<"Workspace connection target"<<runtime->id<<"server UUID"<<pane["host"].toString();
    runtime->process->start();
    refreshHosts();updateUiState();
}

void WorkspaceWindow::stopWorker(Runtime* runtime, bool restart) {
    runtime->reconnect.cancel();
    runtime->wanted = restart;
    runtime->restart = restart;
    if (runtime->process->state() == QProcess::NotRunning) {
        if (restart)
            startWorker(runtime);
        return;
    }
    if (runtime->stopping)
        return;
    runtime->stopping = true;
    const auto generation = runtime->generation;
    QTimer::singleShot(qBound(100,QSettings().value("workspace/processStopTimeoutMs",5000).toInt(),60000), runtime->process, [runtime, generation] {
        if (runtime->generation == generation && runtime->stopping && runtime->process->state() != QProcess::NotRunning)
            runtime->process->kill();
    });
    if (runtime->socket)
        send(runtime, {{"command", "stop"}});
    else
        runtime->process->terminate();
}

void WorkspaceWindow::acceptWorker() {
    while (auto* socket = m_Server->nextPendingConnection()) {
        socket->setProperty("buffer", QByteArray());
        connect(socket, &QLocalSocket::readyRead, this, [this, socket] {
            auto data = socket->property("buffer").toByteArray() + socket->readAll();
            const int maxMessage = int(ClipboardState::MaxTextBytes * 6 + 8192);
            int newline;
            while ((newline = data.indexOf('\n')) >= 0) {
                if (newline > maxMessage) { socket->abort(); return; }
                const auto message = QJsonDocument::fromJson(data.left(newline)).object();
                data.remove(0, newline + 1);
                Runtime* runtime = nullptr;
                for (auto* r : m_Runtimes) {
                    if (r->socket == socket ||
                        (message["token"].toString() == r->token && !r->token.isEmpty() &&
                         message["pid"].toString() == QString::number(r->process->processId()))) {
                        runtime = r;
                        break;
                    }
                }
                if (!runtime) {
                    socket->abort();
                    return;
                }
                runtime->socket = socket;
                handleMessage(runtime, message);
            }
            if (data.size() > maxMessage) { socket->abort(); return; }
            socket->setProperty("buffer", data);
        });
        connect(socket, &QLocalSocket::disconnected, this, [this, socket] {
            for (auto* runtime : m_Runtimes)
                if (runtime->socket == socket) setClipboardCopyPending(runtime->id, false);
        });
        connect(socket, &QLocalSocket::disconnected, socket, &QObject::deleteLater);
    }
}

void WorkspaceWindow::setClipboardCopyPending(const QString& id, bool pending) {
    if (pending) m_ClipboardCopies.insert(id);
    else {
        m_ClipboardCopies.remove(id);
        m_ClipboardCoordinator.cancel(id);
    }
    bool waiting = m_ClipboardCoordinator.pending();
    for (const auto& source : m_ClipboardCopies)
        if (!m_ClipboardCoordinator.contains(source)) waiting = true;
    for (auto* runtime : m_Runtimes)
        send(runtime, {{"command", "clipboardBarrier"}, {"pending", waiting},
                       {"success", m_ClipboardCoordinator.succeeded()}});
}

void WorkspaceWindow::handleMessage(Runtime* runtime, const QJsonObject& message) {
    const auto event = message["event"].toString();
    if (event == "hello") {
        send(runtime, {{"command", "clipboard"}, {"enabled", QSettings().value("clipboardsync", true).toBool()}});
        send(runtime, {{"command", "clipboardBarrier"}, {"pending", m_ClipboardCoordinator.pending() || !m_ClipboardCopies.isEmpty()},
                       {"success", m_ClipboardCoordinator.succeeded()}});
    } else if (event == "clipboardCopy") {
        if (!QSettings().value("clipboardsync", true).toBool()) {
            setClipboardCopyPending(runtime->id, false);
            return;
        }
        auto text = [](const QJsonValue& value) -> std::optional<std::string> {
            if (!value.isString()) return {};
            const auto bytes = value.toString().toUtf8();
            if (bytes.size() > int(ClipboardState::MaxTextBytes) || bytes.contains('\0')) return {};
            return std::string(bytes.constData(), size_t(bytes.size()));
        };
        ClipboardCopyUpdate update{message["operation"].toString().toULongLong(), message["order"].toString().toULongLong(),
            message["pending"].toBool(), message["success"].toBool(), text(message["text"]), text(message["baseline"]),
            message["explicitCopy"].toBool(true)};
        if (update.pending && update.operation && update.order) {
            m_ClipboardCoordinator.begin(runtime->id, update);
            setClipboardCopyPending(runtime->id, true);
        } else if (update.operation) {
            if (message["text"].isString() && !update.text) update.success = false;
            auto local = text(QGuiApplication::clipboard()->text());
            if (local && local->empty()) local.reset();
            const bool latest = m_ClipboardCoordinator.complete(runtime->id, update,
                local, [](const std::string& value) {
                    const auto str = QString::fromUtf8(value.data(), int(value.size()));
                    QGuiApplication::clipboard()->setText(str);
                    return QGuiApplication::clipboard()->text() == str;
                });
            // An older operation on this same pane may finish after a newer
            // one starts. Its completion must not clear the newer barrier.
            if (!m_ClipboardCoordinator.contains(runtime->id)) setClipboardCopyPending(runtime->id, false);
            if (latest && !m_ClipboardCoordinator.succeeded() && QSettings().value("clipboardsync", true).toBool())
                showNotice(tr("클립보드를 가져오지 못해 붙여넣기를 취소했습니다. 연결 상태를 확인하고 Ctrl+V로 다시 시도하세요."));
        } else setClipboardCopyPending(runtime->id, false);
    } else if (event == "clipboardError") {
        showNotice(tr("클립보드 전송에 실패해 붙여넣기를 취소했습니다. Ctrl+V로 다시 시도하세요."));
    } else if (event == "clipboardRetry") {
        auto* source = m_Runtimes.value(m_ClipboardCoordinator.source());
        if (QSettings().value("clipboardsync", true).toBool() && source && source->socket &&
            source->socket->state() == QLocalSocket::ConnectedState && !source->stopping) {
            setClipboardCopyPending(source->id, true);
            send(source, {{"command", "clipboardFlush"}});
        } else {
            send(runtime, {{"command", "clipboardBarrier"}, {"pending", false}, {"success", false}});
            showNotice(tr("복사 원본 화면에 다시 연결한 뒤 붙여넣기를 시도하세요."));
        }
    } else if (event == "window") {
        runtime->reconnect.connected();
        const auto id = message["nativeId"].toString().toULongLong();
        if (!id) {
            runtime->failure = tr("이 표시 환경은 통합 화면을 지원하지 않습니다. Windows 또는 X11에서 실행해 주세요.");
            runtime->status->setText(runtime->failure);
            stopWorker(runtime, false);
            return;
        }
        if (runtime->video) {
            delete runtime->video;
            runtime->video = nullptr;
        }
        runtime->video = new StreamSurface(static_cast<quintptr>(id),QSize(message["videoWidth"].toInt(),message["videoHeight"].toInt()), runtime->frame,
                                           [this, runtime](quintptr parent, const QSize& size) {
                                               send(runtime, {{"command", "embed"},
                                                              {"parentId", QString::number(parent)},
                                                              {"width", size.width()},
                                                              {"height", size.height()}});
                                           });
        runtime->video->setMinimumSize(80, 60);
        runtime->video->setFocusPolicy(Qt::StrongFocus);
        m_PaneDrag->attach(runtime->video, runtime->id, runtime->frame);
        for (auto* child : runtime->video->findChildren<QWidget*>())
            m_PaneDrag->attach(child, runtime->id, runtime->frame);
        runtime->layout->insertWidget(2, runtime->video, 1);
        runtime->status->hide();
        runtime->video->show();
        updateChrome();
#ifndef Q_OS_WIN32
        send(runtime, {{"command", "show"}});
#endif
        updateShortcuts();
        updateRouting();
        traceWorkspaceState("stream-ready");
        refreshHosts();
    } else if (event == "select") {
        requestInput(runtime, message["request"], false, message["hover"].toBool());
    } else if (event == "handoff") {
        auto* target = m_Runtimes.value(message["target"].toString());
        if (!target) { updateRouting(); return; }
        if (message["allowed"].toBool() && runtime->id == m_Selected)
            requestInput(target, message["request"], true, message["hover"].toBool());
        else {
            send(target, {{"command", "activate"}, {"request", message["request"]}, {"enabled", false}});
            updateRouting();
        }
    } else if (event == "released") {
        if (followsMouse()) {
            const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
            for (auto* candidate : m_Runtimes)
                if (visible.contains(candidate->id) && candidate->frame->rect().contains(
                        candidate->frame->mapFromGlobal(QCursor::pos())))
                    send(candidate, {{"command", "refocus"}});
        }
    } else if (event == "action") {
        keyboardAction(message["action"].toString(), true);
    } else if (event == "inputWarning") {
        showNotice(tr("시스템 키 캡처를 시작하지 못했습니다. Windows 키는 로컬에서 처리될 수 있습니다."));
    } else if (event == "menu") {
        if (workspaceModalBlocksInput()) return;
        selectPane(runtime->id);
        showPanel();
    } else if (event == "preset") {
        qInfo() << "Workspace preset shortcut from stream" << runtime->id;
        activatePreset(message["id"].toString());
    } else if (event == "fullscreen") {
        toggleFullscreen();
    }
}

void WorkspaceWindow::send(Runtime* runtime, const QJsonObject& message) {
    if (runtime->socket && runtime->socket->state() == QLocalSocket::ConnectedState) {
        runtime->socket->write(QJsonDocument(message).toJson(QJsonDocument::Compact) + '\n');
        runtime->socket->flush();
    }
}

void WorkspaceWindow::traceWorkspaceState(const QString& action) const {
    if (!qEnvironmentVariableIsSet("MOONLIGHT_WORKSPACE_TRACE"))
        return;
    QJsonObject panes;
    for (const auto& value : m_Draft["panes"].toArray())
        panes.insert(value.toObject()["id"].toString(), value);
    const auto settings = QJsonDocument(QJsonObject{{"defaults", m_Draft["defaults"]}, {"panes", panes}}).toJson(QJsonDocument::Compact);
    QJsonArray runtimes;
    for (auto* runtime : m_Runtimes) {
        auto* host = runtime->video ? runtime->video->findChild<QWidget*>() : nullptr;
        runtimes.append(QJsonObject{{"pane", runtime->id}, {"pid", QString::number(runtime->process->processId())},
            {"nativeHost", host ? QString::number(quintptr(host->effectiveWinId())) : QString()},
            {"connection", QString::fromLatin1(QCryptographicHash::hash(runtime->activeKey.toUtf8(), QCryptographicHash::Sha256).toHex())}});
    }
    qInfo().noquote() << "Workspace verification" << QJsonDocument(QJsonObject{
        {"action", action}, {"layout", m_Draft["layout"]},
        {"settings", QString::fromLatin1(QCryptographicHash::hash(settings, QCryptographicHash::Sha256).toHex())},
        {"runtimes", runtimes}}).toJson(QJsonDocument::Compact);
}

void WorkspaceWindow::swapPanePositions(const QString& source, const QString& target) {
    if (!m_Editing || m_Closing || m_Rebuilding || workspaceModalBlocksInput() || !m_Runtimes.contains(source) ||
        !m_Runtimes.contains(target))
        return;
    readEditor();
    m_Draft["layout"] = snapshotLayout(m_Root);
    const auto candidate = WorkspaceState::swapPanePositions(m_Draft, source, target);
    if (candidate == m_Draft)
        return;
    m_Rebuilding = true;
    const bool moved = WorkspaceSplitter::swapPaneWidgets(m_Runtimes[source]->frame, m_Runtimes[target]->frame);
    m_Rebuilding = false;
    if (!moved)
        return;
    // Pane IDs, runtime objects and connection keys are deliberately unchanged.
    // Only the leaf references move, so applying this edit cannot restart a stream.
    m_Draft = candidate;
    selectPane(source);
    markDirty();
    m_Status->setText(tr("위치를 바꿨습니다. 연결과 화면별 설정은 유지합니다. 저장하고 마침 / 변경 취소"));
    traceWorkspaceState("drag-swap");
}

void WorkspaceWindow::splitSelected(Qt::Orientation orientation) {
    if (!WorkspaceState::leafIds(m_Draft["layout"].toObject()).contains(m_Selected)) {
        showNotice(tr("배치에서 보이는 화면을 선택한 뒤 분할해 주세요."));
        return;
    }
    readEditor();
    auto panes = m_Draft["panes"].toArray();
    const auto added = WorkspaceState::pane();
    panes.append(added);
    m_Draft["panes"] = panes;
    const auto replacement =
        QJsonObject{{"direction", orientation == Qt::Horizontal ? "horizontal" : "vertical"},
                    {"children", QJsonArray{QJsonObject{{"pane", m_Selected}}, QJsonObject{{"pane", added["id"]}}}}};
    m_Draft["layout"] = WorkspaceState::replaceLeaf(snapshotLayout(m_Root), m_Selected, replacement);
    setEditing(true);
    rebuildLayout();
    selectPane(added["id"].toString());
    markDirty();
}

void WorkspaceWindow::independentFour(bool rows) {
    if (!m_Editing || m_Rebuilding || workspaceModalBlocksInput()) return;
    readEditor();
    const auto layout = WorkspaceState::independentFour(snapshotLayout(m_Root), rows, m_Selected);
    if (layout.isEmpty()) return;
    m_Draft["layout"] = layout;
    rebuildLayout();
    selectPane(m_Selected);
    m_SelectedBoundary = qobject_cast<QSplitter*>(m_Runtimes[m_Selected]->frame->parentWidget());
    updateLayoutEditor();
    markDirty();
    m_Status->setText(rows ? tr("이제 위·아래 행의 너비를 따로 조절할 수 있습니다. 각 행의 세로 구분선을 끌어보세요. 저장하고 마침 / 변경 취소") :
                            tr("이제 왼쪽·오른쪽 열의 높이를 따로 조절할 수 있습니다. 각 열의 가로 구분선을 끌어보세요. 저장하고 마침 / 변경 취소"));
    traceWorkspaceState("independent-four");
}

void WorkspaceWindow::chooseTemplate(const QString& kind) {
    readEditor();
    m_Draft["layout"] = snapshotLayout(m_Root);
    auto panes = WorkspaceState::panesInLayoutOrder(m_Draft);
    const int count = kind == "quad" ? 4 : kind == "main" ? 3 : kind == "two" ? 2 : 1;
    while (panes.size() < count)
        panes.append(WorkspaceState::pane());
    m_Draft["panes"] = panes;
    auto leaf = [&panes](int i) { return QJsonObject{{"pane", panes[i].toObject()["id"]}}; };
    QJsonObject layout = leaf(0);
    if (kind == "two")
        layout = {{"direction", "horizontal"}, {"children", QJsonArray{leaf(0), leaf(1)}}};
    if (kind == "main")
        layout = {{"direction", "horizontal"},
                  {"children", QJsonArray{leaf(0), QJsonObject{{"direction", "vertical"},
                                                               {"children", QJsonArray{leaf(1), leaf(2)}}}}}};
    if (kind == "quad")
        layout = {{"direction", "vertical"},
                  {"grid", true},
                  {"children",
                   QJsonArray{QJsonObject{{"direction", "horizontal"}, {"children", QJsonArray{leaf(0), leaf(1)}}},
                              QJsonObject{{"direction", "horizontal"}, {"children", QJsonArray{leaf(2), leaf(3)}}}}}};
    m_Draft["layout"] = layout;
    setEditing(true);
    rebuildLayout();
    selectPane(m_Selected);
    markDirty();
}

void WorkspaceWindow::savePreset() {
    readEditor();
    const auto name = QInputDialog::getText(this, tr("프리셋 저장"), tr("이름"));
    if (name.trimmed().isEmpty())
        return;
    auto presets = m_Draft["presets"].toArray();
    const auto id = QUuid::createUuid().toString(QUuid::WithoutBraces);
    presets.append(QJsonObject{{"id", id},
                               {"shortcut", ""},
                               {"name", name.trimmed()},
                               {"layout", snapshotLayout(m_Root)},
                               {"panes", m_Draft["panes"]},
                               {"defaults", m_Draft["defaults"]},
                               {"audioPolicy", m_Draft["audioPolicy"]}});
    m_Draft["presets"] = presets;
    refreshEditor();
    m_Presets->setCurrentIndex(m_Presets->findData(id));
    refreshPresetEditor();
    markDirty();
}

void WorkspaceWindow::deletePreset() {
    const auto id = m_Presets->currentData().toString();
    if (id.isEmpty()) {
        showNotice(tr("삭제할 프리셋을 선택해 주세요."));
        return;
    }
    if (QMessageBox::question(this, tr("프리셋 삭제"),
                              tr("‘%1’ 프리셋과 지정된 단축키를 삭제할까요?\n현재 화면 배치와 연결은 유지합니다.\n저장 및 적용하면 삭제가 확정됩니다.")
                                  .arg(m_Presets->currentText()),
                              QMessageBox::Yes | QMessageBox::No, QMessageBox::No) != QMessageBox::Yes)
        return;
    readEditor();
    m_Draft = WorkspaceState::withoutPreset(m_Draft, id);
    refreshEditor();
    markDirty();
    m_Status->setText(tr("프리셋 삭제를 준비했습니다. 저장 및 적용하면 확정되고, 변경 취소로 되돌릴 수 있습니다."));
}

void WorkspaceWindow::loadPreset() {
    const auto presets = m_Draft["presets"].toArray();
    const int index = m_Presets->currentIndex();
    if (index < 0 || index >= presets.size())
        return;
    readEditor();
    const auto candidate = WorkspaceState::presetState(m_Draft, presets[index].toObject()["id"].toString());
    if (!WorkspaceState::validate(candidate).isEmpty()) {
        m_Status->setText(tr("프리셋이 유효하지 않습니다."));
        return;
    }
    m_Draft = candidate;
    setEditing(true);
    rebuildLayout();
    selectPane(WorkspaceState::leafIds(m_Draft["layout"].toObject()).first());
    markDirty();
}

void WorkspaceWindow::closeEvent(QCloseEvent* event) {
    bool active = false;
    for (auto* runtime : m_Runtimes)
        active |= runtime->process->state() != QProcess::NotRunning;
    if (active && QMessageBox::question(this, tr("작업 공간 종료"), tr("이 작업 공간의 연결을 해제하고 닫을까요?")) !=
                      QMessageBox::Yes) {
        event->ignore();
        return;
    }
    m_Closing = true;
    QSettings().setValue("workspace/windowGeometry", saveGeometry());
    QTimer::singleShot(0, qApp, &QApplication::quit);
    event->accept();
}

QSplitter* WorkspaceWindow::selectedSplitter() const {
    return m_Editing && m_SelectedBoundary && m_Canvas->isAncestorOf(m_SelectedBoundary.data())
        ? m_SelectedBoundary.data() : nullptr;
}

void WorkspaceWindow::connectVisible() {
    if (m_Apply->isEnabled()) {
        showNotice(tr("변경한 설정을 저장 및 적용한 뒤 전체 연결해 주세요."));
        return;
    }
    const auto visible = WorkspaceState::leafIds(m_Applied["layout"].toObject());
    QSet<QString> hosts;
    for (const auto& value : m_Applied["panes"].toArray()) {
        const auto pane = value.toObject();
        const auto host = pane["host"].toString();
        if (!visible.contains(pane["id"].toString()) || host.isEmpty())
            continue;
        if (hosts.contains(host)) {
            showNotice(tr("같은 호스트를 여러 화면에 지정했습니다. 연결 대상을 수정해 주세요."));
            return;
        }
        hosts.insert(host);
    }
    for (const auto& value : m_Applied["panes"].toArray()) {
        const auto pane = value.toObject();
        if (visible.contains(pane["id"].toString()) && !pane["host"].toString().isEmpty())
            connectPane(pane["id"].toString());
    }
}

void WorkspaceWindow::hideSelected() {
    const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
    if (!visible.contains(m_Selected) || visible.size() <= 1)
        return;
    readEditor();
    m_Draft["layout"] = WorkspaceState::removeLeaf(snapshotLayout(m_Root), m_Selected);
    m_ConnectOnApply.remove(m_Selected);
    rebuildLayout();
    selectPane(WorkspaceState::leafIds(m_Draft["layout"].toObject()).first());
    updateRouting();
    markDirty();
}

void WorkspaceWindow::clearHiddenPanes() {
    readEditor();
    m_Draft["layout"] = snapshotLayout(m_Root);
    const auto candidate = WorkspaceState::withoutHiddenPanes(m_Draft);
    const int removed = m_Draft["panes"].toArray().size() - candidate["panes"].toArray().size();
    if (!removed) {
        showNotice(tr("정리할 숨긴 화면이 없습니다."));
        return;
    }
    if (QMessageBox::question(this, tr("숨긴 화면 정리"),
                              tr("숨긴 화면 %1개의 화면별 설정을 제거할까요?\n현재 보이는 화면, 프리셋, 호스트와 페어링은 유지합니다.\n저장하면 숨긴 화면의 연결도 해제됩니다.").arg(removed),
                              QMessageBox::Yes | QMessageBox::No, QMessageBox::No) != QMessageBox::Yes)
        return;
    m_Draft = candidate;
    const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
    m_ConnectOnApply.intersect(QSet<QString>(visible.begin(), visible.end()));
    if (!visible.contains(m_Selected))
        m_Selected = visible.first();
    selectPane(m_Selected);
    markDirty();
    m_Status->setText(tr("숨긴 화면 %1개를 정리했습니다. 저장하면 확정되고, 변경 취소로 되돌릴 수 있습니다.").arg(removed));
}

void WorkspaceWindow::restorePane(const QString& id) {
    if (paneIndex(id) < 0)
        return;
    const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
    if (visible.contains(id) || !visible.contains(m_Selected))
        return;
    readEditor();
    const QJsonObject replacement{
        {"direction", "horizontal"},
        {"children", QJsonArray{QJsonObject{{"pane", m_Selected}}, QJsonObject{{"pane", id}}}}};
    m_Draft["layout"] = WorkspaceState::replaceLeaf(snapshotLayout(m_Root), m_Selected, replacement);
    rebuildLayout();
    selectPane(id);
    updateRouting();
    markDirty();
}

void WorkspaceWindow::updateLayoutEditor() {
    if (!m_HiddenPanes)
        return;
    const bool four = !WorkspaceState::independentFour(m_Draft["layout"].toObject(), true, m_Selected).isEmpty();
    for (const auto* name : {"independentRows", "independentColumns"})
        if (auto* action = m_LayoutPanel->findChild<QPushButton*>(name)) action->setEnabled(four);
    auto* selected = selectedSplitter();
    const QSignalBlocker blocker(m_Ratio);
    m_Ratio->setEnabled(selected && selected->count() == 2);
    auto* equal = m_LayoutTools->findChild<QPushButton*>("balanceLayout");
    if (equal)
        equal->setEnabled(qobject_cast<QSplitter*>(m_Root) != nullptr);
    if (selected && selected->count() == 2) {
        const auto sizes = selected->sizes();
        const int total = sizes[0] + sizes[1];
        const int ratio = total > 0 ? qRound(sizes[0] * 100.0 / total) : 50;
        m_Ratio->setValue(qBound(m_Ratio->minimum(), ratio, m_Ratio->maximum()));
        m_RatioLabel->setText(tr("%1 : %2").arg(ratio).arg(100 - ratio));
        m_RatioLabel->setToolTip(selected->orientation() == Qt::Horizontal ? tr("왼쪽 : 오른쪽") : tr("위 : 아래"));
    } else
        m_RatioLabel->setText(tr("미선택"));
    if (m_BoundaryLabel) {
        auto* parent = selected ? qobject_cast<QSplitter*>(selected->parentWidget()) : nullptr;
        const bool linked = parent && parent->property("workspaceGrid").toBool();
        const bool whole = selected == m_Root;
        m_BoundaryLabel->setText(!selected ? tr("구분선을 선택하세요") :
            (selected->orientation() == Qt::Horizontal ? (linked ? tr("세로선 · 위아래 함께") :
                                                          (whole ? tr("세로선 · 전체 높이") : tr("세로 구분선"))) :
                                                        (linked ? tr("가로선 · 좌우 함께") :
                                                          (whole ? tr("가로선 · 전체 너비") : tr("가로 구분선")))));
    }
    for (auto* split : m_Canvas->findChildren<QSplitter*>()) {
        const bool scope = m_Editing && WorkspaceSplitter::sameBoundary(split, selected);
        if (split->property("layoutEditing").toBool() != m_Editing) {
            split->setProperty("layoutEditing", m_Editing);
            split->style()->unpolish(split);
            split->style()->polish(split);
        }
        if (split->property("editScope").toBool() != scope) {
            split->setProperty("editScope", scope);
            split->style()->unpolish(split);
            split->style()->polish(split);
        }
        const bool hovered = m_Editing && WorkspaceSplitter::sameBoundary(split, m_HoveredBoundary.data());
        if (split->property("boundaryHovered").toBool() != hovered) {
            split->setProperty("boundaryHovered", hovered);
            split->style()->unpolish(split);
            split->style()->polish(split);
        }
        for (int i = 1; i < split->count(); ++i) {
            auto* handle = split->handle(i);
            const bool active = scope;
            if (handle->property("editScope").toBool() != active) {
                handle->setProperty("editScope", active);
                handle->style()->unpolish(handle);
                handle->style()->polish(handle);
                handle->update();
            }
        }
    }
    const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
    if (auto* hide = m_LayoutTools->findChild<QPushButton*>("hideLayoutPane"))
        hide->setEnabled(visible.size() > 1 && visible.contains(m_Selected));
    QJsonArray hiddenEntries;
    int hidden = 0, panePosition = 0;
    for (const auto& value : m_Draft["panes"].toArray()) {
        ++panePosition;
        const auto pane = value.toObject();
        if (visible.contains(pane["id"].toString()))
            continue;
        ++hidden;
        // The cached menu also displays the model position and host name.
        // Preset/import reordering and host renaming must invalidate it too.
        hiddenEntries.append(QJsonObject{{"id", pane["id"]}, {"host", pane["host"]},
                                         {"position", panePosition},
                                         {"name", hostName(pane["host"].toString())}});
    }
    const auto signature = QJsonDocument(hiddenEntries).toJson(QJsonDocument::Compact);
    m_HiddenPanes->setText(hidden ? tr("숨긴 화면 %1개 ▾").arg(hidden) : tr("숨긴 화면 없음"));
    m_HiddenPanes->setEnabled(hidden > 0);
    if (m_HiddenPanes->property("signature").toByteArray() != signature || !m_HiddenPanes->menu()) {
        m_HiddenPanes->setProperty("signature", signature);
        if (auto* previous = m_HiddenPanes->menu())
            previous->deleteLater();
        auto* menu = new QMenu(m_HiddenPanes);
        int number = 0;
        for (const auto& value : m_Draft["panes"].toArray()) {
            ++number;
            const auto pane = value.toObject();
            const auto id = pane["id"].toString();
            if (visible.contains(id))
                continue;
            auto* action =
                menu->addAction(tr("화면 %1 · %2 다시 넣기").arg(number).arg(hostName(pane["host"].toString())));
            connect(action, &QAction::triggered, this, [this, id] { restorePane(id); });
        }
        if (hidden) {
            menu->addSeparator();
            auto* clear = menu->addAction(tr("숨긴 화면 모두 정리…"));
            connect(clear, &QAction::triggered, this, [this] { clearHiddenPanes(); });
        }
        m_HiddenPanes->setMenu(menu);
    }
}

void WorkspaceWindow::updateUiState() {
    if (m_Updating || !m_Apply || !m_Cancel)
        return;
    const bool dirty = m_Apply->isEnabled();
    m_Apply->setText(m_Editing                     ? tr("저장하고 마침")
                     : !m_ConnectOnApply.isEmpty() ? tr("저장하고 연결")
                                                   : tr("변경 사항 적용"));
    m_Apply->setVisible(dirty || m_Editing);
    m_Cancel->setVisible(dirty || m_Editing);
    m_Cancel->setEnabled(dirty || m_Editing);
    const auto visible = WorkspaceState::leafIds(m_Draft["layout"].toObject());
    int connected = 0, hidden = 0, waiting = 0, missing = 0, configured = 0, allActive = 0;
    for (auto* runtime : m_Runtimes) {
        const bool active = runtime->process->state() != QProcess::NotRunning;
        if (active)
            ++allActive;
        if (!visible.contains(runtime->id)) {
            if (active)
                ++hidden;
            continue;
        }
        if (runtime->video && !runtime->stopping)
            ++connected;
        else if (active || m_PendingConnections.contains(runtime->id))
            ++waiting;
    }
    for (const auto& value : m_Draft["panes"].toArray()) {
        const auto pane = value.toObject();
        const auto id = pane["id"].toString();
        if (!visible.contains(id) || pane["host"].toString().isEmpty())
            continue;
        ++configured;
        const auto* runtime = m_Runtimes.value(id);
        if ((!runtime || runtime->process->state() == QProcess::NotRunning) && !m_PendingConnections.contains(id))
            ++missing;
    }
    QString summary = tr("%1개 화면 · %2개 연결").arg(visible.size()).arg(connected);
    if (waiting)
        summary += tr(" · %1개 대기").arg(waiting);
    if (hidden)
        summary += tr(" · 숨김 %1개").arg(hidden);
    m_ConnectionSummary->setText(summary);
    m_AllConnect->setEnabled(configured > 0 || allActive > 0 || !m_PendingConnections.isEmpty());
    m_AllConnect->setText(missing     ? tr("모든 화면 연결")
                          : connected ? tr("%1개 연결됨").arg(connected)
                          : waiting   ? tr("연결 대기 중")
                                      : tr("모든 화면 연결"));
    m_AllConnect->setPopupMode(missing ? QToolButton::MenuButtonPopup : QToolButton::InstantPopup);
    if (auto* action = findChild<QAction*>("disconnectAll"))
        action->setEnabled(allActive > 0 || !m_PendingConnections.isEmpty());
    const auto* runtime = m_Runtimes.value(m_Selected);
    const auto pane = selectedConfig();
    const bool active = runtime && runtime->process->state() != QProcess::NotRunning;
    const bool pending = m_PendingConnections.contains(m_Selected);
    const bool hasTarget = !pane["host"].toString().isEmpty();
    QString phase = active                                   ? (runtime->stopping ? tr("연결 변경 중")
                                                                : runtime->video  ? tr("연결됨")
                                                                                  : tr("연결 중"))
                    : pending                                ? tr("호스트 응답 대기")
                    : runtime && !runtime->failure.isEmpty() ? tr("연결 실패")
                    : hasTarget                              ? tr("연결 안 됨")
                                                             : tr("호스트를 선택하세요");
    const int tab = m_Tabs->currentIndex();
    m_SelectedHeading->setText(tab == 0   ? tr("화면 %1").arg(paneNumber(m_Selected))
                               : tab == 1 ? tr("공통 설정")
                                          : tr("프리셋"));
    m_SelectedStatus->setText(tab == 0   ? tr("%1 · %2").arg(hostName(pane["host"].toString()), phase)
                              : tab == 1 ? tr("보기·소리와 화면별 기본값")
                                         : tr("저장한 배치와 대상을 한 번에 전환"));
    m_ConnectSelected->setText(active ? tr("연결 중") : dirty ? tr("저장하고 연결") : tr("이 화면 연결"));
    m_ConnectSelected->setEnabled(hasTarget && (!active || dirty));
    if (active && dirty)
        m_ConnectSelected->setText(tr("변경 적용 후 연결"));
    m_DisconnectSelected->setText(pending && !active ? tr("대기 취소") : tr("연결 해제"));
    m_DisconnectSelected->setEnabled(active || pending);
    auto* item = selectedHostItem();
    const QString destination = tr("화면 %1").arg(paneNumber(m_Selected));
    m_HostAction->setText(m_Editing || dirty ? tr("%1에 지정").arg(destination) : tr("%1에 연결").arg(destination));
    if(item && !item->data(Qt::UserRole+3).toBool() && !m_Editing && !dirty)
        m_HostAction->setText(tr("등록하고 %1에 연결").arg(destination));
    m_HostAction->setEnabled(item != nullptr);
    const bool needPair = item && item->data(Qt::UserRole + 1).toBool() && !item->data(Qt::UserRole + 2).toBool();
    m_PairAction->setVisible(!m_Editing && needPair);
    if (auto* manage = m_HostsPanel->findChild<QPushButton*>("manageHost"))
        manage->setEnabled(item != nullptr);
}
