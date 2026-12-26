// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QResizeEvent>
#include <QSplitter>
#include <QSplitterHandle>
#include <QVariant>
#include <QTimer>

// QSplitter's initial size hints and later child visibility changes must not
// replace the user's proportions with content-dependent pixel sizes.
class WorkspaceSplitter : public QSplitter {
  public:
    explicit WorkspaceSplitter(Qt::Orientation orientation) : QSplitter(orientation) {
        setChildrenCollapsible(false);
        // Resize live GPU windows on release rather than on every mouse move.
        setOpaqueResize(false);
        setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Ignored);
        connect(this, &QSplitter::splitterMoved, this, [this] {
            setProperty("workspaceWeights", QVariant::fromValue(sizes()));
            synchronizeRows(this);
        });
    }

    static void setEditorVisible(QSplitter* split, bool editing) {
        split->setHandleWidth(editing ? 12 : 0);
        for (int i = 1; i < split->count(); ++i) {
            auto* handle = split->handle(i);
            // QSplitter expands narrow handles over native children and may
            // show them again on relayout. Constrain their actual paint area.
            handle->setMinimumSize(0, 0);
            handle->setMaximumSize(QWIDGETSIZE_MAX, QWIDGETSIZE_MAX);
            if (split->orientation() == Qt::Horizontal)
                handle->setFixedWidth(split->handleWidth());
            else
                handle->setFixedHeight(split->handleWidth());
            handle->setEnabled(editing);
        }
        // Apply only after releasing the previous view-mode zero-size constraint.
        setProportions(split, proportions(split));
    }

    static void setProportions(QSplitter* split, const QList<int>& weights) {
        split->setProperty("workspaceWeights", QVariant::fromValue(weights));
        apply(split);
        synchronizeRows(split);
    }

    static QList<int> proportions(const QSplitter* split) {
        auto weights = split->property("workspaceWeights").value<QList<int>>();
        if (weights.size() != split->count()) {
            weights.clear();
            for (int i = 0; i < split->count(); ++i)
                weights.append(1);
        }
        return weights;
    }

    // Include the outer boundary: an immediate-parent-only reset can leave
    // four panes with equal heights but unequal column widths.
    static void balanceLayout(QSplitter* split) {
        if (!split)
            return;
        QList<int> weights;
        for (int i = 0; i < split->count(); ++i) {
            weights.append(1);
            balanceLayout(qobject_cast<QSplitter*>(split->widget(i)));
        }
        setProportions(split, weights);
    }

    static bool sameBoundary(const QSplitter* first, const QSplitter* second) {
        if (!first || !second)
            return false;
        if (first == second)
            return true;
        const auto* parent = qobject_cast<QSplitter*>(first->parentWidget());
        return parent && parent->property("workspaceGrid").toBool() &&
               second->parentWidget() == parent && first->orientation() == second->orientation();
    }

    // Exchange existing frames rather than rebuilding the splitter tree or
    // recreating the embedded video host. Slot sizes belong to the layout.
    static bool swapPaneWidgets(QWidget* first, QWidget* second) {
        if (!first || !second || first == second || first->window() != second->window())
            return false;
        auto* a = qobject_cast<QSplitter*>(first->parentWidget());
        auto* b = qobject_cast<QSplitter*>(second->parentWidget());
        if (!a || !b)
            return false;
        const int ai = a->indexOf(first), bi = b->indexOf(second);
        if (ai < 0 || bi < 0)
            return false;
        const auto aw = proportions(a), bw = proportions(b);
        auto* placeholder = new QWidget;
        placeholder->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Ignored);
        a->replaceWidget(ai, placeholder);
        b->replaceWidget(bi, first);
        a->replaceWidget(ai, second);
        delete placeholder;
        setProportions(a, aw);
        if (a != b)
            setProportions(b, bw);
        first->show();
        second->show();
        return true;
    }

  protected:
    void resizeEvent(QResizeEvent* event) override {
        QSplitter::resizeEvent(event);
        scheduleApply();
    }
    void showEvent(QShowEvent* event) override {
        QSplitter::showEvent(event);
        scheduleApply();
    }

  private:
    void scheduleApply() {
        if (m_PendingApply)
            return;
        m_PendingApply = true;
        QTimer::singleShot(0, this, [this] {
            m_PendingApply = false;
            apply(this);
        });
    }
    bool m_PendingApply = false;

    static void apply(QSplitter* split) {
        if (split->property("workspaceApplying").toBool())
            return;
        const auto weights = proportions(split);
        qint64 sum = 0;
        for (int value : weights)
            sum += qMax(1, value);
        if (!sum)
            return;
        const int extent = split->orientation() == Qt::Horizontal ? split->width() : split->height();
        const int available = qMax(0, extent - (split->count() - 1) * split->handleWidth());
        QList<int> pixels;
        qint64 accumulated = 0;
        int previous = 0;
        for (int value : weights) {
            accumulated += qMax(1, value);
            const int end = int((accumulated * available + sum / 2) / sum);
            pixels.append(end - previous);
            previous = end;
        }
        if (split->sizes() != pixels) {
            split->setProperty("workspaceApplying", true);
            split->setSizes(pixels);
            split->setProperty("workspaceApplying", false);
        }
    }

    static void synchronizeRows(QSplitter* split) {
        auto* parent = qobject_cast<QSplitter*>(split->parentWidget());
        if (!parent || !parent->property("workspaceGrid").toBool() || split->count() != 2)
            return;
        for (int i = 0; i < parent->count(); ++i) {
            auto* row = qobject_cast<QSplitter*>(parent->widget(i));
            if (row && row != split && row->count() == 2 && row->orientation() == split->orientation()) {
                row->setProperty("workspaceWeights", QVariant::fromValue(proportions(split)));
                apply(row);
            }
        }
    }
};
