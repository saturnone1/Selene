// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include "workspacestate.h"
#include "settings/streamingpreferences.h"

#include <QJsonArray>
#include <QJsonDocument>
#include <QKeySequence>
#include <QRegularExpression>
#include <QSet>
#include <QUuid>
#include <functional>

namespace {
const QMap<QString, QString> labels{{"resolution", QStringLiteral("요청 해상도 (가로x세로)")},
                                    {"fps", QStringLiteral("FPS")},
                                    {"bitrate", QStringLiteral("비트레이트 (Kbps)")},
                                    {"video-codec", QStringLiteral("코덱 (auto/H.264/HEVC/AV1)")},
                                    {"video-decoder", QStringLiteral("디코더 (auto/hardware/software)")},
                                    {"hdr", QStringLiteral("HDR")},
                                    {"host-display-changes", QStringLiteral("호스트 해상도 변경 허용")},
                                    {"vsync", QStringLiteral("수직 동기화")},
                                    {"frame-pacing", QStringLiteral("프레임 페이싱")},
                                    {"performance-overlay", QStringLiteral("성능 정보 표시")},
                                    {"keep-awake", QStringLiteral("절전 방지")},
                                    {"mouse-buttons-swap", QStringLiteral("마우스 버튼 교환")},
                                    {"reverse-scroll-direction", QStringLiteral("스크롤 방향 반전")},
                                    {"audio-on-host", QStringLiteral("호스트에서 소리 재생")},
                                    {"packet-size", QStringLiteral("네트워크 패킷 크기 (0=자동)")}};
const QSet<QString> values{"resolution", "fps", "bitrate", "video-codec", "video-decoder", "packet-size"};

bool validTree(const QJsonObject& node, QSet<QString>& ids, int depth) {
    if (depth > 32 || ids.size() > 128)
        return false;
    if (node.contains("pane")) {
        const auto id = node["pane"].toString();
        if (id.isEmpty() || ids.contains(id))
            return false;
        ids.insert(id);
        return true;
    }
    const auto direction = node["direction"].toString();
    const auto children = node["children"].toArray();
    if ((direction != "horizontal" && direction != "vertical") || children.size() < 2)
        return false;
    for (const auto& child : children)
        if (!validTree(child.toObject(), ids, depth + 1))
            return false;
    return true;
}
} // namespace

QJsonObject WorkspaceState::pane() {
    return {{"id", QUuid::createUuid().toString(QUuid::WithoutBraces)},
            {"host", ""},
            {"app", "Desktop"},
            {"overrides", QJsonObject{}}};
}

