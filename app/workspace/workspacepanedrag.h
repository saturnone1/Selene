// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QApplication>
#include <QDrag>
#include <QDragEnterEvent>
#include <QDropEvent>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMimeData>
#include <QMouseEvent>
#include <QPointer>
#include <QPainter>
#include <QStyle>
#include <QTimer>
#include <QToolTip>
#include <QUuid>
#include <QVariant>
#include <QWidget>
#include <functional>

// Only pane handles start a drag. All registered pane surfaces accept drops,
// including the local native host widget around an embedded video window.
class WorkspacePaneDrag : public QObject {
  public:
    explicit WorkspacePaneDrag(QWidget* owner) : QObject(owner) {}

    std::function<bool()> enabled;
    std::function<bool(const QString&, const QString&)> canDrop;
    std::function<QString(const QString&, const QString&)> describe;
    std::function<void(const QString&, const QString&)> dropped;

    void attach(QWidget* widget, const QString& pane, QWidget* frame, bool handle = false) {
        widget->setProperty("workspaceDragPane", pane);
        widget->setProperty("workspaceDragHandle", handle);
        widget->setProperty("workspaceDropFrame", QVariant::fromValue<QObject*>(frame));
        widget->setAcceptDrops(true);
        widget->installEventFilter(this);
    }

    QMimeData* mimeFor(const QString& pane) const {
        auto* mime = new QMimeData;
        mime->setData(mimeType(), QJsonDocument(QJsonObject{{"scope", m_Scope}, {"pane", pane}}).toJson(QJsonDocument::Compact));
        return mime;
    }

    static const char* mimeType() { return "application/x-moonlight-workspace-pane"; }

    void clearHighlight() {
        if (m_Highlight) {
            m_Highlight->setProperty("dropTarget", false);
            refreshHighlight(m_Highlight);
            m_Highlight.clear();
        }
        QToolTip::hideText();
    }

  protected:
    bool eventFilter(QObject* object, QEvent* event) override {
        auto* widget = qobject_cast<QWidget*>(object);
        if (!widget)
            return false;
        const bool active = enabled && enabled();
        if (event->type() == QEvent::MouseButtonPress && widget->property("workspaceDragHandle").toBool()) {
            auto* mouse = static_cast<QMouseEvent*>(event);
            m_Pressed = active && mouse->button() == Qt::LeftButton ? widget : nullptr;
            m_Origin = mouse->position().toPoint();
        } else if (event->type() == QEvent::MouseButtonRelease) {
            m_Pressed.clear();
        } else if (event->type() == QEvent::MouseMove && m_Pressed == widget && active) {
            auto* mouse = static_cast<QMouseEvent*>(event);
            if (!(mouse->buttons() & Qt::LeftButton)) {
                m_Pressed.clear();
                return false;
            }
            if ((mouse->position().toPoint() - m_Origin).manhattanLength() < QApplication::startDragDistance())
                return false;
            m_Pressed.clear();
            auto* drag = new QDrag(widget);
            drag->setMimeData(mimeFor(widget->property("workspaceDragPane").toString()));
            const auto image = widget->grab();
            QPixmap preview(image.size());
            preview.setDevicePixelRatio(image.devicePixelRatio());
            preview.fill(Qt::transparent);
            QPainter painter(&preview);
            painter.setOpacity(0.75);
            painter.drawPixmap(QPoint(), image);
            painter.end();
            drag->setPixmap(preview);
            drag->setHotSpot(m_Origin);
            const QPointer<WorkspacePaneDrag> alive(this);
            const QPointer<QDrag> dragAlive(drag);
            drag->exec(Qt::MoveAction, Qt::MoveAction);
            if (!alive)
                return true;
            clearHighlight();
            if (dragAlive)
                dragAlive->deleteLater();
            return true;
        }
        if (event->type() == QEvent::DragLeave) {
            clearHighlight();
            return false;
        }
        if (event->type() != QEvent::DragEnter && event->type() != QEvent::DragMove && event->type() != QEvent::Drop)
            return false;
        auto* drop = static_cast<QDropEvent*>(event);
        const auto source = sourcePane(drop->mimeData());
        const auto target = widget->property("workspaceDragPane").toString();
        if (!active || source.isEmpty() || source == target || !(drop->possibleActions() & Qt::MoveAction) ||
            !canDrop || !canDrop(source, target)) {
            clearHighlight();
            drop->ignore();
            return true;
        }
        drop->setDropAction(Qt::MoveAction);
        drop->accept();
        if (event->type() == QEvent::Drop) {
            clearHighlight();
            // Do not reparent native widgets while Qt is dispatching a drop.
            QTimer::singleShot(0, this, [this, source, target] {
                if (enabled && enabled() && canDrop && canDrop(source, target) && dropped)
                    dropped(source, target);
            });
        } else {
            auto* frame = qobject_cast<QWidget*>(widget->property("workspaceDropFrame").value<QObject*>());
            if (frame && m_Highlight != frame) {
                clearHighlight();
                m_Highlight = frame;
                frame->setProperty("dropTarget", true);
                refreshHighlight(frame);
            }
            if (describe)
                QToolTip::showText(widget->mapToGlobal(drop->position().toPoint()), describe(source, target), widget);
        }
        return true;
    }

  private:
    static void refreshHighlight(QWidget* frame) {
        frame->style()->unpolish(frame);
        frame->style()->polish(frame);
        frame->update();
        // Title rules depend on the frame's dropTarget property. Invalidate
        // their cached style on both entry and exit, including cancelled drags.
        for (auto* title : frame->findChildren<QWidget*>(QStringLiteral("paneTitle"))) {
            title->style()->unpolish(title);
            title->style()->polish(title);
            title->update();
        }
    }

    QString sourcePane(const QMimeData* mime) const {
        if (!mime || !mime->hasFormat(mimeType()))
            return {};
        const auto object = QJsonDocument::fromJson(mime->data(mimeType())).object();
        return object["scope"].toString() == m_Scope ? object["pane"].toString() : QString();
    }
    QPointer<QWidget> m_Pressed;
    QPointer<QWidget> m_Highlight;
    QPoint m_Origin;
    const QString m_Scope = QUuid::createUuid().toString(QUuid::WithoutBraces);
};
