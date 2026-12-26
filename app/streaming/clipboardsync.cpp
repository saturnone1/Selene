// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include "clipboardsync.h"
#include "backend/nvcomputer.h"
#include "backend/identitymanager.h"

#include <QEventLoop>
#include <QJsonDocument>
#include <QJsonObject>
#include <QNetworkAccessManager>
#include <QNetworkProxy>
#include <QNetworkReply>
#include <QSslError>
#include <QTimer>
#include <QSettings>
#include <algorithm>
#include <iterator>

namespace {
constexpr int MaxBodyBytes = int(ClipboardState::MaxTextBytes * 6 + 1024);

bool validText(const QByteArray& bytes) {
    return bytes.size() <= int(ClipboardState::MaxTextBytes) && !bytes.contains('\0') &&
           QString::fromUtf8(bytes).toUtf8() == bytes;
}
}

ClipboardSync::ClipboardSync(NvComputer* computer)
    : m_Ssl(IdentityManager::get()->getSslConfig()), m_Certificate(computer->serverCert)
{
    const QSettings settings;
    m_PollInterval = qBound(50, settings.value("clipboard/pollIntervalMs", 300).toInt(), 5000);
    m_NetworkTimeout = qBound(500, settings.value("clipboard/networkTimeoutMs", 2000).toInt(), 30000);
    m_TransferTimeout = qBound(m_NetworkTimeout + m_PollInterval,
                              settings.value("clipboard/transferTimeoutMs", 5000).toInt(), 60000);
    m_Url.setScheme("https");
    m_Url.setHost(computer->activeAddress.address());
    m_Url.setPort(computer->activeHttpsPort);
    m_Url.setPath("/clipboard");
    m_Unsupported = computer->isNvidiaServerSoftware || m_Certificate.isNull() || !computer->activeHttpsPort;
    if (!m_Unsupported) start();
}

ClipboardSync::~ClipboardSync() { stop(); }

void ClipboardSync::beginCopy(bool explicitCopy) {
    if (m_Unsupported) {
        ++m_CopyOperation;
        m_CopyOrder = ClipboardCopyUpdate::timestamp();
        m_CopyLocal = localText();
        m_ExplicitCopy = explicitCopy;
        if (m_CopyResultHandler) m_CopyResultHandler({m_CopyOperation, m_CopyOrder, true, false, {}, m_CopyLocal, m_ExplicitCopy});
        finishCopy();
        return;
    }
    if (!m_Copying || explicitCopy) {
        if (!m_State.active()) m_State.activate(localText());
        m_Copying = true;
        m_CopyStarted = SDL_GetTicks();
        m_CopyVersion = m_State.request().version;
        m_CopyLocal = localText();
        m_CopyRemote.reset();
        m_ExplicitCopy = explicitCopy;
        ++m_CopyOperation;
        m_CopyOrder = ClipboardCopyUpdate::timestamp();
        if (m_CopyResultHandler) {
            m_CopyBarrier = true;
            m_CopyResultHandler({m_CopyOperation, m_CopyOrder, true, false, {}, m_CopyLocal, m_ExplicitCopy});
        }
        if (m_CopyHandler) m_CopyHandler(true);
    } else m_ExplicitCopy = m_ExplicitCopy || explicitCopy;
    // Discard pre-copy polls; the next read must be issued after this handoff.
    cancel();
    m_CopyFreshRequest = false;
    m_LastRequest = SDL_GetTicks() - Uint32(m_PollInterval);
}

void ClipboardSync::flushCopy() { beginCopy(false); }

void ClipboardSync::finishCopy(bool success, std::optional<std::string> text) {
    if (!m_CopyResultHandler && success && text && localText() == m_CopyLocal) {
        success = SDL_SetClipboardText(text->c_str()) == 0;
        if (success) m_State.applied(*text);
    }
    const bool explicitCopy = m_ExplicitCopy;
    m_Copying = false;
    m_ExplicitCopy = false;
    m_CopyRemote.reset();
    if (m_CopyResultHandler) m_CopyResultHandler({m_CopyOperation, m_CopyOrder, false, success, text, m_CopyLocal, explicitCopy});
    if (m_CopyHandler) m_CopyHandler(false);
    m_ImportAfterCopy = false;
}

void ClipboardSync::setCopyBarrier(bool pending, bool success) {
    if (!pending) {
        if (success) localClipboardChanged();
        else if (!m_CopyTransferFailed && m_CopyRetryHandler) {
            m_CopyTransferFailed = true;
            m_FailedCopyLocal = localText();
        }
    }
    if (m_CopyBarrier && !pending) {
        m_ImportAfterCopy = success;
        if (!success) failPaste();
    }
    m_CopyBarrier = pending;
}