QJsonObject WorkspaceState::create(const StreamingPreferences& p) {
    QJsonObject defaults{
        {"resolution", QString("%1x%2").arg(p.width).arg(p.height)},
        {"fps", QString::number(p.fps)},
        {"bitrate", QString::number(p.bitrateKbps)},
        {"video-codec", p.videoCodecConfig == StreamingPreferences::VCC_FORCE_H264   ? "H.264"
                        : p.videoCodecConfig == StreamingPreferences::VCC_FORCE_HEVC ? "HEVC"
                        : p.videoCodecConfig == StreamingPreferences::VCC_FORCE_AV1  ? "AV1"
                                                                                     : "auto"},
        {"video-decoder", p.videoDecoderSelection == StreamingPreferences::VDS_FORCE_HARDWARE   ? "hardware"
                          : p.videoDecoderSelection == StreamingPreferences::VDS_FORCE_SOFTWARE ? "software"
                                                                                                : "auto"},
        {"hdr", p.enableHdr ? "true" : "false"},
        {"host-display-changes", p.hostDisplayChanges ? "true" : "false"},
        {"vsync", p.enableVsync ? "true" : "false"},
        {"frame-pacing", p.framePacing ? "true" : "false"},
        {"performance-overlay", p.showPerformanceOverlay ? "true" : "false"},
        {"keep-awake", p.keepAwake ? "true" : "false"},
        {"mouse-buttons-swap", p.swapMouseButtons ? "true" : "false"},
        {"reverse-scroll-direction", p.reverseScrollDirection ? "true" : "false"},
        {"audio-on-host", p.playAudioOnHost ? "true" : "false"},
        {"packet-size", QString::number(p.packetSize)}};
    const auto a = pane(), b = pane();
    return {{"version", 1},
            {"name", QStringLiteral("기본 작업 공간")},
            {"defaults", defaults},
            {"panes", QJsonArray{a, b}},
            {"layout",
             QJsonObject{{"direction", "horizontal"},
                         {"children", QJsonArray{QJsonObject{{"pane", a["id"]}}, QJsonObject{{"pane", b["id"]}}}}}},
            {"panelPinned", true},
            {"menuShortcut", "Ctrl+Alt+Shift+M"},
            {"audioPolicy", "selected"},
            {"connectOnOpen", false},
            {"autoReconnect", true},
            {"reconnectDelaySeconds", 1},
            {"connectionTimeoutSeconds", 3},
            {"focusFollowsMouse", false},
            {"holdTargetWhileKeysDown", true},
            {"systemKeys", "remote"},
            {"hostKey", "F12"},
            {"fullscreenShortcut", "Ctrl+Alt+Shift+F"},
            {"presets", QJsonArray{}}};
}

QJsonObject WorkspaceState::effective(const QJsonObject& defaults, const QJsonObject& overrides) {
    auto result = defaults;
    for (auto i = overrides.begin(); i != overrides.end(); ++i)
        result[i.key()] = i.value();
    return result;
}

QStringList WorkspaceState::optionKeys() {
    QStringList ordered{"resolution", "fps", "bitrate", "video-codec", "video-decoder", "host-display-changes", "hdr"};
    for (const auto& key : labels.keys())
        if (!ordered.contains(key))
            ordered.append(key);
    return ordered;
}
QString WorkspaceState::optionLabel(const QString& key) { return labels.value(key, key); }

QString WorkspaceState::validateOptions(const QJsonObject& options) {
    for (auto i = options.begin(); i != options.end(); ++i) {
        const auto key = i.key(), value = i.value().toString();
        if (!labels.contains(key))
            return QStringLiteral("알 수 없는 설정: ") + key;
        if (key == "resolution") {
            const auto match = QRegularExpression("^([1-9][0-9]{1,4})x([1-9][0-9]{1,4})$").match(value);
            if (!match.hasMatch() || match.captured(1).toInt() % 2 || match.captured(2).toInt() % 2 ||
                match.captured(1).toInt() > 65534 || match.captured(2).toInt() > 65534)
                return QStringLiteral("해상도는 짝수 가로x세로로 지정해 주세요.");
        } else if (key == "fps" || key == "bitrate" || key == "packet-size") {
            bool ok;
            const int n = value.toInt(&ok);
            if (!ok || (key == "fps" && (n < 10 || n > 480)) || (key == "bitrate" && (n < 500 || n > 500000)) ||
                (key == "packet-size" && n != 0 && (n < 1024 || n > 1392)))
                return optionLabel(key) + QStringLiteral(" 값이 유효하지 않습니다.");
        } else if (key == "video-codec") {
            if (!QStringList{"auto", "H.264", "HEVC", "AV1"}.contains(value))
                return QStringLiteral("지원하지 않는 코덱입니다.");
        } else if (key == "video-decoder") {
            if (!QStringList{"auto", "hardware", "software"}.contains(value))
                return QStringLiteral("지원하지 않는 디코더입니다.");
        } else if (value != "true" && value != "false")
            return optionLabel(key) + QStringLiteral(": true/false로 입력해 주세요.");
    }
    return {};
}

