// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QKeySequence>
#include <QMap>
#include <QSet>
#include <QVector>

inline bool workspaceSystemKey(int key, bool alt, bool control) {
    return key == Qt::Key_Meta || (alt && (key == Qt::Key_Tab || key == Qt::Key_Escape || key == Qt::Key_F4)) ||
           (control && key == Qt::Key_Escape);
}

// Shared by the Qt management UI and the native stream workers. Only complete
// local actions are consumed; unsuccessful shortcut prefixes replay in order.
template<class Event> class WorkspaceKeyboard {
  public:
    struct Result { QString action; QVector<Event> remote; };
    int hostKey = Qt::Key_F12;
    QMap<QString, QString> bindings;
    QStringList presets;
    bool held() const { return !m_Down.isEmpty(); }
    void reset() { m_Down.clear(); m_Suppressed.clear(); m_Prefix.clear(); m_HostDown = m_Pass = m_ArmPass = false; m_Passing.clear(); }
    void passNext() { m_ArmPass = true; }
    QVector<Event> flush() { auto result = m_Prefix; m_Prefix.clear(); return result; }
    Result process(int key, int modifiers, bool down, bool repeat, const Event& event, int physical = 0) {
        Result result;
        const int identity = physical ? physical : key;
        if (m_ArmPass && m_Down.isEmpty()) { m_Pass = true; m_ArmPass = false; }
        if (down) m_Down.insert(identity); else m_Down.remove(identity);
        if (m_Pass || !m_Passing.isEmpty()) {
            if (down) { m_Passing.insert(identity); m_Pass = false; }
            else m_Passing.remove(identity);
            result.remote = flush(); result.remote.append(event); return result;
        }
        if (m_Suppressed.contains(identity)) {
            if (!down) m_Suppressed.remove(identity);
            return result;
        }
        if (key == hostKey) {
            m_HostDown = down;
            m_Prefix.clear();
            if (down && !repeat) result.action = "hint";
            return result;
        }
        if (m_HostDown) {
            if (down && !repeat) {
                if (key >= Qt::Key_1 && key <= Qt::Key_9 && key - Qt::Key_1 < presets.size())
                    result.action = "preset:" + presets[key - Qt::Key_1];
                else if (key == Qt::Key_M) result.action = "menu";
                else if (key == Qt::Key_F) result.action = "fullscreen";
                else if (key == Qt::Key_P) result.action = "pass";
                else if (key == Qt::Key_Escape) result.action = "release";
                m_Suppressed.insert(identity);
            }
            return result;
        }
        if (down && !repeat) {
            for (auto i = bindings.cbegin(); i != bindings.cend(); ++i) {
                const auto sequence = QKeySequence::fromString(i.value(), QKeySequence::PortableText);
                if (sequence.isEmpty()) continue;
#if QT_VERSION >= QT_VERSION_CHECK(6, 0, 0)
                const int combined = sequence[0].toCombined();
#else
                const int combined = sequence[0];
#endif
                if (combined == (key | modifiers)) {
                    m_Prefix.clear(); m_Suppressed.unite(m_Down);
                    result.action = i.key(); return result;
                }
            }
        }
        const int modifier = key == Qt::Key_Control ? Qt::CTRL : key == Qt::Key_Alt ? Qt::ALT :
                             key == Qt::Key_Shift ? Qt::SHIFT : key == Qt::Key_Meta ? Qt::META : 0;
        if (down && modifier) {
            const int pressed = modifiers | modifier;
            for (auto i = bindings.cbegin(); i != bindings.cend(); ++i) {
                const auto sequence = QKeySequence::fromString(i.value(), QKeySequence::PortableText);
                if (sequence.isEmpty()) continue;
#if QT_VERSION >= QT_VERSION_CHECK(6, 0, 0)
                const int mods = sequence[0].toCombined() & int(Qt::KeyboardModifierMask);
#else
                const int mods = sequence[0] & int(Qt::KeyboardModifierMask);
#endif
                if ((mods & pressed) == pressed) { m_Prefix.append(event); return result; }
            }
        }
        result.remote = flush(); result.remote.append(event); return result;
    }
  private:
    QSet<int> m_Down, m_Suppressed, m_Passing;
    QVector<Event> m_Prefix;
    bool m_Pass = false, m_ArmPass = false, m_HostDown = false;
};
