// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include "workspaceworker.h"
#include "streaming/input/input.h"

#include <QJsonDocument>
#include <QJsonArray>
#include <QCoreApplication>
#include <QLocalSocket>
#include <QMutexLocker>
#include <SDL_syswm.h>
#include <QKeySequence>
#include <QEventLoop>
#include <QTimer>

namespace {
#ifdef Q_OS_WIN32
thread_local WorkspaceWorker* nativeInputWorker = nullptr;
#endif
int qtKey(SDL_Keycode key) {
    if (key >= SDLK_a && key <= SDLK_z) return Qt::Key_A + key - SDLK_a;
    if (key >= SDLK_0 && key <= SDLK_9) return Qt::Key_0 + key - SDLK_0;
    if (key >= SDLK_F1 && key <= SDLK_F12) return Qt::Key_F1 + key - SDLK_F1;
    if (key >= SDLK_F13 && key <= SDLK_F24) return Qt::Key_F13 + key - SDLK_F13;
    switch (key) {
    case SDLK_LCTRL: case SDLK_RCTRL: return Qt::Key_Control;
    case SDLK_LALT: case SDLK_RALT: return Qt::Key_Alt;
    case SDLK_LSHIFT: case SDLK_RSHIFT: return Qt::Key_Shift;
    case SDLK_LGUI: case SDLK_RGUI: return Qt::Key_Meta;
    case SDLK_ESCAPE: return Qt::Key_Escape;
    default: return int(key);
    }
}
int qtMods(Uint16 mods) {
    return ((mods & KMOD_CTRL) ? Qt::CTRL : 0) | ((mods & KMOD_ALT) ? Qt::ALT : 0) |
           ((mods & KMOD_SHIFT) ? Qt::SHIFT : 0) | ((mods & KMOD_GUI) ? Qt::META : 0);
}
}
#ifndef Q_OS_WIN32
#include <unistd.h>
#endif

WorkspaceWorker::WorkspaceWorker(SDL_Window* window, const QSize& videoSize)
    : m_Window(window), m_VideoSize(videoSize), m_Server(qEnvironmentVariable("MOONLIGHT_WORKSPACE_SERVER")),
      m_Token(qEnvironmentVariable("MOONLIGHT_WORKSPACE_TOKEN")),
      m_Shortcut(qEnvironmentVariable("MOONLIGHT_WORKSPACE_SHORTCUT")) {
    if (!enabled())
        return;
#ifdef Q_OS_WIN32
    nativeInputWorker = this;
    m_SystemHook = SetWindowsHookEx(WH_KEYBOARD_LL, systemKeyHook, GetModuleHandle(nullptr), 0);
    if (!m_SystemHook) send({{"event", "inputWarning"}});
#endif
    start();
#ifdef Q_OS_WIN32
    // A DXGI swapchain must be created for its final child HWND. Reparenting
    // an already presenting swapchain can crash the GPU driver's worker thread.
    notifyWindow();
#endif
}

void WorkspaceWorker::notifyWindow() {
    if (!enabled())
        return;
    quintptr nativeId = 0;
    SDL_SysWMinfo info;
    SDL_VERSION(&info.version);
    if (SDL_GetWindowWMInfo(m_Window, &info)) {
#ifdef SDL_VIDEO_DRIVER_WINDOWS
        if (info.subsystem == SDL_SYSWM_WINDOWS)
            nativeId = reinterpret_cast<quintptr>(info.info.win.window);
#endif
#ifdef SDL_VIDEO_DRIVER_X11
        if (info.subsystem == SDL_SYSWM_X11)
            nativeId = static_cast<quintptr>(info.info.x11.window);
#endif
    }
    if (nativeId != m_NativeId || nativeId == 0) {
        m_NativeId = nativeId;
        send({{"event", "window"}, {"nativeId", QString::number(nativeId)},
              {"videoWidth",m_VideoSize.width()},{"videoHeight",m_VideoSize.height()}});
    }
}

WorkspaceWorker::~WorkspaceWorker() {
#ifdef Q_OS_WIN32
    if (m_SystemHook) UnhookWindowsHookEx(m_SystemHook);
    if (nativeInputWorker == this) nativeInputWorker = nullptr;
#endif
    stop();
}

