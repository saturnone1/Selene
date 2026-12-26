// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QColor>
#include <QFont>
#include <QFontDatabase>
#include <QPalette>
#include <QString>
#include <QStyleHints>
#include <QApplication>
#include <QMap>

namespace WorkspaceAppearance {
inline QString paneHighlight(bool dark) { return dark ? "#4fffe0" : "#007969"; }
inline QString boundaryHighlight(bool dark) { return dark ? "#ffac47" : "#a94400"; }
inline QString boundaryHover(bool dark) { return dark ? "#855328" : "#ffd5ac"; }
struct Colors {
    QString background, surface, text, muted, line, hover, accent, selection;
    QString field, controlBorder, onAccent, disabled;
};

inline Colors colors(bool dark) {
    return dark ? Colors{"#0c1422", "#152033", "#edf3ff", "#b5c3d8", "#34445e", "#25364e", "#94b8ff", "#253e64",
                         "#0f192a", "#647b9b", "#101c30", "#8e9eb5"}
                : Colors{"#eef2f8", "#ffffff", "#19283c", "#4b5e76", "#cdd7e5", "#e8eef7", "#245cc4", "#e2ecff",
                         "#f7f9fd", "#7e8fa7", "#ffffff", "#5e7088"};
}

inline bool isDark(const QString& theme) {
    if (theme != "system")
        return theme == "dark";
#if QT_VERSION >= QT_VERSION_CHECK(6, 5, 0)
    return QGuiApplication::styleHints()->colorScheme() == Qt::ColorScheme::Dark;
#else
    return QApplication::palette().color(QPalette::Window).lightness() < 128;
#endif
}

inline QFont font(const QString& choice, int pixels) {
    static const QMap<QString, QString> bundled = [] {
        const int regular = QFontDatabase::addApplicationFont(":/res/fonts/Pretendard-Regular.otf");
        QFontDatabase::addApplicationFont(":/res/fonts/Pretendard-SemiBold.otf");
        const int korean = QFontDatabase::addApplicationFont(":/res/fonts/NotoSansKR.ttf");
        return QMap<QString, QString>{{"pretendard", QFontDatabase::applicationFontFamilies(regular).value(0)},
                                       {"noto-sans-kr", QFontDatabase::applicationFontFamilies(korean).value(0)}};
    }();
    QFont result = QApplication::font();
    if (!bundled.value(choice).isEmpty()) {
        result.setFamily(bundled.value(choice));
        result.setWeight(QFont::Normal);
    }
    result.setPixelSize(qBound(12, pixels, 20));
    return result;
}

inline QPalette palette(bool dark) {
    const auto c = colors(dark);
    QPalette result = QApplication::palette();
    result.setColor(QPalette::Window, QColor(c.background));
    result.setColor(QPalette::WindowText, QColor(c.text));
    result.setColor(QPalette::Base, QColor(c.field));
    result.setColor(QPalette::AlternateBase, QColor(c.hover));
    result.setColor(QPalette::Text, QColor(c.text));
    result.setColor(QPalette::Button, QColor(c.surface));
    result.setColor(QPalette::ButtonText, QColor(c.text));
    result.setColor(QPalette::Highlight, QColor(c.accent));
    result.setColor(QPalette::HighlightedText, QColor(c.onAccent));
    result.setColor(QPalette::ToolTipBase, QColor(c.surface));
    result.setColor(QPalette::ToolTipText, QColor(c.text));
    for (auto role : {QPalette::WindowText, QPalette::Text, QPalette::ButtonText})
        result.setColor(QPalette::Disabled, role, QColor(c.disabled));
    return result;
}

inline QString styleSheet(bool dark, const QFont& font) {
    const auto c = colors(dark);
    // Font family names come from Qt, never from an editable stylesheet field.
    QString family = font.family();
    family.replace('\\', "\\\\");
    family.replace('\'', "\\'");
    return QString(R"(
        QMainWindow, QDialog { background:%1; color:%3; }
        QWidget { font-family:'%13'; font-size:%14px; font-weight:400; color:%3; }
        QToolBar { background:%2; border:0; border-bottom:1px solid %5; spacing:8px; padding:10px 14px; }
        QToolBar#workspaceFooter { padding:0; border:0; }
        QPushButton#disclosure { text-align:left; background:transparent; border:0; border-top:1px solid %5; border-radius:0; padding:12px 0; font-weight:600; }
        QPushButton#disclosure:hover { color:%7; }
        QLabel#connectionSummary { color:%4; padding:0 8px; }
        QPushButton, QToolButton { background:%2; border:1px solid %10; border-radius:6px; padding:8px 12px; }
        QPushButton:hover, QToolButton:hover { background:%6; border-color:%7; }
        QPushButton:pressed, QToolButton:pressed, QPushButton[active=true] { background:%8; border-color:%7; }
        QPushButton:focus, QToolButton:focus { border:2px solid %7; padding:7px 11px; }
        QPushButton:disabled, QToolButton:disabled { color:%12; background:%1; border-color:%5; }
        QPushButton#primary, QToolButton#primary { background:%7; color:%11; border-color:%7; font-weight:600; }
        QPushButton#primary:hover, QToolButton#primary:hover { border:2px solid %3; padding:7px 11px; }
        QPushButton#primary:disabled, QToolButton#primary:disabled { background:%6; color:%12; border-color:%5; }
        QLabel#brand { font-size:%16px; font-weight:600; padding-right:12px; }
        QLabel#section { font-size:%17px; font-weight:600; }
        QLabel#muted { color:%4; }
        QWidget#sidebar { background:%2; border-right:1px solid %5; }
        QWidget#inspector { background:%2; }
        QWidget#footer { background:%2; border-top:1px solid %5; }
        QDockWidget { background:%2; border-left:1px solid %5; }
        QScrollArea { border:0; background:%2; }
        QScrollArea>QWidget>QWidget { background:%2; }
        QComboBox, QLineEdit, QSpinBox, QDoubleSpinBox, QKeySequenceEdit { background:%9; border:1px solid %10; border-radius:5px; padding:8px; min-height:20px; selection-background-color:%7; selection-color:%11; }
        QComboBox:focus, QLineEdit:focus, QSpinBox:focus, QDoubleSpinBox:focus, QKeySequenceEdit:focus { border:2px solid %7; padding:7px; }
        QComboBox:disabled, QLineEdit:disabled, QSpinBox:disabled, QDoubleSpinBox:disabled, QKeySequenceEdit:disabled { background:%1; border-color:%5; color:%12; }
        QComboBox { padding-right:28px; }
        QComboBox:focus { padding-right:27px; }
        QComboBox::drop-down { border:0; width:26px; }
        QComboBox::down-arrow { image:url(:/res/workspace-chevron-%15.svg); width:16px; height:16px; }
        QComboBox QAbstractItemView { background:%2; color:%3; border:1px solid %10; selection-background-color:%8; selection-color:%3; outline:0; padding:4px; }
        QSpinBox, QDoubleSpinBox { padding-right:32px; }
        QSpinBox:focus, QDoubleSpinBox:focus { padding-right:31px; }
        QSpinBox::up-button, QDoubleSpinBox::up-button { subcontrol-origin:border; subcontrol-position:top right; width:28px; border-left:1px solid %10; border-bottom:1px solid %10; border-top-right-radius:5px; background:%6; }
        QSpinBox::down-button, QDoubleSpinBox::down-button { subcontrol-origin:border; subcontrol-position:bottom right; width:28px; border-left:1px solid %10; border-bottom-right-radius:5px; background:%6; }
        QSpinBox::up-button:hover, QSpinBox::down-button:hover, QDoubleSpinBox::up-button:hover, QDoubleSpinBox::down-button:hover { background:%8; }
        QSpinBox::up-arrow, QDoubleSpinBox::up-arrow { image:url(:/res/workspace-step-up-%15.svg); width:14px; height:14px; }
        QSpinBox::down-arrow, QDoubleSpinBox::down-arrow { image:url(:/res/workspace-chevron-%15.svg); width:14px; height:14px; }
        QScrollBar:vertical { background:%1; width:10px; margin:0; }
        QScrollBar::handle:vertical { background:%10; border-radius:5px; min-height:30px; }
        QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical { height:0; }
        QScrollBar::add-page:vertical, QScrollBar::sub-page:vertical { background:transparent; }
        QCheckBox { spacing:9px; padding:4px 0; }
        QCheckBox::indicator { width:18px; height:18px; border:1px solid %10; border-radius:4px; background:%9; }
        QCheckBox::indicator:checked { background:%7; border-color:%7; image:url(:/res/workspace-check-%15.svg); }
        QCheckBox::indicator:hover, QCheckBox::indicator:focus { border:2px solid %7; width:16px; height:16px; }
        QCheckBox:disabled { color:%12; }
        QCheckBox::indicator:disabled { background:%1; border-color:%5; }
        QTabWidget::pane { border:0; }
        QTabBar::tab { background:%2; padding:12px 14px; border-bottom:3px solid transparent; color:%4; }
        QTabBar::tab:selected { background:%8; color:%3; border-bottom:3px solid %7; font-weight:600; }
        QTabBar::tab:hover { background:%6; }
        QListWidget { border:0; background:%2; outline:0; }
        QListWidget::item { padding:13px 10px; margin:4px 0; border:1px solid %5; border-radius:6px; }
        QListWidget::item:hover { background:%6; border-color:%10; }
        QListWidget::item:selected { background:%8; color:%3; border:1px solid %7; }
        QTableWidget { background:%2; color:%3; alternate-background-color:%6; gridline-color:%5; border:1px solid %10; selection-background-color:%8; selection-color:%3; }
        QTableWidget::item { padding:8px; }
        QTableWidget::item:selected { background:%8; color:%3; }
        QHeaderView::section { background:%6; color:%3; border:0; border-right:1px solid %5; border-bottom:1px solid %5; padding:8px; font-weight:600; }
        QTableCornerButton::section { background:%6; border:1px solid %5; }
        QFrame#pane { background:%2; border:1px solid %10; padding:2px; border-radius:7px; }
        QFrame#pane[selected=true] { border:3px solid %18; padding:0; }
        QFrame#pane[dropTarget=true] { border:3px solid %19; padding:0; background:%8; }
        QFrame#pane[dropTarget=true] QPushButton#paneTitle { background:%8; color:%3; }
        QFrame#pane[immersive=true] { background:black; border:0; padding:0; border-radius:0; }
        QFrame#pane[immersive=true] QLabel { color:#bac7da; background:transparent; }
        QPushButton#paneTitle { text-align:left; background:%6; border:1px solid %5; border-radius:4px; font-weight:600; padding:8px 10px; }
        QFrame#pane[selected=true] QPushButton#paneTitle { background:%8; border-color:%18; color:%3; }
        QSplitter::handle { background:transparent; }
        QSplitter[layoutEditing=true]::handle { background:%5; border:1px solid %10; border-radius:3px; }
        QSplitter[layoutEditing=true][boundaryHovered=true]::handle { background:%20; border-color:%19; }
        QSplitter[layoutEditing=true][editScope=true]::handle { background:%19; border-color:%19; }
        QWidget#layoutTemplates { background:%2; border-bottom:1px solid %5; }
        QWidget#layoutTools QPushButton { padding:8px 10px; }
        QGroupBox { border:0; border-top:1px solid %5; margin-top:18px; padding-top:18px; font-weight:600; }
        QGroupBox::title { subcontrol-origin:margin; left:0; padding:0 8px 0 0; }
        QSlider::groove:horizontal { height:6px; background:%10; border-radius:3px; }
        QSlider::sub-page:horizontal { background:%7; border-radius:3px; }
        QSlider::handle:horizontal { background:%7; border:2px solid %2; width:16px; margin:-7px 0; border-radius:9px; }
        QSlider#boundaryRatio::groove:horizontal { height:6px; background:%10; border-radius:3px; }
        QSlider#boundaryRatio::sub-page:horizontal { background:%19; border-radius:3px; }
        QSlider#boundaryRatio::handle:horizontal { background:%19; border:2px solid %2; width:16px; margin:-7px 0; border-radius:9px; }
        QSlider#boundaryRatio::sub-page:horizontal:disabled, QSlider#boundaryRatio::handle:horizontal:disabled { background:%10; }
        QMenu { background:%2; color:%3; border:1px solid %10; padding:5px; }
        QMenu::item { padding:9px 26px; border-radius:4px; }
        QMenu::item:selected { background:%8; color:%3; }
        QMenu::item:disabled { color:%12; }
        QMenu::separator { height:1px; background:%5; margin:5px; }
        QToolTip { background:%2; color:%3; border:1px solid %10; padding:6px; }
        QLabel#workspaceToast { background:%2; color:%3; border:1px solid %10; padding:12px 20px; border-radius:8px; }
    )").arg(c.background, c.surface, c.text, c.muted, c.line, c.hover, c.accent, c.selection)
       .arg(c.field, c.controlBorder, c.onAccent, c.disabled)
       .arg(family, QString::number(font.pixelSize()),
             dark ? "dark" : "light")
       .arg(QString::number(font.pixelSize() + 5), QString::number(font.pixelSize() + 2))
       .arg(paneHighlight(dark), boundaryHighlight(dark), boundaryHover(dark));
}
} // namespace WorkspaceAppearance