QStringList WorkspaceState::leafIds(const QJsonObject& node) {
    if (node.contains("pane"))
        return {node["pane"].toString()};
    QStringList ids;
    for (const auto& child : node["children"].toArray())
        ids += leafIds(child.toObject());
    return ids;
}

QString WorkspaceState::validate(const QJsonObject& state) {
    if (state["version"].toInt() != 1)
        return QStringLiteral("지원하지 않는 작업 공간 파일 버전입니다.");
    if (!state["defaults"].isObject() || !state["panes"].isArray() || state["panes"].toArray().size() > 128)
        return QStringLiteral("작업 공간 설정 형식 또는 화면 수가 유효하지 않습니다.");
    auto error = validateOptions(state["defaults"].toObject());
    if (!error.isEmpty())
        return error;
    QSet<QString> ids;
    for (const auto& value : state["panes"].toArray()) {
        const auto p = value.toObject();
        const auto id = p["id"].toString();
        if (id.isEmpty() || ids.contains(id))
            return QStringLiteral("화면 ID가 중복되거나 비어 있습니다.");
        ids.insert(id);
        error = validateOptions(p["overrides"].toObject());
        if (!error.isEmpty())
            return error;
    }
    QSet<QString> leaves;
    if (!validTree(state["layout"].toObject(), leaves, 0) || leaves.isEmpty())
        return QStringLiteral("화면 배치가 유효하지 않습니다.");
    for (const auto& id : leaves)
        if (!ids.contains(id))
            return QStringLiteral("배치의 화면 정보를 찾을 수 없습니다.");
    if (state.contains("menuShortcut")) {
        error = shortcutError(state["menuShortcut"].toString());
        if (!error.isEmpty())
            return error;
    }
    const auto hostKey = state["hostKey"].toString("F12");
    if (state.contains("connectionTimeoutSeconds") &&
        (!state["connectionTimeoutSeconds"].isDouble() || state["connectionTimeoutSeconds"].toDouble() < 1 ||
         state["connectionTimeoutSeconds"].toDouble() > 60 ||
         state["connectionTimeoutSeconds"].toDouble() != state["connectionTimeoutSeconds"].toInt()))
        return QStringLiteral("연결 끊김 감지 시간은 1~60초의 정수로 지정해 주세요.");
    if (state.contains("reconnectDelaySeconds") &&
        (!state["reconnectDelaySeconds"].isDouble() || state["reconnectDelaySeconds"].toInt() < 1 ||
         state["reconnectDelaySeconds"].toInt() > 60))
        return QStringLiteral("연결 복구 대기 시간은 1~60초로 지정해 주세요.");
    if (!QRegularExpression("^F([1-9]|1[0-9]|2[0-4])$").match(hostKey).hasMatch())
        return QStringLiteral("관리 전용 키는 F1~F24 중에서 선택해 주세요.");
    if (!QStringList{"remote", "fullscreen", "local"}.contains(state["systemKeys"].toString("remote")))
        return QStringLiteral("시스템 키 전달 설정이 유효하지 않습니다.");
    const auto fullscreen = normalizedShortcut(state["fullscreenShortcut"].toString("Ctrl+Alt+Shift+F"));
    error = shortcutError(fullscreen);
    if (!error.isEmpty()) return error;
    auto conflictsHost = [&hostKey](const QString& shortcut) {
        return normalizedShortcut(shortcut).section('+', -1) == hostKey;
    };
    if (conflictsHost(state["menuShortcut"].toString()) || conflictsHost(fullscreen))
        return QStringLiteral("관리 전용 키를 다른 직접 단축키에 사용할 수 없습니다.");
    const auto audio = state["audioPolicy"].toString("selected");
    if (!QStringList{"selected", "all", "muted"}.contains(audio))
        return QStringLiteral("오디오 정책이 유효하지 않습니다.");
    const auto presets = state["presets"].toArray();
    if ((state.contains("presets") && !state["presets"].isArray()) || presets.size() > 64)
        return QStringLiteral("프리셋 목록 형식 또는 개수가 유효하지 않습니다.");
    QSet<QString> shortcuts, presetIds;
    shortcuts.insert(normalizedShortcut(state["menuShortcut"].toString()));
    shortcuts.insert(fullscreen);
    for (const auto& value : presets) {
        const auto preset = value.toObject();
        if (preset["name"].toString().trimmed().isEmpty())
            return QStringLiteral("프리셋 이름을 입력해 주세요.");
        const auto id = preset["id"].toString();
        if (!id.isEmpty() && presetIds.contains(id))
            return QStringLiteral("프리셋 ID가 중복되었습니다.");
        presetIds.insert(id);
        const auto shortcut = normalizedShortcut(preset["shortcut"].toString());
        error = shortcutError(preset["shortcut"].toString(), true);
        if (!error.isEmpty())
            return error;
        if (!shortcut.isEmpty()) {
            if (conflictsHost(shortcut))
                return QStringLiteral("프리셋 직접 단축키에 관리 전용 키를 사용할 수 없습니다.");
            if (shortcuts.contains(shortcut))
                return QStringLiteral("프리셋 단축키가 다른 단축키와 중복됩니다.");
            shortcuts.insert(shortcut);
        }
        const QJsonObject snapshot{{"version", 1},
                                   {"defaults", effective(state["defaults"].toObject(), preset["defaults"].toObject())},
                                   {"panes", preset["panes"]},
                                   {"layout", preset["layout"]},
                                   {"audioPolicy", preset["audioPolicy"].toString("selected")}};
        error = validate(snapshot);
        if (!error.isEmpty())
            return QStringLiteral("프리셋 %1: ").arg(preset["name"].toString()) + error;
    }
    if (normalizedShortcut(state["menuShortcut"].toString()) == fullscreen)
        return QStringLiteral("관리 단축키가 전체화면 단축키와 중복됩니다.");
    return {};
}

