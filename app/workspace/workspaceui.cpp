// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include "workspacewindow.h"
#include "settings/streamingpreferences.h"
#include "workspacestate.h"
#include "scrollsafecontrol.h"
#include "workspacesplitter.h"
#include "workspaceappearance.h"
#include "workspacecontrols.h"
#include <QTimer>
#include "backend/computermanager.h"

#include <QApplication>
#include <QActionGroup>
#include <QCheckBox>
#include <QComboBox>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDockWidget>
#include <QDoubleSpinBox>
#include <QFileDialog>
#include <QFormLayout>
#include <QGroupBox>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonDocument>
#include <QKeySequenceEdit>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMenu>
#include <QMessageBox>
#include <QPushButton>
#include <QSaveFile>
#include <QScreen>
#include <QSettings>
#include <QScrollArea>
#include <QScrollBar>
#include <QShortcut>
#include <QSignalBlocker>
#include <QSlider>
#include <QSpinBox>
#include <QSplitter>
#include <QTabWidget>
#include <QToolBar>
#include <QToolButton>
#include <QVBoxLayout>
#include <functional>
#include <cmath>

using namespace WorkspaceControls;

void WorkspaceWindow::applyAppearance() {
    const QSettings settings;
    const auto theme = settings.value("workspace/appearance/theme", "light").toString();
    const bool dark = WorkspaceAppearance::isDark(theme);
    const auto uiFont = WorkspaceAppearance::font(settings.value("workspace/appearance/font", "noto-sans-kr").toString(),
                                                 settings.value("workspace/appearance/fontSize", 14).toInt());
    setFont(uiFont);
    setPalette(WorkspaceAppearance::palette(dark));
    setStyleSheet(WorkspaceAppearance::styleSheet(dark, uiFont));
    if (m_Panel)
        QTimer::singleShot(0, this, &WorkspaceWindow::fitPanels);
    if (m_Toast) {
        const auto c = WorkspaceAppearance::colors(dark);
        m_Toast->setStyleSheet(QString("background:%1;color:%2;border:1px solid %3;padding:12px 20px;border-radius:8px;")
                                  .arg(c.surface, c.text, c.controlBorder));
    }
}

void WorkspaceWindow::fitPanels() {
    if (!m_Panel || !m_HostsPanel)
        return;
    const int glyph = fontMetrics().horizontalAdvance(QStringLiteral("가"));
    m_HostsPanel->setFixedWidth(qBound(160, glyph * 10 + 56, qMax(160, width() / 4)));
    const int maximum = qMax(240, width() / 2);
    m_Panel->setMaximumWidth(maximum);
    resizeDocks({m_Panel}, {qBound(240, glyph * 20 + 64, maximum)}, Qt::Horizontal);
}

