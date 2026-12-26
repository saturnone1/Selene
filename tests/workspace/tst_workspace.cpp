// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include <QtTest>
#include <QJsonArray>
#include "workspace/workspacestate.h"
#include "workspace/scrollsafecontrol.h"
#include "workspace/workspacesplitter.h"
#include "workspace/workspaceinputbuffer.h"
#include "workspace/workspacekeyboard.h"
#include "workspace/workspacereconnect.h"
#include "workspace/workspaceinteraction.h"
#include "workspace/workspacepanedrag.h"
#include "workspace/workspaceappearance.h"
#include "workspace/workspacecontrols.h"
#include <QScrollArea>
#include <QScrollBar>
#include "streaming/input/mousebuttons.h"
#include <QDialog>
#include <QLabel>
#include <QComboBox>
#include <QSpinBox>
#include <QSlider>
#include <QWindow>
#include <QRawFont>
#include <QMainWindow>
#include <QVBoxLayout>
#include <QGridLayout>
#include <QListWidget>
#include <QTabWidget>
#include <QTabBar>
#include <QRegularExpression>
#include <QPushButton>
#include <QCheckBox>
#include <QLineEdit>
#include <QDir>
#include <QToolBar>
#include <QDockWidget>
#include <QMenu>
#include <cmath>
namespace { QJsonObject presetFixture(); }

class WorkspaceTests : public QObject {
    Q_OBJECT
  private slots:
    void inheritanceRemainsLinked();
    void layoutKeepsConnectionIdentity();
    void splitAndHideKeepOtherPanes();
    void commandArgumentsAreIndependent();
    void invalidProfilesAreRejected();
    void duplicateLayoutReferencesAreRejected();
    void scrollingDoesNotChangeSettings();
    void presetShortcutsValidate();
    void invalidPresetDoesNotPassImport();
    void presetSwitchPreservesIdentityAndHiddenDefaults();
    void presetSwitchCanReleaseHiddenPanes();
    void legacyPresetsGetStableIds();
    void resolutionLimitsMatchEditor();
    void splitterPreservesRatiosAcrossResizes();
    void quadRowsStayAligned();
    void verticalEditingCoalescesResizeEvents();
    void viewModeHasNoDividerGap();
    void editorRestoresBothDividerOrientations();
    void activationClickAndKeysKeepOrder();
    void staleActivationAndCancellationDoNotReplayInput();
    void hostKeyActionsNeverReachRemote();
    void directShortcutConsumesItsModifiers();
    void unmatchedShortcutReplaysInOrder();
    void heldKeysUsePhysicalIdentity();
    void passNextCanSendHostKeyAndCombination();
    void keyboardSettingsValidateAndSurvivePresets();
    void systemKeyCaptureLeavesOrdinaryAndSecureKeysAlone();
    void reconnectSurvivesSessionRestartAndHonorsCancellation();
    void recoveryTimingValidatesAndRestartsOnlyWhenNeeded();
    void captureLossReleasesEverySentMouseButton();
    void queuedActivationIsDeniedInsideAModalDialog();
    void hiddenPaneCleanupPreservesVisibleSettingsAndPresets();
    void presetDeletionKeepsCurrentConnectionsAndOtherShortcuts();
    void paneSwapPreservesSettingsGeometryAndPresetSave();
    void paneSwapIntoBlankKeepsBlankAtSourceAndRejectsStaleIds();
    void paneWidgetSwapPreservesNativeChildrenAndProportions();
    void paneDropRequiresEditingAndSameWorkspace();
    void layoutTemplatePoolKeepsDraggedOrderAndHiddenSettings();
    void appearanceContrastAndPalette();
    void appearanceFontResources();
    void renderAppearancePreviews();
    void koreanFontResourcesAndWeight();
    void inspectorControlsFitNarrowWidths();
    void wrappedControlsRetainInteraction();
    void footerStaysCompactAcrossStateChanges();
    void popupBlocksQueuedActivation();
    void comboTooltipTracksBlockedUpdates();
    void statusMessagesCannotIntroduceRichTextLayout();
};

void WorkspaceTests::popupBlocksQueuedActivation() {
    QWidget owner;
    owner.show();
    QMenu menu(&owner);
    menu.addAction(tr("테마 선택"));
    QVERIFY(!workspaceModalBlocksInput());
    menu.popup(owner.mapToGlobal(QPoint(10, 10)));
    QCoreApplication::processEvents();
    QVERIFY(workspaceModalBlocksInput());
    menu.hide();
    QCoreApplication::processEvents();
    QVERIFY(!workspaceModalBlocksInput());
}

void WorkspaceTests::comboTooltipTracksBlockedUpdates() {
    WorkspaceComboBox combo;
    combo.addItem(tr("이전 호스트"));
    combo.addItem(tr("새 호스트"));
    combo.show();
    {
        QSignalBlocker blocker(&combo);
        combo.setCurrentIndex(1);
        combo.setItemText(1, tr("이름을 변경한 긴 호스트"));
    }
    QHelpEvent hover(QEvent::ToolTip, QPoint(2, 2), combo.mapToGlobal(QPoint(2, 2)));
    QApplication::sendEvent(&combo, &hover);
    QCOMPARE(combo.toolTip(), combo.currentText());
    QToolTip::hideText();
}

void WorkspaceTests::statusMessagesCannotIntroduceRichTextLayout() {
    WorkspaceStatusLabel label(tr("상태"));
    const int height = label.sizeHint().height();
    for (const auto& message : {QString("<h1>host</h1>"), QString("<b>상태</b>\n연결 변경\n프리셋 전환")}) {
        label.setText(message);
        QCOMPARE(label.textFormat(), Qt::PlainText);
        QCOMPARE(label.text(), message);
        QCOMPARE(label.sizeHint().height(), height);
        QVERIFY(!label.hasHeightForWidth());
    }
    const QScopedPointer<QLabel> note(WorkspaceControls::note("<h1>host</h1>"));
    QCOMPARE(note->textFormat(), Qt::PlainText);
}

void WorkspaceTests::footerStaysCompactAcrossStateChanges() {
    for (bool dark : {false, true}) for (int pixels : {12, 14, 20}) {
        QMainWindow window;
        const auto font = WorkspaceAppearance::font("noto-sans-kr", pixels);
        window.setFont(font);
        window.setStyleSheet(WorkspaceAppearance::styleSheet(dark, font));
        window.setPalette(WorkspaceAppearance::palette(dark));
        auto* canvas = new QWidget;
        canvas->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Expanding);
        window.setCentralWidget(canvas);
        auto* dock = new QDockWidget;
        dock->setWidget(new QLabel(tr("공통 설정")));
        window.addDockWidget(Qt::RightDockWidgetArea, dock);
        int applied = 0, cancelled = 0;
        const auto footer = WorkspaceControls::footer(tr("준비됨"), tr("변경 취소"), tr("저장 및 적용"),
                                                       [&] { ++cancelled; }, [&] { ++applied; });
        auto* bar = new QToolBar;
        bar->setObjectName("workspaceFooter");
        bar->setMovable(false);
        bar->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
        bar->addWidget(footer.widget);
        window.addToolBar(Qt::BottomToolBarArea, bar);
        window.resize(960, 720);
        window.show();
        for (int cycle = 0; cycle < 3; ++cycle) for (int width : {640, 1760, 960}) for (bool editing : {false, true, false}) {
            window.resize(width, cycle % 2 ? 1144 : 480);
            footer.status->setText(editing ? tr("화면 제목을 끌어 위치 교환 · 빈 화면으로 이동 · 저장하고 마침 / 변경 취소")
                                          : tr("관리 키 안내\n화면 전환\n화면 배치 편집\n프리셋 전환\n변경 사항을 적용했습니다. 설정이 바뀐 화면을 다시 연결합니다."));
            footer.cancel->setVisible(editing);
            footer.apply->setVisible(editing);
            footer.apply->setText(editing ? tr("저장하고 마침") : tr("저장 및 적용"));
            dock->setVisible(width != 640);
            QCoreApplication::processEvents();
            QCoreApplication::processEvents();
            // QToolBar may retain its previous button-height hint after the
            // buttons hide. It must still stay within one compact control row.
            const int contentHeight = qMax(footer.status->sizeHint().height(),
                                           qMax(footer.apply->sizeHint().height(), footer.cancel->sizeHint().height()));
            const auto margins = footer.widget->layout()->contentsMargins();
            const int limit = contentHeight + margins.top() + margins.bottom() + 8;
            QVERIFY2(bar->height() <= limit, qPrintable(QString("font=%1 width=%2 editing=%3 footer=%4 limit=%5")
                         .arg(pixels).arg(width).arg(editing).arg(bar->height()).arg(limit)));
            QVERIFY(canvas->height() > window.height() / 2);
            QVERIFY(!footer.status->hasHeightForWidth());
            QVERIFY(!footer.widget->hasHeightForWidth());
            QCOMPARE(footer.status->text().contains(tr("화면")), true);
        }
        footer.apply->show();
        footer.cancel->show();
        QTest::mouseClick(footer.apply, Qt::LeftButton);
        QTest::mouseClick(footer.cancel, Qt::LeftButton);
        QCOMPARE(applied, 1);
        QCOMPARE(cancelled, 1);
    }
}