QString WorkspaceState::normalizedShortcut(const QString& shortcut) {
    return QKeySequence::fromString(shortcut, QKeySequence::PortableText).toString(QKeySequence::PortableText);
}

QString WorkspaceState::shortcutError(const QString& shortcut, bool optional) {
    if (shortcut.isEmpty() && optional)
        return {};
    const auto sequence = QKeySequence::fromString(shortcut, QKeySequence::PortableText);
    if (sequence.isEmpty() || sequence.count() != 1)
        return QStringLiteral("단축키는 하나의 키 조합으로 지정해 주세요.");
#if QT_VERSION >= QT_VERSION_CHECK(6, 0, 0)
    const int combined = sequence[0].toCombined();
#else
    const int combined = sequence[0];
#endif
    const int key = combined & ~int(Qt::KeyboardModifierMask);
    const bool supported = (key >= Qt::Key_A && key <= Qt::Key_Z) || (key >= Qt::Key_0 && key <= Qt::Key_9) ||
                           (key >= Qt::Key_F1 && key <= Qt::Key_F24);
    if (!supported || !(combined & (Qt::CTRL | Qt::ALT | Qt::META)))
        return QStringLiteral("Ctrl·Alt·Meta 중 하나와 문자, 숫자 또는 F1~F24를 조합해 주세요.");
    if ((combined & Qt::META) || normalizedShortcut(shortcut) == "Alt+F4")
        return QStringLiteral("Windows/Meta 키 조합과 Alt+F4는 시스템 키 전달을 위해 예약되어 있습니다.");
    return {};
}

QJsonArray WorkspaceState::panesInLayoutOrder(const QJsonObject& state) {
    const auto visible = leafIds(state["layout"].toObject());
    const auto panes = state["panes"].toArray();
    QMap<QString, QJsonObject> byId;
    for (const auto& value : panes)
        byId.insert(value.toObject()["id"].toString(), value.toObject());
    QJsonArray ordered;
    for (const auto& id : visible)
        if (byId.contains(id))
            ordered.append(byId.value(id));
    for (const auto& value : panes)
        if (!visible.contains(value.toObject()["id"].toString()))
            ordered.append(value);
    return ordered;
}

