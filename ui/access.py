# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Local Qt accessibility inspection on the packaged QML and engine, no OS preference changes."""
import os,sys,tempfile,json
os.environ.update(QT_QPA_PLATFORM="offscreen",QT_QUICK_BACKEND="software",QT_ACCESSIBILITY="1")
from types import SimpleNamespace
import main
from main import *
from PySide6.QtTest import QTest
from PySide6.QtCore import QPoint
from PySide6.QtGui import QAccessible
base=root.parent
build=sys.argv[1]
out=base/"handoff/ui"/build
out.mkdir(exist_ok=True)
main.bin_dir=base/os.getenv("ML_TEST_DIR","builds")/build/"Moonlight"
app=QGuiApplication([])
QFontDatabase.addApplicationFont(str(main.bin_dir/"assets/font.ttf"))
QFontDatabase.addApplicationFont("C:/Windows/Fonts/arial.ttf")
v=QQuickView()
v.setResizeMode(QQuickView.SizeRootObjectToView)
tmp=tempfile.TemporaryDirectory()
b=Bridge(v,SimpleNamespace(profile=Path(tmp.name)/"test.json",identity_dir=None,mode="default"))
v.installEventFilter(b)
for k,x in dict(bridge=b,directMode=False,offline=True,connectVisible=False,buildId=build).items():v.rootContext().setContextProperty(k,x)
v.setSource(QUrl.fromLocalFile(str(main.bin_dir/"Shell.qml")))
r=v.rootObject().findChild(QObject,"workspace")
v.resize(960,640)
v.show()
b.start()
def snapshot(name):
    QTest.qWait(240)
    assert v.grabWindow().save(str(out/('ui-'+name+'.png')))
    tree=[]
    def walk(q):
        if not q or not q.isValid() or q.state().invisible:return
        bounds=q.rect()
        tree.append(dict(role=q.role().name,name=q.text(QAccessible.Name),description=q.text(QAccessible.Description),expanded=bool(q.state().expanded),pressed=bool(q.state().pressed),selected=bool(q.state().selected),focused=bool(q.state().focused),x=bounds.x(),y=bounds.y(),w=bounds.width(),h=bounds.height()))
        for i in range(q.childCount()):walk(q.child(i))
    walk(QAccessible.queryAccessibleInterface(v))
    (out/('tree-'+name+'.json')).write_text(json.dumps(tree,ensure_ascii=False,indent=1),encoding='utf8')
    print(name,len(tree),len([t for t in tree if t['role']=='Graphic']),[t['name'] for t in tree if t['focused']])
    return tree
def click(x,y):
    QTest.mouseClick(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,y))
    QTest.qWait(65)
def type_text(s):
    for ch in s:QTest.keyClick(v,ord(ch))
snapshot('welcome')
type_text('???')
QTest.keyClick(v,Qt.Key_Return)
snapshot('error')
QTest.keyClick(v,Qt.Key_A,Qt.ControlModifier)
type_text('192.0.2.14')
QTest.keyClick(v,Qt.Key_Return)
snapshot('corrected')
assert r.property('page')==6 and not r.property('addressError')
r.setProperty('page',7)
def replace_field(value):
    QTest.keyClick(v,Qt.Key_A,Qt.ControlModifier)
    QTest.keyClick(v,Qt.Key_Backspace)
    type_text(value)
r.showKeys()
QTest.qWait(200)
baseline=Path(b.args.profile).read_bytes()
for key in ['C','X','V']:
    replace_field('CTRL+'+key)
    r.saveBindings()
    snapshot('reserved-'+key)
    assert Path(b.args.profile).read_bytes()==baseline
replace_field('CTRL+Y')
click(378,320)
replace_field('CTRL+Y')
r.saveBindings()
snapshot('binding-conflict')
assert Path(b.args.profile).read_bytes()==baseline
replace_field('CTRL+U')
r.saveBindings()
QTest.qWait(200)
saved=json.loads(Path(b.args.profile).read_text())
assert saved['menuShortcut'].upper()=='CTRL+Y' and saved['fullscreenShortcut'].upper()=='CTRL+U',saved
QTest.keyClick(v,Qt.Key_Y,Qt.ControlModifier)
QTest.qWait(200)
assert r.property('page')==1
QTest.keyClick(v,Qt.Key_Y,Qt.ControlModifier)
QTest.qWait(200)
assert r.property('page')==7
QTest.keyClick(v,Qt.Key_F1)
snapshot('help-bindings')
QTest.keyClick(v,Qt.Key_Escape)
QTest.qWait(150)
r.setProperty('page',3)
snapshot('single')
click(804,210)
assert r.property('page')==2 and not r.property('sourceId')
r.setProperty('page',3)
click(214,231)
assert r.property('page')==2 and not r.property('sourceId')
doc=json.loads(Path(b.args.profile).read_text())
doc.update(reducedMotion=True,appearance={'fontSize':18},panes=[],registeredHosts={},layout=dict(direction='vertical',children=[dict(direction='horizontal',children=[dict(pane=k) for k in row]) for row in ['ABC','DEF','GHI']]),activePane='I')
for i,key in enumerate('ABCDEFGHI'):
    a=f'192.0.2.{14+i}:47989'
    doc['registeredHosts'][a]={'name':'장문 표시 이름 테스트 작업실 '+key}
    doc['panes'].append(dict(id=key,host=a,app='Desktop'))
