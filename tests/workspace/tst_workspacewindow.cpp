#include <QtTest>
#include "workspace/workspacewindow.h"
#include "workspace/workspacestate.h"
#include "backend/computermanager.h"
#include <QApplication>
#include <QCheckBox>
#include <QComboBox>
#include <QDockWidget>
#include <QFrame>
#include <QJsonArray>
#include <QJsonDocument>
#include <QPushButton>
#include <QSaveFile>
#include <QSettings>
#include <QTabWidget>
#include <QTemporaryDir>
#include <QVBoxLayout>
#include <memory>
#include <QMessageBox>
#include <QTimer>
#include <QMenu>
#include <QSpinBox>
#include <QToolBar>
#include <QToolButton>
#include <QSplitter>
#include <QSplitterHandle>
#include <QSlider>
#include <QLabel>
#include <QDir>
#include <QFileInfo>
#include <QDialog>
#include "workspace/workspaceappearance.h"
#include "workspace/workspacesplitter.h"

// The production main owns this flag; UI tests use synchronous logging.
QAtomicInt g_AsyncLoggingEnabled{0};

class WorkspaceWindowTests : public QObject {
    Q_OBJECT
    std::unique_ptr<QTemporaryDir> m_Directory;
    std::unique_ptr<ComputerManager> m_Manager;
    std::unique_ptr<WorkspaceWindow> m_Window;
    QString m_First;
    void settle() { QCoreApplication::processEvents(); QTest::qWait(20); }
    QStringList selectedFrames() {
        QStringList result;
        for (auto* frame : m_Window->findChildren<QFrame*>("pane"))
            if (frame->property("selected").toBool() && frame->isVisible())
                result.append(frame->property("workspacePane").toString());
        return result;
    }
  private slots:
    void init() {
        m_Directory = std::make_unique<QTemporaryDir>();
        QVERIFY(m_Directory->isValid());
        QSettings::setDefaultFormat(QSettings::IniFormat);
        QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, m_Directory->path());
        QSettings().setValue("workspace/appearance/font", "noto-sans-kr");
        auto* preferences = StreamingPreferences::get();
        preferences->enableMdns = false;
        auto state = WorkspaceState::create(*preferences);
        state["connectOnOpen"] = false;
        m_First = state["panes"].toArray()[0].toObject()["id"].toString();
        const auto path = m_Directory->filePath("workspace.json");
        QSaveFile file(path);
        QVERIFY(file.open(QIODevice::WriteOnly));
        QVERIFY(file.write(QJsonDocument(state).toJson()) > 0);
        QVERIFY(file.commit());
        qputenv("MOONLIGHT_WORKSPACE_FILE", path.toUtf8());
        m_Manager = std::make_unique<ComputerManager>(preferences);
        m_Window = std::make_unique<WorkspaceWindow>(m_Manager.get(), preferences, nullptr);
        m_Window->show();
        settle();
    }
    void cleanup() {
        m_Window.reset();
        m_Manager.reset();
        m_Directory.reset();
        qunsetenv("MOONLIGHT_WORKSPACE_FILE");
    }
    void quadTemplateResetsUnequalColumnsAndKeepsEqualGeometry() {
        m_Window->chooseTemplate("quad");
        const auto panes = m_Window->m_Draft["panes"];
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto leaf = [&](int i) { return QJsonObject{{"pane", ids[i]}}; };
        auto column = [&](int i) { return QJsonObject{{"direction", "vertical"}, {"sizes", QJsonArray{1, 1}},
                                                     {"children", QJsonArray{leaf(i), leaf(i + 1)}}}; };
        m_Window->m_Draft["layout"] = QJsonObject{{"direction", "horizontal"}, {"sizes", QJsonArray{602, 299}},
                                                 {"children", QJsonArray{column(0), column(2)}}};
        m_Window->rebuildLayout();
        settle();
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        for (int width : {800, 1714, 2560}) for (bool editing : {true, false}) {
            m_Window->resize(width, 1100);
            m_Window->setEditing(editing);
            settle();
            auto* root = qobject_cast<QSplitter*>(m_Window->m_Root);
            QVERIFY(root);
            QVERIFY(qAbs(root->sizes()[0] - root->sizes()[1]) <= 1);
            for (int i = 0; i < 2; ++i) {
                auto* row = qobject_cast<QSplitter*>(root->widget(i));
                QVERIFY(row);
                QVERIFY2(qAbs(row->sizes()[0] - row->sizes()[1]) <= 1,
                         qPrintable(QString("Unequal panes at width %1: %2/%3").arg(width).arg(row->sizes()[0]).arg(row->sizes()[1])));
            }
            QCOMPARE(m_Window->m_Draft["panes"], panes);
        }
    }
    void balancingFourPanesIncludesOuterColumnsWithoutRebuildingFrames() {
        m_Window->chooseTemplate("quad");
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto leaf = [&](int i) { return QJsonObject{{"pane", ids[i]}}; };
        auto column = [&](int i) { return QJsonObject{{"direction", "vertical"}, {"sizes", QJsonArray{3, 2}},
                                                     {"children", QJsonArray{leaf(i), leaf(i + 1)}}}; };
        m_Window->m_Draft["layout"] = QJsonObject{{"direction", "horizontal"}, {"sizes", QJsonArray{602, 299}},
                                                 {"children", QJsonArray{column(0), column(2)}}};
        m_Window->rebuildLayout();
        QVERIFY(m_Window->apply());
        const auto before = m_Window->m_Applied;
        m_Window->setEditing(true);
        settle();
        const auto frames = m_Window->findChildren<QFrame*>("pane");
        m_Window->m_LayoutTools->findChild<QPushButton*>("balanceLayout")->click();
        settle();
        for (auto* split : m_Window->m_Canvas->findChildren<QSplitter*>())
            QVERIFY(qAbs(split->sizes()[0] - split->sizes()[1]) <= 1);
        QCOMPARE(m_Window->findChildren<QFrame*>("pane"), frames);
        QCOMPARE(m_Window->m_Draft["panes"], before["panes"]);
        QCOMPARE(m_Window->m_Draft["defaults"], before["defaults"]);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), before["layout"].toObject());
        m_Window->setEditing(true);
        m_Window->m_LayoutTools->findChild<QPushButton*>("balanceLayout")->click();
        QVERIFY(m_Window->apply());
        m_Window->rebuildLayout();
        settle();
        for (auto* split : m_Window->m_Canvas->findChildren<QSplitter*>())
            QVERIFY(qAbs(split->sizes()[0] - split->sizes()[1]) <= 1);
    }
    void managementSelectionIgnoresHoverButAcceptsClicks() {
        m_Window->m_Applied["focusFollowsMouse"] = true;
        m_Window->m_Pinned->setChecked(true);
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        QVERIFY(ids.size() >= 2);
        auto* other = m_Window->m_Runtimes.value(ids[1]);
        QVERIFY(other);
        QVERIFY(!m_Window->followsMouse());
        for (auto* frame : m_Window->findChildren<QFrame*>("pane"))
            if (frame->property("workspacePane").toString() == ids[1]) QTest::mouseClick(frame,Qt::LeftButton);
        QCOMPARE(m_Window->m_Selected, ids[1]);
        m_Window->selectPane(ids[0]);
        m_Window->requestInput(other, "1", false, true);
        QCOMPARE(m_Window->m_Selected, ids[0]);
        m_Window->requestInput(other, "2", false, false);
        QCOMPARE(m_Window->m_Selected, ids[1]);
        m_Window->selectPane(ids[0]);
        m_Window->showFullScreen();
        m_Window->setImmersive(true);
        settle();
        QVERIFY(m_Window->followsMouse());
        m_Window->showPanel();
        settle();
        QVERIFY(m_Window->isFullScreen());
        QVERIFY(!m_Window->followsMouse());
        // Reject delayed hover requests, including a handoff already in flight.
        m_Window->requestInput(other, "3", false, true);
        m_Window->requestInput(other, "4", true, true);
        QCOMPARE(m_Window->m_Selected, ids[0]);
        m_Window->requestInput(other, "5", false, false);
        QCOMPARE(m_Window->m_Selected, ids[1]);
        m_Window->setImmersive(true);
        QVERIFY(m_Window->followsMouse());
        m_Window->m_Applied["focusFollowsMouse"] = false;
        QVERIFY(!m_Window->followsMouse());
        m_Window->showNormal();
    }
    void dividerSelectionIsIndependentAndGridMovesAsOneBoundary() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        m_Window->setEditing(true);
        settle();
        const auto selectedPane = m_Window->m_Selected;
        const auto panes = m_Window->m_Draft["panes"];
        auto* root = qobject_cast<QSplitter*>(m_Window->m_Root);
        auto* top = qobject_cast<QSplitter*>(root->widget(0));
        auto* bottom = qobject_cast<QSplitter*>(root->widget(1));
        QVERIFY(root->property("workspaceGrid").toBool());
        QVERIFY(!m_Window->m_Ratio->isEnabled());
        QVERIFY(m_Window->m_SelectionLabel->text().contains(tr("4분할 격자")));
        QEvent enter(QEvent::Enter);
        m_Window->eventFilter(top->handle(1),&enter);
        QVERIFY(top->property("boundaryHovered").toBool());
        QVERIFY(bottom->property("boundaryHovered").toBool());
        QVERIFY(!root->property("boundaryHovered").toBool());
        QVERIFY(!m_Window->selectedSplitter());
        QEvent leave(QEvent::Leave);
        m_Window->eventFilter(top->handle(1),&leave);
        QVERIFY(!bottom->property("boundaryHovered").toBool());
        QTest::mouseClick(top->handle(1), Qt::LeftButton);
        settle();
        QCOMPARE(m_Window->selectedSplitter(), top);
        QCOMPARE(m_Window->m_Selected, selectedPane);
        QVERIFY(top->property("editScope").toBool());
        QVERIFY(bottom->property("editScope").toBool());
        QVERIFY(!root->property("editScope").toBool());
        m_Window->m_Ratio->setValue(63);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(top), (QList<int>{63,37}));
        QCOMPARE(WorkspaceSplitter::proportions(bottom), (QList<int>{63,37}));
        QTest::mouseClick(root->handle(1), Qt::LeftButton);
        m_Window->m_Ratio->setValue(42);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(root), (QList<int>{42,58}));
        QVERIFY(root->property("editScope").toBool());
        QVERIFY(!top->property("editScope").toBool());
        QCOMPARE(m_Window->m_Draft["panes"], panes);
        QVERIFY(m_Window->apply());
        m_Window->setEditing(true);
        QVERIFY(!m_Window->m_Ratio->isEnabled());
        m_Window->rebuildLayout();
        settle();
        root = qobject_cast<QSplitter*>(m_Window->m_Root);
        QCOMPARE(WorkspaceSplitter::proportions(root), (QList<int>{42,58}));
        QCOMPARE(WorkspaceSplitter::proportions(qobject_cast<QSplitter*>(root->widget(1))), (QList<int>{63,37}));
    }
    void freeDividersMoveOnlyTheirOwnRegionAndCancelRestoresRatios() {
        m_Window->chooseTemplate("quad");
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto column = [&](int i) { return QJsonObject{{"direction", "vertical"}, {"sizes", QJsonArray{1,1}},
            {"children", QJsonArray{QJsonObject{{"pane",ids[i]}}, QJsonObject{{"pane",ids[i+1]}}}}}; };
        m_Window->m_Draft["layout"] = QJsonObject{{"direction","horizontal"},{"sizes",QJsonArray{1,1}},
            {"children",QJsonArray{column(0),column(2)}}};
        m_Window->rebuildLayout();
        QVERIFY(m_Window->apply());
        const auto before = m_Window->m_Applied;
        m_Window->setEditing(true);
        settle();
        QVERIFY(m_Window->m_SelectionLabel->text().contains(tr("자유 분할")));
        auto* root = qobject_cast<QSplitter*>(m_Window->m_Root);
        auto* left = qobject_cast<QSplitter*>(root->widget(0));
        auto* right = qobject_cast<QSplitter*>(root->widget(1));
        const auto frames = m_Window->findChildren<QFrame*>("pane");
        QTest::mouseClick(left->handle(1),Qt::LeftButton);
        m_Window->m_Ratio->setValue(67);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(left),(QList<int>{67,33}));
        QCOMPARE(WorkspaceSplitter::proportions(right),(QList<int>{1,1}));
        QCOMPARE(WorkspaceSplitter::proportions(root),(QList<int>{1,1}));
        QVERIFY(left->property("editScope").toBool());
        QVERIFY(!right->property("editScope").toBool());
        QCOMPARE(m_Window->findChildren<QFrame*>("pane"),frames);
        QCOMPARE(m_Window->m_Draft["panes"],before["panes"]);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),before["layout"].toObject());
        QVERIFY(!m_Window->m_SelectedBoundary);
        // Splitting an individual pane leaves grid mode and its coupling.
        m_Window->chooseTemplate("quad");
        m_Window->splitSelected(Qt::Horizontal);
        QVERIFY(!qobject_cast<QSplitter*>(m_Window->m_Root)->property("workspaceGrid").toBool());
        QVERIFY(m_Window->m_SelectionLabel->text().contains(tr("자유 분할")));
    }
    void paneHighlightIsVisibleInBothThemesWithoutChangingContentSize() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        m_Window->resize(1500,950);
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        for (const auto& theme : {QString("dark"),QString("light")}) for (bool editing : {false,true}) {
            m_Window->m_ThemeChoice->setCurrentIndex(m_Window->m_ThemeChoice->findData(theme));
            m_Window->setEditing(editing);
            m_Window->selectPane(ids[0]);
            settle();
            QFrame* frame = nullptr;
            for (auto* candidate : m_Window->findChildren<QFrame*>("pane"))
                if(candidate->property("workspacePane").toString()==ids[0]) frame=candidate;
            QVERIFY(frame);
            auto* title=frame->findChild<QPushButton*>("paneTitle");
            QVERIFY(title->text().contains(tr("선택됨")));
            const auto content=frame->contentsRect();
            const auto rendered=frame->grab().toImage();
            const auto expected=QColor(WorkspaceAppearance::paneHighlight(theme=="dark"));
            QCOMPARE(rendered.pixelColor(qRound(rendered.devicePixelRatio()),rendered.height()/2),expected);
            m_Window->selectPane(ids[1]);
            settle();
            QCOMPARE(frame->contentsRect(),content);
            QVERIFY(!title->text().contains(tr("선택됨")));
            m_Window->selectPane(ids[0]);
            if (editing) {
                auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
                QTest::mouseClick(qobject_cast<QSplitter*>(root->widget(0))->handle(1),Qt::LeftButton);
                settle();
                const auto ratioImage=m_Window->m_Ratio->grab().toImage();
                QCOMPARE(ratioImage.pixelColor(ratioImage.width()/4,ratioImage.height()/2),
                         QColor(WorkspaceAppearance::boundaryHighlight(theme=="dark")));
                QVERIFY(m_Window->m_BoundaryLabel->width() >= m_Window->m_BoundaryLabel->minimumSizeHint().width());
            }
            const auto directory=qEnvironmentVariable("MOONLIGHT_UI_TEST_ARTIFACTS",
                QDir::temp().absoluteFilePath("moonlight-workspace-ui-tests"));
            QVERIFY(QDir().mkpath(directory));
            QVERIFY(m_Window->grab().save(directory+"/boundary-"+theme+(editing?"-edit":"-manage")+".png"));
        }
    }
    void rowsCanHaveDifferentWidthsWithPositionsSettingsAndUndoPreserved() {
        m_Window->chooseTemplate("quad");
        const auto ids=WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        auto column=[&](int i) {return QJsonObject{{"direction","vertical"},{"sizes",QJsonArray{1,1}},
            {"children",QJsonArray{QJsonObject{{"pane",ids[i]}},QJsonObject{{"pane",ids[i+1]}}}}};};
        m_Window->m_Draft["layout"]=QJsonObject{{"direction","horizontal"},{"sizes",QJsonArray{52,48}},
            {"children",QJsonArray{column(0),column(2)}}};
        m_Window->rebuildLayout();
        QVERIFY(m_Window->apply());
        const auto before=m_Window->m_Applied;
        const auto runtimes=m_Window->m_Runtimes;
        m_Window->selectPane(ids[1]);
        m_Window->setEditing(true);
        m_Window->m_LayoutPanel->findChild<QPushButton*>("independentRows")->click();
        settle();
        auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
        QCOMPARE(root->orientation(),Qt::Vertical);
        QVERIFY(!root->property("workspaceGrid").toBool());
        auto* top=qobject_cast<QSplitter*>(root->widget(0));
        auto* bottom=qobject_cast<QSplitter*>(root->widget(1));
        QCOMPARE(top->widget(0)->property("workspacePane").toString(),ids[0]);
        QCOMPARE(top->widget(1)->property("workspacePane").toString(),ids[2]);
        QCOMPARE(bottom->widget(0)->property("workspacePane").toString(),ids[1]);
        QCOMPARE(bottom->widget(1)->property("workspacePane").toString(),ids[3]);
        QCOMPARE(m_Window->selectedSplitter(),bottom);
        const auto topWidth=top->widget(0)->width();
        m_Window->m_Ratio->setValue(70);
        settle();
        QCOMPARE(WorkspaceSplitter::proportions(top),(QList<int>{52,48}));
        QCOMPARE(WorkspaceSplitter::proportions(bottom),(QList<int>{70,30}));
        QCOMPARE(top->widget(0)->width(),topWidth);
        QVERIFY(bottom->widget(0)->width()>topWidth);
        QCOMPARE(m_Window->m_Draft["panes"],before["panes"]);
        QCOMPARE(m_Window->m_Draft["defaults"],before["defaults"]);
        QCOMPARE(m_Window->m_Runtimes,runtimes);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),before["layout"].toObject());
        m_Window->setEditing(true);
        m_Window->m_LayoutPanel->findChild<QPushButton*>("independentRows")->click();
        m_Window->m_Ratio->setValue(70);
        QVERIFY(m_Window->apply());
        const auto saved=m_Window->m_Applied;
        m_Window->rebuildLayout();
        settle();
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),saved["layout"].toObject());
        // Presets preserve the independently sized rows as well.
        auto preset=[](const QJsonObject& state,const QString& id) {return QJsonObject{{"id",id},{"name",id},
            {"layout",state["layout"]},{"panes",state["panes"]},{"defaults",state["defaults"]},{"shortcut",""}};};
        auto candidate=saved;
        candidate["presets"]=QJsonArray{preset(before,"columns"),preset(saved,"rows")};
        QVERIFY(m_Window->commitState(candidate));
        m_Window->activatePreset("columns");
        m_Window->activatePreset("rows");
        QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),saved["layout"].toObject());
        m_Window->setEditing(true);
        m_Window->m_LayoutPanel->findChild<QPushButton*>("independentColumns")->click();
        settle();
        root=qobject_cast<QSplitter*>(m_Window->m_Root);
        QCOMPARE(root->orientation(),Qt::Horizontal);
        auto* left=qobject_cast<QSplitter*>(root->widget(0));
        auto* right=qobject_cast<QSplitter*>(root->widget(1));
        QCOMPARE(left->widget(0)->property("workspacePane").toString(),ids[0]);
        QCOMPARE(left->widget(1)->property("workspacePane").toString(),ids[1]);
        const auto rightHeight=right->widget(0)->height();
        m_Window->m_Ratio->setValue(35);
        settle();
        QCOMPARE(right->widget(0)->height(),rightHeight);
        QVERIFY(left->widget(0)->height()<rightHeight);
        QCOMPARE(m_Window->m_Runtimes,runtimes);
    }
    void foreignDialogDividerCannotBecomeWorkspaceSelection() {
        m_Window->chooseTemplate("quad");
        m_Window->setEditing(true);
        QDialog dialog(m_Window.get());
        auto* layout=new QVBoxLayout(&dialog);
        auto* split=new QSplitter(Qt::Horizontal,&dialog);
        split->addWidget(new QWidget);
        split->addWidget(new QWidget);
        layout->addWidget(split);
        dialog.resize(400,200);
        dialog.show();
        settle();
        QTest::mouseClick(split->handle(1),Qt::LeftButton);
        QVERIFY(!m_Window->selectedSplitter());
        QVERIFY(!m_Window->m_Ratio->isEnabled());
        dialog.close();
    }
    void dividerRatioReflectsNarrowAndWideSavedRegions() {
        m_Window->resize(1800,1000);
        m_Window->chooseTemplate("quad");
        auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
        auto* row=qobject_cast<QSplitter*>(root->widget(0));
        for (int percent : {5,95}) {
            WorkspaceSplitter::setProportions(row,{percent,100-percent});
            settle();
            QTest::mouseClick(row->handle(1),Qt::LeftButton);
            const auto sizes=row->sizes();
            const auto actual=qRound(100.0*sizes[0]/(sizes[0]+sizes[1]));
            QCOMPARE(m_Window->m_Ratio->value(),actual);
            m_Window->m_Ratio->setValue(percent==5 ? 6 : 94);
            QCOMPARE(WorkspaceSplitter::proportions(row),(percent==5 ? QList<int>{6,94} : QList<int>{94,6}));
        }
    }
    void immersiveRoundTripRestoresSelectionAndBoundaryPresentation() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto original=m_Window->m_Applied;
        for (const auto& theme : {QString("dark"),QString("light")}) {
            m_Window->m_ThemeChoice->setCurrentIndex(m_Window->m_ThemeChoice->findData(theme));
            m_Window->setEditing(true);
            auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
            QTest::mouseClick(root->handle(1),Qt::LeftButton);
            m_Window->setImmersive(true);
            settle();
            QVERIFY(!m_Window->m_LayoutTools->isVisible());
            for(auto* frame:m_Window->findChildren<QFrame*>("pane")) if(frame->isVisible())
                QCOMPARE(frame->contentsRect(),frame->rect());
            m_Window->setImmersive(false);
            settle();
            QCOMPARE(m_Window->selectedSplitter(),root);
            QVERIFY(root->property("editScope").toBool());
            m_Window->cancelChanges();
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root),original["layout"].toObject());
        }
    }
    void repeatedSplitCancelDoesNotAccumulatePreviewRuntimes() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto baseline=m_Window->m_Applied;
        const auto runtimes=m_Window->m_Runtimes;
        const int frameCount=m_Window->findChildren<QFrame*>("pane").size();
        for(int cycle=0;cycle<8;++cycle) {
            m_Window->setEditing(true);
            m_Window->independentFour(cycle%2==0);
            m_Window->m_Ratio->setValue(35+cycle*4);
            m_Window->splitSelected(cycle%2 ? Qt::Horizontal : Qt::Vertical);
            settle();
            m_Window->cancelChanges();
            settle();
            QCOMPARE(m_Window->m_Runtimes,runtimes);
            QCOMPARE(m_Window->findChildren<QFrame*>("pane").size(),frameCount);
            QCOMPARE(m_Window->m_Draft,baseline);
            QCOMPARE(selectedFrames(),(QStringList{m_Window->m_Selected}));
        }
    }
    void onlyLeftDoubleClickBalancesDivider() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        m_Window->setEditing(true);
        auto* root=qobject_cast<QSplitter*>(m_Window->m_Root);
        WorkspaceSplitter::setProportions(root,{35,65});
        settle();
        QTest::mouseDClick(root->handle(1),Qt::RightButton);
        QCOMPARE(WorkspaceSplitter::proportions(root),(QList<int>{35,65}));
        QTest::mouseDClick(root->handle(1),Qt::LeftButton);
        QCOMPARE(WorkspaceSplitter::proportions(root),(QList<int>{1,1}));
    }
    void cancelNewPaneRestoresSelection() {
        m_Window->splitSelected(Qt::Horizontal);
        settle();
        QVERIFY(m_Window->m_Selected != m_First);
        m_Window->cancelChanges();
        settle();
        QCOMPARE(m_Window->m_Selected, m_First);
        QCOMPARE(selectedFrames(), (QStringList{m_First}));
    }
    void clearingHiddenSelectionRestoresHighlight() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        m_Window->selectPane(ids.last());
        m_Window->setEditing(true);
        m_Window->hideSelected();
        m_Window->selectPane(ids.last()); // Hidden panes are selectable in the settings selector.
        QTimer::singleShot(0, [] {
            if (auto* box = qobject_cast<QMessageBox*>(QApplication::activeModalWidget()))
                box->button(QMessageBox::Yes)->click();
        });
        m_Window->clearHiddenPanes();
        settle();
        QCOMPARE(m_Window->m_Draft["panes"].toArray().size(), 3);
        QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
    }
    void enteringEditFromHiddenSelectionRestoresHighlight() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        m_Window->selectPane(ids.last());
        m_Window->setEditing(true);
        m_Window->hideSelected();
        m_Window->selectPane(ids.last());
        m_Window->setEditing(false);
        m_Window->setEditing(true);
        settle();
        QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
    }
    void settingsSurviveScopeTabCycles() {
        const auto defaults = m_Window->m_Draft["defaults"];
        const auto panes = m_Window->m_Draft["panes"];
        for (int cycle = 0; cycle < 4; ++cycle) for (int tab : {1, 2, 0, 2, 1, 0}) {
            m_Window->m_Tabs->setCurrentIndex(tab);
            settle();
            m_Window->readEditor();
            QCOMPARE(m_Window->m_Draft["defaults"], defaults);
            QCOMPARE(m_Window->m_Draft["panes"], panes);
        }
    }
    void panelReopensAfterAlreadyLeavingImmersiveMode() {
        m_Window->m_InspectorVisible = false;
        m_Window->updateChrome();
        m_Window->setImmersive(true);
        m_Window->setImmersive(false);
        QVERIFY(!m_Window->m_Panel->isVisible());
        m_Window->showPanel();
        settle();
        QVERIFY(m_Window->m_Panel->isVisible());
    }
    void menusBlockLateKeyboardActions() {
        QMenu menu(m_Window.get());
        menu.addAction(tr("선택 중"));
        menu.popup(m_Window->mapToGlobal(QPoint(80, 80)));
        settle();
        const auto selected = m_Window->m_Selected;
        m_Window->keyboardAction("fullscreen", true);
        QVERIFY(!m_Window->isFullScreen());
        QCOMPARE(m_Window->m_Selected, selected);
        menu.hide();
    }
    void hiddenMenuTracksPaneRenumbering() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto ids = WorkspaceState::leafIds(m_Window->m_Draft["layout"].toObject());
        m_Window->selectPane(ids.last());
        m_Window->setEditing(true);
        m_Window->hideSelected();
        QVERIFY(m_Window->m_HiddenPanes->menu()->actions().first()->text().contains(tr("화면 4")));
        const auto panes = m_Window->m_Draft["panes"].toArray();
        m_Window->m_Draft["panes"] = QJsonArray{panes[0], panes[3], panes[1], panes[2]};
        m_Window->refreshEditor();
        QVERIFY(m_Window->m_HiddenPanes->menu()->actions().first()->text().contains(tr("화면 2")));
    }
    void presetsRestoreAfterEditCancelAndViewChanges() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto original = m_Window->m_Applied;
        const auto ids = WorkspaceState::leafIds(original["layout"].toObject());
        const auto moved = WorkspaceState::swapPanePositions(original, ids.first(), ids.last());
        auto preset = [](const QJsonObject& state, const QString& id) {
            return QJsonObject{{"id", id}, {"name", id}, {"layout", state["layout"]},
                               {"defaults", state["defaults"]}, {"panes", state["panes"]}, {"shortcut", ""}};
        };
        auto candidate = original;
        candidate["presets"] = QJsonArray{preset(original, "original"), preset(moved, "moved")};
        QVERIFY(m_Window->commitState(candidate));
        for (int cycle = 0; cycle < 3; ++cycle) {
            m_Window->activatePreset("moved");
            settle();
            QCOMPARE(WorkspaceState::leafIds(m_Window->snapshotLayout(m_Window->m_Root)),
                     WorkspaceState::leafIds(moved["layout"].toObject()));
            m_Window->setEditing(true);
            m_Window->swapPanePositions(ids.first(), ids[1]);
            m_Window->cancelChanges();
            m_Window->setImmersive(true);
            m_Window->setImmersive(false);
            m_Window->activatePreset("original");
            settle();
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), original["layout"].toObject());
            QCOMPARE(m_Window->m_Applied["panes"], original["panes"]);
            QCOMPARE(m_Window->m_Applied["defaults"], original["defaults"]);
            QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
        }
    }
    void realWindowLayoutSurvivesAppearanceAndEditCycles() {
        m_Window->chooseTemplate("quad");
        QVERIFY(m_Window->apply());
        const auto baseline = m_Window->snapshotLayout(m_Window->m_Root);
        const auto panes = m_Window->m_Applied["panes"];
        for (int pixels : {20, 12, 14}) for (const auto& theme : {QString("dark"), QString("light")}) for (int width : {800, 1760}) {
            m_Window->m_UiFontSize->setValue(pixels);
            m_Window->m_ThemeChoice->setCurrentIndex(m_Window->m_ThemeChoice->findData(theme));
            m_Window->resize(width, 900);
            settle();
            m_Window->setEditing(true);
            settle();
            QCOMPARE(m_Window->width(), width);
            m_Window->cancelChanges();
            m_Window->setImmersive(true);
            settle();
            QVERIFY(!m_Window->m_Panel->isVisible());
            m_Window->setImmersive(false);
            settle();
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), baseline);
            QCOMPARE(m_Window->m_Applied["panes"], panes);
            QVERIFY(m_Window->m_Footer->height() < 3 * m_Window->fontMetrics().height() + 30);
            QCOMPARE(selectedFrames(), (QStringList{m_Window->m_Selected}));
            for (auto* frame : m_Window->findChildren<QFrame*>("pane")) if (frame->isVisible()) {
                const QRect rect(frame->mapTo(m_Window->m_Canvas, QPoint()), frame->size());
                QVERIFY2(m_Window->m_Canvas->rect().contains(rect), "A pane extends beyond the real workspace canvas");
            }
        }
        for (int cycle = 0; cycle < 2; ++cycle) {
            m_Window->toggleFullscreen();
            QTest::qWait(300);
            QVERIFY(m_Window->isFullScreen());
            m_Window->toggleFullscreen();
            QTest::qWait(300);
            QVERIFY(!m_Window->isFullScreen());
            QCOMPARE(m_Window->snapshotLayout(m_Window->m_Root), baseline);
        }
    }
};

int main(int argc, char** argv) {
    QApplication app(argc, argv);
    app.setOrganizationName("MoonlightWorkspaceUITests");
    app.setApplicationName("IsolatedStateTransitions");
    app.setQuitOnLastWindowClosed(false);
    WorkspaceWindowTests tests;
    return QTest::qExec(&tests, argc, argv);
}
#include "tst_workspacewindow.moc"