QJsonObject WorkspaceState::swapPanePositions(const QJsonObject& state, const QString& source, const QString& target) {
    const auto visible = leafIds(state["layout"].toObject());
    if (source == target || !visible.contains(source) || !visible.contains(target))
        return state;
    std::function<QJsonObject(QJsonObject)> swap = [&](QJsonObject node) {
        if (node.contains("pane")) {
            const auto id = node["pane"].toString();
            if (id == source) node["pane"] = target;
            else if (id == target) node["pane"] = source;
        } else {
            QJsonArray children;
            for (const auto& child : node["children"].toArray())
                children.append(swap(child.toObject()));
            node["children"] = children;
        }
        return node;
    };
    auto result = state;
    result["layout"] = swap(state["layout"].toObject());
    return result;
}

QJsonObject WorkspaceState::withoutHiddenPanes(QJsonObject state) {
    const auto visible = leafIds(state["layout"].toObject());
    if (visible.isEmpty())
        return state;
    QJsonArray panes;
    for (const auto& value : state["panes"].toArray())
        if (visible.contains(value.toObject()["id"].toString()))
            panes.append(value);
    state["panes"] = panes;
    return state;
}

QJsonObject WorkspaceState::withoutPreset(QJsonObject state, const QString& presetId) {
    if (presetId.isEmpty())
        return state;
    QJsonArray presets;
    for (const auto& value : state["presets"].toArray())
        if (value.toObject()["id"].toString() != presetId)
            presets.append(value);
    state["presets"] = presets;
    if (state.value("activePreset").toString() == presetId)
        state.remove("activePreset");
    return state;
}

QJsonObject WorkspaceState::normalizePresets(QJsonObject state) {
    QJsonArray presets;
    for (const auto& value : state["presets"].toArray()) {
        auto preset = value.toObject();
        if (preset["id"].toString().isEmpty())
            preset["id"] = QUuid::createUuid().toString(QUuid::WithoutBraces);
        preset["shortcut"] = normalizedShortcut(preset["shortcut"].toString());
        presets.append(preset);
    }
    state["presets"] = presets;
    return state;
}

QJsonObject WorkspaceState::presetState(const QJsonObject& state, const QString& presetId) {
    for (const auto& value : state["presets"].toArray()) {
        const auto preset = value.toObject();
        if (preset["id"].toString() != presetId)
            continue;
        auto candidate = state;
        candidate["layout"] = preset["layout"];
        candidate["panes"] = preset["panes"];
        candidate["defaults"] = effective(state["defaults"].toObject(), preset["defaults"].toObject());
        candidate["audioPolicy"] = preset["audioPolicy"].toString(state["audioPolicy"].toString("selected"));
        candidate["activePreset"] = presetId;
        if (state["presetKeepConnections"].toBool(true)) {
            auto panes = candidate["panes"].toArray();
            const auto visible = leafIds(candidate["layout"].toObject());
            for (const auto& previous : state["panes"].toArray()) {
                auto pane = previous.toObject();
                const auto id = pane["id"].toString();
                if (visible.contains(id))
                    continue;
                pane["overrides"] = effective(state["defaults"].toObject(), pane["overrides"].toObject());
                bool found = false;
                for (int i = 0; i < panes.size(); ++i)
                    if (panes[i].toObject()["id"].toString() == id) {
                        panes[i] = pane;
                        found = true;
                        break;
                    }
                if (!found)
                    panes.append(pane);
            }
            candidate["panes"] = panes;
        }
        return candidate;
    }
    return {};
}