void WorkspaceTests::koreanFontResourcesAndWeight() {
    for (int pixels : {12, 14, 20}) {
        const auto font = WorkspaceAppearance::font("noto-sans-kr", pixels);
        QCOMPARE(font.family(), QString("Noto Sans KR"));
        QCOMPARE(font.weight(), QFont::Normal);
        const auto raw = QRawFont::fromFont(font);
        for (uint glyph : {uint('A'), uint('0'), uint(0xd55c), uint(0xae00), uint(0xac00)})
            QVERIFY(raw.supportsCharacter(glyph));
    }
    QFile license(":/res/fonts/LICENSE-NotoSansKR.txt");
    QVERIFY(license.open(QIODevice::ReadOnly));
    QVERIFY(license.readAll().contains("SIL OPEN FONT LICENSE"));
}

void WorkspaceTests::wrappedControlsRetainInteraction() {
    QWidget root;
    const auto font = WorkspaceAppearance::font("noto-sans-kr", 20);
    root.setFont(font);
    root.setStyleSheet(WorkspaceAppearance::styleSheet(false, font));
    auto* layout = new QVBoxLayout(&root);
    auto* checkbox = new WorkspaceCheckBox(tr("마우스가 있는 화면으로 키보드 자동 전환"));
    layout->addWidget(checkbox);
    auto* content = WorkspaceControls::disclosure(tr("연결 대상 · 원격 앱 · 다른 화면 설정"), layout);
    content->addWidget(WorkspaceControls::note(tr("펼쳐진 내용")));
    auto* toggle = root.findChild<QPushButton*>("disclosure");
    QVERIFY(toggle);
    QSignalSpy toggled(checkbox, &QCheckBox::toggled);
    root.resize(240, 300);
    root.show();
    QCoreApplication::processEvents();
    QVERIFY(checkbox->height() > checkbox->fontMetrics().height());
    QTest::mouseClick(checkbox, Qt::LeftButton, Qt::NoModifier, QPoint(checkbox->width() - 8, checkbox->height() - 8));
    QVERIFY(checkbox->isChecked());
    QCOMPARE(toggled.count(), 1);
    QVERIFY(!content->parentWidget()->isVisible());
    QTest::mouseClick(toggle, Qt::LeftButton);
    QVERIFY(content->parentWidget()->isVisible());
    QTest::mouseClick(toggle, Qt::LeftButton);
    QVERIFY(!content->parentWidget()->isVisible());
}

void WorkspaceTests::inspectorControlsFitNarrowWidths() {
    const QJsonObject options{{"resolution", "2560x1440"}, {"fps", "30"}, {"bitrate", "15000"},
                             {"video-codec", "auto"}, {"video-decoder", "hardware"}, {"packet-size", "1392"}};
    const auto previews = qEnvironmentVariable("MOONLIGHT_APPEARANCE_PREVIEW_DIR");
    for (bool dark : {false, true}) for (int pixels : {12, 14, 20}) for (int width : {240, 320, 440}) {
        QScrollArea scroll;
        const auto font = WorkspaceAppearance::font("noto-sans-kr", pixels);
        scroll.setFont(font);
        scroll.setPalette(WorkspaceAppearance::palette(dark));
        scroll.setStyleSheet(WorkspaceAppearance::styleSheet(dark, font));
        scroll.setWidgetResizable(true);
        scroll.setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
        auto* page = new QWidget;
        auto* layout = new QVBoxLayout(page);
        layout->setContentsMargins(12, 12, 12, 12);
        auto* heading = WorkspaceControls::note(tr("화면별 설정 · 실제 제품 컴포넌트"));
        layout->addWidget(heading);
        auto* actions = new QVBoxLayout;
        WorkspaceControls::button(tr("변경 적용 후 연결"), actions, [] {});
        WorkspaceControls::button(tr("연결 해제"), actions, [] {});
        layout->addLayout(actions);
        auto* checkbox = new WorkspaceCheckBox(tr("마우스가 있는 화면으로 키보드 자동 전환"));
        layout->addWidget(checkbox);
        auto* combo = new WorkspaceComboBox;
        combo->addItem(tr("긴 이름의 원격 호스트 · Win10-NineFresh · 바탕화면"));
        layout->addWidget(combo);
        QMap<QString, WorkspaceControls::OptionControl*> controls;
        for (const auto& key : WorkspaceState::optionKeys()) {
            auto* control = new WorkspaceControls::OptionControl(key, options[key].toString("true"), false, true, [] {});
            controls[key] = control;
            layout->addWidget(control);
        }
        auto* disclosure = WorkspaceControls::disclosure(tr("연결 대상 · 원격 앱 · 다른 화면 설정"), layout, true);
        disclosure->addWidget(WorkspaceControls::note(tr("설정 내용이 패널 너비에 맞춰 줄바꿈됩니다.")));
        scroll.setWidget(page);
        scroll.resize(width, 720);
        scroll.show();
        QCoreApplication::processEvents();
        QCoreApplication::processEvents();
        const auto context = QString("theme=%1 font=%2 width=%3 page=%4 viewport=%5")
                                 .arg(dark).arg(pixels).arg(width).arg(page->width()).arg(scroll.viewport()->width()).toUtf8();
        QCOMPARE(scroll.width(), width);
        QVERIFY2(page->width() <= scroll.viewport()->width(), context.constData());
        QCOMPARE(scroll.horizontalScrollBar()->maximum(), 0);
        for (auto* widget : page->findChildren<QWidget*>()) {
            if (widget->isVisible() && widget->hasHeightForWidth())
                QVERIFY2(widget->height() >= widget->heightForWidth(widget->width()),
                         qPrintable(QString::fromUtf8(context) + " " + widget->metaObject()->className() +
                                    QString(" actual=%1 required=%2").arg(widget->height()).arg(widget->heightForWidth(widget->width()))));
        }
        QCOMPARE(controls["resolution"]->value(), QString("2560x1440"));
        QCOMPARE(controls["bitrate"]->value(), QString("15000"));
        QVERIFY(controls["bitrate"]->inherited());
        if (!previews.isEmpty() && pixels == 14 && width == 320) {
            QVERIFY(QDir().mkpath(previews));
            QVERIFY(scroll.grab().save(previews + (dark ? "/inspector-dark.png" : "/inspector-light.png")));
        }
    }
}