#ifdef Q_OS_WIN32
LRESULT CALLBACK WorkspaceWorker::systemKeyHook(int code, WPARAM message, LPARAM data) {
    auto* worker = nativeInputWorker;
    if (code != HC_ACTION || !worker) return CallNextHookEx(nullptr, code, message, data);
    const auto* key = reinterpret_cast<const KBDLLHOOKSTRUCT*>(data);
    const bool down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
    const bool up = message == WM_KEYUP || message == WM_SYSKEYUP;
    if (!down && !up) return CallNextHookEx(nullptr, code, message, data);
    const bool captured = worker->m_SystemKeysDown.contains(key->vkCode);
    if (up && !captured) return CallNextHookEx(nullptr, code, message, data);
    const auto child = reinterpret_cast<HWND>(worker->m_NativeId);
    const bool active = worker->m_SystemKeys && worker->m_InputEnabled && worker->ownsKeyboardFocus() &&
                        GetAncestor(child, GA_ROOT) == GetForegroundWindow();
    const bool alt = (key->flags & LLKHF_ALTDOWN) || (GetAsyncKeyState(VK_MENU) & 0x8000);
    const bool control = (GetAsyncKeyState(VK_CONTROL) & 0x8000) != 0;
    SDL_Keycode symbol = SDLK_UNKNOWN;
    int logical = 0;
    switch (key->vkCode) {
    case VK_LWIN: symbol = SDLK_LGUI; logical = Qt::Key_Meta; break;
    case VK_RWIN: symbol = SDLK_RGUI; logical = Qt::Key_Meta; break;
    case VK_TAB: symbol = SDLK_TAB; logical = Qt::Key_Tab; break;
    case VK_ESCAPE: symbol = SDLK_ESCAPE; logical = Qt::Key_Escape; break;
    case VK_F4: symbol = SDLK_F4; logical = Qt::Key_F4; break;
    }
    if ((!active || !workspaceSystemKey(logical, alt, control)) && !captured)
        return CallNextHookEx(nullptr, code, message, data);
    if (down) worker->m_SystemKeysDown.insert(key->vkCode);
    else worker->m_SystemKeysDown.remove(key->vkCode);
    if (key->vkCode == VK_LWIN) worker->m_NativeLeftWindows = down;
    if (key->vkCode == VK_RWIN) worker->m_NativeRightWindows = down;
    if (active && symbol != SDLK_UNKNOWN) {
        SDL_Event event{};
        event.type = down ? SDL_KEYDOWN : SDL_KEYUP;
        event.key.windowID = SDL_GetWindowID(worker->m_Window);
        event.key.state = down ? SDL_PRESSED : SDL_RELEASED;
        event.key.repeat = down && captured;
        event.key.keysym.sym = symbol;
        event.key.keysym.scancode = SDL_GetScancodeFromKey(symbol);
        event.key.keysym.mod = SDL_GetModState();
        if (alt) event.key.keysym.mod |= KMOD_LALT;
        if (control) event.key.keysym.mod |= KMOD_LCTRL;
        if (worker->m_NativeLeftWindows) event.key.keysym.mod |= KMOD_LGUI;
        if (worker->m_NativeRightWindows) event.key.keysym.mod |= KMOD_RGUI;
        SDL_PushEvent(&event);
    }
    // Consume both halves, including release after capture/focus was removed,
    // so an orphan Windows-key release cannot open the local Start menu.
    return 1;
}
#endif

void WorkspaceWorker::stop() {
    requestInterruption();
    {
        QMutexLocker lock(&m_Mutex);
        if(m_IpcDispatcher) QMetaObject::invokeMethod(m_IpcDispatcher,[socket=static_cast<QLocalSocket*>(m_IpcDispatcher)] {socket->abort();},Qt::QueuedConnection);
    }
    if (isRunning())
        wait();
}

void WorkspaceWorker::send(const QJsonObject& message) {
    QMutexLocker lock(&m_Mutex);
    m_Outgoing.enqueue(message);
    if(m_IpcDispatcher) QMetaObject::invokeMethod(m_IpcDispatcher,[this,socket=static_cast<QLocalSocket*>(m_IpcDispatcher)] {flushOutgoing(socket);},Qt::QueuedConnection);
}