void ClipboardSync::failPaste() {
    const bool held = m_HoldingPaste;
    m_HoldingPaste = false;
    m_PasteWaitingForCopy = false;
    m_PasteText.reset();
    // Never replay a failed paste or dependent buffered key-downs. Keep key-up
    // events so modifiers already pressed on the host cannot remain stuck.
    m_PasteKeys.erase(std::remove_if(m_PasteKeys.begin(), m_PasteKeys.end(),
                                   [](const QueuedKey& key) { return key.event.type != SDL_KEYUP; }), m_PasteKeys.end());
    if (held && !m_Copying) {
        m_State.deactivate();
        if (m_InputActive) m_State.activate(localText());
        cancel();
    }
    if (held) {
        SDL_LogWarn(SDL_LOG_CATEGORY_APPLICATION, "Text clipboard transfer failed; paste cancelled, retry Ctrl+V");
        if (m_FailureHandler) m_FailureHandler();
    }
}

void ClipboardSync::cancel() {
    QMutexLocker lock(&m_Mutex);
    ++m_CancelGeneration;
    if (m_Request) {
        Reply cancelled;
        cancelled.request = *m_Request;
        m_Reply = std::move(cancelled);
    }
    m_Request.reset();
    if (m_NetworkReply) QMetaObject::invokeMethod(m_NetworkReply, "abort", Qt::QueuedConnection);
}

void ClipboardSync::stop() {
    requestInterruption();
    cancel();
    m_Wake.wakeAll();
    wait();
}

std::optional<std::string> ClipboardSync::localText() {
    if (!SDL_HasClipboardText()) return {};
    char* text = SDL_GetClipboardText();
    if (!text) return {};
    const QByteArray bytes(text);
    SDL_free(text);
    if (!validText(bytes)) return {};
    return std::string(bytes.constData(), size_t(bytes.size()));
}

void ClipboardSync::notifyInputDelivered(const SDL_Event& event) {
    const auto modifiers = event.key.keysym.mod;
    if (!m_Unsupported && m_InputActive && m_State.active() && event.type == SDL_KEYDOWN && !event.key.repeat &&
        (((event.key.keysym.sym == SDLK_c || event.key.keysym.sym == SDLK_x) &&
          (modifiers & KMOD_CTRL) && !(modifiers & (KMOD_ALT | KMOD_GUI))) ||
         (event.key.keysym.sym == SDLK_DELETE && (modifiers & KMOD_SHIFT) &&
          !(modifiers & (KMOD_CTRL | KMOD_ALT | KMOD_GUI))) ||
         (event.key.keysym.sym == SDLK_INSERT && (modifiers & KMOD_CTRL) &&
          !(modifiers & (KMOD_SHIFT | KMOD_ALT | KMOD_GUI))))) beginCopy(true);
}

bool ClipboardSync::filterInput(const SDL_Event& event) {
    if (event.type != SDL_KEYDOWN && event.type != SDL_KEYUP) return false;
    if (m_HoldingPaste) {
        // Release a large burst in order rather than dropping a key-up.
        m_PasteKeys.push_back({event, false});
        if (m_PasteKeys.size() >= 128) {
            failPaste();
        }
        return true;
    }
    if (!m_PasteKeys.empty() || m_Unsupported || !m_InputActive || !m_State.active() || event.type != SDL_KEYDOWN || event.key.repeat) return false;
    const auto mods = event.key.keysym.mod;
    const bool paste = (event.key.keysym.sym == SDLK_v && (mods & KMOD_CTRL) && !(mods & (KMOD_ALT | KMOD_GUI))) ||
                       (event.key.keysym.sym == SDLK_INSERT && (mods & KMOD_SHIFT) && !(mods & (KMOD_CTRL | KMOD_ALT | KMOD_GUI)));
    if (!paste) return false;
    if (m_CopyTransferFailed && localText() != m_FailedCopyLocal) localClipboardChanged();
    const bool retrySource = m_CopyTransferFailed && !m_CopyBarrier && bool(m_CopyRetryHandler);
    if (retrySource) m_CopyBarrier = true;
    m_PasteWaitingForCopy = m_CopyBarrier || m_Copying;
    const auto text = m_PasteWaitingForCopy ? std::nullopt : localText();
    if (!text && !m_PasteWaitingForCopy) return false;
    if (text) m_State.copy(*text);
    m_PasteText = text;
    m_PasteStarted = SDL_GetTicks();
    m_LastRequest = m_PasteStarted - Uint32(m_PollInterval);
    m_HoldingPaste = true;
    m_PasteKeys.push_back({event, true});
    if (retrySource) m_CopyRetryHandler();
    return true;
}

