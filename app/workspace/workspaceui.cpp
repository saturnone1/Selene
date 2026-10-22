#include "workspacewindow.h"
#include "workspacestate.h"
#include "scrollsafecontrol.h"
#include "backend/computermanager.h"

#include <QApplication>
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

namespace {
class BitrateBox : public ScrollSafeControl<QDoubleSpinBox> {
  protected:
    QString textFromValue(double value) const override {
        auto text = QDoubleSpinBox::textFromValue(value);
        const QString decimal = locale().decimalPoint();
        if (text.contains(decimal)) {
            while (text.endsWith('0'))
                text.chop(1);
            if (text.endsWith(decimal))
                text.chop(decimal.size());
        }
        return text;
    }
};
QPushButton* button(const QString& text, QBoxLayout* layout, const std::function<void()>& action) {
    auto* b = new QPushButton(text);
    layout->addWidget(b);
    QObject::connect(b, &QPushButton::clicked, b, action);
    return b;
}
QLabel* note(const QString& text) {
    auto* label = new QLabel(text);
    label->setWordWrap(true);
    label->setObjectName("muted");
    return label;
}
QVBoxLayout* disclosure(const QString& title, QBoxLayout* outer, bool expanded = false,
                        const std::function<void(bool)>& changed = {}) {
    auto* toggle = new QToolButton;
    toggle->setText(title);
    toggle->setCheckable(true);
    toggle->setChecked(expanded);
    toggle->setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
    toggle->setArrowType(expanded ? Qt::DownArrow : Qt::RightArrow);
    toggle->setObjectName("disclosure");
    toggle->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    outer->addWidget(toggle);
    auto* content = new QWidget;
    auto* box = new QVBoxLayout(content);
    box->setContentsMargins(0, 6, 0, 6);
    box->setSpacing(8);
    outer->addWidget(content);
    content->setVisible(expanded);
    QObject::connect(toggle, &QToolButton::toggled, content, [toggle, content, changed](bool open) {
        toggle->setArrowType(open ? Qt::DownArrow : Qt::RightArrow);
        content->setVisible(open);
        if (changed)
            changed(open);
    });
    return box;
}
QString shortLabel(const QString& key) {
    if (key == "resolution")
        return QStringLiteral("요청 해상도");
    if (key == "video-codec")
        return QStringLiteral("영상 코덱");
    if (key == "video-decoder")
        return QStringLiteral("영상 디코더");
    if (key == "bitrate")
        return QStringLiteral("비트레이트");
    if (key == "packet-size")
        return QStringLiteral("네트워크 패킷 크기");
    return WorkspaceState::optionLabel(key);
}

// Controls keep the file format in protocol units, while presenting choices,
// switches and Mbps to the user. The existing defaults/override model is retained.
class OptionControl : public QWidget {
  public:
    OptionControl(const QString& key, const QString& value, bool global, bool inherited,
                  const std::function<void()>& changed)
        : m_Key(key), m_Changed(changed) {
        auto* box = new QVBoxLayout(this);
        box->setContentsMargins(0, 4, 0, 7);
        box->setSpacing(5);
        auto* heading = new QHBoxLayout;
        auto* label = new QLabel(shortLabel(key));
        heading->addWidget(label);
        heading->addStretch();
        if (!global) {
            m_Inherit = new QCheckBox(tr("공통값 사용"));
            m_Inherit->setChecked(inherited);
            m_Inherit->setAccessibleName(shortLabel(key) + tr(" 공통값 사용"));
            heading->addWidget(m_Inherit);
        }
        box->addLayout(heading);
        m_Field = new QWidget;
        auto* field = new QVBoxLayout(m_Field);
        field->setContentsMargins(0, 0, 0, 0);
        field->setSpacing(5);
        if (key == "resolution" || key == "fps" || key == "video-codec" || key == "video-decoder") {
            m_Combo = new ScrollSafeControl<QComboBox>;
            if (key == "resolution") {
                for (const auto& resolution :
                     QStringList{"1280x720", "1920x1080", "2560x1440", "3440x1440", "3840x2160"}) {
                    const auto dimensions = resolution.split('x');
                    m_Combo->addItem(dimensions[0] + QStringLiteral(" × ") + dimensions[1], resolution);
                }
            } else if (key == "fps") {
                for (const int fps : {15, 24, 25, 30, 50, 60, 90, 120, 144, 165, 240, 360, 480})
                    m_Combo->addItem(tr("%1 FPS").arg(fps), QString::number(fps));
            } else if (key == "video-codec") {
                m_Combo->addItem(tr("자동 선택"), "auto");
                m_Combo->addItem(tr("H.264 · 호환성 우선"), "H.264");
                m_Combo->addItem(tr("HEVC · 압축 효율 우선"), "HEVC");
                m_Combo->addItem(tr("AV1"), "AV1");
            } else {
                m_Combo->addItem(tr("자동 선택 (권장)"), "auto");
                m_Combo->addItem(tr("하드웨어 디코딩"), "hardware");
                m_Combo->addItem(tr("소프트웨어 디코딩"), "software");
            }
            if (m_Combo->findData(value) < 0)
                m_Combo->addItem(key == "fps" ? tr("%1 FPS").arg(value) : value, value);
            m_Combo->setCurrentIndex(m_Combo->findData(value));
            m_Last = value;
            if (key == "resolution" || key == "fps")
                m_Combo->addItem(tr("사용자 지정…"), "custom");
            field->addWidget(m_Combo);
            m_Combo->setAccessibleName(shortLabel(key));
            QObject::connect(m_Combo, QOverload<int>::of(&QComboBox::activated), this, [this](int index) {
                if (m_Combo->itemData(index).toString() == "custom") {
                    QString selected;
                    if (m_Key == "fps") {
                        bool ok = false;
                        const int fps = QInputDialog::getInt(this, tr("사용자 지정 FPS"), tr("초당 프레임 수"),
                                                             m_Last.toInt(), 10, 480, 1, &ok);
                        if (ok)
                            selected = QString::number(fps);
                    } else {
                        QDialog dialog(this);
                        dialog.setWindowTitle(tr("사용자 지정 해상도"));
                        auto* layout = new QVBoxLayout(&dialog);
                        auto* form = new QFormLayout;
                        const auto size = m_Last.split('x');
                        auto* width = new ScrollSafeControl<QSpinBox>;
                        auto* height = new ScrollSafeControl<QSpinBox>;
                        for (auto* spin : {width, height}) {
                            spin->setRange(10, 65534);
                            spin->setSingleStep(2);
                        }
                        width->setValue(size.value(0).toInt());
                        height->setValue(size.value(1).toInt());
                        form->addRow(tr("가로 (px)"), width);
                        form->addRow(tr("세로 (px)"), height);
                        layout->addLayout(form);
                        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
                        layout->addWidget(buttons);
                        QObject::connect(buttons, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
                        QObject::connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
                        if (dialog.exec() == QDialog::Accepted)
                            selected = QString("%1x%2").arg(width->value()).arg(height->value());
                    }
                    if (selected.isEmpty()) {
                        m_Combo->setCurrentIndex(m_Combo->findData(m_Last));
                        return;
                    }
                    if (m_Combo->findData(selected) < 0)
                        m_Combo->insertItem(m_Combo->count() - 1, selected, selected);
                    m_Combo->setCurrentIndex(m_Combo->findData(selected));
                }
                m_Last = m_Combo->currentData().toString();
                m_Changed();
            });
        } else if (key == "bitrate") {
            m_Bitrate = new BitrateBox;
            m_Bitrate->setButtonSymbols(QAbstractSpinBox::NoButtons);
            m_Bitrate->setRange(0.5, 500);
            m_Bitrate->setDecimals(3);
            m_Bitrate->setSingleStep(1);
            m_Bitrate->setSuffix(tr(" Mbps"));
            m_Bitrate->setValue(value.toDouble() / 1000.0);
            m_Bitrate->setAccessibleName(tr("비트레이트 Mbps"));
            auto position = [](double kbps) {
                return qRound(std::log(qBound(500.0, kbps, 500000.0) / 500.0) / std::log(1000.0) * 1000.0);
            };
            auto* slider = new ScrollSafeControl<QSlider>(Qt::Horizontal);
            slider->setRange(0, 1000);
            slider->setSingleStep(5);
            slider->setValue(position(value.toDouble()));
            slider->setAccessibleName(tr("비트레이트 조절"));
            field->addWidget(m_Bitrate);
            field->addWidget(slider);
            auto* presets = new QHBoxLayout;
            for (const int mbps : {5, 10, 20, 50})
                button(tr("%1M").arg(mbps), presets, [this, mbps] { m_Bitrate->setValue(mbps); });
            field->addLayout(presets);
            QObject::connect(slider, &QSlider::valueChanged, this, [this](int position) {
                m_Bitrate->setValue(qRound(500.0 * std::pow(1000.0, position / 1000.0) / 100.0) / 10.0);
            });
            QObject::connect(m_Bitrate, QOverload<double>::of(&QDoubleSpinBox::valueChanged), this,
                             [this, slider, position](double mbps) {
                                 QSignalBlocker block(slider);
                                 slider->setValue(position(mbps * 1000));
                                 m_Changed();
                             });
        } else if (key == "packet-size") {
            m_Packet = new ScrollSafeControl<QComboBox>;
            m_Packet->addItem(tr("자동 (권장)"), "0");
            for (const auto& size : QStringList{"1024", "1200", "1280", "1392"})
                m_Packet->addItem(size + tr(" 바이트"), size);
            if (m_Packet->findData(value) < 0)
                m_Packet->addItem(value + tr(" 바이트"), value);
            m_Packet->setCurrentIndex(m_Packet->findData(value));
            m_Last = value;
            m_Packet->addItem(tr("사용자 지정…"), "custom");
            field->addWidget(m_Packet);
            QObject::connect(m_Packet, QOverload<int>::of(&QComboBox::activated), this, [this] {
                if (m_Packet->currentData().toString() == "custom") {
                    bool ok;
                    const int size = QInputDialog::getInt(this, tr("패킷 크기"), tr("바이트"),
                                                          qMax(1024, m_Last.toInt()), 1024, 1392, 1, &ok);
                    if (!ok) {
                        m_Packet->setCurrentIndex(m_Packet->findData(m_Last));
                        return;
                    }
                    const auto value = QString::number(size);
                    if (m_Packet->findData(value) < 0)
                        m_Packet->insertItem(m_Packet->count() - 1, value + tr(" 바이트"), value);
                    m_Packet->setCurrentIndex(m_Packet->findData(value));
                }
                m_Last = m_Packet->currentData().toString();
                m_Changed();
            });
        } else {
            m_Toggle = new QCheckBox(tr("사용"));
            m_Toggle->setChecked(value == "true");
            m_Toggle->setAccessibleName(shortLabel(key));
            field->addWidget(m_Toggle);
            QObject::connect(m_Toggle, &QCheckBox::toggled, this, [this] { m_Changed(); });
        }
        box->addWidget(m_Field);
        m_Field->setEnabled(!inherited || global);
        if (m_Inherit)
            QObject::connect(m_Inherit, &QCheckBox::toggled, this, [this](bool inherit) {
                m_Field->setEnabled(!inherit);
                m_Changed();
            });
    }
    bool inherited() const { return m_Inherit && m_Inherit->isChecked(); }
    QString value() const {
        if (m_Combo)
            return m_Combo->currentData().toString();
        if (m_Bitrate)
            return QString::number(qRound(m_Bitrate->value() * 1000));
        if (m_Packet)
            return m_Packet->currentData().toString();
        return m_Toggle->isChecked() ? "true" : "false";
    }

  private:
    QString m_Key, m_Last;
    std::function<void()> m_Changed;
    QWidget* m_Field;
    QCheckBox* m_Inherit = nullptr;
    QComboBox* m_Combo = nullptr;
    QComboBox* m_Packet = nullptr;
    QDoubleSpinBox* m_Bitrate = nullptr;
    QCheckBox* m_Toggle = nullptr;
};
} // namespace

void WorkspaceWindow::buildUi() {
    const bool dark = palette().color(QPalette::Window).lightness() < 128;
    const QString bg = dark ? "#171a20" : "#f4f5f7", surface = dark ? "#222630" : "#ffffff";
    const QString fg = dark ? "#e6e9ef" : "#222a34", muted = dark ? "#aeb8c6" : "#596574";
    const QString line = dark ? "#3c4655" : "#d9dee6", soft = dark ? "#2b3340" : "#e9edf3";
    const QString accent = dark ? "#91b4ff" : "#285fc6", selected = dark ? "#273d60" : "#e4edff";
    setStyleSheet(QString(R"(
        QMainWindow { background:%1; color:%3; }
        QWidget { font-family:'Segoe UI','Noto Sans KR'; font-size:13px; color:%3; }
        QToolBar { background:%2; border:0; border-bottom:1px solid %5; spacing:8px; padding:10px 14px; }
        QToolBar#workspaceFooter { padding:0; border:0; }
        QToolButton#disclosure { text-align:left; background:transparent; border:0; border-top:1px solid %5; border-radius:0; padding:10px 0; }
        QToolButton#disclosure:hover { color:%7; }
        QLabel#connectionSummary { color:%4; padding:0 8px; }
        QPushButton, QToolButton { background:%2; border:1px solid %5; border-radius:6px; padding:7px 11px; }
        QPushButton:hover,QToolButton:hover { background:%6; }
        QPushButton:pressed,QPushButton[active=true] { background:%8; border-color:%7; }
        QPushButton:disabled { color:%4; background:%1; }
        QPushButton#primary,QToolButton#primary { background:%7; color:%2; border-color:%7; font-weight:600; }
        QPushButton#primary:disabled,QToolButton#primary:disabled { background:%6; color:%4; border-color:%5; }
        QLabel#brand { font-size:17px; font-weight:600; padding-right:12px; }
        QLabel#section { font-size:14px; font-weight:600; }
        QLabel#muted { color:%4; font-size:12px; }
        QWidget#sidebar { background:%2; border-right:1px solid %5; }
        QWidget#inspector { background:%2; }
        QWidget#footer { background:%2; border-top:1px solid %5; }
        QDockWidget { background:%2; border-left:1px solid %5; }
        QScrollArea { border:0; background:%2; }
        QScrollArea>QWidget>QWidget { background:%2; }
        QComboBox,QLineEdit,QSpinBox,QDoubleSpinBox,QKeySequenceEdit { background:%2; border:1px solid %5; border-radius:5px; padding:7px; min-height:18px; }
        QComboBox:disabled,QSpinBox:disabled,QDoubleSpinBox:disabled { background:%1; color:%4; }
        QComboBox::drop-down { border:0; width:22px; }
        QComboBox::down-arrow { image:url(:/res/workspace-chevron.svg); width:16px; height:16px; }
        QScrollBar:vertical { background:transparent; width:8px; margin:0; }
        QScrollBar::handle:vertical { background:%5; border-radius:4px; min-height:30px; }
        QScrollBar::add-line:vertical,QScrollBar::sub-line:vertical { height:0; }
        QScrollBar::add-page:vertical,QScrollBar::sub-page:vertical { background:transparent; }
        QCheckBox { spacing:6px; }
        QTabWidget::pane { border:0; }
        QTabBar::tab { background:%2; padding:10px 13px; border-bottom:2px solid transparent; color:%4; }
        QTabBar::tab:selected { color:%7; border-bottom:2px solid %7; font-weight:600; }
        QListWidget { border:0; background:%2; outline:0; }
        QListWidget::item { padding:12px 9px; margin:3px 0; border-radius:6px; }
        QListWidget::item:selected { background:%8; color:%3; }
        QListWidget::item:hover { background:%6; }
        QFrame#pane { background:%2; border:1px solid %5; border-radius:7px; }
        QFrame#pane[selected=true] { border:2px solid %7; }
        QFrame#pane[immersive=true] { border:0; border-radius:0; }
        QPushButton#paneTitle { text-align:left; background:%6; border:0; border-radius:4px; font-weight:600; padding:7px 10px; }
        QSplitter::handle { background:%1; }
        QSplitter::handle:hover { background:%7; }
        QSplitter[editScope=true]::handle { background:%8; border:1px solid %7; border-radius:3px; }
        QWidget#layoutTemplates { background:%2; border-bottom:1px solid %5; }
        QWidget#layoutTools QPushButton { padding:7px 9px; }
        QFrame#pane[editing=true][selected=true] QPushButton#paneTitle { background:%8; color:%7; }
        QGroupBox { border:0; border-top:1px solid %5; margin-top:16px; padding-top:15px; font-weight:600; }
        QGroupBox::title { subcontrol-origin:margin; left:0; padding:0 6px 0 0; }
        QSlider::groove:horizontal { height:5px; background:%6; border-radius:2px; }
        QSlider::handle:horizontal { background:%7; width:14px; margin:-5px 0; border-radius:7px; }
    )")
                      .arg(bg, surface, fg, muted, line, soft, accent, selected));
    const auto available = QGuiApplication::primaryScreen() ? QGuiApplication::primaryScreen()->availableGeometry()
                                                            : QRect(0, 0, 1440, 900);
    resize(qMin(1440, available.width()), qMin(900, qMax(1, available.height() - 32)));
    m_Bar = addToolBar(tr("작업 공간"));
    m_Bar->setMovable(false);
    m_Bar->setObjectName("workspaceToolbar");
    auto* brand = new QLabel("Moonlight");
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
    hosts->addWidget(note(tr("내부망의 Sunshine 호스트")));
    m_HostList = new QListWidget;
    m_HostList->setAccessibleName(tr("등록된 Sunshine 호스트"));
    hosts->addWidget(m_HostList, 1);
    m_HostAction = button(tr("선택 화면에 연결"), hosts, [this] { connectSelectedHost(); });
    m_HostAction->setObjectName("primary");
    button(tr("＋ 호스트 추가"), hosts, [this] { addHost(); })->setProperty("hideWhenEditing", true);
    m_PairAction = button(tr("PIN으로 인증"), hosts, [this] { pairSelectedHost(); });
    m_PairAction->setProperty("hideWhenEditing", true);
    auto* manageHost = button(tr("호스트 관리 ▾"), hosts, [this] {
        if (auto* item = m_HostList->currentItem())
            showHostMenu(m_HostList->visualItemRect(item).center());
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
    m_Panel->setMinimumWidth(320);
    m_Panel->setMaximumWidth(370);
    auto* panelRoot = new QWidget;
    panelRoot->setObjectName("inspector");
    auto* panelBox = new QVBoxLayout(panelRoot);
    panelBox->setContentsMargins(6, 4, 6, 4);
    m_Tabs = new QTabWidget;
    panelBox->addWidget(m_Tabs);
    auto page = [this](const QString& title) {
        auto* scroll = new QScrollArea;
        scroll->setWidgetResizable(true);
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
    auto* paneActions = new QHBoxLayout;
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
    m_PaneSelector = new ScrollSafeControl<QComboBox>;
    paneForm->addRow(tr("설정할 화면"), m_PaneSelector);
    m_HostSelector = new ScrollSafeControl<QComboBox>;
    paneForm->addRow(tr("연결 대상"), m_HostSelector);
    m_AppName = new ScrollSafeControl<QComboBox>;
    paneForm->addRow(tr("원격 화면 / 앱"), m_AppName);
    targetBox->addLayout(paneForm);
    m_Scope = new ScrollSafeControl<QComboBox>(this);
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
                                                           {tr("4분할"), "quad"}}) {
        auto* choice = button(item.first, layoutBox, [this, kind = item.second] { chooseTemplate(kind); });
        choice->setToolTip(tr("기존 연결을 유지하며 전체 배치를 바꿉니다."));
    }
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
    auto* hide = button(tr("배치에서 빼기"), tools, [this] { hideSelected(); });
    hide->setObjectName("hideLayoutPane");
    hide->setToolTip(tr("연결은 유지합니다. ‘숨긴 화면’에서 다시 넣을 수 있습니다."));
    tools->addSpacing(12);
    tools->addWidget(note(tr("선택한 경계")));
    m_Ratio = new ScrollSafeControl<QSlider>(Qt::Horizontal);
    m_Ratio->setRange(10, 90);
    m_Ratio->setValue(50);
    m_Ratio->setAccessibleName(tr("선택 화면 분할 비율"));
    m_Ratio->setToolTip(tr("파란 경계의 비율을 조정합니다. 화면 사이 경계를 직접 끌어도 됩니다."));
    tools->addWidget(m_Ratio, 1);
    m_RatioLabel = new QLabel("50 : 50");
    m_RatioLabel->setMinimumWidth(66);
    tools->addWidget(m_RatioLabel);
    auto* equal = button(tr("반반 맞추기"), tools, [this] {
        if (auto* split = selectedSplitter()) {
            QList<int> sizes;
            for (int i = 0; i < split->count(); ++i)
                sizes << 1;
            split->setSizes(sizes);
            m_Draft["layout"] = snapshotLayout(m_Root);
            updateLayoutEditor();
            markDirty();
        }
    });
    equal->setToolTip(tr("선택한 경계로 나뉜 영역의 크기를 같게 맞춥니다. 경계를 두 번 클릭해도 됩니다."));
    equal->setObjectName("balanceLayout");
    connect(m_Ratio, &QSlider::valueChanged, this, [this](int ratio) {
        if (m_Updating)
            return;
        if (auto* split = selectedSplitter())
            if (split->count() == 2) {
                split->setSizes({ratio, 100 - ratio});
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
    auto* viewGroup = new QGroupBox(tr("보기 및 연결"));
    auto* viewBox = new QVBoxLayout(viewGroup);
    m_Pinned = new QCheckBox(tr("관리 패널 고정"));
    m_Pinned->setChecked(m_Draft["panelPinned"].toBool());
    viewBox->addWidget(m_Pinned);
    viewBox->addWidget(note(tr("끄면 원격 화면 선택 시 관리 UI를 숨깁니다.")));
    m_AutoConnect = new QCheckBox(tr("작업 공간을 열면 자동 연결"));
    m_AutoConnect->setChecked(m_Draft["connectOnOpen"].toBool());
    viewBox->addWidget(m_AutoConnect);
    m_KeepConnections = new QCheckBox(tr("프리셋 전환 시 숨긴 화면의 연결 유지"));
    m_KeepConnections->setChecked(m_Draft["presetKeepConnections"].toBool(true));

    m_AudioPolicy = new ScrollSafeControl<QComboBox>;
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
    m_Presets = new ScrollSafeControl<QComboBox>;
    presets->addWidget(m_Presets);
    button(tr("선택 프리셋으로 전환"), presets, [this] { activatePreset(m_Presets->currentData().toString()); });
    auto* presetEdit = disclosure(tr("단축키 · 프리셋 편집"), presets);
    button(tr("배치를 불러와 편집"), presetEdit, [this] { loadPreset(); });
    presetEdit->addWidget(new QLabel(tr("선택 프리셋 단축키")));
    m_PresetKey = new QKeySequenceEdit;
    m_PresetKey->setAccessibleName(tr("선택 프리셋 단축키"));
    presetEdit->addWidget(m_PresetKey);
    button(tr("단축키 해제"), presetEdit, [this] { m_PresetKey->clear(); });
    presetEdit->addWidget(note(tr("예: Ctrl+Alt+1 · 변경 후 저장 및 적용\n"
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
    m_Footer = new QWidget;
    m_Footer->setObjectName("footer");
    auto* footer = new QHBoxLayout(m_Footer);
    footer->setContentsMargins(16, 10, 16, 10);
    m_Status = note(tr("배치 편집에서 화면 구성을 바꿀 수 있습니다."));
    footer->addWidget(m_Status, 1);
    m_Cancel = button(tr("변경 취소"), footer, [this] { cancelChanges(); });
    m_Apply = button(tr("저장 및 적용"), footer, [this] { apply(); });
    m_Apply->setObjectName("primary");
    m_Apply->setEnabled(false);
    // Bottom toolbar spans the whole workspace, like the approved design.
    auto* bottom = new QToolBar;
    bottom->setMovable(false);
    bottom->addWidget(m_Footer);
    m_Footer->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
    addToolBar(Qt::BottomToolBarArea, bottom);
    bottom->setObjectName("workspaceFooter");
    m_Reveal =
        new QWidget(this, Qt::Tool | Qt::FramelessWindowHint | Qt::WindowStaysOnTopHint | Qt::WindowDoesNotAcceptFocus);
    m_Reveal->setAttribute(Qt::WA_ShowWithoutActivating);
    m_Reveal->setObjectName("revealHandle");
    auto* revealBox = new QHBoxLayout(m_Reveal);
    revealBox->setContentsMargins(4, 4, 4, 4);
    button(tr("관리 메뉴"), revealBox, [this] { showPanel(); });
    button(tr("전체화면 해제"), revealBox, [this] {
        if (isFullScreen())
            toggleFullscreen();
        else
            showPanel();
    });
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
    connect(m_HostList, &QListWidget::customContextMenuRequested, this, &WorkspaceWindow::showHostMenu);
    connect(m_HostList, &QListWidget::currentItemChanged, this, [this] { updateUiState(); });
    connect(m_Manager, &ComputerManager::computerAddCompleted, this, [this](QVariant success, QVariant) {
        m_Status->setText(success.toBool() ? tr("호스트를 추가했습니다. 목록에서 선택해 페어링하세요.")
                                           : tr("호스트를 찾지 못했습니다. 주소와 Sunshine 실행 상태를 확인하세요."));
        refreshHosts();
    });
    connect(m_Manager, &ComputerManager::pairingCompleted, this, [this](NvComputer* host, const QString& error) {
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

void WorkspaceWindow::refreshHosts() {
    if (!m_HostSelector || m_Updating)
        return;
    const auto selected = m_HostSelector->currentData().toString();
    const auto listed =
        m_HostList->currentItem() ? m_HostList->currentItem()->data(Qt::UserRole).toString() : QString();
    m_Updating = true;
    m_HostSelector->clear();
    m_HostSelector->addItem(tr("대상을 선택하세요"), "");
    m_HostList->clear();
    for (auto* host : m_Manager->getComputers()) {
        QReadLocker lock(&host->lock);
        const bool online = host->state == NvComputer::CS_ONLINE, paired = host->pairState == NvComputer::PS_PAIRED;
        m_HostSelector->addItem(host->name, host->uuid);
        auto* item = new QListWidgetItem(
            host->name + "\n" + (online ? (paired ? tr("● 연결 가능") : tr("● PIN 인증 필요")) : tr("○ 오프라인")),
            m_HostList);
        item->setData(Qt::UserRole, host->uuid);
        item->setData(Qt::UserRole + 1, online);
        item->setData(Qt::UserRole + 2, paired);
        item->setToolTip(host->name);
        if (host->uuid == listed)
            m_HostList->setCurrentItem(item);
    }
    if (!selected.isEmpty() && m_HostSelector->findData(selected) < 0)
        m_HostSelector->addItem(tr("등록 대상 확인 필요"), selected);
    m_HostSelector->setCurrentIndex(qMax(0, m_HostSelector->findData(selected)));
    m_Updating = false;
    refreshPaneLabels();
}

void WorkspaceWindow::refreshApps() {
    const bool updating = m_Updating;
    m_Updating = true;
    const auto selected = selectedConfig()["app"].toString("Desktop");
    m_AppName->clear();
    for (auto* host : m_Manager->getComputers())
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
    const auto panes = m_Draft["panes"].toArray();
    for (int i = 0; i < panes.size(); ++i) {
        const auto p = panes[i].toObject();
        const bool visible = WorkspaceState::leafIds(m_Draft["layout"].toObject()).contains(p["id"].toString());
        m_PaneSelector->addItem(tr("화면 %1 · %2").arg(i + 1).arg(hostName(p["host"].toString())) +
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

    m_Pinned->setChecked(m_Draft["panelPinned"].toBool());
    m_AutoConnect->setChecked(m_Draft["connectOnOpen"].toBool());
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
    else
        p["overrides"] = options;
    panes[paneIndex(m_Selected)] = p;
    m_Draft["panes"] = panes;
    m_Draft["panelPinned"] = m_Pinned->isChecked();
    m_Draft["connectOnOpen"] = m_AutoConnect->isChecked();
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
    auto* item = m_HostList->currentItem();
    if (!item) {
        m_Status->setText(tr("왼쪽 목록에서 연결할 호스트를 선택하세요."));
        return;
    }
    const bool hadChanges = m_Apply->isEnabled();
    const auto uuid = item->data(Qt::UserRole).toString();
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
    for (auto* host : m_Manager->getComputers())
        if (host->uuid == uuid) {
            bool pair;
            {
                QReadLocker lock(&host->lock);
                pair = host->state == NvComputer::CS_ONLINE && host->pairState != NvComputer::PS_PAIRED;
            }
            if (pair)
                pairSelectedHost();
            break;
        }
}

void WorkspaceWindow::pairSelectedHost() {
    auto* item = m_HostList->currentItem();
    if (!item) {
        m_Status->setText(tr("페어링할 호스트를 먼저 선택하세요."));
        return;
    }
    if (m_PairDialog) {
        m_PairDialog->raise();
        return;
    }
    const auto uuid = item->data(Qt::UserRole).toString();
    for (auto* host : m_Manager->getComputers())
        if (host->uuid == uuid) {
            bool online, paired;
            {
                QReadLocker lock(&host->lock);
                online = host->state == NvComputer::CS_ONLINE;
                paired = host->pairState == NvComputer::PS_PAIRED;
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
            box->addWidget(new QLabel(tr("호스트의 Sunshine 관리 화면에 이 PIN을 입력하세요.")));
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

void WorkspaceWindow::showHostMenu(const QPoint& point) {
    auto* item = m_HostList->itemAt(point);
    if (!item)
        return;
    m_HostList->setCurrentItem(item);
    const auto uuid = item->data(Qt::UserRole).toString();
    QMenu menu(this);
    auto* connectAction = menu.addAction(tr("선택 화면에 연결"));
    auto* pair = menu.addAction(tr("PIN으로 페어링"));
    auto* rename = menu.addAction(tr("이름 변경"));
    auto* wake = menu.addAction(tr("PC 깨우기"));
    menu.addSeparator();
    auto* forget = menu.addAction(tr("호스트 등록 해제"));
    auto* chosen = menu.exec(m_HostList->viewport()->mapToGlobal(point));
    if (chosen == connectAction) {
        connectSelectedHost();
        return;
    }
    if (chosen == pair) {
        pairSelectedHost();
        return;
    }
    for (auto* host : m_Manager->getComputers())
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
            } else if (chosen == forget &&
                       QMessageBox::question(this, tr("호스트 등록 해제"),
                                             tr("이 클라이언트의 호스트 목록에서 제거할까요?")) == QMessageBox::Yes)
                m_Manager->deleteHost(host);
            break;
        }
    refreshHosts();
}
