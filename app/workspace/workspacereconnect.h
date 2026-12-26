// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once
#include <QtGlobal>

// A delayed retry belongs to one connection generation. Intentional stops and
// successful reconnections invalidate callbacks left over from earlier ones.
class WorkspaceReconnect {
  public:
    void connected() { m_Established = true; m_Pending = false; ++m_Generation; }
    void cancel() { m_Established = m_Pending = false; ++m_Generation; }
    quint64 disconnected(bool enabled, bool wanted, bool intentional) {
        m_Pending = enabled && wanted && !intentional && m_Established;
        ++m_Generation;
        return m_Pending ? m_Generation : 0;
    }
    bool pending() const { return m_Pending; }
    bool current(quint64 generation) const { return m_Pending && generation == m_Generation; }
    bool consume(quint64 generation) {
        if (!m_Pending || generation != m_Generation) return false;
        m_Pending = false;
        return true;
    }
  private:
    quint64 m_Generation = 0;
    bool m_Established = false, m_Pending = false;
};