bool ClipboardSync::takeEvent(SDL_Event& event) {
    if (m_HoldingPaste || m_PasteKeys.empty()) return false;
    const auto queued = m_PasteKeys.front();
    event = queued.event;
    m_PasteKeys.pop_front();
    if (!queued.prepared) {
        // A subsequent Ctrl+V may depend on a Ctrl+C delivered earlier in this
        // same queue. Synchronize it at replay time, preserving every key-up.
        std::deque<QueuedKey> remaining;
        remaining.swap(m_PasteKeys);
        const bool held = filterInput(event);
        m_PasteKeys.insert(m_PasteKeys.end(), std::make_move_iterator(remaining.begin()),
                           std::make_move_iterator(remaining.end()));
        if (held) return false;
    }
    return true;
}

void ClipboardSync::tick(bool active) {
    m_InputActive = active;
    if (m_Unsupported) return;
    if (!active) {
        m_HoldingPaste = false;
        m_PasteWaitingForCopy = false;
        m_PasteText.reset();
        m_PasteKeys.clear();
    }
    const auto now = SDL_GetTicks();
    if (m_Copying && Uint32(now - m_CopyStarted) >= Uint32(m_TransferTimeout)) {
        // Copying identical text does not advance the host's content revision.
        // A successful fresh read still supplies that text at the deadline.
        finishCopy(m_CopyRemote.has_value(), m_CopyRemote);
    }
    if (!active && m_State.active() && !m_Copying) {
        m_State.deactivate();
        m_HoldingPaste = false;
        m_PasteText.reset();
        m_PasteKeys.clear();
        cancel();
    }
    if (m_HoldingPaste && m_PasteWaitingForCopy && !m_CopyBarrier && !m_Copying) {
        m_PasteWaitingForCopy = false;
        m_PasteText = localText();
        if (m_PasteText) m_State.copy(*m_PasteText);
        else failPaste();
        m_PasteStarted = now;
        m_LastRequest = now - Uint32(m_PollInterval);
    }
    if (m_HoldingPaste && Uint32(now - m_PasteStarted) >= Uint32(m_TransferTimeout)) {
        failPaste();
    }
    if (!m_Sampled || Uint32(now - m_LastSample) >= 100 || (active && !m_State.active())) {
        m_Sampled = true;
        m_LastSample = now;
        if (active && (!m_State.active() || (!m_Copying && !m_CopyBarrier))) {
            const auto text = localText();
            if (!m_State.active()) m_State.activate(text);
            else m_State.observe(text);
        }
    }
    std::optional<Reply> reply;
    if (active && m_State.active() && !m_CopyBarrier && !m_Copying && m_ImportAfterCopy) {
        m_ImportAfterCopy = false;
        const auto text = localText();
        if (text) m_State.copy(*text);
        m_LastRequest = now - Uint32(m_PollInterval);
    }
    {
        QMutexLocker lock(&m_Mutex);
        reply.swap(m_Reply);
    }
    if (reply) {
        m_InFlight = false;
        if (reply->unsupported) {
            m_Unsupported = true;
            failPaste();
            if (m_Copying) finishCopy();
            SDL_LogInfo(SDL_LOG_CATEGORY_APPLICATION, "Host does not support text clipboard sharing");
            return;
        }
        const bool currentEpoch = (active || m_Copying) && reply->request.epoch == m_State.request().epoch;
        if (m_Copying && m_CopyFreshRequest && currentEpoch && reply->valid) {
            if (reply->text) m_CopyRemote = reply->text;
            const bool initialHandoff = m_CopyVersion.empty() && !m_ExplicitCopy;
            const bool changed = !m_CopyVersion.empty() && reply->version != m_CopyVersion;
            if (m_CopyVersion.empty()) m_CopyVersion = reply->version;
            if (changed || !m_ExplicitCopy) {
                finishCopy(true, (changed || initialHandoff) ? m_CopyRemote : std::nullopt);
            }
            // Read-only capture must never turn another pane's local clipboard
            // into a write to this source host.
            reply.reset();
        }
        if (reply && !m_Copying && !m_CopyBarrier && currentEpoch && reply->valid) {
            // A copy can occur between timer samples and a network completion.
            m_State.observe(localText());
            const auto current = m_State.request();
            const auto text = m_State.complete(reply->request, reply->version, reply->text, reply->conflict);
            if (m_HoldingPaste && current.epoch == reply->request.epoch) {
                if (reply->text == m_PasteText) {
                    m_HoldingPaste = false;
                    m_PasteText.reset();
                } else {
                    m_State.copy(*m_PasteText);
                    m_LastRequest = now - Uint32(m_PollInterval);
                }
            } else if (text) {
                if (SDL_SetClipboardText(text->c_str()) == 0) m_State.applied(*text);
                else m_State.retryRemote(reply->request);
            }
            m_UnavailableLogged = false;
        } else if (reply && currentEpoch && !reply->valid) {
            if (!m_UnavailableLogged) {
                SDL_LogWarn(SDL_LOG_CATEGORY_APPLICATION, "Text clipboard sharing is unavailable on the host; check its desktop session and clipboard backend");
                m_UnavailableLogged = true;
            }
        }
    }
    if ((!active && !m_Copying) || (m_CopyBarrier && !m_Copying) || m_InFlight ||
        Uint32(now - m_LastRequest) < Uint32(m_PollInterval)) return;
    {
        QMutexLocker lock(&m_Mutex);
        m_Request = m_State.request();
        if (m_Copying) {
            m_Request->text.reset();
            m_Request->version.clear();
            m_CopyFreshRequest = true;
        }
        m_InFlight = true;
        m_LastRequest = now;
        m_Wake.wakeAll();
    }
}