QJsonObject WorkspaceState::independentFour(const QJsonObject& layout, bool rows, const QString& referencePane) {
    const auto children = layout["children"].toArray();
    const auto direction = layout["direction"].toString();
    if (children.size() != 2 || (direction != "horizontal" && direction != "vertical")) return {};
    for (const auto& value : children) {
        const auto child = value.toObject();
        const auto leaves = child["children"].toArray();
        if (child["direction"].toString() != (direction == "horizontal" ? "vertical" : "horizontal") || leaves.size() != 2 ||
            !leaves[0].toObject().contains("pane") || !leaves[1].toObject().contains("pane")) return {};
    }
    auto result = layout;
    result.remove("grid");
    if ((direction == "vertical") == rows) return result;
    // Transpose the splitter tree, not pane identities. Keep each pane in its
    // spatial corner. The selected pane's old row/column supplies the shared
    // cross-boundary position when the two old positions differ.
    int reference = 0;
    if (leafIds(children[1].toObject()).contains(referencePane)) reference = 1;
    const auto weights = [](const QJsonObject& node) {
        const auto sizes = node["sizes"].toArray();
        return sizes.size() == 2 ? sizes : QJsonArray{1,1};
    };
    QJsonArray transposed;
    for (int i = 0; i < 2; ++i) {
        transposed.append(QJsonObject{{"direction", rows ? "horizontal" : "vertical"}, {"sizes", weights(layout)},
            {"children", QJsonArray{children[0].toObject()["children"].toArray()[i],
                                     children[1].toObject()["children"].toArray()[i]}}});
    }
    result["direction"] = rows ? "vertical" : "horizontal";
    result["sizes"] = weights(children[reference].toObject());
    result["children"] = transposed;
    return result;
}

QJsonObject WorkspaceState::replaceLeaf(const QJsonObject& layout, const QString& id, const QJsonObject& replacement) {
    if (layout["pane"].toString() == id)
        return replacement;
    auto node = layout;
    if (node.contains("children")) {
        QJsonArray children;
        for (const auto& child : node["children"].toArray())
            children.append(replaceLeaf(child.toObject(), id, replacement));
        node["children"] = children;
    }
    return node;
}

QJsonObject WorkspaceState::removeLeaf(const QJsonObject& layout, const QString& id) {
    if (layout["pane"].toString() == id)
        return {};
    auto node = layout;
    if (node.contains("children")) {
        QJsonArray children;
        for (const auto& child : node["children"].toArray()) {
            auto kept = removeLeaf(child.toObject(), id);
            if (!kept.isEmpty())
                children.append(kept);
        }
        if (children.size() == 1)
            return children.first().toObject();
        node["children"] = children;
        node.remove("sizes");
    }
    return node;
}

QStringList WorkspaceState::arguments(const QJsonObject& pane, const QJsonObject& defaults) {
    QStringList args{"stream",
                     pane["host"].toString(),
                     pane["app"].toString("Desktop"),
                     "--display-mode",
                     "windowed",
                     "--absolute-mouse",
                     "--no-quit-after",
                     "--no-background-gamepad",
                     "--no-mute-on-focus-loss"};
    const auto options = effective(defaults, pane["overrides"].toObject());
    for (auto i = options.begin(); i != options.end(); ++i) {
        if (i.key() == "packet-size" && i.value().toString() == "0")
            continue;
        if (values.contains(i.key()))
            args << "--" + i.key() << i.value().toString();
        else
            args << QStringLiteral("--") + (i.value().toString() == "false" ? "no-" : "") + i.key();
    }
    return args;
}

QString WorkspaceState::connectionKey(const QJsonObject& pane, const QJsonObject& defaults, int connectionTimeoutSeconds) {
    return QString::fromUtf8(QJsonDocument(QJsonObject{{"host", pane["host"]},
                                                       {"app", pane["app"]},
                                                       {"connectionTimeoutSeconds", connectionTimeoutSeconds},
                                                       {"options", effective(defaults, pane["overrides"].toObject())}})
                                 .toJson(QJsonDocument::Compact));
}