void WorkspaceWindow::buildUi() {
    applyAppearance();
    const auto available = QGuiApplication::primaryScreen() ? QGuiApplication::primaryScreen()->availableGeometry()
                                                            : QRect(0, 0, 1440, 900);
    resize(qMin(1440, available.width()), qMin(900, qMax(1, available.height() - 32)));
    m_Bar = addToolBar(tr("작업 공간"));
    m_Bar->setMovable(false);
    m_Bar->setObjectName("workspaceToolbar");
    auto* brand = new QLabel("Selene");
    brand->setObjectName("brand");
    m_Bar->addWidget(brand);
    m_Bar->addWidget(note(tr("작업 공간")));
    auto add = [this](const QString& text, const std::function<void()>& action) {
        auto* b = new QPushButton(text);
        m_Bar->addWidget(b);
        connect(b, &QPushButton::clicked, this, action);
        return b;
    };
    m_Edit = add(tr("화면 배치 편집"), [this] {
        if (!m_Editing)
            setEditing(true);
        else if (m_Apply->isEnabled())
            apply();
        else
            setEditing(false);
    });
    m_Edit->setProperty("keepInEditor", true);
    m_QuickPresets = new QToolButton;
    m_QuickPresets->setText(tr("프리셋"));
    m_QuickPresets->setAccessibleName(tr("프리셋 바로 전환"));
    m_QuickPresets->setPopupMode(QToolButton::InstantPopup);
    m_Bar->addWidget(m_QuickPresets);
    auto* spacer = new QWidget;
    spacer->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
    m_Bar->addWidget(spacer);
    m_ConnectionSummary = new QLabel;
    m_ConnectionSummary->setObjectName("connectionSummary");
    m_Bar->addWidget(m_ConnectionSummary);
    m_AllConnect = new QToolButton;
    m_AllConnect->setText(tr("모든 화면 연결"));
    m_AllConnect->setObjectName("primary");
    m_AllConnect->setPopupMode(QToolButton::MenuButtonPopup);
    m_Bar->addWidget(m_AllConnect);
    connect(m_AllConnect, &QToolButton::clicked, this, [this] { connectVisible(); });
    auto* connectionMenu = new QMenu(m_AllConnect);
    auto* disconnectAll = connectionMenu->addAction(tr("연결된 화면 모두 해제"));
    disconnectAll->setObjectName("disconnectAll");
    connect(disconnectAll, &QAction::triggered, this, [this] {
        m_PendingConnections.clear();
        // Process ownership stays in the controller.
        for (const auto& id : m_Runtimes.keys())
            stopWorker(m_Runtimes.value(id), false);
        updateUiState();
    });
    m_AllConnect->setMenu(connectionMenu);
    m_ViewMenu = new QToolButton;
    m_ViewMenu->setText(tr("보기"));
    m_ViewMenu->setPopupMode(QToolButton::InstantPopup);
    m_Bar->addWidget(m_ViewMenu);
    auto* viewMenu = new QMenu(m_ViewMenu);
    auto* themes = viewMenu->addMenu(tr("테마"));
    auto* themeGroup = new QActionGroup(themes);
    for (const auto& theme : QStringList{"light", "dark", "system"}) {
        auto* action = themes->addAction(theme == "light" ? tr("화이트") : theme == "dark" ? tr("다크") : tr("시스템 설정 따르기"));
        action->setCheckable(true);
        action->setData(theme);
        themeGroup->addAction(action);
        connect(action, &QAction::triggered, this, [this, theme] {
            m_ThemeChoice->setCurrentIndex(m_ThemeChoice->findData(theme));
        });
    }
    connect(themes, &QMenu::aboutToShow, this, [this, themeGroup] {
        for (auto* action : themeGroup->actions())
            action->setChecked(action->data() == m_ThemeChoice->currentData());
    });
    viewMenu->addSeparator();
    auto* videoOnly = viewMenu->addAction(tr("화면만 보기"));
    connect(videoOnly, &QAction::triggered, this, [this] { setImmersive(true); });
    auto* full = viewMenu->addAction(tr("전체화면"));
    full->setCheckable(true);
    connect(full, &QAction::triggered, this, [this] { toggleFullscreen(); });
    auto* inspector = viewMenu->addAction(tr("오른쪽 설정 패널 표시"));
    inspector->setCheckable(true);
    connect(inspector, &QAction::triggered, this, [this](bool checked) {
        m_InspectorVisible = checked;
        QSettings().setValue("workspace/inspectorVisible", checked);
        updateChrome();
    });
    connect(viewMenu, &QMenu::aboutToShow, this, [this, full, inspector] {
        full->setChecked(isFullScreen());
        inspector->setChecked(m_InspectorVisible);
    });
    m_ViewMenu->setMenu(viewMenu);
    add(tr("설정"), [this] {
        showPanel();
        m_Tabs->setCurrentIndex(1);
    });

    auto* body = new QWidget;
    auto* bodyBox = new QHBoxLayout(body);
    bodyBox->setContentsMargins(0, 0, 0, 0);
    bodyBox->setSpacing(0);
    setCentralWidget(body);
    m_HostsPanel = new QWidget;
    m_HostsPanel->setObjectName("sidebar");
    m_HostsPanel->setFixedWidth(210);
    auto* hosts = new QVBoxLayout(m_HostsPanel);
    hosts->setContentsMargins(14, 18, 14, 14);
    hosts->setSpacing(8);
    m_HostTitle = new QLabel(tr("연결 대상"));
    m_HostTitle->setObjectName("section");
    hosts->addWidget(m_HostTitle);
    m_HostSearch=new QLineEdit;
    m_HostSearch->setObjectName("hostSearch");m_HostSearch->setPlaceholderText(tr("이름·별칭·IP 검색"));
    m_HostSearch->setClearButtonEnabled(true);hosts->addWidget(m_HostSearch);
    m_HostFilter=new WorkspaceComboBox;
    for(const auto& item:QList<QPair<QString,QString>>{{tr("전체"),"all"},{tr("즐겨찾기"),"favorites"},{tr("연결 가능"),"available"},{tr("연결 중"),"connected"},{tr("PIN 인증 필요"),"unpaired"},{tr("오프라인"),"offline"}})
        m_HostFilter->addItem(item.first,item.second);
    hosts->addWidget(m_HostFilter);
    hosts->addWidget(note(tr("등록된 호스트")));
    connect(m_HostSearch,&QLineEdit::textChanged,this,[this]{refreshHosts();});
    connect(m_HostFilter,QOverload<int>::of(&QComboBox::currentIndexChanged),this,[this]{refreshHosts();});
    m_HostList = new QListWidget;
    m_HostList->setAccessibleName(tr("등록된 Sunshine 호스트"));
    hosts->addWidget(m_HostList, 1);
    m_DiscoveryHeading=note(tr("네트워크에서 발견"));hosts->addWidget(m_DiscoveryHeading);
    m_DiscoveredHostList=new QListWidget;
    m_DiscoveredHostList->setObjectName("discoveredHosts");
    m_DiscoveredHostList->setAccessibleName(tr("네트워크에서 발견한 미등록 호스트"));
    m_DiscoveredHostList->setMaximumHeight(fontMetrics().height()*7);
    hosts->addWidget(m_DiscoveredHostList);
    // Keep cards within the sidebar on native styles too. Long hostnames and
    // IPv6 endpoints are elided; their full details remain in the tooltip.
    for (auto* list : {m_HostList, m_DiscoveredHostList}) {
        list->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
        list->setTextElideMode(Qt::ElideRight);
    }
    auto* discoveryActions=new QHBoxLayout;
    hosts->addLayout(discoveryActions);
    button(tr("지금 검색"),discoveryActions,[this]{m_Manager->refreshDiscovery();m_Status->setText(StreamingPreferences::get()->enableMdns ? tr("네트워크에서 호스트를 검색합니다. 응답한 호스트가 발견 목록에 표시됩니다.") : tr("자동 검색이 꺼져 있습니다. 호스트 관리에서 켜 주세요."));})->setObjectName("scanHosts");
    button(tr("관리"),discoveryActions,[this]{showHostManager();})->setObjectName("hostManager");
    connect(m_DiscoveredHostList,&QListWidget::itemDoubleClicked,this,[this]{connectSelectedHost();});
    connect(m_DiscoveredHostList,&QListWidget::currentItemChanged,this,[this](QListWidgetItem* item){if(item){QSignalBlocker block(m_HostList);m_HostList->setCurrentRow(-1);}updateUiState();});
    connect(m_HostList,&QListWidget::currentItemChanged,this,[this](QListWidgetItem* item){if(item){QSignalBlocker block(m_DiscoveredHostList);m_DiscoveredHostList->setCurrentRow(-1);}});
    m_DiscoveredHostList->setContextMenuPolicy(Qt::CustomContextMenu);
    connect(m_DiscoveredHostList,&QListWidget::customContextMenuRequested,this,[this](const QPoint& point){showHostMenu(point,m_DiscoveredHostList);});
    m_HostAction = button(tr("선택 화면에 연결"), hosts, [this] { connectSelectedHost(); });
    m_HostAction->setObjectName("primary");
    button(tr("＋ 호스트 추가"), hosts, [this] { addHost(); })->setProperty("hideWhenEditing", true);
    m_PairAction = button(tr("PIN으로 인증"), hosts, [this] { pairSelectedHost(); });
    m_PairAction->setProperty("hideWhenEditing", true);
    auto* manageHost = button(tr("호스트 관리 ▾"), hosts, [this] {
        if(auto* item=selectedHostItem()) {
            auto* list=item->listWidget();showHostMenu(list->visualItemRect(item).center(),list);
        }
    });
    manageHost->setObjectName("manageHost");
    manageHost->setProperty("hideWhenEditing", true);
    m_HostHelp = note(tr("호스트를 선택해 연결하거나\n오른쪽 연결 대상을 바꾸세요."));
    hosts->addWidget(m_HostHelp);
    bodyBox->addWidget(m_HostsPanel);
    m_Canvas = new QWidget;
    m_CanvasLayout = new QVBoxLayout(m_Canvas);
    m_CanvasLayout->setContentsMargins(14, 12, 14, 12);
    m_CanvasLayout->setSpacing(10);
    m_SelectionLabel = note(tr("연결 전 · 화면 배치를 준비하세요"));
    m_SelectionLabel->setSizePolicy(QSizePolicy::Preferred, QSizePolicy::Fixed);
    m_CanvasLayout->addWidget(m_SelectionLabel);
    bodyBox->addWidget(m_Canvas, 1);
    m_Parking = new QWidget(this);
    m_Parking->hide();
    m_Panel = new QDockWidget(this);
    m_Panel->setTitleBarWidget(new QWidget);
    m_Panel->setFeatures(QDockWidget::NoDockWidgetFeatures);
    m_Panel->setAllowedAreas(Qt::RightDockWidgetArea);
    m_Panel->setMinimumWidth(240);
    auto* panelRoot = new QWidget;
    panelRoot->setObjectName("inspector");
    auto* panelBox = new QVBoxLayout(panelRoot);
    panelBox->setContentsMargins(6, 4, 6, 4);
    m_Tabs = new QTabWidget;
    panelBox->addWidget(m_Tabs);
    auto page = [this](const QString& title) {
        auto* scroll = new QScrollArea;
        scroll->setWidgetResizable(true);
        scroll->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
        auto* c = new QWidget;
        auto* l = new QVBoxLayout(c);
        l->setContentsMargins(12, 12, 12, 12);
        l->setSpacing(8);
        scroll->setWidget(c);
        m_Tabs->addTab(scroll, title);
        return l;
    };
    m_SelectedHeading = new QLabel;
    m_SelectedHeading->setObjectName("section");
    panelBox->addWidget(m_SelectedHeading);
    m_SelectedStatus = note("");
    panelBox->addWidget(m_SelectedStatus);
    panelBox->removeWidget(m_Tabs);
    panelBox->addWidget(m_Tabs, 1);
    auto* pane = page(tr("화면 설정"));
    auto* global = page(tr("공통 설정"));
    auto* presets = page(tr("프리셋"));
    auto* paneActions = new QVBoxLayout;
    m_ConnectSelected = button(tr("이 화면 연결"), paneActions, [this] {
        if (apply())
            connectPane(m_Selected);
    });
    m_ConnectSelected->setObjectName("primary");
    m_DisconnectSelected = button(tr("연결 해제"), paneActions, [this] {
        m_PendingConnections.remove(m_Selected);
        m_ConnectOnApply.remove(m_Selected);
        if (m_Runtimes.contains(m_Selected))
            stopWorker(m_Runtimes[m_Selected], false);
        updateUiState();
    });
    pane->addLayout(paneActions);
    pane->addWidget(note(tr("화질을 바꾸고 적용하면 이 화면만 다시 연결합니다.")));
    auto* paneOptions = new QWidget;
    auto* paneOptionsBox = new QVBoxLayout(paneOptions);
    paneOptionsBox->setContentsMargins(0, 0, 0, 0);
    pane->addWidget(paneOptions);
    auto* targetBox = disclosure(tr("연결 대상 · 원격 앱 · 다른 화면 설정"), pane);
    auto* paneForm = new QFormLayout;
    paneForm->setRowWrapPolicy(QFormLayout::WrapAllRows);
    m_PaneSelector = new WorkspaceComboBox;
    paneForm->addRow(tr("설정할 화면"), m_PaneSelector);
    m_HostSelector = new WorkspaceComboBox;
    paneForm->addRow(tr("연결 대상"), m_HostSelector);
    m_AppName = new WorkspaceComboBox;
    paneForm->addRow(tr("원격 화면 / 앱"), m_AppName);
    targetBox->addLayout(paneForm);
    m_Scope = new WorkspaceComboBox(this);
    m_Scope->addItem("pane", "pane");
    m_Scope->addItem("global", "global");
    m_Scope->hide();
    m_Options = new QWidget;
    auto* options = new QVBoxLayout(m_Options);
    options->setContentsMargins(0, 0, 0, 0);
    options->setSpacing(0);
    paneOptionsBox->addWidget(m_Options);
    m_LayoutPanel = new QDockWidget(tr("화면 배치 편집"), this);
    m_LayoutPanel->setTitleBarWidget(new QWidget);
    m_LayoutPanel->setFeatures(QDockWidget::NoDockWidgetFeatures);
    m_LayoutPanel->setAllowedAreas(Qt::TopDockWidgetArea);
    auto* layoutGroup = new QWidget;
    layoutGroup->setObjectName("layoutTemplates");
    auto* layoutBox = new QHBoxLayout(layoutGroup);
    layoutBox->setContentsMargins(16, 8, 16, 8);
    layoutBox->setSpacing(6);
    layoutBox->addWidget(note(tr("전체 배치")));
    for (const auto& item : QList<QPair<QString, QString>>{{tr("한 화면"), "single"},
                                                           {tr("좌우 2분할"), "two"},
                                                           {tr("주 화면 + 보조"), "main"},
                                                           {tr("4분할 격자"), "quad"}}) {
        auto* choice = button(item.first, layoutBox, [this, kind = item.second] { chooseTemplate(kind); });
        choice->setToolTip(item.second == "quad" ? tr("가로·세로가 정렬된 균등 4분할입니다. 중앙 구분선은 각각 전체 너비·높이에 걸쳐 함께 움직입니다. 기존 연결과 화면별 설정은 유지합니다.") : tr("기존 연결을 유지하며 전체 배치를 바꿉니다."));
    }
    auto* independentRows = button(tr("행마다 너비 따로"), layoutBox, [this] { independentFour(true); });
    independentRows->setObjectName("independentRows");
    independentRows->setToolTip(tr("위쪽과 아래쪽의 세로 구분선을 따로 조절합니다. 기존 화면 위치·연결·설정은 유지합니다. 방향을 바꾸면 가로 경계는 선택 화면이 속한 열의 위치로 정렬합니다. 저장 전 취소할 수 있습니다."));
    auto* independentColumns = button(tr("열마다 높이 따로"), layoutBox, [this] { independentFour(false); });
    independentColumns->setObjectName("independentColumns");
    independentColumns->setToolTip(tr("왼쪽과 오른쪽의 가로 구분선을 따로 조절합니다. 기존 화면 위치·연결·설정은 유지합니다. 방향을 바꾸면 세로 경계는 선택 화면이 속한 행의 위치로 정렬합니다. 저장 전 취소할 수 있습니다."));
    layoutBox->addStretch();
    m_HiddenPanes = new QToolButton;
    m_HiddenPanes->setPopupMode(QToolButton::InstantPopup);
    m_HiddenPanes->setAccessibleName(tr("숨긴 화면 다시 배치"));
    layoutBox->addWidget(m_HiddenPanes);
    m_LayoutPanel->setWidget(layoutGroup);
    addDockWidget(Qt::TopDockWidgetArea, m_LayoutPanel);
    m_LayoutPanel->hide();

    // Keep the selected pane's tools directly above the canvas. Streaming
    // settings stay in their existing inspector and are hidden while arranging.
    m_LayoutTools = new QWidget(m_Canvas);
    m_LayoutTools->setObjectName("layoutTools");
    auto* tools = new QHBoxLayout(m_LayoutTools);
    tools->setContentsMargins(0, 0, 0, 0);
    tools->setSpacing(6);
    button(tr("좌우로 나누기"), tools, [this] { splitSelected(Qt::Horizontal); });
    button(tr("상하로 나누기"), tools, [this] { splitSelected(Qt::Vertical); });
    auto* hide = button(tr("화면 숨기기"), tools, [this] { hideSelected(); });
    hide->setObjectName("hideLayoutPane");
    hide->setToolTip(tr("연결은 유지합니다. ‘숨긴 화면’에서 다시 넣을 수 있습니다."));
    tools->addSpacing(12);
    m_BoundaryLabel = note(tr("구분선을 선택하세요"));
    m_BoundaryLabel->setObjectName("boundaryLabel");
    m_BoundaryLabel->setWordWrap(false);
    m_BoundaryLabel->setSizePolicy(QSizePolicy::Minimum, QSizePolicy::Fixed);
    tools->addWidget(m_BoundaryLabel);
    m_Ratio = new ScrollSafeControl<QSlider>(Qt::Horizontal);
    m_Ratio->setObjectName("boundaryRatio");
    m_Ratio->setRange(0, 100);
    m_Ratio->setTracking(false);
    m_Ratio->setValue(50);
    m_Ratio->setAccessibleName(tr("선택 구분선 분할 비율"));
    m_Ratio->setToolTip(tr("주황색으로 선택된 구분선의 비율을 조정합니다. 격자에서는 이어진 구분선이 함께 움직입니다."));
    tools->addWidget(m_Ratio, 1);
    m_RatioLabel = new QLabel("50 : 50");
    m_RatioLabel->setMinimumWidth(66);
    tools->addWidget(m_RatioLabel);
    auto* equal = button(tr("전체 배치 반반 맞춤"), tools, [this] {
        if (auto* split = qobject_cast<QSplitter*>(m_Root)) {
            WorkspaceSplitter::balanceLayout(split);
            m_Draft["layout"] = snapshotLayout(m_Root);
            updateLayoutEditor();
            markDirty();
        }
    });
    equal->setToolTip(tr("바깥쪽부터 모든 분할 경계의 비율을 같게 맞춥니다. 4분할은 네 칸이 같은 크기가 됩니다. 한 경계만 맞추려면 해당 경계를 두 번 클릭하세요."));
    equal->setObjectName("balanceLayout");
    connect(m_Ratio, &QSlider::valueChanged, this, [this](int ratio) {
        if (m_Updating)
            return;
        if (auto* split = selectedSplitter())
            if (split->count() == 2) {
                WorkspaceSplitter::setProportions(split, {qMax(1, ratio), qMax(1, 100 - ratio)});
                m_Draft["layout"] = snapshotLayout(m_Root);
                updateLayoutEditor();
                markDirty();
            }
    });
    m_CanvasLayout->insertWidget(1, m_LayoutTools);
    m_LayoutTools->hide();
    pane->addStretch();

    global->addWidget(note(tr("각 화면에서 바꾸지 않은 값은 공통 설정을 따릅니다.")));
    // The option editor moves between these pages without changing its model.
    auto* globalOptions = new QWidget;
    globalOptions->setObjectName("globalOptions");
    auto* go = new QVBoxLayout(globalOptions);
    go->setContentsMargins(0, 0, 0, 0);
    auto* appearanceGroup = new QGroupBox(tr("화면 스타일"));
    auto* appearance = new QVBoxLayout(appearanceGroup);
    appearance->setSpacing(9);
    appearance->addWidget(new QLabel(tr("색상 테마")));
    m_ThemeChoice = new WorkspaceComboBox;
    m_ThemeChoice->setAccessibleName(tr("색상 테마"));
    m_ThemeChoice->addItem(tr("화이트"), "light");
    m_ThemeChoice->addItem(tr("다크"), "dark");
    m_ThemeChoice->addItem(tr("시스템 설정 따르기"), "system");
    m_ThemeChoice->setCurrentIndex(qMax(0, m_ThemeChoice->findData(QSettings().value("workspace/appearance/theme", "light"))));
    appearance->addWidget(m_ThemeChoice);
    appearance->addWidget(new QLabel(tr("글꼴")));
    m_FontChoice = new WorkspaceComboBox;
    m_FontChoice->setAccessibleName(tr("UI 글꼴"));
    m_FontChoice->addItem(tr("Noto Sans KR · 한글 기본"), "noto-sans-kr");
    m_FontChoice->addItem(tr("Pretendard"), "pretendard");
    m_FontChoice->addItem(tr("시스템 기본 글꼴"), "system");
    m_FontChoice->setCurrentIndex(qMax(0, m_FontChoice->findData(QSettings().value("workspace/appearance/font", "noto-sans-kr"))));
    appearance->addWidget(m_FontChoice);
    appearance->addWidget(new QLabel(tr("글자 크기")));
    m_UiFontSize = new ScrollSafeControl<QSpinBox>;
    m_UiFontSize->setAccessibleName(tr("UI 글자 크기"));
    m_UiFontSize->setRange(12, 20);
    m_UiFontSize->setSuffix(tr(" px"));
    m_UiFontSize->setValue(QSettings().value("workspace/appearance/fontSize", 14).toInt());
    appearance->addWidget(m_UiFontSize);
    appearance->addWidget(note(tr("테마와 글꼴은 즉시 적용됩니다. 접속 중에도 바꿀 수 있습니다.")));
    global->addWidget(appearanceGroup);
    for (auto* combo : {m_ThemeChoice, m_FontChoice})
        connect(combo, QOverload<int>::of(&QComboBox::currentIndexChanged), this, [this, combo] {
            QSettings().setValue(combo == m_ThemeChoice ? "workspace/appearance/theme" : "workspace/appearance/font", combo->currentData());
            applyAppearance();
        });
    connect(m_UiFontSize, QOverload<int>::of(&QSpinBox::valueChanged), this, [this](int pixels) {
        QSettings().setValue("workspace/appearance/fontSize", pixels);
        applyAppearance();
    });
#if QT_VERSION >= QT_VERSION_CHECK(6, 5, 0)
    connect(QGuiApplication::styleHints(), &QStyleHints::colorSchemeChanged, this, [this] {
        if (m_ThemeChoice->currentData().toString() == "system")
            applyAppearance();
    });
#endif
    QTimer::singleShot(0, this, &WorkspaceWindow::fitPanels);
    auto* viewGroup = new QGroupBox(tr("보기 및 연결"));
    auto* viewBox = new QVBoxLayout(viewGroup);
    auto* clipboard = new WorkspaceCheckBox(tr("선택 화면과 텍스트 클립보드 공유"));
    clipboard->setObjectName("clipboardSharing");
    clipboard->setChecked(QSettings().value("clipboardsync", true).toBool());
    viewBox->addWidget(clipboard);
    auto* clipboardTiming = disclosure(tr("클립보드 전달 고급 설정"), viewBox);
    auto clipboardTime = [clipboardTiming](const QString& label, const QString& key, int fallback, int minimum, int maximum) {
        clipboardTiming->addWidget(new QLabel(label));
        auto* spin = new ScrollSafeControl<QSpinBox>;
        spin->setRange(minimum, maximum);
        spin->setSuffix(tr(" ms"));
        spin->setKeyboardTracking(false);
        spin->setValue(QSettings().value(key, fallback).toInt());
        spin->setObjectName(key);
        clipboardTiming->addWidget(spin);
        QObject::connect(spin, QOverload<int>::of(&QSpinBox::valueChanged), spin,
                         [key](int value) { QSettings().setValue(key, value); });
        return spin;
    };
    auto* clipboardPoll = clipboardTime(tr("변경 확인 간격"), "clipboard/pollIntervalMs", 300, 50, 5000);
    auto* clipboardNetwork = clipboardTime(tr("요청 제한 시간"), "clipboard/networkTimeoutMs", 2000, 500, 30000);
    auto* clipboardTransfer = clipboardTime(tr("복사·붙여넣기 전체 제한 시간"), "clipboard/transferTimeoutMs", 5000, 500, 60000);
    auto constrainClipboardTime = [clipboardPoll, clipboardNetwork, clipboardTransfer] {
        clipboardTransfer->setMinimum(clipboardPoll->value() + clipboardNetwork->value());
    };
    connect(clipboardPoll, QOverload<int>::of(&QSpinBox::valueChanged), this, constrainClipboardTime);
    connect(clipboardNetwork, QOverload<int>::of(&QSpinBox::valueChanged), this, constrainClipboardTime);
    constrainClipboardTime();
    clipboardTiming->addWidget(note(tr("시간 설정은 다음 연결부터 적용됩니다. 복사가 끝나면 제한 시간을 기다리지 않고 바로 전달합니다.")));
    viewBox->addWidget(note(tr("선택한 화면에만 적용하며, 접속 중에도 바로 변경됩니다.")));
    connect(clipboard, &QCheckBox::toggled, this, [this](bool enabled) {
        QSettings().setValue("clipboardsync", enabled);
        StreamingPreferences::get()->clipboardSync = enabled;
        if (!enabled) {
            const auto pending = m_ClipboardCopies;
            for (const auto& id : pending) setClipboardCopyPending(id, false);
            m_ClipboardCoordinator = WorkspaceClipboard{};
        }
        for (auto* runtime : m_Runtimes) send(runtime, {{"command", "clipboard"}, {"enabled", enabled}});
    });
    m_Pinned = new WorkspaceCheckBox(tr("관리 패널 고정"));
    m_Pinned->setChecked(m_Draft["panelPinned"].toBool());
    viewBox->addWidget(m_Pinned);
    viewBox->addWidget(note(tr("끄면 원격 화면 선택 시 관리 UI를 숨깁니다.")));
    m_AutoConnect = new WorkspaceCheckBox(tr("작업 공간을 열면 자동 연결"));
    m_AutoConnect->setChecked(m_Draft["connectOnOpen"].toBool());
    viewBox->addWidget(m_AutoConnect);
    m_AutoReconnect = new WorkspaceCheckBox(tr("연결이 끊어지면 자동으로 복구"));
    viewBox->addWidget(m_AutoReconnect);
    auto* reconnectOptions = disclosure(tr("연결 복구 시간"), viewBox);
    reconnectOptions->addWidget(new QLabel(tr("연결 끊김 감지 시간")));
    m_ConnectionTimeout = new ScrollSafeControl<QSpinBox>;
    m_ConnectionTimeout->setRange(1, 60);
    m_ConnectionTimeout->setSuffix(tr(" 초"));
    reconnectOptions->addWidget(m_ConnectionTimeout);
    reconnectOptions->addWidget(note(tr("호스트 응답이 이 시간 동안 없으면 복구를 시작합니다. 짧게 설정하면 일시적인 네트워크 중단에도 재연결할 수 있습니다. 적용하면 연결 중인 화면을 다시 연결합니다.")));
    reconnectOptions->addWidget(new QLabel(tr("호스트 응답 재확인 간격")));
    m_ReconnectDelay = new ScrollSafeControl<QSpinBox>;
    m_ReconnectDelay->setRange(1, 60);
    m_ReconnectDelay->setSuffix(tr(" 초"));
    reconnectOptions->addWidget(m_ReconnectDelay);
    reconnectOptions->addWidget(note(tr("끊김 감지 즉시 호스트를 확인하고, 준비된 응답이 오면 바로 연결합니다. 아직 응답하지 않을 때만 이 간격으로 다시 확인합니다. 직접 연결 해제하면 중지합니다.")));
    m_FocusFollowsMouse = new WorkspaceCheckBox(tr("전체화면에서 마우스가 있는 화면으로 키보드 자동 전환"));
    m_FocusFollowsMouse->setToolTip(tr("관리 메뉴가 보일 때는 클릭한 화면을 선택합니다. 관리 메뉴를 숨긴 전체화면에서만 자동 전환합니다."));
    m_FocusFollowsMouse->setChecked(m_Draft["focusFollowsMouse"].toBool());
    viewBox->addWidget(m_FocusFollowsMouse);
    viewBox->addWidget(note(tr("끄면 화면을 클릭할 때 전환합니다. 배치 편집 중에는 원격 입력을 보내지 않습니다.")));
    auto* keyboardBox = disclosure(tr("키보드 · 시스템 키"), viewBox);
    m_HoldTarget = new WorkspaceCheckBox(tr("키를 누르는 동안 입력 대상 유지"));
    keyboardBox->addWidget(m_HoldTarget);
    keyboardBox->addWidget(note(tr("키를 모두 놓으면 마우스가 있는 화면으로 전환합니다.")));
    keyboardBox->addWidget(new QLabel(tr("Windows 키 · Alt+Tab 전달")));
    m_SystemKeys = new WorkspaceComboBox;
    m_SystemKeys->addItem(tr("원격 화면 조작 중 전달"), "remote");
    m_SystemKeys->addItem(tr("전체화면에서만 전달"), "fullscreen");
    m_SystemKeys->addItem(tr("로컬 PC에서 처리"), "local");
    keyboardBox->addWidget(m_SystemKeys);
    keyboardBox->addWidget(new QLabel(tr("로컬 관리 전용 키")));
    m_HostKey = new WorkspaceComboBox;
    for (int i = 1; i <= 24; ++i) m_HostKey->addItem(QString("F%1").arg(i), QString("F%1").arg(i));
    keyboardBox->addWidget(m_HostKey);
    keyboardBox->addWidget(note(tr("관리 키를 누른 채 1~9: 프리셋 순서 · M: 메뉴 · F: 전체화면\n"
                                   "P: 다음 키 조합 원격 전달 · Esc: 제어 해제\n"
                                   "관리 키 자체는 원격으로 전달하지 않습니다.")));
    button(tr("다음 키 조합을 원격으로 보내기"), keyboardBox, [this] { keyboardAction("pass"); });
    m_KeepConnections = new WorkspaceCheckBox(tr("프리셋 전환 시 숨긴 화면의 연결 유지"));
    m_KeepConnections->setChecked(m_Draft["presetKeepConnections"].toBool(true));

    m_AudioPolicy = new WorkspaceComboBox;
    m_AudioPolicy->addItem(tr("선택 화면만 재생"), "selected");
    m_AudioPolicy->addItem(tr("전체 화면 소리 믹스"), "all");
    m_AudioPolicy->addItem(tr("전체 음소거"), "muted");
    viewBox->addWidget(new QLabel(tr("오디오")));
    viewBox->addWidget(m_AudioPolicy);
    auto* behavior = disclosure(tr("단축키 · 숨긴 연결 정책"), viewBox);
    behavior->addWidget(m_KeepConnections);
    behavior->addWidget(note(tr("숨긴 연결을 유지하면 복귀가 빠르고, 해제하면 자원을 절약합니다.")));
    behavior->addWidget(new QLabel(tr("관리 메뉴 단축키")));
    m_KeyEdit = new QKeySequenceEdit(QKeySequence(m_Draft["menuShortcut"].toString()));
    behavior->addWidget(m_KeyEdit);
    behavior->addWidget(new QLabel(tr("전체화면 단축키")));
    m_FullscreenKey = new QKeySequenceEdit;
    behavior->addWidget(m_FullscreenKey);
    behavior->addWidget(note(tr("화면만 보기에서도 이 키 또는 화면 위쪽 가장자리로 메뉴를 엽니다.")));
    global->addWidget(viewGroup);
    auto* defaultsBox = disclosure(tr("공통 화질 기본값"), global);
    defaultsBox->addWidget(note(tr("‘공통값 사용’이 켜진 화면에 적용합니다. 개별 설정은 유지합니다.")));
    defaultsBox->addWidget(globalOptions);
    m_MenuShortcut = new QShortcut(m_KeyEdit->keySequence(), this);
    m_MenuShortcut->setContext(Qt::ApplicationShortcut);
    connect(m_MenuShortcut, &QShortcut::activated, this, &WorkspaceWindow::showPanel);

    auto* presetHeading = new QLabel(tr("저장한 작업 공간"));
    presetHeading->setObjectName("section");
    presets->addWidget(presetHeading);
    presets->addWidget(note(tr("화면 배치·연결 대상·전역 및 화면별 설정을 함께 저장합니다.")));
    m_Presets = new WorkspaceComboBox;
    presets->addWidget(m_Presets);
    button(tr("선택 프리셋으로 전환"), presets, [this] { activatePreset(m_Presets->currentData().toString()); });
    auto* presetEdit = disclosure(tr("단축키 · 프리셋 편집"), presets);
    button(tr("배치를 불러와 편집"), presetEdit, [this] { loadPreset(); });
    presetEdit->addWidget(new QLabel(tr("선택 프리셋 단축키")));
    m_PresetKey = new QKeySequenceEdit;
    m_PresetKey->setAccessibleName(tr("선택 프리셋 단축키"));
    presetEdit->addWidget(m_PresetKey);
    button(tr("단축키 해제"), presetEdit, [this] { m_PresetKey->clear(); });
    presetEdit->addWidget(note(tr("기본: 관리 키 + 프리셋 순서(1~9). 아래 직접 단축키는 선택 사항입니다.\n"
                                  "예: Ctrl+Alt+1 · 변경 후 저장 및 적용\n"
                                  "전체화면에서도 배치와 연결 대상을 즉시 전환합니다.\n"
                                  "연결·전송값이 같은 화면은 재접속하지 않습니다.")));
    connect(m_Presets, QOverload<int>::of(&QComboBox::activated), this, [this] { refreshPresetEditor(); });
    connect(m_PresetKey, &QKeySequenceEdit::keySequenceChanged, this, [this](const QKeySequence& sequence) {
        if (m_Updating)
            return;
        auto items = m_Draft["presets"].toArray();
        const int index = m_Presets->currentIndex();
        if (index < 0 || index >= items.size())
            return;
        auto preset = items[index].toObject();
        preset["shortcut"] = sequence.toString(QKeySequence::PortableText);
        items[index] = preset;
        m_Draft["presets"] = items;
        markDirty();
    });
    button(tr("현재 구성을 프리셋으로 저장"), presets, [this] { savePreset(); });
    button(tr("선택 프리셋 삭제…"), presetEdit, [this] { deletePreset(); });
    auto* files = disclosure(tr("설정 파일 관리"), global);
    button(tr("내보내기…"), files, [this] {
        const auto file = QFileDialog::getSaveFileName(this, tr("작업 공간 내보내기"), {}, tr("JSON (*.json)"));
        if (file.isEmpty())
            return;
        readEditor();
        m_Draft["layout"] = snapshotLayout(m_Root);
        const auto error = WorkspaceState::validate(m_Draft);
        if (!error.isEmpty()) {
            m_Status->setText(error);
            return;
        }
        QSaveFile output(file);
        const auto data = QJsonDocument(m_Draft).toJson();
        if (!output.open(QIODevice::WriteOnly) || output.write(data) != data.size() || !output.commit())
            showNotice(tr("내보내기 실패: %1").arg(output.errorString()));
        else
            showNotice(tr("작업 공간을 내보냈습니다."));
    });
    button(tr("가져오기…"), files, [this] {
        const auto file = QFileDialog::getOpenFileName(this, tr("작업 공간 가져오기"), {}, tr("JSON (*.json)"));
        if (file.isEmpty())
            return;
        const auto previous = m_Applied;
        if (loadState(file)) {
            m_Draft = m_Applied;
            m_Applied = previous;
            rebuildLayout();
            m_Selected = WorkspaceState::leafIds(m_Draft["layout"].toObject()).first();
            refreshEditor();
            markDirty();
        } else
            m_Status->setText(tr("올바른 작업 공간 파일을 선택해 주세요."));
    });
    button(tr("저장 위치 변경…"), files, [this] {
        const auto file = QFileDialog::getSaveFileName(this, tr("저장 위치"), m_FileName, tr("JSON (*.json)"));
        if (!file.isEmpty()) {
            m_FileName = file;
            markDirty();
        }
    });
    global->addStretch();
    presets->addStretch();
    m_Panel->setWidget(panelRoot);
    addDockWidget(Qt::RightDockWidgetArea, m_Panel);
    const auto footer = WorkspaceControls::footer(tr("배치 편집에서 화면 구성을 바꿀 수 있습니다."),
                                                   tr("변경 취소"), tr("저장 및 적용"),
                                                   [this] { cancelChanges(); }, [this] { apply(); });
    m_Footer = footer.widget;
    m_Status = footer.status;
    m_Cancel = footer.cancel;
    m_Apply = footer.apply;
    m_Apply->setEnabled(false);
    // Bottom toolbar spans the whole workspace, like the approved design.
    auto* bottom = new QToolBar;
    bottom->setMovable(false);
    bottom->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    bottom->addWidget(m_Footer);
    addToolBar(Qt::BottomToolBarArea, bottom);
    bottom->setObjectName("workspaceFooter");
    // An owned tool stays above Moonlight without becoming globally topmost
    // over unrelated applications when windowed presentation is in the back.
    m_Reveal = new QWidget(this, Qt::Tool | Qt::FramelessWindowHint | Qt::WindowDoesNotAcceptFocus);
    m_Reveal->setAttribute(Qt::WA_ShowWithoutActivating);
    m_Reveal->setObjectName("revealHandle");
    auto* revealBox = new QHBoxLayout(m_Reveal);
    revealBox->setContentsMargins(4, 4, 4, 4);
    auto* manage = button(tr("관리 메뉴"), revealBox, [this] { showPanel(); });
    manage->setObjectName("returnToManagement");
    manage->setToolTip(tr("연결을 유지하며 호스트·화면 배치·설정 화면으로 돌아갑니다."));
    auto* exitFullscreen = button(tr("전체화면 해제"), revealBox, [this] {
        if (isFullScreen())
            toggleFullscreen();
        else
            showPanel();
    });
    exitFullscreen->setObjectName("exitFullscreen");
    m_Reveal->hide();
    m_Reveal->installEventFilter(this);

    connect(m_Tabs, &QTabWidget::currentChanged, this, [this, globalOptions, paneOptions](int index) {
        readEditor();
        m_Updating = true;
        m_Scope->setCurrentIndex(index == 1 ? 1 : 0);
        // Keep one set of controls, with one explicit settings scope.
        if (index == 1)
            globalOptions->layout()->addWidget(m_Options);
        else if (index == 0)
            paneOptions->layout()->addWidget(m_Options);
        m_Updating = false;
        refreshEditor();
    });
    connect(m_PaneSelector, QOverload<int>::of(&QComboBox::activated), this, [this](int index) {
        const auto id = m_PaneSelector->itemData(index).toString();
        readEditor();
        selectPane(id);
    });
    connect(m_HostSelector, QOverload<int>::of(&QComboBox::activated), this, [this] {
        readEditor();
        refreshApps();
        markDirty();
    });
    connect(m_AppName, QOverload<int>::of(&QComboBox::activated), this, [this] {
        readEditor();
        markDirty();
    });
    connect(m_Pinned, &QCheckBox::toggled, this, [this] {
        if (!m_Updating) {
            readEditor();
            markDirty();
        }
    });
    connect(m_FocusFollowsMouse, &QCheckBox::toggled, this, [this] {
        if (!m_Updating) {
            readEditor();
            markDirty();
        }
    });
    connect(m_HoldTarget, &QCheckBox::toggled, this, [this] {
        if (!m_Updating) { readEditor(); markDirty(); }
    });
    for (auto* combo : {m_SystemKeys, m_HostKey})
        connect(combo, QOverload<int>::of(&QComboBox::activated), this, [this] {
            if (!m_Updating) { readEditor(); markDirty(); }
        });
    connect(m_FullscreenKey, &QKeySequenceEdit::keySequenceChanged, this, [this] {
        if (!m_Updating) { readEditor(); markDirty(); }
    });
    connect(m_KeepConnections, &QCheckBox::toggled, this, [this] {
        if (!m_Updating) {
            readEditor();
            markDirty();
        }
    });
    connect(m_AutoConnect, &QCheckBox::toggled, this, [this] {
        if (!m_Updating) {
            readEditor();
            markDirty();
        }
    });
    connect(m_AutoReconnect, &QCheckBox::toggled, this, [this] {
        if (!m_Updating) { readEditor(); markDirty(); }
    });
    connect(m_ReconnectDelay, QOverload<int>::of(&QSpinBox::valueChanged), this, [this] {
        if (!m_Updating) { readEditor(); markDirty(); }
    });
    connect(m_ConnectionTimeout, QOverload<int>::of(&QSpinBox::valueChanged), this, [this] {
        if (!m_Updating) { readEditor(); markDirty(); }
    });
    connect(m_AudioPolicy, QOverload<int>::of(&QComboBox::activated), this, [this] {
        readEditor();
        markDirty();
        updateRouting();
    });
    connect(m_KeyEdit, &QKeySequenceEdit::keySequenceChanged, this, [this] {
        if (!m_Updating) {
            readEditor();
            markDirty();
        }
    });
    connect(m_HostList, &QListWidget::itemDoubleClicked, this, [this] { connectSelectedHost(); });
    m_HostList->setContextMenuPolicy(Qt::CustomContextMenu);
    connect(m_HostList, &QListWidget::customContextMenuRequested, this, [this](const QPoint& point){showHostMenu(point);});
    connect(m_HostList, &QListWidget::currentItemChanged, this, [this] { updateUiState(); });
    connect(m_Manager, &ComputerManager::computerAddCompleted, this, [this](QVariant success, QVariant) {
        m_Status->setText(success.toBool() ? tr("호스트를 추가했습니다. 목록에서 선택해 페어링하세요.")
                                           : tr("호스트를 찾지 못했습니다. 주소와 Sunshine 실행 상태를 확인하세요."));
        refreshHosts();
    });
    connect(m_Manager, &ComputerManager::pairingCompleted, this, [this](QSharedPointer<NvComputer> host, const QString& error) {
        if (host->uuid != m_PairHost)
            return;
        if (m_PairDialog)
            m_PairDialog->close();
        m_PairHost.clear();
        m_Status->setText(error.isEmpty() ? tr("페어링 완료 · 이 작업 공간에서 바로 연결할 수 있습니다.") : error);
        refreshHosts();
        connectPending();
    });
}