void WorkspaceWorker::flushOutgoing(QLocalSocket* socket) {
    if(socket->state()!=QLocalSocket::ConnectedState) return;
    QQueue<QJsonObject> outgoing;
    {QMutexLocker lock(&m_Mutex);outgoing.swap(m_Outgoing);}
    for(const auto& message:outgoing) socket->write(QJsonDocument(message).toJson(QJsonDocument::Compact)+'\n');
    socket->flush();
}

void WorkspaceWorker::enqueue(const QJsonObject& message) {
    {
        QMutexLocker lock(&m_Mutex);
        m_Commands.enqueue(message);
    }
    SDL_Event event{};
    event.type = SDL_USEREVENT;
    event.user.code = ControlEvent;
    SDL_PushEvent(&event);
}

void WorkspaceWorker::run() {
    QLocalSocket socket;
    QEventLoop loop;
    QTimer timeout;timeout.setSingleShot(true);
    connect(&timeout,&QTimer::timeout,&socket,&QLocalSocket::abort);
    connect(&timeout,&QTimer::timeout,&loop,&QEventLoop::quit);
    connect(&socket,&QLocalSocket::disconnected,&loop,&QEventLoop::quit);
    connect(&socket,&QLocalSocket::stateChanged,&loop,[&](QLocalSocket::LocalSocketState state){if(state==QLocalSocket::UnconnectedState)loop.quit();});
    connect(&socket,&QLocalSocket::errorOccurred,&loop,[&]{if(socket.state()==QLocalSocket::UnconnectedState)loop.quit();});
    connect(&socket,&QLocalSocket::connected,&socket,[&]{
        timeout.stop();
        const auto hello=QJsonObject{{"event","hello"},{"token",m_Token},{"pid",QString::number(QCoreApplication::applicationPid())}};
        socket.write(QJsonDocument(hello).toJson(QJsonDocument::Compact)+'\n');
        flushOutgoing(&socket);
    });
    QByteArray pending;
    connect(&socket,&QLocalSocket::readyRead,&socket,[&]{
        pending += socket.readAll();
        if (pending.size() > 65536) {socket.abort();return;}
        int newline;
        while ((newline = pending.indexOf('\n')) >= 0) {
            const auto message = QJsonDocument::fromJson(pending.left(newline)).object();
            pending.remove(0, newline + 1);
            if (!message.isEmpty())
                enqueue(message);
        }
    });
    {
        QMutexLocker lock(&m_Mutex);
        if(isInterruptionRequested()) return;
        m_IpcDispatcher=&socket;
    }
    timeout.start(5000);QTimer::singleShot(0,&socket,[&]{socket.connectToServer(m_Server);});loop.exec();
    {QMutexLocker lock(&m_Mutex);m_IpcDispatcher=nullptr;}
    if (!isInterruptionRequested()) {
        enqueue({{"command", "stop"}});
        // A controller that crashes can leave a native window thread blocked
        // in the OS. Give normal session cleanup time, then terminate only this
        // worker so it cannot outlive its owner indefinitely.
        for (int attempt = 0; attempt < 30 && !isInterruptionRequested(); ++attempt)
            msleep(100);
        if (!isInterruptionRequested()) {
#ifdef Q_OS_WIN32
            TerminateProcess(GetCurrentProcess(), 1);
#else
            ::_exit(1);
#endif
        }
    }
}