void ClipboardSync::run() {
    QNetworkAccessManager network;
    network.setProxy(QNetworkProxy(QNetworkProxy::NoProxy));
    while (!isInterruptionRequested()) {
        ClipboardState::Request request;
        std::uint64_t generation;
        {
            QMutexLocker lock(&m_Mutex);
            while (!m_Request && !isInterruptionRequested()) m_Wake.wait(&m_Mutex);
            if (isInterruptionRequested()) break;
            request = *m_Request;
            generation = m_CancelGeneration;
            m_Request.reset();
        }
        QJsonObject body{{"protocol", 1}, {"version", QString::fromStdString(request.version)}};
        if (request.text) body["text"] = QString::fromUtf8(request.text->data(), int(request.text->size()));
        QNetworkRequest http(m_Url);
        http.setSslConfiguration(m_Ssl);
        http.setHeader(QNetworkRequest::ContentTypeHeader, "application/json; charset=utf-8");
        http.setRawHeader("Cache-Control", "no-store");
        http.setAttribute(QNetworkRequest::RedirectPolicyAttribute, QNetworkRequest::ManualRedirectPolicy);
        http.setAttribute(QNetworkRequest::Http2AllowedAttribute, false);
        QNetworkReply* response;
        {
            QMutexLocker lock(&m_Mutex);
            if (generation != m_CancelGeneration || isInterruptionRequested()) {
                Reply cancelled;
                cancelled.request = request;
                m_Reply = std::move(cancelled);
                continue;
            }
            response = network.post(http, QJsonDocument(body).toJson(QJsonDocument::Compact));
            m_NetworkReply = response;
        }
        QEventLoop loop;
        QTimer timeout;
        timeout.setSingleShot(true);
        connect(&timeout, &QTimer::timeout, response, &QNetworkReply::abort);
        connect(response, &QNetworkReply::finished, &loop, &QEventLoop::quit);
        connect(response, &QNetworkReply::encrypted, response, [this, response] {
            if (response->sslConfiguration().peerCertificate() != m_Certificate) response->abort();
        });
        connect(response, &QNetworkReply::sslErrors, response, [this, response](const QList<QSslError>& errors) {
            for (const auto& error : errors) if (error.certificate() != m_Certificate) return;
            response->ignoreSslErrors(errors);
        });
        QByteArray bytes;
        bool overflow = false;
        connect(response, &QNetworkReply::readyRead, response, [&] {
            if (response->bytesAvailable() > MaxBodyBytes - bytes.size()) { overflow = true; response->abort(); }
            else bytes += response->readAll();
        });
        timeout.start(m_NetworkTimeout);
        if (!isInterruptionRequested() && !response->isFinished()) loop.exec();
        if (!response->isFinished()) response->abort();
        Reply result;
        result.request = request;
        const auto status = response->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt();
        const bool pinned = response->sslConfiguration().peerCertificate() == m_Certificate;
        result.unsupported = pinned && (status == 404 || status == 405);
        const auto remaining = response->isOpen() ? response->readAll() : QByteArray();
        if (remaining.size() <= MaxBodyBytes - bytes.size()) bytes += remaining;
        else bytes.clear();
        if (pinned && !overflow && response->error() != QNetworkReply::OperationCanceledError && (status == 200 || status == 409)) {
            const auto object = QJsonDocument::fromJson(bytes).object();
            if (object["protocol"].toInt() == 1 && object["version"].isString() &&
                !object["version"].toString().isEmpty() && object["version"].toString().size() <= 128 &&
                (object["text"].isNull() || object["text"].isString())) {
                result.version = object["version"].toString().toStdString();
                result.conflict = status == 409;
                result.valid = true;
                if (object["text"].isString()) {
                    const auto text = object["text"].toString().toUtf8();
                    result.valid = validText(text);
                    result.text = std::string(text.constData(), size_t(text.size()));
                }
            }
        }
        {
            QMutexLocker lock(&m_Mutex);
            m_NetworkReply = nullptr;
            if (generation != m_CancelGeneration) result.valid = result.unsupported = false;
            m_Reply = std::move(result);
        }
        delete response;
    }
}
