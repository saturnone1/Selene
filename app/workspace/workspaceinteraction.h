#pragma once

#include <QApplication>

// Nested dialogs, menus and combo popups still receive worker IPC. Selection
// changes must not rebuild the controls that own these active interactions.
inline bool workspaceModalBlocksInput() {
    return QApplication::activeModalWidget() != nullptr || QApplication::activePopupWidget() != nullptr;
}
