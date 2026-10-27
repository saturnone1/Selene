#pragma once

#include "clipboardstate.h"
#include "SDL_compat.h"
#include <QMutex>
#include <QSslCertificate>
#include <QSslConfiguration>
#include <QThread>
#include <QUrl>
#include <QWaitCondition>
#include <deque>

class NvComputer;
class QNetworkReply;

// SDL owns clipboard access. This thread owns only HTTPS, so clipboard polling
// never stalls video/input and never requires running Qt events in the SDL loop.
class ClipboardSync : public QThread {
public:
    explicit ClipboardSync(NvComputer* computer);
    ~ClipboardSync() override;
    void tick(bool active);
    bool filterInput(const SDL_Event& event);
    bool takeEvent(SDL_Event& event);
    void stop();

protected:
    void run() override;

private:
    struct Reply {
        ClipboardState::Request request;
        std::string version;
        std::optional<std::string> text;
        bool conflict = false;
        bool valid = false;
        bool unsupported = false;
    };
    static std::optional<std::string> localText();
    void cancel();
    QUrl m_Url;
    QSslConfiguration m_Ssl;
    QSslCertificate m_Certificate;
    QMutex m_Mutex;
    QWaitCondition m_Wake;
    QNetworkReply* m_NetworkReply = nullptr; // Protected by m_Mutex; owned by run().
    std::optional<ClipboardState::Request> m_Request;
    std::optional<Reply> m_Reply;
    std::uint64_t m_CancelGeneration = 0; // Protected by m_Mutex.
    ClipboardState m_State;
    bool m_InFlight = false;
    bool m_Unsupported = false;
    bool m_Sampled = false;
    Uint32 m_LastSample = 0;
    Uint32 m_LastRequest = 0;
    std::optional<std::string> m_PasteText;
    std::deque<SDL_Event> m_PasteKeys;
    Uint32 m_PasteStarted = 0;
    bool m_HoldingPaste = false;
    bool m_UnavailableLogged = false;
};
