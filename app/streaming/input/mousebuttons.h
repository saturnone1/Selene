// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <set>
#include <utility>

// Track buttons actually sent to the host, so capture loss can release them
// even when the physical button-up is delivered to another native window.
class MouseButtonState {
public:
    bool update(int button, bool pressed) {
        return pressed ? m_Down.insert(button).second : m_Down.erase(button) != 0;
    }
    template<class Release> void releaseAll(Release release) {
        const auto down = std::move(m_Down);
        m_Down.clear();
        for (int button : down) release(button);
    }
private:
    std::set<int> m_Down;
};
