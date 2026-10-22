#include <QtTest>
#include <QJsonArray>
#include "workspace/workspacestate.h"
#include "workspace/scrollsafecontrol.h"
#include <QComboBox>
#include <QSpinBox>
#include <QSlider>

class WorkspaceTests : public QObject {
    Q_OBJECT
  private slots:
    void inheritanceRemainsLinked();
    void layoutKeepsConnectionIdentity();
    void splitAndHideKeepOtherPanes();
    void commandArgumentsAreIndependent();
    void invalidProfilesAreRejected();
    void duplicateLayoutReferencesAreRejected();
    void scrollingDoesNotChangeSettings();
    void presetShortcutsValidate();
    void invalidPresetDoesNotPassImport();
    void presetSwitchPreservesIdentityAndHiddenDefaults();
    void presetSwitchCanReleaseHiddenPanes();
    void legacyPresetsGetStableIds();
    void resolutionLimitsMatchEditor();
};

void WorkspaceTests::scrollingDoesNotChangeSettings() {
    ScrollSafeControl<QComboBox> templates;
    templates.addItems({"Choose", "Single", "Quad"});
    templates.setCurrentIndex(2);
    QSignalSpy activated(&templates, QOverload<int>::of(&QComboBox::activated));
    ScrollSafeControl<QSpinBox> fps;
    fps.setRange(10, 480);
    fps.setValue(30);
    ScrollSafeControl<QSlider> ratio(Qt::Horizontal);
    ratio.setRange(10, 90);
    ratio.setValue(50);
    for (auto* control : QList<QWidget*>{&templates, &fps, &ratio}) {
        control->setFocus();
        QWheelEvent wheel(QPointF(5, 5), QPointF(5, 5), QPoint(), QPoint(0, -120), Qt::NoButton, Qt::NoModifier,
                          Qt::NoScrollPhase, false);
        QApplication::sendEvent(control, &wheel);
        QVERIFY(!wheel.isAccepted());
    }
    QCOMPARE(templates.currentIndex(), 2);
    QCOMPARE(activated.count(), 0);
    QCOMPARE(fps.value(), 30);
    QCOMPARE(ratio.value(), 50);
    QTest::keyClick(&templates, Qt::Key_Up);
    QCOMPARE(templates.currentIndex(), 1);
}

void WorkspaceTests::inheritanceRemainsLinked() {
    const QJsonObject defaults{{"fps", "30"}, {"bitrate", "5000"}};
    const QJsonObject overrides{{"fps", "15"}};
    QCOMPARE(WorkspaceState::effective(defaults, overrides)["fps"].toString(), QString("15"));
    auto changed = defaults;
    changed["bitrate"] = "10000";
    QCOMPARE(WorkspaceState::effective(changed, overrides)["bitrate"].toString(), QString("10000"));
    QCOMPARE(overrides.size(), 1);
}

void WorkspaceTests::layoutKeepsConnectionIdentity() {
    auto pane = WorkspaceState::pane();
    pane["host"] = "host-a";
    QJsonObject defaults{{"fps", "30"}};
    const auto key = WorkspaceState::connectionKey(pane, defaults);
    pane["position"] = QJsonObject{{"x", 200}, {"width", 600}};
    QCOMPARE(WorkspaceState::connectionKey(pane, defaults), key);
    pane["host"] = "host-b";
    QVERIFY(WorkspaceState::connectionKey(pane, defaults) != key);
    pane["host"] = "host-a";
    pane["overrides"] = QJsonObject{{"fps", "15"}};
    const auto overridden = WorkspaceState::connectionKey(pane, defaults);
    defaults["fps"] = "60";
    QCOMPARE(WorkspaceState::connectionKey(pane, defaults), overridden);
}