void WorkspaceWindow::refreshApps() {
    const bool updating = m_Updating;
    m_Updating = true;
    const auto selected = selectedConfig()["app"].toString("Desktop");
    m_AppName->clear();
    for (const auto& host : m_Manager->getComputers())
        if (host->uuid == m_HostSelector->currentData().toString()) {
            QReadLocker lock(&host->lock);
            for (const auto& app : host->appList)
                if (!app.hidden)
                    m_AppName->addItem(app.name == "Desktop" ? tr("데스크톱") : app.name, app.name);
            break;
        }
    if (m_AppName->findData(selected) < 0)
        m_AppName->addItem(selected == "Desktop" ? tr("데스크톱") : selected, selected);
    m_AppName->setCurrentIndex(m_AppName->findData(selected));
    m_Updating = updating;
}

void WorkspaceWindow::refreshEditor() {
    refreshHosts();
    m_Updating = true;
    m_PaneSelector->clear();
    const auto panes = WorkspaceState::panesInLayoutOrder(m_Draft);
    const auto visibleIds = WorkspaceState::leafIds(m_Draft["layout"].toObject());
    for (const auto& value : panes) {
        const auto p = value.toObject();
        const auto id = p["id"].toString();
        const bool visible = visibleIds.contains(id);
        m_PaneSelector->addItem(tr("화면 %1 · %2").arg(paneNumber(id)).arg(hostName(p["host"].toString())) +
                                    (visible ? QString() : tr(" (숨김)")),
                                p["id"].toString());
    }
    m_PaneSelector->setCurrentIndex(m_PaneSelector->findData(m_Selected));
    const auto p = selectedConfig();
    const auto host = p["host"].toString();
    if (!host.isEmpty() && m_HostSelector->findData(host) < 0)
        m_HostSelector->addItem(tr("등록 대상 확인 필요"), host);
    m_HostSelector->setCurrentIndex(qMax(0, m_HostSelector->findData(host)));
    refreshApps();
    const bool global = m_Scope->currentData().toString() == "global";
    const auto settings = global ? m_Draft["defaults"].toObject() : p["overrides"].toObject();
    const auto resolved = WorkspaceState::effective(m_Draft["defaults"].toObject(), p["overrides"].toObject());
    bool reuse = m_Options->property("globalScope").isValid() &&
                 m_Options->property("globalScope").toBool() == global;
    for (const auto& key : WorkspaceState::optionKeys()) {
        const auto* control = static_cast<OptionControl*>(m_OptionEditors.value(key));
        if (!control || control->value() != (global ? settings[key].toString() : resolved[key].toString()) ||
            control->inherited() != (!global && !settings.contains(key))) {
            reuse = false;
            break;
        }
    }
    // Hover focus often changes between panes sharing the same inherited values.
    // Keep their existing controls and scroll/focus state instead of allocating
    // and laying out the entire inspector again for every handoff.
    if (!reuse) {
        m_Options->setProperty("globalScope", global);
        m_OptionEditors.clear();
        auto* layout = qobject_cast<QVBoxLayout*>(m_Options->layout());
        while (auto* item = layout->takeAt(0)) {
            delete item->widget();
            delete item;
        }
        const QStringList primary{"resolution", "fps", "bitrate"};
        const auto scope = global ? QStringLiteral("global") : QStringLiteral("pane");
        // Advanced controls are disclosures, not checkboxes that look like feature switches.
        auto* advancedFieldsBox = disclosure(tr("코덱 · 화면 · 입력 세부 설정"), layout, m_SectionExpanded.value(scope),
                                             [this, scope](bool expanded) { m_SectionExpanded[scope] = expanded; });
        for (const auto& key : WorkspaceState::optionKeys()) {
            const auto current = global ? settings[key].toString() : resolved[key].toString();
            auto* control = new OptionControl(key, current, global, !global && !settings.contains(key), [this] {
                if (!m_Updating) {
                    readEditor();
                    markDirty();
                }
            });
            m_OptionEditors[key] = control;
            if (primary.contains(key))
                layout->insertWidget(layout->count() - 2, control);
            else
                advancedFieldsBox->addWidget(control);
        }
    }

    m_Pinned->setChecked(m_Draft["panelPinned"].toBool());
    m_AutoConnect->setChecked(m_Draft["connectOnOpen"].toBool());
    m_AutoReconnect->setChecked(m_Draft["autoReconnect"].toBool(true));
    m_ReconnectDelay->setValue(m_Draft["reconnectDelaySeconds"].toInt(1));
    m_ConnectionTimeout->setValue(m_Draft["connectionTimeoutSeconds"].toInt(3));
    m_FocusFollowsMouse->setChecked(m_Draft["focusFollowsMouse"].toBool());
    m_HoldTarget->setChecked(m_Draft["holdTargetWhileKeysDown"].toBool(true));
    m_SystemKeys->setCurrentIndex(qMax(0, m_SystemKeys->findData(m_Draft["systemKeys"].toString("remote"))));
    m_HostKey->setCurrentIndex(qMax(0, m_HostKey->findData(m_Draft["hostKey"].toString("F12"))));
    m_FullscreenKey->setKeySequence(QKeySequence(m_Draft["fullscreenShortcut"].toString("Ctrl+Alt+Shift+F")));
    m_KeepConnections->setChecked(m_Draft["presetKeepConnections"].toBool(true));
    m_KeyEdit->setKeySequence(QKeySequence(m_Draft["menuShortcut"].toString()));
    m_AudioPolicy->setCurrentIndex(qMax(0, m_AudioPolicy->findData(m_Draft["audioPolicy"].toString())));
    const auto selectedPreset = m_Presets->currentData().toString();
    m_Presets->clear();
    for (const auto& value : m_Draft["presets"].toArray()) {
        const auto preset = value.toObject();
        m_Presets->addItem(preset["name"].toString() + (preset["shortcut"].toString().isEmpty()
                                                            ? QString()
                                                            : "  [" + preset["shortcut"].toString() + "]"),
                           preset["id"].toString());
    }
    const int previousIndex = m_Presets->findData(selectedPreset);
    if (previousIndex >= 0)
        m_Presets->setCurrentIndex(previousIndex);
    refreshPresetEditor();
    updateLayoutEditor();
    m_Updating = false;
    refreshPaneLabels();
}