void WorkspaceTests::appearanceContrastAndPalette() {
    auto luminance = [](const QString& hex) {
        const QColor color(hex);
        auto linear = [](double value) { return value <= 0.04045 ? value / 12.92 : std::pow((value + 0.055) / 1.055, 2.4); };
        return 0.2126 * linear(color.redF()) + 0.7152 * linear(color.greenF()) + 0.0722 * linear(color.blueF());
    };
    auto contrast = [&](const QString& a, const QString& b) {
        const double x = luminance(a), y = luminance(b);
        return (qMax(x, y) + 0.05) / (qMin(x, y) + 0.05);
    };
    for (bool dark : {false, true}) {
        const auto c = WorkspaceAppearance::colors(dark);
        for (const auto& background : {c.background, c.surface, c.field}) {
            QVERIFY(contrast(c.text, background) >= 4.5);
            QVERIFY(contrast(c.muted, background) >= 4.5);
        }
        QVERIFY(contrast(c.controlBorder, c.field) >= 3.0);
        QVERIFY(contrast(c.onAccent, c.accent) >= 4.5);
        const auto palette = WorkspaceAppearance::palette(dark);
        QCOMPARE(palette.color(QPalette::Base), QColor(c.field));
        QCOMPARE(palette.color(QPalette::HighlightedText), QColor(c.onAccent));
        const auto sheet = WorkspaceAppearance::styleSheet(dark, WorkspaceAppearance::font("pretendard", 14));
        QVERIFY(!QRegularExpression("%[0-9]+").match(sheet).hasMatch());
        QVERIFY(sheet.contains(dark ? "workspace-check-dark.svg" : "workspace-check-light.svg"));
    }
    QVERIFY(WorkspaceAppearance::isDark("dark"));
    QVERIFY(!WorkspaceAppearance::isDark("light"));
}

void WorkspaceTests::appearanceFontResources() {
    const auto font = WorkspaceAppearance::font("pretendard", 14);
    QCOMPARE(font.family(), QString("Pretendard"));
    QCOMPARE(font.weight(), QFont::Normal);
    const auto raw = QRawFont::fromFont(font);
    QVERIFY(raw.isValid());
    for (uint glyph : {uint('A'), uint('0'), uint(0xd55c), uint(0xae00)})
        QVERIFY(raw.supportsCharacter(glyph));
    QCOMPARE(WorkspaceAppearance::font("pretendard", 2).pixelSize(), 12);
    QCOMPARE(WorkspaceAppearance::font("pretendard", 99).pixelSize(), 20);
    QCOMPARE(WorkspaceAppearance::font("system", 16).family(), QApplication::font().family());
    QFile license(":/res/fonts/LICENSE-Pretendard.txt");
    QVERIFY(license.open(QIODevice::ReadOnly));
    QVERIFY(license.readAll().contains("SIL OPEN FONT LICENSE"));
}

void WorkspaceTests::renderAppearancePreviews() {
    const auto directory = qEnvironmentVariable("MOONLIGHT_APPEARANCE_PREVIEW_DIR");
    if (directory.isEmpty())
        QSKIP("Component previews are generated only on request.");
    QVERIFY(QDir().mkpath(directory));
    for (bool dark : {false, true}) {
        QMainWindow window;
        const auto font = WorkspaceAppearance::font("pretendard", 14);
        window.setFont(font);
        window.setPalette(WorkspaceAppearance::palette(dark));
        window.setStyleSheet(WorkspaceAppearance::styleSheet(dark, font));
        auto* body = new QWidget;
        auto* row = new QHBoxLayout(body);
        row->setContentsMargins(16, 16, 16, 16);
        row->setSpacing(20);
        window.setCentralWidget(body);
        auto* sidebar = new QWidget;
        sidebar->setObjectName("sidebar");
        sidebar->setFixedWidth(220);
        auto* hosts = new QVBoxLayout(sidebar);
        auto* brand = new QLabel("Selene"); brand->setObjectName("brand"); hosts->addWidget(brand);
        auto* heading = new QLabel(tr("연결 대상")); heading->setObjectName("section"); hosts->addWidget(heading);
        auto* list = new QListWidget;
        list->addItems({"Win10-Clean\n● 연결 가능", "Win10-NineFresh\n● 연결 가능", "RockyLinux-9.7\n○ 오프라인"});
        list->setCurrentRow(0);
        hosts->addWidget(list);
        auto* connect = new QPushButton(tr("선택 화면에 연결")); connect->setObjectName("primary"); hosts->addWidget(connect);
        hosts->addWidget(new QPushButton(tr("＋ 호스트 추가")));
        row->addWidget(sidebar);
        auto* canvas = new QVBoxLayout;
        auto* top = new QHBoxLayout;
        top->addWidget(new QPushButton(tr("화면 배치 편집")));
        top->addWidget(new QPushButton(tr("프리셋")));
        top->addStretch();
        canvas->addLayout(top);
        auto* grid = new QGridLayout;
        grid->setSpacing(12);
        for (int i = 0; i < 4; ++i) {
            auto* pane = new QFrame;
            pane->setObjectName("pane"); pane->setProperty("selected", i == 0);
            auto* box = new QVBoxLayout(pane);
            auto* title = new QPushButton(tr("화면 %1 · %2").arg(i + 1).arg(i < 2 ? "Win10" : tr("대상 없음")));
            title->setObjectName("paneTitle"); box->addWidget(title);
            auto* status = new QLabel(i < 2 ? tr("연결 화면") : tr("호스트를 선택하세요"));
            status->setAlignment(Qt::AlignCenter); box->addWidget(status, 1);
            auto* details = new QLabel("1280 × 720 · 30 FPS · 15 Mbps"); details->setObjectName("muted"); box->addWidget(details);
            grid->addWidget(pane, i / 2, i % 2);
        }
        canvas->addLayout(grid, 1);
        row->addLayout(canvas, 1);
        auto* panel = new QWidget; panel->setObjectName("inspector"); panel->setFixedWidth(300);
        auto* settings = new QVBoxLayout(panel); settings->setSpacing(14);
        auto* title = new QLabel(tr("화면 1 · 송출 설정")); title->setObjectName("section"); settings->addWidget(title);
        auto* tabs = new QTabBar; tabs->addTab(tr("화면별 설정")); tabs->addTab(tr("공통 설정")); settings->addWidget(tabs);
        settings->addWidget(new QLabel(tr("요청 해상도")));
        auto* resolution = new QComboBox; resolution->addItems({"1280 × 720", "1920 × 1080", "2560 × 1440"}); settings->addWidget(resolution);
        settings->addWidget(new QLabel(tr("비트레이트")));
        auto* bitrate = new QSpinBox; bitrate->setRange(1, 500); bitrate->setValue(15); bitrate->setSuffix(" Mbps"); settings->addWidget(bitrate);
        auto* slider = new QSlider(Qt::Horizontal); slider->setValue(40); settings->addWidget(slider);
        auto* inherit = new QCheckBox(tr("공통값 사용")); inherit->setChecked(true); settings->addWidget(inherit);
        auto* disabled = new QLineEdit(tr("공통 설정을 따릅니다")); disabled->setEnabled(false); settings->addWidget(disabled);
        auto* control = new QCheckBox(tr("관리 패널 고정")); settings->addWidget(control);
        auto* help = new QLabel(tr("색상만이 아니라 테두리와 선택 표시로\n현재 조작 대상을 구분합니다.")); help->setObjectName("muted"); settings->addWidget(help);
        settings->addStretch();
        auto* apply = new QPushButton(tr("변경 사항 적용")); apply->setObjectName("primary"); settings->addWidget(apply);
        settings->addWidget(new QPushButton(tr("변경 취소")));
        row->addWidget(panel);
        window.resize(1280, 760);
        window.show();
        QCoreApplication::processEvents();
        QVERIFY(window.grab().save(directory + (dark ? "/dark.png" : "/light.png")));
    }
}

void WorkspaceTests::layoutTemplatePoolKeepsDraggedOrderAndHiddenSettings() {
    auto state = presetFixture();
    const auto original = state["panes"].toArray();
    state["layout"] = state["presets"].toArray()[0].toObject()["layout"];
    auto moved = WorkspaceState::swapPanePositions(state, "a", "b");
    const auto pool = WorkspaceState::panesInLayoutOrder(moved);
    QCOMPARE(pool.size(), 3);
    QCOMPARE(pool[0], original[1]);
    QCOMPARE(pool[1], original[0]);
    QCOMPARE(pool[2], original[2]);
    QCOMPARE(moved["panes"].toArray(), original);
    moved["panes"] = pool; // Templates may change array order, never pane identity/settings.
    QCOMPARE(WorkspaceState::panesInLayoutOrder(moved), pool);
    const auto visible = WorkspaceState::leafIds(moved["layout"].toObject());
    QCOMPARE(visible, (QStringList{"b", "a"}));
    QVERIFY(WorkspaceState::validate(moved).isEmpty());
}

