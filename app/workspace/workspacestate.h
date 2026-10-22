#pragma once

#include <QJsonObject>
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
QString connectionKey(const QJsonObject& pane, const QJsonObject& defaults);
QString shortcutError(const QString& shortcut, bool optional = false);
QString normalizedShortcut(const QString& shortcut);
QJsonObject normalizePresets(QJsonObject state);
QJsonObject presetState(const QJsonObject& state, const QString& presetId);
} // namespace WorkspaceState