void WorkspaceWindow::readEditor() {
    if (m_Updating || paneIndex(m_Selected) < 0)
        return;
    auto panes = m_Draft["panes"].toArray();
    auto p = selectedConfig();
    p["host"] = m_HostSelector->currentData().toString();
    p["app"] = m_AppName->currentData().toString();
    QJsonObject options;
    for (auto it = m_OptionEditors.begin(); it != m_OptionEditors.end(); ++it) {
        auto* control = static_cast<OptionControl*>(it.value());
        if (!control->inherited()) {
            const auto value = control->value();
            if (!value.isEmpty())
                options[it.key()] = value;
        }
    }
    if (m_Scope->currentData().toString() == "global")
        m_Draft["defaults"] = options;
    else {
        p["overrides"] = options;
        const auto resolved = WorkspaceState::effective(m_Draft["defaults"].toObject(), options);
        for (auto it = m_OptionEditors.begin(); it != m_OptionEditors.end(); ++it)
            static_cast<OptionControl*>(it.value())->setInheritedValue(resolved[it.key()].toString());
    }
    panes[paneIndex(m_Selected)] = p;
    m_Draft["panes"] = panes;
    m_Draft["panelPinned"] = m_Pinned->isChecked();
    m_Draft["connectOnOpen"] = m_AutoConnect->isChecked();
    m_Draft["focusFollowsMouse"] = m_FocusFollowsMouse->isChecked();
    m_Draft["autoReconnect"] = m_AutoReconnect->isChecked();
    m_Draft["reconnectDelaySeconds"] = m_ReconnectDelay->value();
    m_Draft["connectionTimeoutSeconds"] = m_ConnectionTimeout->value();
    m_Draft["holdTargetWhileKeysDown"] = m_HoldTarget->isChecked();
    m_Draft["systemKeys"] = m_SystemKeys->currentData().toString();
    m_Draft["hostKey"] = m_HostKey->currentData().toString();
    m_Draft["fullscreenShortcut"] = m_FullscreenKey->keySequence().toString(QKeySequence::PortableText);
    m_Draft["presetKeepConnections"] = m_KeepConnections->isChecked();
    m_Draft["menuShortcut"] = m_KeyEdit->keySequence().toString(QKeySequence::PortableText);
    m_Draft["audioPolicy"] = m_AudioPolicy->currentData().toString();
}