void WorkspaceTests::paneSwapPreservesSettingsGeometryAndPresetSave() {
    auto state = presetFixture();
    auto panesWithSettings = state["panes"].toArray();
    auto tunedPane = panesWithSettings[0].toObject();
    tunedPane["overrides"] = QJsonObject{{"fps", "60"}, {"bitrate", "18000"}, {"resolution", "2560x1440"}};
    panesWithSettings[0] = tunedPane;
    state["panes"] = panesWithSettings;
    state["layout"] = QJsonObject{{"direction", "horizontal"}, {"sizes", QJsonArray{3, 7}},
        {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"direction", "vertical"},
            {"sizes", QJsonArray{1, 2}}, {"children", QJsonArray{QJsonObject{{"pane", "b"}}, QJsonObject{{"pane", "c"}}}}}}}};
    QVERIFY(WorkspaceState::validate(state).isEmpty());
    const auto moved = WorkspaceState::swapPanePositions(state, "a", "c");
    QCOMPARE(WorkspaceState::leafIds(moved["layout"].toObject()), (QStringList{"c", "b", "a"}));
    auto withoutLayout = moved;
    withoutLayout["layout"] = state["layout"];
    QCOMPARE(withoutLayout, state);
    QCOMPARE(moved["layout"].toObject()["sizes"], state["layout"].toObject()["sizes"]);
    QCOMPARE(moved["layout"].toObject()["children"].toArray()[1].toObject()["sizes"], QJsonValue(QJsonArray{1, 2}));
    const auto panes = state["panes"].toArray();
    for (const auto& pane : panes)
        QCOMPARE(WorkspaceState::connectionKey(pane.toObject(), moved["defaults"].toObject()),
                 WorkspaceState::connectionKey(pane.toObject(), state["defaults"].toObject()));
    QVERIFY(WorkspaceState::validate(moved).isEmpty());
    QCOMPARE(WorkspaceState::swapPanePositions(moved, "a", "c"), state);
    auto preset = state["presets"].toArray()[0].toObject();
    preset["layout"] = moved["layout"];
    preset["panes"] = moved["panes"];
    auto saved = moved;
    saved["presets"] = QJsonArray{preset};
    QCOMPARE(WorkspaceState::presetState(saved, "two")["layout"], moved["layout"]);
}

void WorkspaceTests::paneSwapIntoBlankKeepsBlankAtSourceAndRejectsStaleIds() {
    auto state = presetFixture();
    auto panes = state["panes"].toArray();
    auto blank = panes[1].toObject();
    blank["host"] = "";
    blank["overrides"] = QJsonObject{{"fps", "60"}};
    panes[1] = blank;
    state["panes"] = panes;
    const auto moved = WorkspaceState::swapPanePositions(state, "a", "b");
    QCOMPARE(WorkspaceState::leafIds(moved["layout"].toObject()), (QStringList{"b", "a", "c"}));
    QCOMPARE(moved["panes"], state["panes"]);
    QCOMPARE(WorkspaceState::swapPanePositions(state, "a", "missing"), state);
    QCOMPARE(WorkspaceState::swapPanePositions(state, "a", "a"), state);
    QCOMPARE(WorkspaceState::swapPanePositions(state, {}, "b"), state);
    state["layout"] = QJsonObject{{"pane", "a"}};
    QCOMPARE(WorkspaceState::swapPanePositions(state, "a", "b"), state);
}

void WorkspaceTests::paneWidgetSwapPreservesNativeChildrenAndProportions() {
    QWidget owner;
    WorkspaceSplitter root(Qt::Horizontal);
    root.setParent(&owner);
    auto* row = new WorkspaceSplitter(Qt::Vertical);
    auto* a = new QWidget;
    auto* b = new QWidget;
    auto* c = new QWidget;
    root.addWidget(a);
    root.addWidget(row);
    row->addWidget(b);
    row->addWidget(c);
    auto* native = new QWidget(a);
    native->setAttribute(Qt::WA_NativeWindow);
    native->setGeometry(0, 0, 30, 30);
    const auto nativeId = native->winId();
    WorkspaceSplitter::setProportions(&root, {3, 7});
    WorkspaceSplitter::setProportions(row, {2, 5});
    owner.resize(900, 700);
    root.resize(900, 700);
    owner.show();
    QTest::qWait(20);
    const auto rootSizes = root.sizes();
    const auto rowSizes = row->sizes();
    for (int i = 0; i < 10; ++i) {
        QVERIFY(WorkspaceSplitter::swapPaneWidgets(a, c));
        QCoreApplication::processEvents();
        QCOMPARE(root.widget(0), c);
        QCOMPARE(row->widget(1), a);
        QCOMPARE(native->parentWidget(), a);
        QCOMPARE(native->winId(), nativeId);
        QCOMPARE(root.sizes(), rootSizes);
        QCOMPARE(row->sizes(), rowSizes);
        QVERIFY(WorkspaceSplitter::swapPaneWidgets(a, c));
        QCoreApplication::processEvents();
    }
    QVERIFY(WorkspaceSplitter::swapPaneWidgets(b, c));
    QCOMPARE(row->widget(0), c);
    QCOMPARE(row->widget(1), b);
    QCOMPARE(WorkspaceSplitter::proportions(row), (QList<int>{2, 5}));
    QVERIFY(!WorkspaceSplitter::swapPaneWidgets(b, b));
    QVERIFY(!WorkspaceSplitter::swapPaneWidgets(nullptr, b));
}

void WorkspaceTests::paneDropRequiresEditingAndSameWorkspace() {
    QWidget owner;
    QWidget other;
    QWidget target(&owner);
    WorkspacePaneDrag drag(&owner), foreign(&other);
    drag.attach(&target, "b", &target);
    bool editing = true;
    int calls = 0;
    drag.enabled = [&] { return editing; };
    drag.canDrop = [](const QString& a, const QString& b) { return a == "a" && b == "b"; };
    drag.dropped = [&](const QString& a, const QString& b) { QCOMPARE(a, QString("a")); QCOMPARE(b, QString("b")); ++calls; };
    auto send = [&](const QMimeData* mime, bool drop) {
        QDragEnterEvent enter(QPoint(5, 5), Qt::MoveAction, mime, Qt::LeftButton, Qt::NoModifier);
        QApplication::sendEvent(&target, &enter);
        if (drop && enter.isAccepted()) {
            QDropEvent event(QPointF(5, 5), Qt::MoveAction, mime, Qt::LeftButton, Qt::NoModifier);
            QApplication::sendEvent(&target, &event);
            return event.isAccepted();
        }
        return enter.isAccepted();
    };
    const QScopedPointer<QMimeData> valid(drag.mimeFor("a")), outside(foreign.mimeFor("a")), self(drag.mimeFor("b"));
    QVERIFY(!send(outside.data(), true));
    QVERIFY(!send(self.data(), true));
    editing = false;
    QVERIFY(!send(valid.data(), true));
    editing = true;
    QVERIFY(send(valid.data(), false));
    QVERIFY(target.property("dropTarget").toBool());
    QDragLeaveEvent leave;
    QApplication::sendEvent(&target, &leave);
    QVERIFY(!target.property("dropTarget").toBool());
    QCOMPARE(calls, 0);
    QVERIFY(send(valid.data(), true));
    QCoreApplication::processEvents();
    QCOMPARE(calls, 1);
    QVERIFY(!target.property("dropTarget").toBool());
    QVERIFY(send(valid.data(), true));
    editing = false; // Ending edit mode before deferred delivery cancels the drop.
    QCoreApplication::processEvents();
    QCOMPARE(calls, 1);
}

