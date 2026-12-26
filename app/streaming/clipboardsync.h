// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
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
#include <functional>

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
    void notifyInputDelivered(const SDL_Event& event);
    bool takeEvent(SDL_Event& event);
    void stop();
    void flushCopy();
    void cancelCopy() { if (m_Copying) finishCopy(); m_CopyBarrier = m_CopyTransferFailed = m_ImportAfterCopy = false; }
    void setCopyBarrier(bool pending, bool success = true);
    void localClipboardChanged() { m_CopyTransferFailed = false; m_FailedCopyLocal.reset(); }
    void setCopyHandler(std::function<void(bool)> handler) { m_CopyHandler = std::move(handler); }
    void setCopyResultHandler(std::function<void(const ClipboardCopyUpdate&)> handler) { m_CopyResultHandler = std::move(handler); }
    void setFailureHandler(std::function<void()> handler) { m_FailureHandler = std::move(handler); }
    void setCopyRetryHandler(std::function<void()> handler) { m_CopyRetryHandler = std::move(handler); }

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
    void beginCopy(bool explicitCopy);
    void finishCopy(bool success = false, std::optional<std::string> text = {});
    void failPaste();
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
    struct QueuedKey { SDL_Event event; bool prepared; };
    std::deque<QueuedKey> m_PasteKeys;
    Uint32 m_PasteStarted = 0;
    bool m_HoldingPaste = false;
    bool m_UnavailableLogged = false;
    std::function<void(bool)> m_CopyHandler;
    std::function<void(const ClipboardCopyUpdate&)> m_CopyResultHandler;
    std::function<void()> m_FailureHandler;
    std::function<void()> m_CopyRetryHandler;
    std::uint64_t m_CopyOperation = 0, m_CopyOrder = 0;
    bool m_Copying = false;
    bool m_InputActive = false;
    bool m_ExplicitCopy = false;
    bool m_CopyBarrier = false;
    bool m_CopyTransferFailed = false;
    std::optional<std::string> m_FailedCopyLocal;
    bool m_ImportAfterCopy = false;
    bool m_PasteWaitingForCopy = false;
    bool m_CopyFreshRequest = false;
    Uint32 m_CopyStarted = 0;
    std::string m_CopyVersion;
    std::optional<std::string> m_CopyLocal;
    std::optional<std::string> m_CopyRemote;
    int m_PollInterval = 300;
    int m_TransferTimeout = 5000;
    int m_NetworkTimeout = 2000;
};
