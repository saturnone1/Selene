#pragma once

#include "SDL_compat.h"
#include <QJsonObject>
#include <QMutex>
#include <QQueue>
#include <QMap>
#include <QSet>
#include <QThread>

class SdlInputHandler;

// IPC stays off the SDL/Qt main thread. Video never passes through this channel.
class WorkspaceWorker : public QThread {
  public:
    static constexpr int ControlEvent = 210;
    explicit WorkspaceWorker(SDL_Window* window);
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
    void dispatch(SdlInputHandler* input, bool& audioMuted);
    void notifyFocus();
    void notifyWindow();
    void stop();

  protected:
    void run() override;

  private:
    void send(const QJsonObject& message);
    void enqueue(const QJsonObject& message);
    SDL_Window* m_Window;
    QString m_Server;
    QString m_Token;
    QString m_Shortcut;
    QMap<QString, QString> m_PresetBindings;
    QSet<SDL_Keycode> m_LocalKeys;
    quintptr m_NativeId = 0;
    QMutex m_Mutex;
    QQueue<QJsonObject> m_Outgoing;
    QQueue<QJsonObject> m_Commands;
    bool m_InputEnabled = false;
    bool m_Embedded = false;
};