void WorkspaceTests::hiddenPaneCleanupPreservesVisibleSettingsAndPresets() {
    auto state = presetFixture();
    auto presets = state["presets"].toArray();
    auto preset = presets[0].toObject();
    preset["panes"] = state["panes"];
    presets[0] = preset;
    state["presets"] = presets;
    state["layout"] = preset["layout"];
    state["activePreset"] = "two";
    QVERIFY(WorkspaceState::validate(state).isEmpty());
    const auto cleaned = WorkspaceState::withoutHiddenPanes(state);
    QCOMPARE(cleaned["panes"].toArray().size(), 2);
    QCOMPARE(cleaned["panes"].toArray()[0], state["panes"].toArray()[0]);
    QCOMPARE(cleaned["panes"].toArray()[1], state["panes"].toArray()[1]);
    auto expected = state;
    expected["panes"] = QJsonArray{state["panes"].toArray()[0], state["panes"].toArray()[1]};
    QCOMPARE(cleaned, expected);
    QVERIFY(WorkspaceState::validate(cleaned).isEmpty());
    QCOMPARE(WorkspaceState::withoutHiddenPanes(cleaned), cleaned);
    QVERIFY(!WorkspaceState::presetState(cleaned, "two").isEmpty());
}

void WorkspaceTests::presetDeletionKeepsCurrentConnectionsAndOtherShortcuts() {
    auto state = presetFixture();
    auto presets = state["presets"].toArray();
    auto other = presets[0].toObject();
    other["id"] = "other";
    other["shortcut"] = "Ctrl+Alt+3";
    presets.append(other);
    state["presets"] = presets;
    state["activePreset"] = "two";
    const auto deleted = WorkspaceState::withoutPreset(state, "two");
    auto expected = state;
    expected["presets"] = QJsonArray{other};
    expected.remove("activePreset");
    QCOMPARE(deleted, expected);
    QVERIFY(WorkspaceState::validate(deleted).isEmpty());
    QVERIFY(WorkspaceState::presetState(deleted, "two").isEmpty());
    QCOMPARE(WorkspaceState::withoutPreset(state, "missing"), state);
    QCOMPARE(WorkspaceState::withoutPreset(state, {}), state);
    QCOMPARE(WorkspaceState::withoutPreset(deleted, "two"), deleted);
    QCOMPARE(WorkspaceState::withoutPreset(deleted, "other")["presets"].toArray().size(), 0);
}

void WorkspaceTests::captureLossReleasesEverySentMouseButton() {
    MouseButtonState buttons;
    QVector<int> released;
    for (int button = 1; button <= 5; ++button) {
        QVERIFY(buttons.update(button, true));
        QVERIFY(!buttons.update(button, true));
    }
    QVERIFY(buttons.update(3, false));
    buttons.releaseAll([&](int button) { released.append(button); });
    QCOMPARE(released, (QVector<int>{1, 2, 4, 5}));
    buttons.releaseAll([&](int button) { released.append(button); });
    QCOMPARE(released.size(), 4);
    QVERIFY(!buttons.update(1, false)); // A late physical release cannot reach another host.
    QVERIFY(buttons.update(1, true)); // A new capture can start a fresh drag.
}

void WorkspaceTests::queuedActivationIsDeniedInsideAModalDialog() {
    QWidget editor;
    QPointer<QWidget> owner = new QWidget(&editor);
    QDialog dialog(owner);
    WorkspaceInputBuffer<int> input;
    const auto request = input.begin();
    input.append(1);
    bool blocked = false;
    QTimer::singleShot(0, &dialog, [&] {
        blocked = workspaceModalBlocksInput();
        const auto events = input.confirm(request, !blocked);
        QVERIFY(events.has_value());
        QVERIFY(events->isEmpty());
        if (!blocked) delete owner.data();
        dialog.accept();
    });
    dialog.exec();
    QVERIFY(blocked);
    QVERIFY(owner);
    QVERIFY(!input.pending());
    QVERIFY(!workspaceModalBlocksInput());
}

void WorkspaceTests::recoveryTimingValidatesAndRestartsOnlyWhenNeeded() {
    auto profile = presetFixture();
    const auto pane = profile["panes"].toArray()[0].toObject();
    const auto defaults = profile["defaults"].toObject();
    QVERIFY(WorkspaceState::validate(profile).isEmpty()); // Older profiles use the documented defaults.
    QCOMPARE(WorkspaceState::connectionKey(pane, defaults), WorkspaceState::connectionKey(pane, defaults, 3));
    QVERIFY(WorkspaceState::connectionKey(pane, defaults, 3) != WorkspaceState::connectionKey(pane, defaults, 10));
    for (int value : {1, 3, 10, 60}) {
        profile["connectionTimeoutSeconds"] = value;
        QVERIFY(WorkspaceState::validate(profile).isEmpty());
        QCOMPARE(WorkspaceState::presetState(profile, "two")["connectionTimeoutSeconds"], profile["connectionTimeoutSeconds"]);
    }
    for (const auto& value : QJsonArray{0, -1, 61, 1.5, "3", true}) {
        profile["connectionTimeoutSeconds"] = value;
        QVERIFY(!WorkspaceState::validate(profile).isEmpty());
    }
}

void WorkspaceTests::reconnectSurvivesSessionRestartAndHonorsCancellation() {
    WorkspaceReconnect retry;
    QCOMPARE(retry.disconnected(true, true, false), quint64(0)); // Never connected: do not loop on bad setup.
    retry.connected();
    const auto logout = retry.disconnected(true, true, false);
    QVERIFY(logout != 0); QVERIFY(retry.pending());
    QVERIFY(retry.current(logout)); // A readiness response can reconnect immediately, without a delay timer.
    QVERIFY(retry.consume(logout)); QVERIFY(!retry.consume(logout));
    const auto unavailable = retry.disconnected(true, true, false);
    QVERIFY(unavailable != 0); // Host not ready yet: retain reconnection intent.
    retry.cancel();
    QVERIFY(!retry.current(unavailable)); // Late probe results cannot revive a canceled connection.
    QVERIFY(!retry.consume(unavailable));
    retry.connected();
    QCOMPARE(retry.disconnected(true, true, true), quint64(0)); // Explicit stop.
    QCOMPARE(retry.disconnected(false, true, false), quint64(0));
    QCOMPARE(retry.disconnected(true, false, false), quint64(0));
    const auto stale = retry.disconnected(true, true, false);
    retry.connected();
    QVERIFY(!retry.consume(stale));
    auto profile = presetFixture();
    profile["autoReconnect"] = true;
    profile["reconnectDelaySeconds"] = 3;
    QVERIFY(WorkspaceState::validate(profile).isEmpty());
    QCOMPARE(WorkspaceState::presetState(profile, "two")["autoReconnect"], profile["autoReconnect"]);
    QCOMPARE(WorkspaceState::presetState(profile, "two")["reconnectDelaySeconds"], profile["reconnectDelaySeconds"]);
    profile["reconnectDelaySeconds"] = 0;
    QVERIFY(!WorkspaceState::validate(profile).isEmpty());
}

void WorkspaceTests::systemKeyCaptureLeavesOrdinaryAndSecureKeysAlone() {
    QVERIFY(workspaceSystemKey(Qt::Key_Meta, false, false));
    QVERIFY(workspaceSystemKey(Qt::Key_Tab, true, false));
    QVERIFY(workspaceSystemKey(Qt::Key_F4, true, false));
    QVERIFY(workspaceSystemKey(Qt::Key_Escape, false, true));
    QVERIFY(!workspaceSystemKey(Qt::Key_Tab, false, false));
    QVERIFY(!workspaceSystemKey(Qt::Key_A, true, true));
    QVERIFY(!workspaceSystemKey(Qt::Key_Delete, true, true));
}

