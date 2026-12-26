// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#pragma once

#include <QJsonObject>
#include <QMainWindow>
#include <QMap>
#include <QPointer>
#include <QSet>
#include <QKeyEvent>
#include <QSharedPointer>
#include <QHash>
#include <QSslCertificate>
#include "workspacekeyboard.h"
#include "workspaceclipboard.h"

class ComputerManager;
class StreamingPreferences;
class QWindow;
class QDockWidget;
class QComboBox;
class QLineEdit;
class QTableWidget;
class QCheckBox;
class QLabel;
class QPushButton;
class QLocalServer;
class QLocalSocket;
class QKeySequenceEdit;
class QShortcut;
class QVBoxLayout;
class QListWidget;
class QListWidgetItem;
class QTabWidget;
class QToolBar;
class QDialog;
class QSlider;
class QSpinBox;
class QSplitter;
class QToolButton;
class WorkspacePaneDrag;

class WorkspaceWindow : public QMainWindow {
    Q_OBJECT
    friend class WorkspaceWindowTests;
  public:
    WorkspaceWindow(ComputerManager* manager, StreamingPreferences* preferences, QWindow* legacy);
    ~WorkspaceWindow() override;

  protected:
    void closeEvent(QCloseEvent* event) override;
    bool eventFilter(QObject* object, QEvent* event) override;

  private:
    struct Runtime;
    void buildUi();
    void applyAppearance();
    void fitPanels();
    void rebuildLayout();
    QWidget* buildNode(const QJsonObject& node);
    QJsonObject snapshotLayout(QWidget* widget) const;
    void ensurePane(const QString& id);
    void discardPreviewRuntimes();
    void selectPane(const QString& id, bool fromRemote = false);
    void refreshEditor();
    void readEditor();
    void refreshHosts();
    QJsonArray hostRows() const;
    QSet<QString> activeHostIds() const;
    QListWidgetItem* selectedHostItem() const;
    void showHostManager();
    void toggleHostFavorite(const QString& uuid);
    void unregisterHost(const QString& uuid);
    void disconnectHost(const QString& uuid);
    void connectHost(const QString& uuid);
    void pairHost(const QString& uuid);
    void refreshPaneLabels();
    void markDirty();
    bool apply();
    bool commitState(const QJsonObject& state, bool activate = false);
    void activatePreset(const QString& id);
    void updateShortcuts();
    void keyboardAction(const QString& action, bool fromWorker = false);
    bool followsMouse() const;
    void requestInput(Runtime* runtime, const QJsonValue& request, bool yielded = false, bool hover = false);
    void refreshPresetEditor();
    void updateUiState();
    void showHostMenu(const QPoint& point, QListWidget* list = nullptr);
    void showNotice(const QString& text);
    void setEditing(bool editing);
    void showPanel();
    void setImmersive(bool immersive);
    void toggleFullscreen();
    void updateReveal();
    void updateChrome();
    void fitToScreen();
    void addHost();
    void pairSelectedHost();
    void connectSelectedHost();
    void refreshApps();
    void cancelChanges();
    void updateRouting();
    void connectPane(const QString& id);
    void connectVisible();
    QSplitter* selectedSplitter() const;
    QPointer<QSplitter> m_SelectedBoundary;
    QPointer<QSplitter> m_HoveredBoundary;
    QLabel* m_BoundaryLabel = nullptr;
    void connectPending();
    void recoverWhenReady(Runtime* runtime, quint64 retry);
    void startWorker(Runtime* runtime);
    void stopWorker(Runtime* runtime, bool restart);
    void acceptWorker();
    void handleMessage(Runtime* runtime, const QJsonObject& message);
    void setClipboardCopyPending(const QString& id, bool pending);
    QSet<QString> m_ClipboardCopies;
    WorkspaceClipboard m_ClipboardCoordinator;
    void send(Runtime* runtime, const QJsonObject& message);
    void splitSelected(Qt::Orientation orientation);
    void swapPanePositions(const QString& source, const QString& target);
    void traceWorkspaceState(const QString& action) const;
    void hideSelected();
    void clearHiddenPanes();
    void restorePane(const QString& id);
    void updateLayoutEditor();
    void chooseTemplate(const QString& kind);
    void independentFour(bool rows);
    void savePreset();
    void deletePreset();
    void loadPreset();
    bool writeState(const QJsonObject& state);
    bool loadState(const QString& fileName);
    QJsonObject selectedConfig() const;
    int paneIndex(const QString& id) const;
    int paneNumber(const QString& id) const;
    QString hostName(const QString& uuid) const;