void WorkspaceWindow::addHost() {
    bool ok = false;
    const auto address = QInputDialog::getText(this, tr("호스트 추가"), tr("Sunshine PC의 IP 주소 또는 호스트 이름"),
                                               QLineEdit::Normal, {}, &ok)
                             .trimmed();
    if (!ok || address.isEmpty())
        return;
    m_Status->setText(tr("호스트를 확인하고 있습니다…"));
    m_Manager->addNewHostManually(address);
}

void WorkspaceWindow::connectSelectedHost() {
    auto* item = selectedHostItem();
    if (!item) {
        m_Status->setText(tr("왼쪽 목록에서 연결할 호스트를 선택하세요."));
        return;
    }
    connectHost(item->data(Qt::UserRole).toString());
}

void WorkspaceWindow::connectHost(const QString& uuid) {
    const bool hadChanges = m_Apply->isEnabled();
    m_Manager->registerHost(uuid);
    m_HostSelector->setCurrentIndex(m_HostSelector->findData(uuid));
    readEditor();
    refreshApps();
    markDirty();
    if (m_Editing || hadChanges) {
        m_ConnectOnApply.insert(m_Selected);
        refreshPaneLabels();
        updateUiState();
        m_Status->setText(tr("대상을 지정했습니다. 아래 저장 버튼을 누르면 변경 사항과 함께 연결합니다."));
        return;
    }
    if (!apply())
        return;
    connectPane(m_Selected);
    for (const auto& host : m_Manager->getComputers())
        if (host->uuid == uuid) {
            bool pair;
            {
                QReadLocker lock(&host->lock);
                pair = host->state == NvComputer::CS_ONLINE && host->pairState != NvComputer::PS_PAIRED;
            }
            if (pair)
                pairHost(uuid);
            break;
        }
}