void WorkspaceTests::hostKeyActionsNeverReachRemote() {
    WorkspaceKeyboard<int> keyboard;
    keyboard.presets = {"a", "b"};
    auto result = keyboard.process(Qt::Key_F12, 0, true, false, 1);
    QCOMPARE(result.action, QString("hint")); QVERIFY(result.remote.isEmpty());
    result = keyboard.process(Qt::Key_2, 0, true, false, 2);
    QCOMPARE(result.action, QString("preset:b")); QVERIFY(result.remote.isEmpty());
    result = keyboard.process(Qt::Key_2, 0, true, true, 3);
    QVERIFY(result.action.isEmpty()); QVERIFY(result.remote.isEmpty());
    QVERIFY(keyboard.process(Qt::Key_F12, 0, false, false, 4).remote.isEmpty());
    QVERIFY(keyboard.process(Qt::Key_2, 0, false, false, 5).remote.isEmpty());
    QVERIFY(!keyboard.held());
    QCOMPARE(keyboard.process(Qt::Key_A, 0, true, false, 6).remote, QVector<int>{6});
}

void WorkspaceTests::directShortcutConsumesItsModifiers() {
    WorkspaceKeyboard<int> keyboard;
    keyboard.bindings["preset:a"] = "Ctrl+Alt+1";
    QVERIFY(keyboard.process(Qt::Key_Control, Qt::CTRL, true, false, 1).remote.isEmpty());
    QVERIFY(keyboard.process(Qt::Key_Alt, Qt::CTRL | Qt::ALT, true, false, 2).remote.isEmpty());
    const auto result = keyboard.process(Qt::Key_1, Qt::CTRL | Qt::ALT, true, false, 3);
    QCOMPARE(result.action, QString("preset:a")); QVERIFY(result.remote.isEmpty());
    QVERIFY(keyboard.process(Qt::Key_1, Qt::CTRL | Qt::ALT, false, false, 4).remote.isEmpty());
    QVERIFY(keyboard.process(Qt::Key_Control, Qt::ALT, false, false, 5).remote.isEmpty());
    QVERIFY(keyboard.process(Qt::Key_Alt, 0, false, false, 6).remote.isEmpty());
    QVERIFY(!keyboard.held()); QVERIFY(keyboard.flush().isEmpty());
}

void WorkspaceTests::unmatchedShortcutReplaysInOrder() {
    WorkspaceKeyboard<int> keyboard;
    keyboard.bindings["menu"] = "Ctrl+Alt+Shift+M";
    QVERIFY(keyboard.process(Qt::Key_Control, Qt::CTRL, true, false, 1).remote.isEmpty());
    QCOMPARE(keyboard.process(Qt::Key_C, Qt::CTRL, true, false, 2).remote, (QVector<int>{1, 2}));
    QCOMPARE(keyboard.process(Qt::Key_C, Qt::CTRL, false, false, 3).remote, QVector<int>{3});
    QCOMPARE(keyboard.process(Qt::Key_Control, 0, false, false, 4).remote, QVector<int>{4});
    keyboard.process(Qt::Key_Control, Qt::CTRL, true, false, 5);
    QCOMPARE(keyboard.process(Qt::Key_Control, 0, false, false, 6).remote, (QVector<int>{5, 6}));
    keyboard.process(Qt::Key_Control, Qt::CTRL, true, false, 7);
    QCOMPARE(keyboard.flush(), QVector<int>{7}); // modifier + mouse click
}

void WorkspaceTests::heldKeysUsePhysicalIdentity() {
    WorkspaceKeyboard<int> keyboard;
    keyboard.process(Qt::Key_Control, Qt::CTRL, true, false, 1, 224);
    keyboard.process(Qt::Key_Control, Qt::CTRL, true, false, 2, 228);
    keyboard.process(Qt::Key_Control, Qt::CTRL, false, false, 3, 224);
    QVERIFY(keyboard.held());
    keyboard.process(Qt::Key_Control, 0, false, false, 4, 228);
    QVERIFY(!keyboard.held());
    keyboard.process(Qt::Key_A, 0, true, false, 5);
    QVERIFY(keyboard.held()); keyboard.reset(); QVERIFY(!keyboard.held());
}

void WorkspaceTests::passNextCanSendHostKeyAndCombination() {
    WorkspaceKeyboard<int> keyboard;
    keyboard.process(Qt::Key_F12, 0, true, false, 1);
    QCOMPARE(keyboard.process(Qt::Key_P, 0, true, false, 2).action, QString("pass"));
    keyboard.passNext();
    QVERIFY(keyboard.process(Qt::Key_P, 0, false, false, 3).remote.isEmpty());
    QVERIFY(keyboard.process(Qt::Key_F12, 0, false, false, 4).remote.isEmpty());
    QCOMPARE(keyboard.process(Qt::Key_F12, 0, true, false, 5).remote, QVector<int>{5});
    QCOMPARE(keyboard.process(Qt::Key_F12, 0, false, false, 6).remote, QVector<int>{6});
    keyboard.bindings["preset:a"] = "Ctrl+Alt+1";
    keyboard.passNext();
    for (auto key : {Qt::Key_Control, Qt::Key_Alt, Qt::Key_1}) {
        const auto result = keyboard.process(key, Qt::CTRL | Qt::ALT, true, false, int(key));
        QVERIFY(result.action.isEmpty()); QCOMPARE(result.remote, QVector<int>{int(key)});
    }
    for (auto key : {Qt::Key_1, Qt::Key_Alt, Qt::Key_Control})
        QCOMPARE(keyboard.process(key, 0, false, false, int(key)).remote, QVector<int>{int(key)});
}

void WorkspaceTests::keyboardSettingsValidateAndSurvivePresets() {
    auto state = presetFixture();
    state["hostKey"] = "F9";
    state["systemKeys"] = "fullscreen";
    state["holdTargetWhileKeysDown"] = false;
    QVERIFY(WorkspaceState::validate(state).isEmpty());
    const auto switched = WorkspaceState::presetState(state, "two");
    QCOMPARE(switched["hostKey"], state["hostKey"]);
    QCOMPARE(switched["systemKeys"], state["systemKeys"]);
    QCOMPARE(switched["holdTargetWhileKeysDown"], state["holdTargetWhileKeysDown"]);
    state["hostKey"] = "Windows"; QVERIFY(!WorkspaceState::validate(state).isEmpty());
    state["hostKey"] = "F9";
    state["menuShortcut"] = "Ctrl+F9"; QVERIFY(!WorkspaceState::validate(state).isEmpty());
    QVERIFY(!WorkspaceState::shortcutError("Meta+E").isEmpty());
    QVERIFY(!WorkspaceState::shortcutError("Alt+F4").isEmpty());
}

void WorkspaceTests::splitterPreservesRatiosAcrossResizes() {
    WorkspaceSplitter split(Qt::Horizontal);
    for (const auto& text : {QString("short"), QString(150, 'X')}) {
        auto* label = new QLabel(text);
        label->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Ignored);
        split.addWidget(label);
    }
    WorkspaceSplitter::setProportions(&split, {1, 1});
    split.resize(800, 500);
    split.show();
    QTest::qWait(20);
    QVERIFY(qAbs(split.sizes()[0] - split.sizes()[1]) <= 1);
    WorkspaceSplitter::setProportions(&split, {3, 1});
    for (int width : {1440, 640, 1920, 800}) {
        split.resize(width, 500);
        QCoreApplication::processEvents();
        QVERIFY(qAbs(split.sizes()[0] - split.sizes()[1] * 3) <= 3);
        QCOMPARE(WorkspaceSplitter::proportions(&split), QList<int>({3, 1}));
    }
    split.hide();
    split.resize(1200, 500);
    split.show();
    QCoreApplication::processEvents();
    QVERIFY(qAbs(split.sizes()[0] - split.sizes()[1] * 3) <= 3);
}