void WorkspaceWorker::dispatch(SdlInputHandler* input, bool& audioMuted, bool* clipboardEnabled) {
    QQueue<QJsonObject> commands;
    {
        QMutexLocker lock(&m_Mutex);
        commands.swap(m_Commands);
    }
    for (const auto& message : commands) {
        const auto command = message["command"].toString();
        if (command == "stop") {
            SDL_Event event{};
            event.type = SDL_QUIT;
            SDL_PushEvent(&event);
        } else if (command == "input") {
            if (message.contains("followMouse"))
                m_FocusFollowsMouse = message["followMouse"].toBool();
            m_InputEnabled = message["enabled"].toBool();
            m_LockWhileHeld = message["holdTarget"].toBool(true);
            m_SystemKeys = message["systemKeys"].toBool();
            input->setWorkspaceSystemKeysMode(m_SystemKeys);
            if (!m_InputEnabled) {
                input->raiseAllKeys();
                m_Keyboard.reset();
#ifdef Q_OS_WIN32
                m_LeftWindows = m_RightWindows = false;
                m_NativeLeftWindows = m_NativeRightWindows = false;
#endif
            }
            input->setCaptureActive(m_InputEnabled && readyForRendering());
        } else if (command == "activate") {
            const bool allowed = message["enabled"].toBool() && readyForRendering();
            const auto events = m_Activation.confirm(message["request"].toString().toULongLong(), allowed);
            if (events) {
                m_InputEnabled = allowed;
                input->setCaptureActive(allowed);
                if (!allowed)
                    input->raiseAllKeys();
                if (allowed) {
                    // Do not pull focus back after the user has already moved
                    // to another pane or to the controller's settings.
                    if (SDL_GetMouseFocus() == m_Window)
                        focusInputWindow();
                    if (qEnvironmentVariableIsSet("MOONLIGHT_WORKSPACE_TRACE"))
                        SDL_LogInfo(SDL_LOG_CATEGORY_APPLICATION, "Workspace system key capture: %s",
                                    input->isSystemKeyCaptureActive() ? "active" : "inactive");
                    for (const auto& event : *events) {
                        replayActivationEvent(event, input);
                    }
                    if (!ownsKeyboardFocus())
                        input->raiseAllKeys();
                }
            }
        } else if (command == "handoff") {
            const bool allowed = !m_LockWhileHeld || !m_Keyboard.held();
            m_DeferredHover = !allowed;
            if (allowed) {
                m_InputEnabled = false;
                input->raiseAllKeys();
                input->setCaptureActive(false);
            }
            send({{"event", "handoff"}, {"target", message["target"]},
                  {"request", message["request"]}, {"allowed", allowed}, {"hover", message["hover"]}});
        } else if (command == "refocus" && !m_Released) {
            if (!m_Activation.pending()) {
                const auto request = m_Activation.begin();
                send({{"event", "select"}, {"request", QString::number(request)}, {"hover", true}});
            }
        } else if (command == "pass") {
            m_Keyboard.passNext();
        } else if (command == "clipboardFlush" || command == "clipboardBarrier" || command == "clipboardLocalChange") {
            if (m_ClipboardCommandHandler) m_ClipboardCommandHandler(message);
        } else if (command == "clipboard") {
            if (clipboardEnabled) *clipboardEnabled = message["enabled"].toBool();
            if (m_ClipboardCommandHandler) m_ClipboardCommandHandler(message);
        } else if (command == "mute") {
            audioMuted = message["enabled"].toBool();
        } else if (command == "shortcut") {
            m_Shortcut = message["value"].toString();
        } else if (command == "shortcuts") {
            m_Shortcut = message["menu"].toString();
            m_Keyboard.bindings.clear();
            m_Keyboard.presets.clear();
            const auto host = QKeySequence::fromString(message["hostKey"].toString("F12"), QKeySequence::PortableText);
#if QT_VERSION >= QT_VERSION_CHECK(6, 0, 0)
            m_Keyboard.hostKey = host.isEmpty() ? Qt::Key_F12 : host[0].key();
#else
            m_Keyboard.hostKey = host.isEmpty() ? Qt::Key_F12 : host[0];
#endif
            m_Keyboard.bindings["menu"] = m_Shortcut;
            m_Keyboard.bindings["fullscreen"] = message["fullscreenShortcut"].toString("Ctrl+Alt+Shift+F");
            for (const auto& value : message["presets"].toArray()) {
                const auto preset = value.toObject();
                m_Keyboard.presets.append(preset["id"].toString());
                if (!preset["shortcut"].toString().isEmpty())
                    m_Keyboard.bindings["preset:" + preset["id"].toString()] = preset["shortcut"].toString();
            }
        } else if (command == "embed") {
#ifdef Q_OS_WIN32
            // Perform native child operations on the window's owning SDL
            // thread. The controller sends asynchronous IPC and never waits
            // synchronously for another process's GUI thread during resizing.
            const auto parent =
                reinterpret_cast<HWND>(static_cast<quintptr>(message["parentId"].toString().toULongLong()));
            const auto child = reinterpret_cast<HWND>(m_NativeId);
            int width = message["width"].toInt(), height = message["height"].toInt();
            RECT client{};
            if (GetClientRect(parent, &client)) {
                width = client.right - client.left;
                height = client.bottom - client.top;
            }
            if (IsWindow(parent) && IsWindow(child) && width > 0 && height > 0) {
                const bool reparent = GetParent(child) != parent;
                if (reparent) {
                    auto style = GetWindowLongPtr(child, GWL_STYLE);
                    style &= ~(WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU);
                    SetWindowLongPtr(child, GWL_STYLE, style | WS_CHILD);
                    SetParent(child, parent);
                    SetWindowPos(child, nullptr, 0, 0, width, height, SWP_NOACTIVATE | SWP_NOZORDER | SWP_FRAMECHANGED);
                }
                int previousWidth, previousHeight;
                SDL_GetWindowSize(m_Window, &previousWidth, &previousHeight);
                if (previousWidth != width || previousHeight != height)
                    SDL_SetWindowSize(m_Window, width, height);
                const bool firstEmbed = !m_Embedded;
                m_Embedded = true;
                if (SDL_GetWindowFlags(m_Window) & SDL_WINDOW_HIDDEN)
                    SDL_ShowWindow(m_Window);
                if (firstEmbed)
                    input->setCaptureActive(m_InputEnabled);
            }
#endif
        } else if (command == "show") {
            SDL_ShowWindow(m_Window);
        }
    }
}

