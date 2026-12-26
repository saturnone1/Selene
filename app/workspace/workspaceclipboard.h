// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include "streaming/clipboardstate.h"
#include <QMap>
#include <QScopedValueRollback>
#include <QString>
#include <functional>

// The controller is the only publisher of completed workspace copies. Ordering
// comes from the workers' monotonic clock, not the order of network replies.
class WorkspaceClipboard {
public:
    void begin(const QString& source, const ClipboardCopyUpdate& update) {
        const auto previous = m_Operations.constFind(source);
        if (previous != m_Operations.cend() && previous->update.operation == update.operation) return;
        const bool explicitPending = pending() && m_Operations.value(m_LatestSource).update.explicitCopy;
        Operation operation{update, ++m_Serial};
        m_Operations[source] = operation;
        if (update.order >= m_LatestOrder && (update.explicitCopy || !explicitPending)) {
            m_LatestOrder = update.order;
            m_LatestSerial = operation.serial;
            m_LatestSource = source;
            m_Succeeded = true;
        }
    }
    bool complete(const QString& source, const ClipboardCopyUpdate& update,
                  const std::optional<std::string>& local,
                  const std::function<bool(const std::string&)>& publish) {
        auto it = m_Operations.find(source);
        if (it == m_Operations.end() || it->update.operation != update.operation) return false;
        const auto operation = *it;
        m_Operations.erase(it);
        if (operation.serial != m_LatestSerial) return false;
        // A newer PC copy supersedes this operation, including its failure.
        // Content equality cannot identify a new copy of an older remote value.
        if (m_LocalChangeOrder > operation.update.order) {
            m_Succeeded = true;
            m_LatestSource.clear();
            return true;
        }
        m_Succeeded = update.success;
        const bool previousRemoteCopy = m_LastPublishedText && local == m_LastPublishedText &&
                                        m_LastPublishedOrder < operation.update.order;
        if (m_Succeeded && update.text && (local == operation.update.baseline || previousRemoteCopy)) {
            QScopedValueRollback<bool> publishing(m_Publishing, true);
            m_Succeeded = publish(*update.text);
            if (m_Succeeded) {
                m_LastPublishedText = update.text;
                m_LastPublishedOrder = operation.update.order;
            }
        }
        return true;
    }
    void cancel(const QString& source) {
        auto it = m_Operations.find(source);
        if (it == m_Operations.end()) return;
        if (it->serial == m_LatestSerial) m_Succeeded = false;
        m_Operations.erase(it);
    }
    bool contains(const QString& source) const { return m_Operations.contains(source); }
    bool pending() const {
        for (const auto& operation : m_Operations)
            if (operation.serial == m_LatestSerial) return true;
        return false;
    }
    bool succeeded() const { return m_Succeeded; }
    QString source() const { return m_LatestSource; }
    void localChanged(std::uint64_t order) { if (!m_Publishing) m_LocalChangeOrder = order; }
    bool publishing() const { return m_Publishing; }
private:
    struct Operation { ClipboardCopyUpdate update; std::uint64_t serial; };
    QMap<QString, Operation> m_Operations;
    std::uint64_t m_Serial = 0, m_LatestSerial = 0, m_LatestOrder = 0;
    QString m_LatestSource;
    bool m_Succeeded = true;
    std::optional<std::string> m_LastPublishedText;
    std::uint64_t m_LastPublishedOrder = 0;
    std::uint64_t m_LocalChangeOrder = 0;
    bool m_Publishing = false;
};