void WorkspaceTests::quadRowsStayAligned() {
    WorkspaceSplitter grid(Qt::Vertical);
    QList<WorkspaceSplitter*> rows;
    for (int i = 0; i < 2; ++i) {
        auto* row = new WorkspaceSplitter(Qt::Horizontal);
        row->addWidget(new QWidget);
        row->addWidget(new QWidget);
        WorkspaceSplitter::setProportions(row, {1, 1});
        grid.addWidget(row);
        rows.append(row);
    }
    grid.setProperty("workspaceGrid", true);
    WorkspaceSplitter::setProportions(&grid, {1, 1});
    grid.resize(1000, 700);
    grid.show();
    QTest::qWait(20);
    for (int width : {640, 1920, 1000}) {
        grid.resize(width, 700);
        QCoreApplication::processEvents();
        QCOMPARE(rows[0]->sizes(), rows[1]->sizes());
        QVERIFY(qAbs(rows[0]->sizes()[0] - rows[0]->sizes()[1]) <= 1);
    }
    WorkspaceSplitter::setProportions(rows[0], {2, 1});
    QCOMPARE(rows[0]->sizes(), rows[1]->sizes());
    // A mouse-driven boundary also updates both rows, before the editor saves.
    rows[1]->setSizes({200, 700});
    QMetaObject::invokeMethod(rows[1], "splitterMoved", Q_ARG(int, 200), Q_ARG(int, 1));
    QCOMPARE(rows[0]->sizes(), rows[1]->sizes());
    QCOMPARE(WorkspaceSplitter::proportions(rows[0]), WorkspaceSplitter::proportions(rows[1]));
}

void WorkspaceTests::verticalEditingCoalescesResizeEvents() {
    WorkspaceSplitter split(Qt::Vertical);
    split.addWidget(new QWidget);
    split.addWidget(new QWidget);
    split.resize(1280, 720);
    WorkspaceSplitter::setProportions(&split, {1, 1});
    split.show();
    QTest::qWait(20);
    QVERIFY(!split.opaqueResize());
    QSignalSpy moved(&split, &QSplitter::splitterMoved);
    for (int i = 0; i < 200; ++i) {
        const int first = i % 2 ? 25 : 75;
        WorkspaceSplitter::setProportions(&split, {first, 100 - first});
        split.resize(1280, i % 2 ? 720 : 900);
        QCoreApplication::processEvents();
        QVERIFY(qAbs(split.sizes()[0] * (100 - first) - split.sizes()[1] * first) <= 100);
    }
    // Deferred layout updates must settle and must not appear as new user drags.
    WorkspaceSplitter::setProportions(&split, {1, 1});
    QTest::qWait(20);
    const auto settled = split.sizes();
    QTest::qWait(20);
    QCOMPARE(split.sizes(), settled);
    QVERIFY(qAbs(settled[0] - settled[1]) <= 1);
    QCOMPARE(moved.count(), 0);
}

void WorkspaceTests::viewModeHasNoDividerGap() {
    WorkspaceSplitter split(Qt::Horizontal);
    split.addWidget(new QWidget);
    split.addWidget(new QWidget);
    split.resize(1280, 720);
    split.show();
    QTest::qWait(20);
    for (bool editing : {true, false, true, false}) {
        WorkspaceSplitter::setEditorVisible(&split, editing);
        QCoreApplication::processEvents();
        QCOMPARE(split.handle(1)->isEnabled(), editing);
        if (!editing) {
            QCOMPARE(split.handle(1)->width(), 0);
            QCOMPARE(split.widget(1)->x(), split.widget(0)->width());
            QCOMPARE(split.widget(0)->width() + split.widget(1)->width(), split.width());
        }
    }
    split.resize(1920, 1080);
    QTest::qWait(20);
    QCOMPARE(split.handle(1)->width(), 0);
    QCOMPARE(split.widget(1)->x(), split.widget(0)->width());
}

void WorkspaceTests::editorRestoresBothDividerOrientations() {
    for (auto orientation : {Qt::Horizontal, Qt::Vertical}) {
        WorkspaceSplitter split(orientation);
        split.addWidget(new QWidget);
        split.addWidget(new QWidget);
        split.resize(960, 640);
        split.show();
        WorkspaceSplitter::setProportions(&split, {2, 3});
        for (bool editing : {false, true, false, true}) {
            WorkspaceSplitter::setEditorVisible(&split, editing);
            QCoreApplication::processEvents();
            auto* handle = split.handle(1);
            QVERIFY(handle->isVisible());
            QCOMPARE(orientation == Qt::Horizontal ? handle->width() : handle->height(), editing ? 12 : 0);
            const int gap = orientation == Qt::Horizontal
                ? split.widget(1)->x() - split.widget(0)->width()
                : split.widget(1)->y() - split.widget(0)->height();
            QCOMPARE(gap, editing ? 12 : 0);
            QCOMPARE(WorkspaceSplitter::proportions(&split), (QList<int>{2, 3}));
        }
    }
}

void WorkspaceTests::activationClickAndKeysKeepOrder() {
    WorkspaceInputBuffer<QString> buffer;
    const auto request = buffer.begin();
    QVERIFY(buffer.append("click down"));
    QVERIFY(buffer.append("click up"));
    QVERIFY(buffer.append("key down"));
    QVERIFY(buffer.append("key up"));
    const auto events = buffer.confirm(request, true);
    QVERIFY(events.has_value());
    QCOMPARE(events->toList(), QStringList({"click down", "click up", "key down", "key up"}));
    QVERIFY(!buffer.pending());
    QVERIFY(!buffer.confirm(request, true).has_value());
}

void WorkspaceTests::staleActivationAndCancellationDoNotReplayInput() {
    WorkspaceInputBuffer<QString> buffer;
    const auto old = buffer.begin();
    buffer.append("old click");
    buffer.cancel(); // Switching to a menu, preset, or layout editor.
    const auto current = buffer.begin();
    buffer.append("current click");
    QVERIFY(!buffer.confirm(old, true).has_value());
    QVERIFY(buffer.pending());
    const auto denied = buffer.confirm(current, false);
    QVERIFY(denied.has_value());
    QVERIFY(denied->isEmpty());
    QVERIFY(!buffer.pending());
    const auto cancelled = buffer.begin();
    buffer.append("must not reach remote desktop");
    buffer.cancel();
    QVERIFY(!buffer.confirm(cancelled, true).has_value());
}

void WorkspaceTests::scrollingDoesNotChangeSettings() {
    ScrollSafeControl<QComboBox> templates;
    templates.addItems({"Choose", "Single", "Quad"});
    templates.setCurrentIndex(2);
    QSignalSpy activated(&templates, QOverload<int>::of(&QComboBox::activated));
    ScrollSafeControl<QSpinBox> fps;
    fps.setRange(10, 480);
    fps.setValue(30);
    ScrollSafeControl<QSlider> ratio(Qt::Horizontal);
    ratio.setRange(10, 90);
    ratio.setValue(50);
    for (auto* control : QList<QWidget*>{&templates, &fps, &ratio}) {
        control->setFocus();
        QWheelEvent wheel(QPointF(5, 5), QPointF(5, 5), QPoint(), QPoint(0, -120), Qt::NoButton, Qt::NoModifier,
                          Qt::NoScrollPhase, false);
        QApplication::sendEvent(control, &wheel);
        QVERIFY(!wheel.isAccepted());
    }
    QCOMPARE(templates.currentIndex(), 2);
    QCOMPARE(activated.count(), 0);
    QCOMPARE(fps.value(), 30);
    QCOMPARE(ratio.value(), 50);
    QTest::keyClick(&templates, Qt::Key_Up);
    QCOMPARE(templates.currentIndex(), 1);
}

void WorkspaceTests::inheritanceRemainsLinked() {
    const QJsonObject defaults{{"fps", "30"}, {"bitrate", "5000"}};
    const QJsonObject overrides{{"fps", "15"}};
    QCOMPARE(WorkspaceState::effective(defaults, overrides)["fps"].toString(), QString("15"));
    auto changed = defaults;
    changed["bitrate"] = "10000";
    QCOMPARE(WorkspaceState::effective(changed, overrides)["bitrate"].toString(), QString("10000"));
    QCOMPARE(overrides.size(), 1);
}

void WorkspaceTests::layoutKeepsConnectionIdentity() {
    auto pane = WorkspaceState::pane();
    pane["host"] = "host-a";
    QJsonObject defaults{{"fps", "30"}};
    const auto key = WorkspaceState::connectionKey(pane, defaults);
    pane["position"] = QJsonObject{{"x", 200}, {"width", 600}};
    QCOMPARE(WorkspaceState::connectionKey(pane, defaults), key);
    pane["host"] = "host-b";
    QVERIFY(WorkspaceState::connectionKey(pane, defaults) != key);
    pane["host"] = "host-a";
    pane["overrides"] = QJsonObject{{"fps", "15"}};
    const auto overridden = WorkspaceState::connectionKey(pane, defaults);
    defaults["fps"] = "60";
    QCOMPARE(WorkspaceState::connectionKey(pane, defaults), overridden);
}

