#include "workspaceworker.h"
#include "streaming/input/input.h"

#include <QJsonDocument>
#include <QJsonArray>
#include <QCoreApplication>
#include <QLocalSocket>
#include <QMutexLocker>
#include <SDL_syswm.h>
#ifndef Q_OS_WIN32
#include <unistd.h>
#endif

WorkspaceWorker::WorkspaceWorker(SDL_Window* window)
    : m_Window(window), m_Server(qEnvironmentVariable("MOONLIGHT_WORKSPACE_SERVER")),
      m_Token(qEnvironmentVariable("MOONLIGHT_WORKSPACE_TOKEN")),
      m_Shortcut(qEnvironmentVariable("MOONLIGHT_WORKSPACE_SHORTCUT")) {
    if (!enabled())
        return;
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
        send({{"event", "window"}, {"nativeId", QString::number(nativeId)}});
    }
}

WorkspaceWorker::~WorkspaceWorker() { stop(); }

void WorkspaceWorker::stop() {
    requestInterruption();
    if (isRunning())
        wait();
}

void WorkspaceWorker::send(const QJsonObject& message) {
    QMutexLocker lock(&m_Mutex);
    m_Outgoing.enqueue(message);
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
    socket.connectToServer(m_Server);
    if (!socket.waitForConnected(5000)) {
        enqueue({{"command", "stop"}});
        return;
    }
    const auto hello = QJsonObject{
        {"event", "hello"}, {"token", m_Token}, {"pid", QString::number(QCoreApplication::applicationPid())}};
    socket.write(QJsonDocument(hello).toJson(QJsonDocument::Compact) + '\n');
    socket.flush();
    QByteArray pending;
    while (!isInterruptionRequested() && socket.state() == QLocalSocket::ConnectedState) {
        {
            QMutexLocker lock(&m_Mutex);
            while (!m_Outgoing.isEmpty())
                socket.write(QJsonDocument(m_Outgoing.dequeue()).toJson(QJsonDocument::Compact) + '\n');
        }
        socket.flush();
        socket.waitForReadyRead(25);
        pending += socket.readAll();
        if (pending.size() > 65536)
            break;
        int newline;
        while ((newline = pending.indexOf('\n')) >= 0) {
            const auto message = QJsonDocument::fromJson(pending.left(newline)).object();
            pending.remove(0, newline + 1);
            if (!message.isEmpty())
                enqueue(message);
        }
    }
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

void WorkspaceWorker::dispatch(SdlInputHandler* input, bool& audioMuted) {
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
            m_InputEnabled = message["enabled"].toBool();
            if (!m_InputEnabled)
                input->raiseAllKeys();
            input->setCaptureActive(m_InputEnabled && readyForRendering());
        } else if (command == "mute") {
            audioMuted = message["enabled"].toBool();
        } else if (command == "shortcut") {
            m_Shortcut = message["value"].toString();
        } else if (command == "shortcuts") {
            m_Shortcut = message["menu"].toString();
            m_PresetBindings.clear();
            for (const auto& value : message["presets"].toArray()) {
                const auto preset = value.toObject();
                m_PresetBindings[preset["id"].toString()] = preset["shortcut"].toString();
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

bool WorkspaceWorker::filterInput(const SDL_Event& event, SdlInputHandler* input) {
    if (!enabled())
        return false;
    // Foreign window containers don't consistently produce SDL focus events.
    // A click must activate even a pane whose input is currently disabled.
    if (event.type == SDL_MOUSEBUTTONDOWN)
        send({{"event", "select"}});
    if ((event.type == SDL_KEYDOWN || event.type == SDL_KEYUP) && m_LocalKeys.contains(event.key.keysym.sym)) {
        if (event.type == SDL_KEYUP)
            m_LocalKeys.remove(event.key.keysym.sym);
        return true;
    }
    if (event.type == SDL_KEYDOWN && !event.key.repeat) {
        const auto matches = [&event](const QString& sequence) {
            if (sequence.isEmpty())
                return false;
            const auto parts = sequence.toUpper().split('+');
            const auto mods = event.key.keysym.mod;
            return parts.last() == QString::fromUtf8(SDL_GetKeyName(event.key.keysym.sym)).toUpper() &&
                   parts.contains("CTRL") == bool(mods & KMOD_CTRL) && parts.contains("ALT") == bool(mods & KMOD_ALT) &&
                   parts.contains("SHIFT") == bool(mods & KMOD_SHIFT) &&
                   parts.contains("META") == bool(mods & KMOD_GUI);
        };
        QJsonObject action;
        if (matches(m_Shortcut))
            action = {{"event", "menu"}};
        else if (matches("Ctrl+Alt+Shift+F"))
            action = {{"event", "fullscreen"}};
        else
            for (auto it = m_PresetBindings.cbegin(); it != m_PresetBindings.cend(); ++it)
                if (matches(it.value())) {
                    action = {{"event", "preset"}, {"id", it.key()}};
                    break;
                }
        if (!action.isEmpty()) {
            input->raiseAllKeys();
            m_LocalKeys.insert(event.key.keysym.sym);
            if (action["event"] == "menu") {
                input->setCaptureActive(false);
                m_InputEnabled = false;
            }
            send(action);
            return true;
        }
    }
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