void WorkspaceWorker::notifyFocus() {
    if (enabled())
        send({{"event", "focus"}});
}

void WorkspaceWorker::notifyFocusLost() {
    if (!enabled()) return;
    m_Keyboard.reset();
#ifdef Q_OS_WIN32
    m_LeftWindows = m_RightWindows = false;
    m_NativeLeftWindows = m_NativeRightWindows = false;
#endif
    m_Activation.cancel();
    if (m_DeferredHover) { m_DeferredHover = false; send({{"event", "released"}}); }
}

void WorkspaceWorker::focusInputWindow() {
    if (!readyForRendering())
        return;
#ifdef Q_OS_WIN32
    const auto child = reinterpret_cast<HWND>(m_NativeId);
    POINT pointer{};
    GetCursorPos(&pointer);
    const auto underPointer = WindowFromPoint(pointer);
    if (IsWindow(child) && (underPointer == child || IsChild(child, underPointer)) &&
        GetAncestor(child, GA_ROOT) == GetForegroundWindow())
        SetFocus(child); // Called on the native window's owning SDL thread.
#else
    SDL_SetWindowInputFocus(m_Window);
#endif
    if (qEnvironmentVariableIsSet("MOONLIGHT_WORKSPACE_TRACE"))
        SDL_LogInfo(SDL_LOG_CATEGORY_APPLICATION, "Workspace keyboard focus: %s",
                    ownsKeyboardFocus() ? "acquired" : "not acquired");
}

bool WorkspaceWorker::ownsKeyboardFocus() const {
#ifdef Q_OS_WIN32
    return GetFocus() == reinterpret_cast<HWND>(m_NativeId);
#else
    return SDL_GetKeyboardFocus() == m_Window;
#endif
}

void WorkspaceWorker::deliverInput(SDL_Event event, SdlInputHandler* input) {
    switch (event.type) {
    case SDL_KEYDOWN:
    case SDL_KEYUP:
        input->handleKeyEvent(&event.key);
        if (m_InputDeliveredHandler) m_InputDeliveredHandler(event);
        break;
    case SDL_MOUSEMOTION:
        input->handleMouseMotionEvent(&event.motion);
        break;
    case SDL_MOUSEBUTTONDOWN:
    case SDL_MOUSEBUTTONUP:
        if (event.type == SDL_MOUSEBUTTONDOWN)
            for (const auto& key : m_Keyboard.flush()) deliverInput(key, input);
        // A pane's first click must reach the same position as its pointer,
        // even if earlier motion was filtered while this pane was inactive.
        {
            SDL_MouseMotionEvent motion{};
            motion.type = SDL_MOUSEMOTION;
            motion.which = event.button.which;
            motion.x = event.button.x;
            motion.y = event.button.y;
            input->handleMouseMotionEvent(&motion);
        }
        input->handleMouseButtonEvent(&event.button);
        break;
    case SDL_MOUSEWHEEL:
        input->handleMouseWheelEvent(&event.wheel);
        break;
    default:
        break;
    }
}