void WorkspaceTests::splitAndHideKeepOtherPanes() {
    QJsonObject tree{{"direction", "horizontal"},
                     {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "b"}}}}};
    const QJsonObject split{{"direction", "vertical"},
                            {"children", QJsonArray{QJsonObject{{"pane", "b"}}, QJsonObject{{"pane", "c"}}}}};
    tree = WorkspaceState::replaceLeaf(tree, "b", split);
    QCOMPARE(WorkspaceState::leafIds(tree), QStringList({"a", "b", "c"}));
    tree = WorkspaceState::removeLeaf(tree, "b");
    QCOMPARE(WorkspaceState::leafIds(tree), QStringList({"a", "c"}));
}

void WorkspaceTests::commandArgumentsAreIndependent() {
    QJsonObject pane{{"host", "host-a"}, {"app", "Desktop"}, {"overrides", QJsonObject{{"fps", "15"}}}};
    const QJsonObject defaults{{"fps", "60"}, {"hdr", "false"}, {"host-display-changes", "true"}};
    const auto args = WorkspaceState::arguments(pane, defaults);
    QCOMPARE(args[args.indexOf("--fps") + 1], QString("15"));
    QVERIFY(args.contains("--no-hdr"));
    QVERIFY(args.contains("--host-display-changes"));
    QVERIFY(args.contains("--no-quit-after"));
    QCOMPARE(defaults["fps"].toString(), QString("60"));
}

void WorkspaceTests::invalidProfilesAreRejected() {
    QVERIFY(!WorkspaceState::validateOptions({{"resolution", "1921x1080"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"fps", "zero"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"fps", "0"}}).isEmpty());
    QVERIFY(WorkspaceState::validateOptions({{"fps", "480"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"hdr", "maybe"}}).isEmpty());
    QVERIFY(!WorkspaceState::validateOptions({{"arbitrary-command", "bad"}}).isEmpty());
    QVERIFY(
        WorkspaceState::validateOptions({{"resolution", "1920x1080"}, {"fps", "30"}, {"bitrate", "10000"}}).isEmpty());
}

void WorkspaceTests::duplicateLayoutReferencesAreRejected() {
    const QJsonObject pane{{"id", "a"}, {"host", "host-a"}, {"overrides", QJsonObject{}}};
    QJsonObject state{
        {"version", 1},
        {"defaults", QJsonObject{}},
        {"panes", QJsonArray{pane}},
        {"layout", QJsonObject{{"direction", "horizontal"},
                               {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "a"}}}}}}};
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
    state["layout"] = QJsonObject{{"pane", "a"}};
    QVERIFY(WorkspaceState::validate(state).isEmpty());
}

