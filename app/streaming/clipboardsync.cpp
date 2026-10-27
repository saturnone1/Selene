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
    m_Url.setScheme("https");
    m_Url.setHost(computer->activeAddress.address());
    m_Url.setPort(computer->activeHttpsPort);
    m_Url.setPath("/clipboard");
    m_Unsupported = computer->isNvidiaServerSoftware || m_Certificate.isNull() || !computer->activeHttpsPort;
    if (!m_Unsupported) start();
}

ClipboardSync::~ClipboardSync() { stop(); }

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

bool ClipboardSync::filterInput(const SDL_Event& event) {
    if (event.type != SDL_KEYDOWN && event.type != SDL_KEYUP) return false;
    if (m_HoldingPaste) {
        // Release a large burst in order rather than dropping a key-up.
        m_PasteKeys.push_back(event);
        if (m_PasteKeys.size() >= 128) {
            m_HoldingPaste = false;
            m_PasteText.reset();
        }
        return true;
    }
    if (!m_PasteKeys.empty() || m_Unsupported || !m_State.active() || event.type != SDL_KEYDOWN || event.key.repeat) return false;
    const auto mods = event.key.keysym.mod;
    const bool paste = (event.key.keysym.sym == SDLK_v && (mods & KMOD_CTRL) && !(mods & (KMOD_ALT | KMOD_GUI))) ||
                       (event.key.keysym.sym == SDLK_INSERT && (mods & KMOD_SHIFT) && !(mods & (KMOD_CTRL | KMOD_ALT | KMOD_GUI)));
    if (!paste) return false;
    const auto text = localText();
    if (!text) return false;
    m_State.copy(*text);
    m_PasteText = text;
    m_PasteStarted = SDL_GetTicks();
    m_LastRequest = m_PasteStarted - 300;
    m_HoldingPaste = true;
    m_PasteKeys.push_back(event);
    return true;
}

bool ClipboardSync::takeEvent(SDL_Event& event) {
    if (m_HoldingPaste || m_PasteKeys.empty()) return false;
    event = m_PasteKeys.front();
    m_PasteKeys.pop_front();
    return true;
}

void ClipboardSync::tick(bool active) {
    if (m_Unsupported) return;
    if (!active && m_State.active()) {
        m_State.deactivate();
        m_HoldingPaste = false;
        m_PasteText.reset();
        m_PasteKeys.clear();
        cancel();
    }
    const auto now = SDL_GetTicks();
    if (m_HoldingPaste && Uint32(now - m_PasteStarted) >= 1500) {
        m_HoldingPaste = false;
        m_PasteText.reset();
        SDL_LogWarn(SDL_LOG_CATEGORY_APPLICATION, "Text clipboard paste synchronization timed out");
    }
    if (!m_Sampled || Uint32(now - m_LastSample) >= 100 || (active && !m_State.active())) {
        m_Sampled = true;
        m_LastSample = now;
        if (active) {
            const auto text = localText();
            if (!m_State.active()) m_State.activate(text);
            else m_State.observe(text);
        }
    }
    std::optional<Reply> reply;
    {
        QMutexLocker lock(&m_Mutex);
        reply.swap(m_Reply);
    }
    if (reply) {
        m_InFlight = false;
        if (reply->unsupported) {
            m_Unsupported = true;
            m_HoldingPaste = false;
            m_PasteText.reset();
            SDL_LogInfo(SDL_LOG_CATEGORY_APPLICATION, "Host does not support text clipboard sharing");
            return;
        }
        const bool currentEpoch = active && reply->request.epoch == m_State.request().epoch;
        if (currentEpoch && reply->valid) {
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
                    m_LastRequest = now - 300;
                }
            } else if (text) {
                if (SDL_SetClipboardText(text->c_str()) == 0) m_State.applied(*text);
                else m_State.retryRemote(reply->request);
            }
            m_UnavailableLogged = false;
        } else if (currentEpoch && !reply->valid) {
            m_HoldingPaste = false;
            m_PasteText.reset();
            if (!m_UnavailableLogged) {
                SDL_LogWarn(SDL_LOG_CATEGORY_APPLICATION, "Text clipboard sharing is unavailable on the host; check its desktop session and clipboard backend");
                m_UnavailableLogged = true;
            }
        }
    }
    if (!active || m_InFlight || Uint32(now - m_LastRequest) < 300) return;
    {
        QMutexLocker lock(&m_Mutex);
        m_Request = m_State.request();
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
        timeout.start(2000);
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
            m_Reply = std::move(result);
        }
        delete response;
    }
}