void WorkspaceTests::splitAndHideKeepOtherPanes() {
    QJsonObject tree{{"direction", "horizontal"},
                     {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "b"}}}}};
    const QJsonObject split{{"direction", "vertical"},
                            {"children", QJsonArray{QJsonObject{{"pane", "b"}}, QJsonObject{{"pane", "c"}}}}};
    tree = WorkspaceState::replaceLeaf(tree, "b", split);
    QCOMPARE(WorkspaceState::leafIds(tree), QStringList({"a", "b", "c"}));
    tree = WorkspaceState::removeLeaf(tree, "b");
    QCOMPARE(WorkspaceState::leafIds(tree), QStringList({"a", "c"}));
}

void WorkspaceTests::commandArgumentsAreIndependent() {
    QJsonObject pane{{"host", "host-a"}, {"app", "Desktop"}, {"overrides", QJsonObject{{"fps", "15"}}}};
    const QJsonObject defaults{{"fps", "60"}, {"hdr", "false"}, {"host-display-changes", "true"}};
    const auto args = WorkspaceState::arguments(pane, defaults);
    QCOMPARE(args[args.indexOf("--fps") + 1], QString("15"));
    QVERIFY(args.contains("--no-hdr"));
    QVERIFY(args.contains("--host-display-changes"));
    QVERIFY(args.contains("--no-quit-after"));
    QCOMPARE(defaults["fps"].toString(), QString("60"));
}

void WorkspaceTests::invalidProfilesAreRejected() {
    QVERIFY(!WorkspaceState::validateOptions({{"resolution", "1921x1080"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"fps", "zero"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"fps", "0"}}).isEmpty());
    QVERIFY(WorkspaceState::validateOptions({{"fps", "480"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"hdr", "maybe"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"arbitrary-command", "bad"}}).isEmpty());
    QVERIFY(
        WorkspaceState::validateOptions({{"resolution", "1920x1080"}, {"fps", "30"}, {"bitrate", "10000"}}).isEmpty());
}

void WorkspaceTests::duplicateLayoutReferencesAreRejected() {
    const QJsonObject pane{{"id", "a"}, {"host", "host-a"}, {"overrides", QJsonObject{}}};
    QJsonObject state{
        {"version", 1},
        {"defaults", QJsonObject{}},
        {"panes", QJsonArray{pane}},
        {"layout", QJsonObject{{"direction", "horizontal"},
                               {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "a"}}}}}}};
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
    state["layout"] = QJsonObject{{"pane", "a"}};
    QVERIFY(WorkspaceState::validate(state).isEmpty());
}

namespace {
QJsonObject presetFixture() {
    QJsonObject a{{"id", "a"}, {"host", "host-a"}, {"app", "Desktop"}, {"overrides", QJsonObject{}}};
    auto b = a;
    b["id"] = "b";
    b["host"] = "host-b";
    auto c = a;
    c["id"] = "c";
    c["host"] = "host-c";
    const QJsonObject preset{
        {"id", "two"},
        {"name", "Two"},
        {"shortcut", "Ctrl+Alt+2"},
        {"defaults", QJsonObject{{"bitrate", "10000"}}},
        {"panes", QJsonArray{a, b}},
        {"layout", QJsonObject{{"direction", "horizontal"},
                               {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "b"}}}}}}};
    return {{"version", 1},
            {"menuShortcut", "Ctrl+Alt+Shift+M"},
            {"defaults", QJsonObject{{"fps", "30"}, {"bitrate", "5000"}}},
            {"panes", QJsonArray{a, b, c}},
            {"layout", QJsonObject{{"direction", "vertical"},
                                   {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "b"}},
                                                           QJsonObject{{"pane", "c"}}}}}},
            {"presets", QJsonArray{preset}}};
}
} // namespace
void WorkspaceTests::presetShortcutsValidate() {
    auto state = presetFixture();
    QVERIFY(WorkspaceState::validate(state).isEmpty());
    auto presets = state["presets"].toArray();
    auto p = presets[0].toObject();
    for (const auto& key :
         QStringList{"Ctrl+Alt+Shift+M", "Ctrl+Alt+Shift+F", "Ctrl+K, Ctrl+1", "Shift+A", "Ctrl+PgUp"}) {
        p["shortcut"] = key;
        presets[0] = p;
        state["presets"] = presets;
        QVERIFY2(!WorkspaceState::validate(state).isEmpty(), qPrintable(key));
    }
    p["shortcut"] = "Ctrl+Alt+2";
    presets[0] = p;
    p["id"] = "another";
    presets.append(p);
    state["presets"] = presets;
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
    QVERIFY(WorkspaceState::shortcutError("Ctrl+Alt+F12").isEmpty());
    QVERIFY(WorkspaceState::shortcutError("", true).isEmpty());
}
void WorkspaceTests::invalidPresetDoesNotPassImport() {
    auto state = presetFixture();
    auto presets = state["presets"].toArray();
    auto p = presets[0].toObject();
    p["layout"] = QJsonObject{{"pane", "missing"}};
    presets[0] = p;
    state["presets"] = presets;
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
    state = presetFixture();
    presets = state["presets"].toArray();
    p = presets[0].toObject();
    p["defaults"] = QJsonObject{{"fps", "9999"}};
    presets[0] = p;
    state["presets"] = presets;
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
}
void WorkspaceTests::presetSwitchPreservesIdentityAndHiddenDefaults() {
    auto state = presetFixture();
    state["focusFollowsMouse"] = true;
    const auto result = WorkspaceState::presetState(state, "two");
    QVERIFY(result["focusFollowsMouse"].toBool());
    QCOMPARE(WorkspaceState::leafIds(result["layout"].toObject()), QStringList({"a", "b"}));
    QCOMPARE(result["defaults"].toObject()["fps"].toString(), QString("30"));
    QCOMPARE(result["defaults"].toObject()["bitrate"].toString(), QString("10000"));
    const auto hidden = result["panes"].toArray()[2].toObject();
    QCOMPARE(hidden["id"].toString(), QString("c"));
    QCOMPARE(WorkspaceState::connectionKey(hidden, result["defaults"].toObject()),
             WorkspaceState::connectionKey(state["panes"].toArray()[2].toObject(), state["defaults"].toObject()));
    QVERIFY(WorkspaceState::validate(result).isEmpty());
    QVERIFY(WorkspaceState::presetState(state, "missing").isEmpty());
}
void WorkspaceTests::presetSwitchCanReleaseHiddenPanes() {
    auto state = presetFixture();
    state["presetKeepConnections"] = false;
    const auto result = WorkspaceState::presetState(state, "two");
    QCOMPARE(result["panes"].toArray().size(), 2);
    QVERIFY(WorkspaceState::validate(result).isEmpty());
}
void WorkspaceTests::legacyPresetsGetStableIds() {
    auto state = presetFixture();
    auto presets = state["presets"].toArray();
    auto preset = presets[0].toObject();
    preset.remove("id");
    presets[0] = preset;
    state["presets"] = presets;
    QVERIFY(WorkspaceState::validate(state).isEmpty());
    const auto normalized = WorkspaceState::normalizePresets(state);
    QVERIFY(!normalized["presets"].toArray()[0].toObject()["id"].toString().isEmpty());
    QCOMPARE(WorkspaceState::normalizePresets(normalized), normalized);
}
void WorkspaceTests::resolutionLimitsMatchEditor() {
    QVERIFY(!WorkspaceState::validateOptions({{"resolution", "99998x1080"}}).isEmpty());
    QVERIFY(WorkspaceState::validateOptions({{"resolution", "65534x1080"}}).isEmpty());
}

QTEST_MAIN(WorkspaceTests)
#include "tst_workspace.moc"
