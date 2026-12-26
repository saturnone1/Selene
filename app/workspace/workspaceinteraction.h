// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QApplication>

// Nested dialogs, menus and combo popups still receive worker IPC. Selection
// changes must not rebuild the controls that own these active interactions.
inline bool workspaceModalBlocksInput() {
    return QApplication::activeModalWidget() != nullptr || QApplication::activePopupWidget() != nullptr;
}