result=b.call(dict(op='save',doc=doc))
assert result['ok'],result
b.completed.emit('init',json.dumps(result))
b.poll()
for page,name in enumerate(['nine','split','devices','layout','settings']):
    r.setProperty('page',page)
    snapshot(name)
assert r.property('reduced') and r.property('chosen')=='I'
for x in [894,933]:
    QTest.mousePress(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,165))
    QTest.mouseMove(v,QPoint(x,310),100)
    QTest.mouseRelease(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,310))
    rail=snapshot('rail-'+str(x))
    assert not any(q['role']=='Dialog' for q in rail)
    QTest.mousePress(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,310))
    QTest.mouseMove(v,QPoint(x,155),100)
    QTest.mouseRelease(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,155))
r.setProperty('page',3)
r.setProperty('page',4)
click(886,187)
snapshot('resolution-dialog')
items=[t for t in json.loads((out/'tree-resolution-dialog.json').read_text(encoding='utf8')) if t['name']=='1920x1080' and t['role']=='ListItem']
assert items,items
it=items[0]
point=QPoint(it['x']+50,it['y']+15)
QTest.mouseMove(v,point)
snapshot("option-hover")
QTest.mousePress(v,Qt.LeftButton,Qt.NoModifier,point)
snapshot("option-held")
QTest.mouseRelease(v,Qt.LeftButton,Qt.NoModifier,point)
click(740,187)
QTest.keyClick(v,Qt.Key_Down)
QTest.keyClick(v,Qt.Key_Return)
click(745,252)
snapshot('second-menu')
QTest.keyClick(v,Qt.Key_Escape)
for i in range(10):QTest.keyClick(v,Qt.Key_Tab)
snapshot('tab-scroll')
r.setProperty('page',3)
click(67,150)
grips=snapshot('dividers')
grip=next(t for t in grips if '분할 비율 조절' in t['name'])
saved=Path(b.args.profile).read_bytes()
for value in ['99','9','91','']:
    click(grip['x']+20,grip['y']+20)
    QTest.keyClick(v,Qt.Key_A,Qt.ControlModifier)
    QTest.keyClick(v,Qt.Key_Backspace)
    type_text(value)
    QTest.keyClick(v,Qt.Key_Return)
    data=snapshot('ratio-invalid-'+(value or 'empty'))
    assert any(t['role']=='EditableText' and t['focused'] and '90' in t['description'] for t in data)
    QTest.keyClick(v,Qt.Key_Escape)
    QTest.qWait(140)
    assert Path(b.args.profile).read_bytes()==saved
for value in ['10','45','90']:
    grip=next(t for t in snapshot('grip-'+value) if '분할 비율 조절' in t['name'])
    click(grip['x']+20,grip['y']+20)
    QTest.keyClick(v,Qt.Key_A,Qt.ControlModifier)
    type_text(value)
    QTest.keyClick(v,Qt.Key_Return)
    snapshot('ratio-valid-'+value)
    data=json.loads(Path(b.args.profile).read_text())
    print('ratio',value,data['layout']['children'][0].get('sizes'))
    assert Path(b.args.profile).read_bytes()!=saved
    saved=Path(b.args.profile).read_bytes()
r.setProperty('page',4)
doc['appearance']['theme']='light'
b.completed.emit('init',json.dumps(dict(ok=True,doc=doc)))
snapshot('light-settings')
click(820,185)
snapshot('light-popup')
QTest.keyClick(v,Qt.Key_Escape)
doc['language']='English'
b.completed.emit('init',json.dumps(dict(ok=True,doc=doc)))
snapshot('english')
doc['language']='he'
b.completed.emit('init',json.dumps(dict(ok=True,doc=doc)))
snapshot('rtl')
doc['language']='한국어'
b.completed.emit('init',json.dumps(dict(ok=True,doc=doc)))
from PySide6.QtGui import QFont
f=QFont(app.font());f.setPixelSize(36);app.setFont(f)
QTest.qWait(1400)
snapshot("font36")
assert v.rootObject().property('zoom')==2.25
for w,h in [(960,640),(1280,840)]:
    v.resize(w,h)
    QTest.qWait(180)
    click(350,208)
    QTest.keyClick(v,Qt.Key_Escape)
    for step in range(25):
        if step:QTest.keyClick(v,Qt.Key_Tab,Qt.NoModifier if step<=12 else Qt.ShiftModifier)
        tree=snapshot(f'focus-{w}-{step:02d}')
        focused=next(t for t in tree if t['focused'])
        assert focused['x']>=-1 and focused['x']+focused['w']<=w+1 and focused['y']>=-1 and focused['y']+focused['h']<=h+1,focused
        assert ' · ' in focused['name'],focused
b.stop()
v.close()
