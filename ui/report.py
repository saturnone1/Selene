# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import json,hashlib,csv,sys,re
from pathlib import Path
base=Path(__file__).resolve().parents[1]
build=sys.argv[1]
out=base/'handoff/ui'/build
bin=base/'builds'/build/'Moonlight'
def digest(path):
    with path.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest().upper()
if not (out/'manifest.csv').exists():
  with (out/'manifest.csv').open('w',encoding='utf8',newline='') as f:
    writer=csv.writer(f)
    writer.writerow(['Hash','Path'])
    for path in sorted(bin.rglob('*')):
        if path.is_file():writer.writerow([digest(path),path.relative_to(bin)])
manifest=digest(out/'manifest.csv')
qml=digest(bin/'Main.qml')
dll=digest(bin/'moon151.dll')
assert qml==digest(base/'ui/Main.qml')
def read(name):return json.loads((out/('tree-'+name+'.json')).read_text(encoding='utf8'))
def ratio(a,b):
    def luminance(h):
        values=[int(h[i:i+2],16)/255 for i in (0,2,4)]
        return .05+sum(c*(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4) for c,x in zip((.2126,.7152,.0722),values))
    return f'{luminance(a)/luminance(b):.2f}:1'
tree=sum([json.loads(p.read_text(encoding='utf8')) for p in out.glob('tree-*.json')],[])
buttons=[r for r in tree if r['role'] in ('Button','EditableText','ListItem')]
small=[r for r in buttons if min(r['w'],r['h'])<44]
unnamed=[r for r in buttons if not r['name']]
print('small',len(small),'unnamed',len(unnamed))
assert any(t['selected'] and '09' in t['name'] and t['x']+t['w']<=962 for t in read('nine'))
assert any(t['focused'] and t['description'] for t in read('error'))
assert any(t['focused'] and t['y']+t['h']<642 for t in read('tab-scroll'))
rules=(Path.home()/'.agents/skills/ui-ux-pro-max/references/pro-rules.md').read_text(encoding='utf8')
rows=[]
grades=["PP-UPF","PP-PP","PFPPUP","PPPP-","PP-PP-","PPPFPFPP--F"]
if build=='151-r06':grades=["PP-UPF","PP-PP","PFPFUF","PPPP-","PP-PP-","PPPPPPPP--P"]
groups=['Process','Visual Quality','Interaction','Light/Dark Mode','Layout','Accessibility']
comments=[
'포커스와 드래그 대안 검색. ui/access.py로 메뉴와 행 재현|tree-second-menu.json',
'quick-reference §1–3 기준으로 입력, 대비, 키 이동 확인|tree-tab-scroll.json',
'앱 글자 18px와 reducedMotion=true. Windows 전역 최대 글자 배율은 미검증|ui-nine.png',
'흑연 배경과 본문 대비 '+ratio('f4f6f8','121415')+'|Default-studio.png',
f'Qt 트리의 버튼·필드·목록 선택지 {len(buttons)}개 중 44 미만 {len(small)}개. 분할선 및 스크롤바는 별도 예외, 모든 터치 대상 충족은 미확인|tree-layout.json',
'승인 SVG 자산 사용, 사진은 첫 화면 장식 전용|ui-welcome.png',
'동일 SVG 자산군 및 톤 적용|ui-settings.png',
'누름 시 크기 변화 없이 반투명 오버레이 표시|Main.qml / Hit',
'공통 outline, pressedFill, focusColor 정의. 일부 개별 색상 남음|Main.qml / app',
'행과 타일, 버튼 공통 Hit.pressed 오버레이. 모든 제스처의 물리 터치 미검증|Main.qml / Hit',
f'필드 44, 지우기 44, 기본 버튼 44 이상. 12px 드래그 경계선은 키보드 및 비율 대화상자 병행|tree-error.json',
'공통 motion=140ms, reducedMotion이면 0ms. 영상에 페이드 없음|Main.qml / motion',
'비활성은 enabled=false, opacity 0.39|ui-welcome.png',
f'버튼·필드·선택지 중 이름 누락 {len(unnamed)}. Qt 접근 트리 검사, Windows 내레이터 발화 순서 미검증|tree-split.json',
'선택과 원격 입력을 구분, C를 선택한 뒤 B 포인터 이벤트만 수신|Default-pointer.json',
'어두운 작업실 본문 '+ratio('f4f6f8','242729')+'|ui-settings.png',
'보조 글자와 패널 '+ratio('afb5bc','242729')+'|ui-settings.png',
'윤곽선 #828b91 대비 '+ratio('828b91','242729')+' 및 '+ratio('828b91','121415')+'|ui-welcome.png',
'팝업 흰색 글자와 #303436 대비 '+ratio('ffffff','303436')+'|ui-second-menu.png',
'960×640와 1280×840에서 헤더와 하단 명령 표시|Default-split-active.png',
'저장 알림을 설정 제목 옆으로 이동. 바로 다음 행 클릭으로 FPS 팝업 열림|ui-second-menu.png',
'960에서 24, 1280에서 32 논리 px 외곽 여백|Default-studio-1280.png',
'unit=4와 12 간격, 일부 도구 행은 2·6 간격 사용|Main.qml / gutter',
f'Qt 트리 Graphic {sum(t["role"]=="Graphic" for t in tree)}개. 아이콘은 Accessible.ignored. 실제 보조기기 미검증|tree-welcome.json',
'아이콘 전용 이전·다음·입력 지우기 이름 지정|tree-nine.json',
'현재 칸·화면 ID·대상과 선택 정보 노출, 메뉴 선택지 이름 포함|tree-second-menu.json',
'오류 입력값 유지, 이름과 접근 설명 제공|tree-error.json',
'입력 중과 선택됨 별도 표시 및 하단 대상 명시|Direct-split-active.png',
'앱 최대 글자 18px, 동작 줄이기, 09 선택 자동 스크롤 검사. 시스템 최대 배율 미검증|ui-nine.png',
'키보드 이동 시 11번째 행의 하단이 620px로 창 안에 표시|tree-tab-scroll.json',
'교환은 클릭 두 번, 비율은 분할선 포커스 후 Enter로 편집|Default-draft.png',
'제출 오류의 접근 설명과 입력 포커스, 정상 주소 등록 시 오류 제거|ui-corrected.png']
from PIL import Image,ImageChops
hover=Image.open(out/'ui-option-hover.png').convert('RGB')
held=Image.open(out/'ui-option-held.png').convert('RGB')
delta=ImageChops.difference(hover,held)
pixels=sum(1 for pixel in delta.getdata() if any(pixel))
assert pixels>1000
assert any(t['expanded'] and '해상도' in t['name'] for t in read('resolution-dialog'))
assert any(t['role']=='Dialog' and t['name']=='해상도 선택' for t in read('resolution-dialog'))
assert any(t['pressed'] and t['name']=='1920x1080' for t in read('option-held'))
dividers=[t for t in read('dividers') if '분할 비율 조절' in t['name']]
assert len(dividers)==8 and all(t['w']==t['h']==44 for t in dividers)
comments[2]='앱 상한 18px, reducedMotion=true. 프로세스 글꼴 36px에 2.25배 확대 확인. OS 설정 변경 없음|ui-font36.png'
comments[4]=f'Qt 트리의 버튼·필드·선택지 {len(buttons)}개 중 44 미만 {len(small)}개. 44×44 비율 손잡이 8개, 보조 스크롤바 및 물리 터치는 미검증|tree-dividers.json'
comments[8]='공통 색 토큰으로 패널·선택·누름·메뉴·비디오 및 테마별 강조색 분리|Main.qml'
comments[9]=f'해상도 1920×1080 누름 전후 차이 {pixels}픽셀. pressed=true 확인|ui-option-hover.png / ui-option-held.png'
comments[10]='별도 편집 모드에만 44×44 조절점 표시. 일반 모드 타일 선택 영역 유지. 물리 터치 미검증|tree-dividers.json'
comments[14]='비율 편집 모드에서 타일 이동 차단, 일반 모드는 조절점 없음|ui-layout.png / ui-dividers.png'
comments[16]='보조 글자 대비 '+ratio('afb5bc','242729')+' · 밝은 설정값과 흰 패널 '+ratio('ffffff','315f09')+' · 연결 수와 배경 '+ratio('eef0eb','315f09')+'|ui-light-settings.png'
comments[17]='윤곽선 어두운 패널 '+ratio('828b91','242729')+' 밝은 패널 '+ratio('ffffff','536159')+' 밝은 입력 포커스 '+ratio('ffffff','315f09')+'|ui-light-settings.png'
comments[22]='unit=4, 4·8·12 간격 및 적응형 외곽 여백|Main.qml'
comments[25]='해상도 버튼 expanded=true, Dialog 이름 해상도 선택. 누른 목록 선택지와 현재 칸·화면 ID 노출|tree-resolution-dialog.json'
comments[28]='18px, 저동작, 36px 프로세스 글자 시험. OS 실제 최대 글자와 내레이터 발화 미검증|ui-font36.png'
comments[30]='조절점 클릭·Enter로 비율 숫자 입력. 드래그와 다른 조작 경로|ui-dividers.png'
comments[4]=f'버튼·필드·선택지 표본 {len(buttons)}개 중 폭 또는 높이 44 미만 {len(small)}개. 설정 스크롤 레일 폭 44. 물리 터치 미검증|ui-rail-894.png / ui-rail-933.png'
comments[10]='레일 x894·933 드래그 중 팝업 없음. 인접 값 x886 한 번 클릭 시 열림. 손잡이 8개 모두 44×44|tree-resolution-dialog.json / tree-dividers.json'
comments[18]='밝은 테마 메뉴에 흰 배경과 어두운 글자, 현재 선택 체크|ui-light-popup.png'
comments[26]='비율 9, 91, 99, 공란 오류 시 원래 텍스트와 포커스 유지, 필드에 접근 설명 및 칸 번호 연결|tree-ratio-invalid-99.json'
comments[28]='36px에서 960×640·1280×840 각각 팝업 복귀, Tab과 역방향 12회씩 50장. 이름과 값의 행 경계가 창 안에 유지됨|tree-focus-960-12.json / tree-focus-1280-24.json'
comments[31]='비율 편집 Esc는 원본 유지. 10, 45, 90은 실제 비율 변경|ui-ratio-valid-45.png / ui-ratio-invalid-99.png'
if build in ('151-r06','151-r07'):
    edges=[json.loads(t) for t in (out/'edges.jsonl').read_text().splitlines()]
    assert len(edges)==12 and all(e['actions']==0 and e['before']==e['after'] if e.get('editing') else e['press']==e['click'] and min(e['rect'][2:])>=44 for e in edges)
    comments[4]=f'버튼·필드·선택지 표본 {len(buttons)}개 중 폭 또는 높이 44 미만 {len(small)}개. 실제 OS 배율과 물리 터치는 미검증|tree-edge-960-90-finished.json'
    comments[10]='10%와 90% 좁은 칸 폭은 960에서 44, 1280에서 53. 같은 위치 마우스와 Press 상태 동일|edges.jsonl'
    comments[12]='비율 편집 중 지도와 목록 양쪽 모두 접근 Press를 제거. 클릭 전후 선택과 초안 동일|edges.jsonl / tree-edge-960-10-editing.json'
    comments[14]='비율 편집을 끝낸 뒤 지도와 우측 목록이 동일한 선택·교환 동작을 실행. 두 크기와 양쪽 극단값 확인|edges.jsonl'
    comments[18]='밝은 테마 메뉴의 글자·체크 표시와 설정 정렬 확인|ui-light-popup.png'
    comments[25]='접근 트리에서 비율 편집 중 타일과 목록의 Press가 제외됨. 조절점에는 칸 번호가 있는 대화상자 제공|tree-edge-1280-90-editing.json / tree-ratio-invalid-99.json'
