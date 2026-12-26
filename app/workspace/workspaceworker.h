// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include "SDL_compat.h"
#include "workspaceinputbuffer.h"
#include "workspacekeyboard.h"
#include <QJsonObject>
#include <QMutex>
#include <QQueue>
#include <QMap>
#include <QSet>
#include <QThread>
#include <QSize>
#include <functional>
#ifdef Q_OS_WIN32
#include <SDL_syswm.h>
#endif

class SdlInputHandler;

// IPC stays off the SDL/Qt main thread. Video never passes through this channel.
class WorkspaceWorker : public QThread {
    friend class WorkspaceWindowTests;
  public:
    static constexpr int ControlEvent = 210;
    explicit WorkspaceWorker(SDL_Window* window, const QSize& videoSize = {});
    ~WorkspaceWorker() override;
    bool enabled() const { return !m_Server.isEmpty(); }
    bool acceptsInput() const { return m_InputEnabled; }
    bool readyForRendering() const {
#ifdef Q_OS_WIN32
        return !enabled() || m_Embedded;
#else
        return true;
#endif
    }
    bool filterInput(const SDL_Event& event, SdlInputHandler* input);
    void dispatch(SdlInputHandler* input, bool& audioMuted, bool* clipboardEnabled = nullptr);
    void setActivationKeyFilter(std::function<bool(const SDL_Event&)> filter) { m_ActivationKeyFilter = std::move(filter); }
    void setClipboardCommandHandler(std::function<void(const QJsonObject&)> handler) { m_ClipboardCommandHandler = std::move(handler); }
    void notifyClipboardCopy(QJsonObject update) { update["event"] = "clipboardCopy"; send(update); }
    void notifyClipboardFailure() { send({{"event", "clipboardError"}}); }
    void retryClipboardCopy() { send({{"event", "clipboardRetry"}}); }
    void setInputDeliveredHandler(std::function<void(const SDL_Event&)> handler) { m_InputDeliveredHandler = std::move(handler); }
    void notifyFocus();
    void notifyFocusLost();
    void notifyWindow();
    void stop();

  protected:
    void run() override;

  private:
    void send(const QJsonObject& message);
    void enqueue(const QJsonObject& message);
    void flushOutgoing(class QLocalSocket* socket);
    void focusInputWindow();
    bool ownsKeyboardFocus() const;
    void deliverInput(SDL_Event event, SdlInputHandler* input);
    void replayActivationEvent(const SDL_Event& event, SdlInputHandler* input);
#ifdef Q_OS_WIN32
    static LRESULT CALLBACK systemKeyHook(int code, WPARAM message, LPARAM data);
    HHOOK m_SystemHook = nullptr;
    QSet<DWORD> m_SystemKeysDown;
    bool m_LeftWindows = false, m_RightWindows = false;
    bool m_NativeLeftWindows = false, m_NativeRightWindows = false;
#endif
    SDL_Window* m_Window;
    QSize m_VideoSize;
    QString m_Server;
    QString m_Token;
    QString m_Shortcut;
    WorkspaceKeyboard<SDL_Event> m_Keyboard;
    bool m_LockWhileHeld = true;
    bool m_DeferredHover = false;
    bool m_Released = false;
    int m_SystemKeys = 0;
    quintptr m_NativeId = 0;
    QMutex m_Mutex;
    QObject* m_IpcDispatcher = nullptr; // Protected by m_Mutex; lives on run()'s event loop.
    QQueue<QJsonObject> m_Outgoing;
    QQueue<QJsonObject> m_Commands;
    bool m_InputEnabled = false;
    bool m_FocusFollowsMouse = false;
    WorkspaceInputBuffer<SDL_Event> m_Activation;
    std::function<bool(const SDL_Event&)> m_ActivationKeyFilter;
    std::function<void(const QJsonObject&)> m_ClipboardCommandHandler;
    std::function<void(const SDL_Event&)> m_InputDeliveredHandler;
    bool m_Embedded = false;
};