void WorkspaceWorker::replayActivationEvent(const SDL_Event& event, SdlInputHandler* input) {
    if (event.type == SDL_KEYDOWN || event.type == SDL_KEYUP) {
        if (!m_ActivationKeyFilter || !m_ActivationKeyFilter(event)) filterInput(event, input);
    } else deliverInput(event, input);
}

bool WorkspaceWorker::filterInput(const SDL_Event& event, SdlInputHandler* input) {
    if (!enabled())
        return false;
    // Foreign window containers don't consistently produce SDL focus events.
    // A click must activate even a pane whose input is currently disabled.
    if (event.type == SDL_WINDOWEVENT && event.window.event == SDL_WINDOWEVENT_LEAVE)
        m_Released = false;
    const bool hoverActivation = !m_Released && m_FocusFollowsMouse && event.type == SDL_MOUSEMOTION &&
                                 (!m_InputEnabled || !ownsKeyboardFocus());
    if ((event.type == SDL_MOUSEBUTTONDOWN || hoverActivation) && !m_Activation.pending()) {
        const auto request = m_Activation.begin();
        m_Released = false;
        send({{"event", "select"}, {"request", QString::number(request)}, {"hover", event.type != SDL_MOUSEBUTTONDOWN}});
    }
    if (m_Activation.pending()) {
        switch (event.type) {
        case SDL_MOUSEBUTTONDOWN:
        case SDL_MOUSEBUTTONUP:
        case SDL_MOUSEMOTION:
        case SDL_MOUSEWHEEL:
        case SDL_KEYDOWN:
        case SDL_KEYUP:
            if (!m_Activation.append(event)) {
                m_InputEnabled = false;
                input->raiseAllKeys();
                input->setCaptureActive(false);
            }
            return true;
        default:
            break;
        }
    }
    if (event.type == SDL_KEYDOWN || event.type == SDL_KEYUP) {
        if (!m_InputEnabled) return true;
        SDL_Event keyEvent = event;
#ifdef Q_OS_WIN32
        if (keyEvent.key.keysym.sym == SDLK_LGUI) m_LeftWindows = keyEvent.type == SDL_KEYDOWN;
        if (keyEvent.key.keysym.sym == SDLK_RGUI) m_RightWindows = keyEvent.type == SDL_KEYDOWN;
        if (m_LeftWindows) keyEvent.key.keysym.mod |= KMOD_LGUI;
        if (m_RightWindows) keyEvent.key.keysym.mod |= KMOD_RGUI;
#endif
        const auto result = m_Keyboard.process(qtKey(keyEvent.key.keysym.sym), qtMods(keyEvent.key.keysym.mod),
                                               keyEvent.type == SDL_KEYDOWN, keyEvent.key.repeat, keyEvent,
                                               int(keyEvent.key.keysym.scancode));
        if (!result.action.isEmpty()) {
            input->raiseAllKeys();
            if (result.action == "release" || result.action == "menu") {
                m_Released = true;
                input->setCaptureActive(false);
                m_InputEnabled = false;
            }
            if (result.action == "pass") m_Keyboard.passNext();
            send({{"event", "action"}, {"action", result.action}});
        }
        for (const auto& key : result.remote) deliverInput(key, input);
        if (m_DeferredHover && !m_Keyboard.held()) {
            m_DeferredHover = false;
            send({{"event", "released"}});
        }
        return true;
    }
    if (m_InputEnabled && (event.type == SDL_MOUSEBUTTONDOWN || event.type == SDL_MOUSEWHEEL))
        for (const auto& key : m_Keyboard.flush()) deliverInput(key, input);
    if (m_InputEnabled)
        return false;
    switch (event.type) {
    case SDL_KEYDOWN:
    case SDL_KEYUP:
    case SDL_TEXTINPUT:
    case SDL_MOUSEMOTION:
    case SDL_MOUSEBUTTONDOWN:
    case SDL_MOUSEBUTTONUP:
    case SDL_MOUSEWHEEL:
    case SDL_FINGERDOWN:
    case SDL_FINGERUP:
    case SDL_FINGERMOTION:
    case SDL_CONTROLLERBUTTONDOWN:
    case SDL_CONTROLLERBUTTONUP:
    case SDL_CONTROLLERAXISMOTION:
        return true;
    default:
        return false;
    }
}