if build=='151-r07':
    grades=["PP-UPF","PP-PP","PFPPUF","PPPP-","PF-PP-","PPPPPPPP--P"]
    comments[4]='F4 도움말의 중앙 수평선에서 매 픽셀 마우스 캡처 검사. he 52·64, ckb 62·74, 영어 54·66. 물리 터치 미검증|rail-comparison.csv'
    comments[10]='양 런처와 두 크기에서 양 끝과 중앙 36회 모두 열림. 9면 10·90 편집 종료 후 타일 44 이상|rail-comparison.csv / edges.jsonl'
    comments[14]='F4 레일 왕복 드래그 12회에서 도움말이 열리지 않음. 입력 3개 복귀 확인. 편집 중 지도·목록 Press 없음|rail-comparison.csv / edges.jsonl'
    comments[20]='F4 관리 내용 너비에서 레일 44와 간격 8 제외. RTL 콘텐츠 x=76·84, LTR x=24·32. 앱 번역 337개 키 매핑|rail-he-960.json / rail-ckb-1280.json / locales.csv'
for group,status in zip(groups,grades):
    body=rules.split('### '+group+'\n',1)[1].split('### ')[0]
    items=re.findall(r'^- \[ \] (.*)$',body,re.M)
    assert len(items)==len(status),(group,len(items),status)
    for i,(grade,item) in enumerate(zip(status,items),1):
        if grade=='-':continue
        comment,file=comments[len(rows)].split('|')
        rows.append([group,i,item,grade,comment,file,manifest])
with (out/'review-32.csv').open('w',encoding='utf-8-sig',newline='') as f:
    w=csv.writer(f);w.writerow(['영역','원문 순번','항목','r06' if build=='151-r07' else 'r05' if build=='151-r06' else 'r04',build+' 변경·관측 및 제한','근거','manifest SHA256']);w.writerows(rows)
assert len(rows)==32
print('SHA256',manifest,qml,dll)
(out/'hashes.txt').write_text(f'{build}\nmanifest.csv {manifest}\nMain.qml {qml}\nmoon151.dll {dll}\n',encoding='utf8')