    ComputerManager* m_Manager;
    QPointer<QWindow> m_Legacy;
    QJsonObject m_Applied;
    QJsonObject m_Draft;
    QString m_FileName;
    QString m_UnreadableFile;
    QString m_AppliedFileName;
    QString m_Selected;
    bool m_Updating = false;
    bool m_Rebuilding = false;
    bool m_Editing = false;
    bool m_Closing = false;
    bool m_Immersive = false;
    bool m_Transitioning = false;
    bool m_RestoreMaximized = false;
    bool m_InspectorVisible = true;
    QMap<QString, bool> m_SectionExpanded;
    QMap<QString, Runtime*> m_Runtimes;
    QSet<QString> m_PendingConnections;
    QSet<QString> m_ConnectOnApply;
    QWidget* m_Canvas;
    QWidget* m_Root = nullptr;
    QWidget* m_Parking;
    WorkspacePaneDrag* m_PaneDrag = nullptr;
    QVBoxLayout* m_CanvasLayout;
    QDockWidget* m_Panel = nullptr;
    QDockWidget* m_LayoutPanel;
    QComboBox* m_PaneSelector;
    QComboBox* m_HostSelector;
    QComboBox* m_AppName;
    QComboBox* m_Scope;
    QWidget* m_Options;
    QMap<QString, QWidget*> m_OptionEditors;
    QCheckBox* m_Pinned;
    QCheckBox* m_AutoConnect;
    QCheckBox* m_AutoReconnect;
    QSpinBox* m_ReconnectDelay;
    QSpinBox* m_ConnectionTimeout;
    QCheckBox* m_FocusFollowsMouse;
    QCheckBox* m_HoldTarget;
    QComboBox* m_SystemKeys;
    QComboBox* m_HostKey;
    QKeySequenceEdit* m_FullscreenKey;
    WorkspaceKeyboard<QSharedPointer<QKeyEvent>> m_Keyboard;
    bool m_ReplayingKey = false;
    QCheckBox* m_KeepConnections;
    QComboBox* m_AudioPolicy;
    QComboBox* m_ThemeChoice = nullptr;
    QComboBox* m_FontChoice = nullptr;
    QSpinBox* m_UiFontSize = nullptr;
    QComboBox* m_Presets;
    QKeySequenceEdit* m_KeyEdit;
    QKeySequenceEdit* m_PresetKey;
    QShortcut* m_MenuShortcut;
    QList<QShortcut*> m_PresetShortcuts;
    QLabel* m_Toast = nullptr;
    QPushButton* m_Apply;
    QPushButton* m_Cancel;
    QToolButton* m_AllConnect;
    QPushButton* m_ConnectSelected;
    QPushButton* m_DisconnectSelected;
    QPushButton* m_PairAction;
    QToolButton* m_QuickPresets;
    QToolButton* m_ViewMenu;
    QLabel* m_ConnectionSummary;
    QLabel* m_SelectedHeading;
    QLabel* m_SelectedStatus;
    QPushButton* m_Edit;
    QLabel* m_Status;
    QLocalServer* m_Server;
    QToolBar* m_Bar;
    QWidget* m_HostsPanel = nullptr;
    QListWidget* m_HostList;
    QListWidget* m_DiscoveredHostList = nullptr;
    QLineEdit* m_HostSearch = nullptr;
    QComboBox* m_HostFilter = nullptr;
    QLabel* m_DiscoveryHeading = nullptr;
    QTabWidget* m_Tabs;
    QWidget* m_Footer;
    QWidget* m_Reveal;
    QLabel* m_SelectionLabel;
    QSlider* m_Ratio;
    QWidget* m_LayoutTools;
    QLabel* m_RatioLabel;
    QPushButton* m_HostAction;
    QLabel* m_HostTitle;
    QLabel* m_HostHelp;
    QToolButton* m_HiddenPanes;
    QPointer<QDialog> m_PairDialog;
    QString m_PairHost;
    bool m_HostRefreshScheduled = false;
    mutable QHash<QString,QPair<QSslCertificate,QString>> m_HostCertificateDigests;
};
