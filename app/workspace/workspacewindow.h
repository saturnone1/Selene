#pragma once

#include <QJsonObject>
#include <QMainWindow>
#include <QMap>
#include <QPointer>
#include <QSet>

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
class QTabWidget;
class QToolBar;
class QDialog;
class QSlider;
class QSplitter;
class QToolButton;

class WorkspaceWindow : public QMainWindow {
    Q_OBJECT
  public:
    WorkspaceWindow(ComputerManager* manager, StreamingPreferences* preferences, QWindow* legacy);
    ~WorkspaceWindow() override;

  protected:
    void closeEvent(QCloseEvent* event) override;
    bool eventFilter(QObject* object, QEvent* event) override;

  private:
    struct Runtime;
    void buildUi();
    void rebuildLayout();
    QWidget* buildNode(const QJsonObject& node);
    QJsonObject snapshotLayout(QWidget* widget) const;
    void ensurePane(const QString& id);
    void selectPane(const QString& id, bool fromRemote = false);
    void refreshEditor();
    void readEditor();
    void refreshHosts();
    void refreshPaneLabels();
    void markDirty();
    bool apply();
    bool commitState(const QJsonObject& state, bool activate = false);
    void activatePreset(const QString& id);
    void updateShortcuts();
    void refreshPresetEditor();
    void updateUiState();
    void showHostMenu(const QPoint& point);
    void showNotice(const QString& text);
    void setEditing(bool editing);
    void showPanel();
    void setImmersive(bool immersive);
    void toggleFullscreen();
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
    void connectPending();
    void startWorker(Runtime* runtime);
    void stopWorker(Runtime* runtime, bool restart);
    void acceptWorker();
    void handleMessage(Runtime* runtime, const QJsonObject& message);
    void send(Runtime* runtime, const QJsonObject& message);
    void splitSelected(Qt::Orientation orientation);
    void hideSelected();
    void restorePane(const QString& id);
    void updateLayoutEditor();
    void chooseTemplate(const QString& kind);
    void savePreset();
    void loadPreset();
    bool writeState(const QJsonObject& state);
    bool loadState(const QString& fileName);
    QJsonObject selectedConfig() const;
    int paneIndex(const QString& id) const;
    QString hostName(const QString& uuid) const;

    ComputerManager* m_Manager;
    QPointer<QWindow> m_Legacy;
    QJsonObject m_Applied;
    QJsonObject m_Draft;
    QString m_FileName;
    QString m_AppliedFileName;
    QString m_Selected;
    bool m_Updating = false;
    bool m_Rebuilding = false;
    bool m_Editing = false;
    bool m_Closing = false;
    bool m_Immersive = false;
    bool m_Transitioning = false;
    bool m_InspectorVisible = true;
    QMap<QString, bool> m_SectionExpanded;
    QMap<QString, Runtime*> m_Runtimes;
    QSet<QString> m_PendingConnections;
    QSet<QString> m_ConnectOnApply;
    QWidget* m_Canvas;
    QWidget* m_Root = nullptr;
    QWidget* m_Parking;
    QVBoxLayout* m_CanvasLayout;
    QDockWidget* m_Panel;
    QDockWidget* m_LayoutPanel;
    QComboBox* m_PaneSelector;
    QComboBox* m_HostSelector;
    QComboBox* m_AppName;
    QComboBox* m_Scope;
    QWidget* m_Options;
    QMap<QString, QWidget*> m_OptionEditors;
    QCheckBox* m_Pinned;
    QCheckBox* m_AutoConnect;
    QCheckBox* m_KeepConnections;
    QComboBox* m_AudioPolicy;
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
    QWidget* m_HostsPanel;
    QListWidget* m_HostList;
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
};
