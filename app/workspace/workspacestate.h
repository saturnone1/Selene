// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QJsonObject>
#include <QJsonArray>
#include <QStringList>

class StreamingPreferences;

// Versioned user data. Pane identities remain stable when the layout changes.
namespace WorkspaceState {
QJsonObject create(const StreamingPreferences& preferences);
QJsonObject pane();
QJsonObject effective(const QJsonObject& defaults, const QJsonObject& overrides);
QString validate(const QJsonObject& state);
QString validateOptions(const QJsonObject& options);
QStringList optionKeys();
QString optionLabel(const QString& key);
QStringList arguments(const QJsonObject& pane, const QJsonObject& defaults);
QStringList leafIds(const QJsonObject& layout);
QJsonObject replaceLeaf(const QJsonObject& layout, const QString& id, const QJsonObject& replacement);
QJsonObject removeLeaf(const QJsonObject& layout, const QString& id);
QString connectionKey(const QJsonObject& pane, const QJsonObject& defaults, int connectionTimeoutSeconds = 3);
QString shortcutError(const QString& shortcut, bool optional = false);
QString normalizedShortcut(const QString& shortcut);
QJsonObject normalizePresets(QJsonObject state);
QJsonObject presetState(const QJsonObject& state, const QString& presetId);
QJsonObject withoutHiddenPanes(QJsonObject state);
QJsonObject withoutPreset(QJsonObject state, const QString& presetId);
QJsonObject swapPanePositions(const QJsonObject& state, const QString& source, const QString& target);
QJsonArray panesInLayoutOrder(const QJsonObject& state);
QJsonObject independentFour(const QJsonObject& layout, bool rows, const QString& referencePane);
} // namespace WorkspaceState
