# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import sys,os,tempfile,json
from pathlib import Path
from contextlib import ExitStack
with ExitStack() as stack:
    t=stack.enter_context(tempfile.TemporaryDirectory())
    os.environ.update(QT_QPA_PLATFORM='offscreen',QT_QUICK_BACKEND='software',QML_DISABLE_DISK_CACHE='1',APPDATA=t,LOCALAPPDATA=t,QT_QPA_OFFSCREEN_CONFIG_FILE='')
    import main
    from PySide6.QtCore import QObject,QTimer,QEvent,Qt,QPointF
    from PySide6.QtGui import QMouseEvent,QGuiApplication
    from PySide6.QtTest import QTest
    main.root=main.bin_dir=Path('builds/151-r18/Moonlight').resolve()
    mode=sys.argv[1]
    w=Path(t)/'work.json'
    w.write_text(json.dumps(dict(version=1,language='ko',activePane='B',configurationWarnings=False,focusFollowsMouse=True,panes=[dict(id=x) for x in 'AB'],layout=dict(direction='horizontal',children=[dict(pane=x) for x in 'AB']),defaults={},presets=[],registeredHosts={'127.0.0.1:42401':{}})))
    sys.argv=[sys.argv[0],'--mode',mode,'--offline-start','--profile',str(w)]
    orig=main.Bridge.start
    def start(self):
        orig(self)
        def test():
            v=self.view;item=v.rootObject().findChild(QObject,'workspace')
            item.setProperty('page',1)
            def status():
                print(mode,item.property('chosen'),item.property('isFull'),v.isActive(),self.mouse_motion,v.size())
            def move(x):
                p=QPointF(x,150)
                QGuiApplication.sendEvent(v,QMouseEvent(QEvent.MouseMove,p,p,Qt.NoButton,Qt.NoButton,Qt.NoModifier));QTest.qWait(190);status()
            try:
                status();move(120)
                QTest.keyClick(v,Qt.Key_F11);QTest.qWait(250);status()
                move(121);move(125);move(700)
                QTest.keyClick(v,Qt.Key_F11);QTest.qWait(250);status()
            finally:v.close()
        QTimer.singleShot(500,test)
    main.Bridge.start=start
    main.run()
