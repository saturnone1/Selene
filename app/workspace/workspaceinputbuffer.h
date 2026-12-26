// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QQueue>
#include <optional>

// Preserve the activation click and immediately following keys until the
// controller confirms this pane. Old replies must not activate a newer click.
template<class Event> class WorkspaceInputBuffer {
  public:
    quint64 begin() {
        m_Events.clear();
        m_Pending = true;
        return ++m_Request;
    }
    bool pending() const { return m_Pending; }
    bool append(const Event& event) {
        if (!m_Pending)
            return false;
        if (m_Events.size() >= 512) {
            cancel();
            return false;
        }
        m_Events.enqueue(event);
        return true;
    }
    std::optional<QQueue<Event>> confirm(quint64 request, bool allowed) {
        if (!m_Pending || request != m_Request)
            return std::nullopt;
        QQueue<Event> result;
        if (allowed)
            result.swap(m_Events);
        cancel();
        return result;
    }
    void cancel() {
        m_Events.clear();
        m_Pending = false;
    }
  private:
    quint64 m_Request = 0;
    bool m_Pending = false;
    QQueue<Event> m_Events;
};