namespace {
QJsonObject presetFixture() {
    QJsonObject a{{"id", "a"}, {"host", "host-a"}, {"app", "Desktop"}, {"overrides", QJsonObject{}}};
    auto b = a;
    b["id"] = "b";
    b["host"] = "host-b";
    auto c = a;
    c["id"] = "c";
    c["host"] = "host-c";
    const QJsonObject preset{
        {"id", "two"},
        {"name", "Two"},
        {"shortcut", "Ctrl+Alt+2"},
        {"defaults", QJsonObject{{"bitrate", "10000"}}},
        {"panes", QJsonArray{a, b}},
        {"layout", QJsonObject{{"direction", "horizontal"},
                               {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "b"}}}}}}};
    return {{"version", 1},
            {"menuShortcut", "Ctrl+Alt+Shift+M"},
            {"defaults", QJsonObject{{"fps", "30"}, {"bitrate", "5000"}}},
            {"panes", QJsonArray{a, b, c}},
            {"layout", QJsonObject{{"direction", "vertical"},
                                   {"children", QJsonArray{QJsonObject{{"pane", "a"}}, QJsonObject{{"pane", "b"}},
                                                           QJsonObject{{"pane", "c"}}}}}},
            {"presets", QJsonArray{preset}}};
}
} // namespace
void WorkspaceTests::presetShortcutsValidate() {
    auto state = presetFixture();
    QVERIFY(WorkspaceState::validate(state).isEmpty());
    auto presets = state["presets"].toArray();
    auto p = presets[0].toObject();
    for (const auto& key :
         QStringList{"Ctrl+Alt+Shift+M", "Ctrl+Alt+Shift+F", "Ctrl+K, Ctrl+1", "Shift+A", "Ctrl+PgUp"}) {
        p["shortcut"] = key;
        presets[0] = p;
        state["presets"] = presets;
        QVERIFY2(!WorkspaceState::validate(state).isEmpty(), qPrintable(key));
    }
    p["shortcut"] = "Ctrl+Alt+2";
    presets[0] = p;
    p["id"] = "another";
    presets.append(p);
    state["presets"] = presets;
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
    QVERIFY(WorkspaceState::shortcutError("Ctrl+Alt+F12").isEmpty());
    QVERIFY(WorkspaceState::shortcutError("", true).isEmpty());
}
void WorkspaceTests::invalidPresetDoesNotPassImport() {
    auto state = presetFixture();
    auto presets = state["presets"].toArray();
    auto p = presets[0].toObject();
    p["layout"] = QJsonObject{{"pane", "missing"}};
    presets[0] = p;
    state["presets"] = presets;
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
    state = presetFixture();
    presets = state["presets"].toArray();
    p = presets[0].toObject();
    p["defaults"] = QJsonObject{{"fps", "9999"}};
    presets[0] = p;
    state["presets"] = presets;
    QVERIFY(!WorkspaceState::validate(state).isEmpty());
}
void WorkspaceTests::presetSwitchPreservesIdentityAndHiddenDefaults() {
    const auto state = presetFixture();
    const auto result = WorkspaceState::presetState(state, "two");
    QCOMPARE(WorkspaceState::leafIds(result["layout"].toObject()), QStringList({"a", "b"}));
    QCOMPARE(result["defaults"].toObject()["fps"].toString(), QString("30"));
    QCOMPARE(result["defaults"].toObject()["bitrate"].toString(), QString("10000"));
    const auto hidden = result["panes"].toArray()[2].toObject();
    QCOMPARE(hidden["id"].toString(), QString("c"));
    QCOMPARE(WorkspaceState::connectionKey(hidden, result["defaults"].toObject()),
             WorkspaceState::connectionKey(state["panes"].toArray()[2].toObject(), state["defaults"].toObject()));
    QVERIFY(WorkspaceState::validate(result).isEmpty());
    QVERIFY(WorkspaceState::presetState(state, "missing").isEmpty());
}
void WorkspaceTests::presetSwitchCanReleaseHiddenPanes() {
    auto state = presetFixture();
    state["presetKeepConnections"] = false;
    const auto result = WorkspaceState::presetState(state, "two");
    QCOMPARE(result["panes"].toArray().size(), 2);
    QVERIFY(WorkspaceState::validate(result).isEmpty());
}
void WorkspaceTests::legacyPresetsGetStableIds() {
    auto state = presetFixture();
    auto presets = state["presets"].toArray();
    auto preset = presets[0].toObject();
    preset.remove("id");
    presets[0] = preset;
    state["presets"] = presets;
    QVERIFY(WorkspaceState::validate(state).isEmpty());
    const auto normalized = WorkspaceState::normalizePresets(state);
    QVERIFY(!normalized["presets"].toArray()[0].toObject()["id"].toString().isEmpty());
    QCOMPARE(WorkspaceState::normalizePresets(normalized), normalized);
}
void WorkspaceTests::resolutionLimitsMatchEditor() {
    QVERIFY(!WorkspaceState::validateOptions({{"resolution", "99998x1080"}}).isEmpty());
    QVERIFY(WorkspaceState::validateOptions({{"resolution", "65534x1080"}}).isEmpty());
}

QTEST_MAIN(WorkspaceTests)
#include "tst_workspace.moc"
