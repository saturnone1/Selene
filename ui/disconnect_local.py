# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Read MouseArea.held from unmodified packaged QML with a real test stream."""
import os,json,time
from types import SimpleNamespace
from desktop import binpath,out,build

def inspect(folder,mode,bindings):
    assert os.getenv('ML_DROP_LINK') and os.getenv('ML_RECOVERY_TEST')
    os.environ.update(QT_QPA_PLATFORM='offscreen',QT_QUICK_BACKEND='software',LOCALAPPDATA=str(folder),APPDATA=str(folder),QML_DISABLE_DISK_CACHE='1')
    import main
    from PySide6.QtTest import QTest
    from PySide6.QtCore import Qt,QPoint,QUrl,QObject
    from PySide6.QtGui import QGuiApplication
    from PySide6.QtQuick import QQuickView
    main.root=main.bin_dir=binpath
    main.version=build
    app=QGuiApplication([])
    assert app.platformName()=='offscreen'
    v=QQuickView()
    v.setResizeMode(QQuickView.SizeRootObjectToView)
    b=main.Bridge(v,SimpleNamespace(profile=folder/'work.json',identity_dir=folder/'identity',mode=mode.lower()))
    v.installEventFilter(b)
    for k,x in dict(bridge=b,directMode=mode=='Direct',offline=True,connectVisible=False,buildId=build).items():v.rootContext().setContextProperty(k,x)
    v.setSource(QUrl.fromLocalFile(str(binpath/'Shell.qml')))
    r=v.rootObject().findChild(QObject,'workspace')
    v.resize(960,640);v.show()
    b.start()
    def wait(test):
        end=time.monotonic()+25
        while not test():
            if time.monotonic()>end:raise AssertionError((b.active,[(x['id'],x['ready'],x['finished']) for x in b.sessions]))
            QTest.qWait(50)
    def rows(item):
        for c in item.childItems():
            if c.isVisible():
                if c.property('held') is not None and c.parentItem().property('pid')=='B':yield c
                yield from rows(c)
    def record(stage):
        items=list(rows(r))
        assert len(items)==1,len(items)
        area=items[0]
        s=b.sessions[0]
        event=dict(stage=stage,at=time.time_ns()//1000,active=b.active,baseEnabled=area.isEnabled(),mouseEnabled=area.property("enabled"),captured=area.parentItem().property("captured"),held=area.property('held'),epoch=area.property('epoch'),pressed=area.property('pressed'),slot=s['id'],generation=s['generation'],ready=s['ready'],finished=s['finished'],frames=s['frames'])
        print(event,flush=True)
        with (out/(mode+'-held.jsonl')).open('a') as f:print(json.dumps(event),file=f)
        return event['held']
    try:
        QTest.qWait(350)
        QTest.mouseClick(v,Qt.LeftButton,Qt.NoModifier,QPoint(391,36))
        QTest.qWait(200)
        QTest.mouseClick(v,Qt.LeftButton,Qt.NoModifier,QPoint(655,180))
        QTest.keyClick(v,Qt.Key_F8)
        wait(lambda:b.sessions and b.sessions[0]['frames']>10)
        s=b.sessions[0]
        bindings.sample('held-local',[[s['id'],s['generation'],s['ready'],s['finished']]])
        QTest.keyClick(v,Qt.Key_F9);wait(lambda:b.active=='B')
        QTest.qWait(200)
        assert record('initial')==0
        QTest.mousePress(v,Qt.LeftButton,Qt.NoModifier,QPoint(710,165))
        target=folder/'A/pointer.jsonl'
        wait(lambda:target.exists() and any(json.loads(x)[1]==513 for x in target.read_text().splitlines()))
        assert record('held')==1
        (folder/'drop').touch()
        wait(lambda:not b.active and b.sessions[0]['finished'])
        QTest.qWait(400)
        assert record('lost-before-release')==0
        QTest.mouseRelease(v,Qt.LeftButton,Qt.NoModifier,QPoint(710,165))
        QTest.qWait(220)
        assert record('after-release')==0
        (out/(mode+'-receiver.jsonl')).write_bytes(target.read_bytes())
    finally:
        b.stop();v.close()