void WorkspaceWindow::pairSelectedHost() {
    auto* item = selectedHostItem();
    if (!item) {
        m_Status->setText(tr("페어링할 호스트를 먼저 선택하세요."));
        return;
    }
    pairHost(item->data(Qt::UserRole).toString());
}

void WorkspaceWindow::pairHost(const QString& uuid) {
    m_Manager->registerHost(uuid);
    if (m_PairDialog) {
        m_PairDialog->raise();
        return;
    }
    for (const auto& host : m_Manager->getComputers())
        if (host->uuid == uuid) {
            bool online, paired;
            QString targetLabel;
            {
                QReadLocker lock(&host->lock);
                online = host->state == NvComputer::CS_ONLINE;
                paired = host->pairState == NvComputer::PS_PAIRED;
                targetLabel=host->name+" · "+host->activeAddress.toString();
            }
            if (!online) {
                m_Status->setText(tr("호스트가 오프라인입니다. Sunshine 실행 상태를 확인하세요."));
                return;
            }
            if (paired) {
                m_Status->setText(tr("이미 페어링된 호스트입니다. 바로 연결할 수 있습니다."));
                return;
            }
            const auto pin = m_Manager->generatePinString();
            auto* dialog = new QDialog(this);
            dialog->setAttribute(Qt::WA_DeleteOnClose);
            dialog->setWindowTitle(tr("Sunshine 페어링"));
            dialog->setMinimumWidth(360);
            auto* box = new QVBoxLayout(dialog);
            box->addWidget(note(tr("%1\n이 호스트의 Sunshine 관리 화면에 PIN을 입력하세요.").arg(targetLabel)));
            auto* code = new QLabel(pin);
            code->setAlignment(Qt::AlignCenter);
            code->setStyleSheet("font-size:36px;font-weight:600;padding:18px;letter-spacing:6px;");
            box->addWidget(code);
            box->addWidget(note(tr("페어링이 완료되면 이 창이 닫힙니다.")));
            auto* close = new QDialogButtonBox(QDialogButtonBox::Close);
            box->addWidget(close);
            connect(close, &QDialogButtonBox::rejected, dialog, &QDialog::close);
            m_PairHost = uuid;
            m_PairDialog = dialog;
            dialog->show();
            m_Manager->pairHost(host, pin);
            return;
        }
}

