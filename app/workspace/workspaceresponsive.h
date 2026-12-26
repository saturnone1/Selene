// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include "scrollsafecontrol.h"
#include <QCheckBox>
#include <QComboBox>
#include <QPushButton>
#include <QStyleOptionButton>
#include <QStyleOptionComboBox>
#include <QStylePainter>
#include <QLabel>
#include <QHelpEvent>
#include <QToolTip>

// A status line must never request extra height when its message becomes long.
// Preserve the full message for accessibility and the tooltip.
class WorkspaceStatusLabel : public QLabel {
  public:
    explicit WorkspaceStatusLabel(const QString& text, QWidget* parent = nullptr) : QLabel(text, parent) {
        setTextFormat(Qt::PlainText);
        setWordWrap(false);
        setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Fixed);
        setMinimumWidth(0);
    }
    QSize sizeHint() const override {
        const auto margins = contentsMargins();
        return {fontMetrics().horizontalAdvance(text().simplified()),
                fontMetrics().height() + margins.top() + margins.bottom() + 2 * margin()};
    }
    QSize minimumSizeHint() const override { return {0, sizeHint().height()}; }
  protected:
    bool event(QEvent* event) override {
        if (event->type() == QEvent::ToolTip) {
            auto* help = static_cast<QHelpEvent*>(event);
            QToolTip::showText(help->globalPos(), text(), this);
            return true;
        }
        return QLabel::event(event);
    }
    void paintEvent(QPaintEvent*) override {
        QStylePainter painter(this);
        QStyleOption option;
        option.initFrom(this);
        painter.drawPrimitive(QStyle::PE_Widget, option);
        style()->drawItemText(&painter, contentsRect(), Qt::AlignLeft | Qt::AlignVCenter | Qt::TextSingleLine,
                              palette(), isEnabled(), fontMetrics().elidedText(text().simplified(), Qt::ElideRight, contentsRect().width()),
                              foregroundRole());
    }
};

// These controls retain their native behavior and accessible text, but report
// height-for-width rather than forcing a narrow inspector wider than its viewport.
class WorkspaceButton : public QPushButton {
  public:
    explicit WorkspaceButton(const QString& text, QWidget* parent = nullptr) : QPushButton(text, parent) {
        auto policy = QSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
        policy.setHeightForWidth(true);
        setSizePolicy(policy);
    }
    QSize minimumSizeHint() const override { return {0, QPushButton::minimumSizeHint().height()}; }
    int heightForWidth(int width) const override {
        QStyleOptionButton option;
        initStyleOption(&option);
        option.rect = QRect(0, 0, qMax(1, width), 100);
        const auto content = style()->subElementRect(QStyle::SE_PushButtonContents, &option, this);
        const auto bounds = fontMetrics().boundingRect(QRect(0, 0, qMax(1, content.width()), 10000), Qt::TextWordWrap, text());
        return qMax(QPushButton::sizeHint().height(), bounds.height() + 100 - content.height());
    }
  protected:
    void paintEvent(QPaintEvent* event) override {
        QStyleOptionButton option;
        initStyleOption(&option);
        const auto content = style()->subElementRect(QStyle::SE_PushButtonContents, &option, this);
        if (!text().contains('\n') && fontMetrics().horizontalAdvance(text()) <= content.width()) {
            QPushButton::paintEvent(event);
            return;
        }
        option.text.clear();
        QStylePainter painter(this);
        painter.drawControl(QStyle::CE_PushButton, option);
        style()->drawItemText(&painter, content, Qt::AlignCenter | Qt::TextWordWrap, option.palette,
                              isEnabled(), text(), QPalette::ButtonText);
    }
};

class WorkspaceCheckBox : public QCheckBox {
  public:
    explicit WorkspaceCheckBox(const QString& text, QWidget* parent = nullptr) : QCheckBox(text, parent) {
        auto policy = QSizePolicy(QSizePolicy::Preferred, QSizePolicy::Preferred);
        policy.setHeightForWidth(true);
        setSizePolicy(policy);
    }
    QSize minimumSizeHint() const override { return {0, QCheckBox::minimumSizeHint().height()}; }
    int heightForWidth(int width) const override {
        QStyleOptionButton option;
        initStyleOption(&option);
        option.rect = QRect(0, 0, qMax(1, width), 100);
        const auto content = style()->subElementRect(QStyle::SE_CheckBoxContents, &option, this);
        const auto bounds = fontMetrics().boundingRect(QRect(0, 0, qMax(1, content.width()), 10000), Qt::TextWordWrap, text());
        return qMax(QCheckBox::sizeHint().height(), bounds.height() + 100 - content.height());
    }
  protected:
    bool hitButton(const QPoint& point) const override { return rect().contains(point); }
    void paintEvent(QPaintEvent*) override {
        QStyleOptionButton option;
        initStyleOption(&option);
        const auto content = style()->subElementRect(QStyle::SE_CheckBoxContents, &option, this);
        option.text.clear();
        QStylePainter painter(this);
        painter.drawControl(QStyle::CE_CheckBox, option);
        style()->drawItemText(&painter, content, Qt::AlignLeft | Qt::AlignVCenter | Qt::TextWordWrap,
                              option.palette, isEnabled(), text(), QPalette::WindowText);
    }
};

class WorkspaceComboBox : public ScrollSafeControl<QComboBox> {
  public:
    explicit WorkspaceComboBox(QWidget* parent = nullptr) : ScrollSafeControl<QComboBox>(parent) {
        setSizeAdjustPolicy(QComboBox::AdjustToMinimumContentsLengthWithIcon);
        setMinimumContentsLength(0);
        setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
        connect(this, QOverload<int>::of(&QComboBox::currentIndexChanged), this,
                [this] { setToolTip(currentText()); });
    }
  protected:
    bool event(QEvent* event) override {
        // Refreshes may intentionally block selection signals or rename the
        // current item in place. Resolve the full tooltip at display time.
        if (event->type() == QEvent::ToolTip)
            setToolTip(currentText());
        return ScrollSafeControl<QComboBox>::event(event);
    }
    void paintEvent(QPaintEvent*) override {
        QStyleOptionComboBox option;
        initStyleOption(&option);
        const auto content = style()->subControlRect(QStyle::CC_ComboBox, &option, QStyle::SC_ComboBoxEditField, this);
        option.currentText = fontMetrics().elidedText(option.currentText, Qt::ElideRight, qMax(0, content.width()));
        QStylePainter painter(this);
        painter.drawComplexControl(QStyle::CC_ComboBox, option);
        painter.drawControl(QStyle::CE_ComboBoxLabel, option);
    }
};
