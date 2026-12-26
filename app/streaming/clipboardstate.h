// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <cstdint>
#include <chrono>
#include <optional>
#include <string>

struct ClipboardCopyUpdate {
    std::uint64_t operation = 0;
    std::uint64_t order = 0;
    bool pending = false;
    bool success = false;
    std::optional<std::string> text;
    std::optional<std::string> baseline;
    bool explicitCopy = true;

    static std::uint64_t timestamp() {
        return std::chrono::duration_cast<std::chrono::nanoseconds>(
            std::chrono::steady_clock::now().time_since_epoch()).count();
    }
};

// All state belongs to the SDL thread. Network responses carry both an activation
// epoch and a local copy sequence, so old panes and delayed polls cannot overwrite
// text copied more recently on this PC.
class ClipboardState {
public:
    static constexpr std::size_t MaxTextBytes = 1024 * 1024;
    struct Request {
        std::uint64_t epoch;
        std::uint64_t sequence;
        std::string version;
        std::optional<std::string> text;
    };

    void activate(const std::optional<std::string>& local) {
        ++m_Epoch;
        m_Active = true;
        m_Ready = false;
        m_Version.clear();
        m_Local = local;
        m_Pending.reset();
        ++m_Sequence;
    }
    void deactivate() {
        if (m_Active) ++m_Epoch;
        m_Active = false;
        m_Pending.reset();
    }
    bool active() const { return m_Active; }
    void observe(const std::optional<std::string>& local) {
        if (!m_Active || local == m_Local) return;
        m_Local = local;
        m_Pending = local;
        ++m_Sequence;
    }
    // An explicit paste also sends text copied before the pane was selected.
    void copy(const std::string& text) {
        m_Local = text;
        m_Pending = text;
        ++m_Sequence;
    }
    Request request() const {
        return {m_Epoch, m_Sequence, m_Version, m_Ready ? m_Pending : std::nullopt};
    }
    std::optional<std::string> complete(const Request& request, const std::string& version,
                                      const std::optional<std::string>& remote, bool conflict) {
        if (!m_Active || request.epoch != m_Epoch || version.empty()) return {};
        const bool initialized = m_Ready;
        m_Ready = true;
        m_Version = version;
        if (request.text && request.sequence == m_Sequence && (!conflict || remote == request.text)) m_Pending.reset();
        // Establish baselines on entry without replacing either existing clipboard.
        if (!initialized || request.sequence != m_Sequence || m_Pending) return {};
        if (remote && remote != m_Local && (version != request.version || conflict)) return remote;
        return {};
    }
    void applied(const std::string& text) {
        m_Local = text;
        m_Pending.reset();
        ++m_Sequence;
    }
    void retryRemote(const Request& request) {
        if (m_Active && request.epoch == m_Epoch) m_Version = request.version;
    }

private:
    bool m_Active = false;
    bool m_Ready = false;
    std::uint64_t m_Epoch = 0;
    std::uint64_t m_Sequence = 0;
    std::string m_Version;
    std::optional<std::string> m_Local;
    std::optional<std::string> m_Pending;
};