void WorkspaceWindow::refreshPresetEditor() {
    const QSignalBlocker blocker(m_PresetKey);
    const auto presets = m_Draft["presets"].toArray();
    const int index = m_Presets->currentIndex();
    m_PresetKey->setEnabled(index >= 0 && index < presets.size());
    m_PresetKey->setKeySequence(
        index >= 0 && index < presets.size()
            ? QKeySequence::fromString(presets[index].toObject()["shortcut"].toString(), QKeySequence::PortableText)
            : QKeySequence());
}

void WorkspaceWindow::showHostMenu(const QPoint& point, QListWidget* list) {
    if(!list) list=m_HostList;
    auto* item = list->itemAt(point);
    if (!item)
        return;
    list->setCurrentItem(item);
    const auto uuid = item->data(Qt::UserRole).toString();
    QMenu menu(this);
    auto* connectAction = menu.addAction(tr("선택 화면에 연결"));
    auto* pair = menu.addAction(tr("PIN으로 페어링"));
    auto* rename = menu.addAction(tr("별칭 변경"));
    auto* favorite=menu.addAction(tr("즐겨찾기 전환"));
    auto* disconnectAction=menu.addAction(tr("연결 해제"));
    auto* wake = menu.addAction(tr("PC 깨우기"));
    menu.addSeparator();
    auto* forget = menu.addAction(tr("호스트 등록 해제"));
    auto* chosen = menu.exec(list->viewport()->mapToGlobal(point));
    if (chosen == connectAction) {
        connectSelectedHost();
        return;
    }
    if (chosen == pair) {
        pairSelectedHost();
        return;
    }
    if(chosen==favorite) {toggleHostFavorite(uuid);return;}
    if(chosen==disconnectAction) {disconnectHost(uuid);return;}
    if(chosen==forget) {unregisterHost(uuid);return;}
    for (const auto& host : m_Manager->getComputers())
        if (host->uuid == uuid) {
            if (chosen == rename) {
                QString current;
                {
                    QReadLocker lock(&host->lock);
                    current = host->name;
                }
                bool ok;
                const auto name =
                    QInputDialog::getText(this, tr("호스트 이름"), tr("표시 이름"), QLineEdit::Normal, current, &ok);
                if (ok && !name.trimmed().isEmpty())
                    m_Manager->renameHost(host, name.trimmed());
            } else if (chosen == wake) {
                QReadLocker lock(&host->lock);
                host->wake();
            }
            break;
        }
    refreshHosts();
}
