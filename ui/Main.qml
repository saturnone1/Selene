// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import QtQuick
import QtQml
import Moonlight.Input 1.0
import "assets/VideoBounds.js" as Pixels
import QtQuick.Controls.Basic
import QtQuick.Dialogs as Files

Rectangle {
    id: app
    width: 1280; height: 840; color:bright?"#eef0eb":"#121415"; focus: true
    property var translations: JSON.parse(bridge.translations())
    readonly property var localeCodes: {"system":"auto","English":"en","Français":"fr","简体中文":"zh_cn","Deutsch":"de","Norwegian Bokmål":"nb_no","русский":"ru","Español":"es","日本語":"ja","Tiếng Việt":"vi","ภาษาไทย":"th","한국어":"ko","Magyar":"hu","Nederlands":"nl","Svenska":"sv","Türkçe":"tr","Українська":"uk","繁體中文":"zh_tw","Português":"pt","Português do Brasil":"pt_br","Ελληνικά":"el","Italiano":"it","हिन्दी, हिंदी":"hi","Język polski":"pl","Čeština":"cs","עִבְרִית":"he","کرمانجیی خواروو":"ckb","Lietuvių kalba":"lt","Eesti":"et","Български":"bg","Esperanto":"eo","தமிழ்":"ta"}
    property string languageCode: resolveLocale(doc.language || "system")
    function resolveLocale(name){
        if(name!=="system"&&localeCodes[name])return localeCodes[name]
        let tag=(name==="system"?bridge.systemLocale():String(name)).toLowerCase().replace(/-/g,"_")
        let codes=Object.values(localeCodes), base=tag.split("_")[0]
        if(codes.includes(tag))return tag
        if(base==="zh")return /_(tw|hk|mo)$/.test(tag)?"zh_tw":"zh_cn"
        return codes.find(c=>c.split("_")[0]===base)||"en"
    }
    property bool compactSettings: page===4 && scale>1
    property bool aliasDirty: page===8 && !!doc.registeredHosts?.[address] && (aliasName.query!==(doc.registeredHosts[address].name||"")||mac.query!==(doc.registeredHosts[address].wakeMac||""))
    property bool presetDirty: presetEditor.opened&&(presetName.query!==(presetItem.name||"")||presetKey.query!==(presetItem.shortcut||""))
    property bool editsPending: aliasDirty||!!destId||presetDirty||keysDialog.modified
    onEditsPendingChanged:bridge.holdClose(editsPending)
    onDocChanged:if(doc?.layout)bridge.configureKeys(JSON.stringify({hostKey:doc.hostKey,menuShortcut:doc.menuShortcut,fullscreenShortcut:doc.fullscreenShortcut}))
    function saveAlias(){
        let d=clone();d.registeredHosts[address].name=aliasName.query;d.registeredHosts[address].wakeMac=mac.query
        return save(d)
    }
    function saveDraft(){
        if(keysDialog.modified)return saveBindings()
        if(presetDirty)return updatePreset(false,false)
        if(aliasDirty)return saveAlias()
        if(destId)return commit()
        return true
    }
    function showKeys(){
        bridge.unlock()
        keysDialog.origin=app.Window.window.activeFocusItem
        menuKey.query=doc.menuShortcut||""
        fullKey.query=doc.fullscreenShortcut||""
        keysDialog.error=""
        keysDialog.open()
    }
    function binding(text){
        if(!text.trim())return ""
        let r=JSON.parse(bridge.send(JSON.stringify({op:"shortcut",text:text.trim()})))
        return r.ok?r.key+"/"+r.mods:"invalid"
    }
    function saveBindings(){
        let d=clone(), seen=["83/1","115/2"]
        for(let p of d.presets||[])if(p.shortcut)seen.push(binding(p.shortcut))
        for(let [key,field] of [["menuShortcut",menuKey],["fullscreenShortcut",fullKey]]){
            let t=field.query.trim(),keyId=binding(t)
            if(keyId==="invalid"||keyId&&seen.includes(keyId)){
                keysDialog.error=tx("사용 중이거나 예약된 단축키입니다.")
                field.takeFocus()
                return false
            }
            if(keyId)seen.push(keyId)
            d[key]=t
        }
        if(!save(d))return false
        keysDialog.close()
        return true
    }
    function showHelp(){
        bridge.unlock()
        help.origin=app.Window.window.activeFocusItem
        help.open()
    }
    Shortcut{sequence:"F1";enabled:!app.active&&!help.visible&&!keysDialog.visible&&!closeDraft.visible;onActivated:showHelp()}
    Dialog{id:closeDraft;anchors.centerIn:parent;width:500;height:184;modal:true;focus:true
        title:tx("변경 내용을 저장할까요?")
        header:Item{implicitHeight:66;T{x:20;y:24;text:closeDraft.title;font.pixelSize:21;font.weight:700}}
        background:Rectangle{color:panel;border.color:outline;radius:16}
        onOpened:{contentItem.parent.Accessible.name=title;keepEditing.takeFocus()}
        contentItem:Row{spacing:8
            Btn{id:keepEditing;label:tx("취소");outlined:true;onTap:closeDraft.reject()}
            Btn{label:tx("저장 안 함");onTap:bridge.finishClose()}
            Btn{label:tx("저장");primary:true;onTap:{closeDraft.close();if(saveDraft()&&!editsPending)bridge.finishClose()}}
        }
    }
    Dialog{id:portableDialog;objectName:"portableDialog";anchors.centerIn:parent;width:Math.min(560,app.width-32);padding:24;modal:true;focus:true
        property var origin
        Component.onCompleted:if(bridge.portableNotice)open()
        onOpened:{contentItem.parent.Accessible.name=tx("포터블 버전 안내");dismissPortable.takeFocus()}
        onClosed:{bridge.portableNoticeShown();if(origin)origin.forceActiveFocus()}
        background:Rectangle{color:panel;border.color:outline;radius:16}
        contentItem:Column{spacing:12
            T{text:tx("포터블 버전 안내");font.pixelSize:21;font.weight:700}
            T{width:parent.width;wrapMode:Text.Wrap;text:tx("설정과 등록한 PC, 페어링 정보를 모두 아래 폴더에 저장합니다.")}
            T{width:parent.width;wrapMode:Text.WrapAnywhere;color:muted;font.pixelSize:14;text:bridge.portable}
            T{width:parent.width;wrapMode:Text.Wrap;color:errorInk;text:tx("이 폴더를 가진 사람은 페어링한 PC에 그대로 접속할 수 있습니다. 다른 PC에서도 열리도록 인증 키를 암호화하지 않고 저장합니다. 폴더를 통째로 공유하지 마세요.")}
            T{width:parent.width;wrapMode:Text.Wrap;text:tx("다른 사람에게 줄 때는 data 폴더를 먼저 지우세요. 폴더를 잃어버렸다면 각 호스트에서 이 기기의 페어링을 해제하세요.")}
            Btn{id:dismissPortable;objectName:"dismissPortable";label:tx("닫기");primary:true;onTap:portableDialog.close()}
        }
    }
    function showPortable(){
        portableDialog.origin=app.Window.window.activeFocusItem
        portableDialog.open()
    }
    Dialog{id:keysDialog;anchors.centerIn:parent;width:540;height:370;padding:20;modal:true;focus:true
        property var origin
        property string error:""
        property bool modified:opened&&(menuKey.query!==(doc.menuShortcut||"")||fullKey.query!==(doc.fullscreenShortcut||""))
        onOpened:{contentItem.parent.Accessible.name=tx("관리 단축키");menuKey.takeFocus()}
        onClosed:if(origin)origin.forceActiveFocus()
        background:Rectangle{color:panel;border.color:outline;radius:16}
        contentItem:Column{spacing:8
            T{text:tx("관리 단축키")+"   ·   "+(doc.hostKey||"F12");font.pixelSize:21;font.weight:700}
            T{text:tx("메뉴 열기")+"   ·   "+(doc.hostKey||"F12")+" + M"}
            Search{id:menuKey;hint:"Ctrl+Alt+M";width:490;errorText:keysDialog.error}
            T{text:tx("전체 화면")+"   ·   "+(doc.hostKey||"F12")+" + F"}
            Search{id:fullKey;hint:"Ctrl+Alt+F";width:490;errorText:keysDialog.error;onAccepted:saveBindings()}
            T{text:keysDialog.error||tx("Ctrl 또는 Alt 조합을 입력하세요. 비우면 관리 키만 사용합니다.");color:keysDialog.error?errorInk:muted;font.pixelSize:14}
            Row{spacing:8;Btn{label:tx("취소");onTap:keysDialog.reject()}Btn{label:tx("저장");primary:true;onTap:saveBindings()}}
        }
    }
    Dialog{id:help;objectName:"managementHelp";anchors.centerIn:parent;width:Math.min(640,app.width-32);height:directMode?414:Math.min(590,app.height-32);padding:24;modal:true;focus:true
        property var origin
        onOpened:{contentItem.parent.Accessible.name=tx("도움말");dismissHelp.takeFocus()}
        onClosed:if(origin)origin.forceActiveFocus()
        background:Rectangle{color:panel;border.color:outline;radius:16}
        contentItem:Column{spacing:12
            T{text:"Selene   "+buildId+"   /   "+(directMode?"Direct":"Default");font.pixelSize:24;font.weight:700}
            T{visible:!directMode;width:parent.width;wrapMode:Text.Wrap;font.weight:650;text:tx("상단 메뉴 · 빠른 배치 · 소스 · 칸 추가")}
            T{visible:!directMode;width:parent.width;wrapMode:Text.Wrap;color:muted;font.pixelSize:15;text:tx("마우스를 화면 맨 위로 옮기면 ‘메뉴 열기’ 버튼이 나타나고, 버튼을 클릭하면 메뉴가 열립니다. 터치 화면에서는 맨 위를 한 번 누르면 버튼이 나타납니다. 원격 PC에 입력 중일 때는 맨 위에 잠시 멈추면 버튼이 나타나고, 메뉴를 닫으면 입력이 이어집니다. 상대 마우스 모드에서는 Ctrl+Alt+Space로 메뉴를 여세요. 칸 오른쪽 아래 모서리에 마우스를 대고 점 여섯 개를 다른 칸으로 끌어 교환하세요. 키보드는 손잡이에서 방향키로 고른 뒤 Enter로 교환합니다. 경계를 끌면 크기가 바뀝니다.")}
            T{visible:!directMode;width:parent.width;wrapMode:Text.Wrap;color:accent;text:tx("Ctrl+Alt+Space 로컬 조작 · 숫자 칸 선택 · Enter 확대/복귀 · Esc 닫기")}
            T{text:tx("메뉴 열기")+"    "+(doc.hostKey||"F12")+" + M    "+(doc.menuShortcut||"");color:accent}
            T{text:tx("전체 화면")+"    "+(doc.hostKey||"F12")+" + F    "+(doc.fullscreenShortcut||"");color:accent}
            T{text:(doc.hostKey||"F12")+" + 1…9    "+tx("저장한 배치")}
            T{text:directMode?tx("F2 이름 변경    F3 기기    F4 PC 검색    F5 페어링"):tx("F2 이름 변경    F3 기기    F4 관리    F5 페어링")}
            T{text:tx("F7 연결 해제    F8 연결    F9 입력    Esc 입력 해제")}
            T{text:directMode?tx("F10 명령 검색    F11 전체 화면    Ctrl+S 저장"):tx("F10 설정    F11 전체 화면    Ctrl+S 저장")}
            T{text:tx("관리 키로 지정한 기능 키는 기본 동작보다 우선합니다.");color:muted;font.pixelSize:14}
            Btn{id:dismissHelp;label:tx("닫기");primary:true;onTap:help.close()}
        }
    }
    readonly property bool rtl:languageCode==="he"||languageCode==="ckb"
    LayoutMirroring.enabled:rtl
    LayoutMirroring.childrenInherit:true
    function tx(ko){
        if(languageCode==="ko"||!translations)return ko
        let en=translations.en[ko]||ko
        return translations[languageCode]?.[en]||en
    }
    readonly property int unit:4
    readonly property int gutter:width<1100?6*unit:8*unit
    readonly property int motion:reduced?0:140
    readonly property int motionFast:reduced?0:110
    readonly property int motionPanel:reduced?0:200
    readonly property int targetSize:11*unit
    readonly property color outline:bright?"#536159":"#828b91"
    readonly property color focusColor:bright?"#283226":"#ffffff"
    readonly property color pressedFill:bright?"#24000000":"#30ffffff"
    property string addressError:""
    function invalidAddress(reason){
        addressError=reason
        pairAfterAdd=false
        if(assignDialog.opened)dlgAddress.takeFocus();else if(welcome)firstAddress.takeFocus();else entry.takeFocus()
    }
    property bool pairAfterAdd:false
    property string webError:""
    function isEmptyPane(id){let p=pane(id);return !!p.id&&!host(p)&&!p.target?.url}
    // Missing scheme means HTTPS. Any other scheme, credentials or whitespace is refused here; the engine re-checks.
    function webCandidate(raw){
        let u=raw.trim()
        if(!u||/\s/.test(u))return ""
        if(!/^https?:\/\//i.test(u)){
            if(u.includes("://"))return ""
            u="https://"+u
        }
        let authority=/^https?:\/\/([^\/?#]*)/i.exec(u)[1]
        return authority&&!authority.includes("@")&&/^(\[[\da-fA-F:]+\]|[\w.-]+)(:\d{1,5})?$/.test(authority)?u:""
    }
    function assignWeb(id,raw){
        let u=webCandidate(raw)
        if(!u||!pane(id).id){webError=tx("http:// 또는 https:// 웹 주소를 확인하세요");return false}
        let d=clone(),p=pane(id,d)
        p.target={kind:"web",url:u};delete p.host;delete p.app
        d.activePane=id;d.started=true
        if(!save(d)){webError=tx("웹 주소를 저장하지 못했습니다. 계정 정보나 토큰이 없는 주소인지 확인하세요");return false}
        webError="";if(!assignDialog.visible||page!==0&&page!==3)page=1
        return true
    }
    function startEmpty(){
        let d=clone();d.started=true
        if(save(d))page=1
    }
    function openAssign(id,mode){
        if(directMode||!id)return
        if(id!==chosen)select(id)
        assignDialog.pid=id;assignDialog.mode=mode
        webError="";addressError=""
        assignDialog.open()
    }
    // Add a screen: use the first empty slot, otherwise grow the layout by one.
    function addScreen(mode="web"){
        let id=cells.map(c=>c.id).find(c=>isEmptyPane(c))
        if(!id){
            if(cells.length>=9){warn(tx("빈 칸이 없습니다"));return}
            template(cells.length+1)
            id=cells.map(c=>c.id).find(c=>isEmptyPane(c))
        }
        openAssign(id,mode)
    }
    // Compute once from all mapped endpoints. A swap must not change a device's label.
    readonly property var mappingLabels: {
        let groups=new Map(), labels=new Map()
        for(let c of cells){
            let addr=host(pane(c.id)), title=name(c.id)
            if(!addr)continue
            if(!groups.has(title))groups.set(title,[])
            groups.get(title).push({id:c.id,addr:addr})
        }
        groups.forEach(group=>{
            let addresses=Array.from(new Set(group.map(x=>x.addr))).sort()
            if(addresses.length<2)return
            let endpoints=addresses.map(addr=>{
                let key=pairKey(addr),i=key.lastIndexOf(":")
                return {host:key.slice(0,i),port:key.slice(i)}
            })
            let hosts=Array.from(new Set(endpoints.map(x=>x.host)))
            let values=endpoints.map(e=>{
                if(hosts.length===1)return e.port
                let others=hosts.filter(h=>h!==e.host)
                let suffix=endpoints.some(x=>x!==e&&x.host===e.host)?e.port:""
                let limit=suffix?6:10
                if(e.host.length<=limit||(!suffix&&/^([0-9]{1,3}\.){3}[0-9]{1,3}$/.test(e.host)))return e.host+suffix
                // Prefer a complete DNS label or word to a single different character.
                let words=e.host.split(/[.\-:]/).filter(w=>w.length>1&&w.length<=limit&&!others.some(h=>h.split(/[.\-:]/).includes(w)))
                if(words.length)return words.sort((a,b)=>a.length-b.length)[0]+suffix
                for(let size=3;size<=limit;size++){
                    for(let pos=0;pos+size<=e.host.length;pos++){
                        let part=e.host.slice(pos,pos+size)
                        if(!others.some(h=>h.includes(part)))return part+suffix
                    }
                }
                return e.host.slice(0,limit)+suffix
            })
            group.forEach(x=>{
                let index=addresses.indexOf(x.addr), value=values[index]
                // Handle repeated fragments and equivalent spelling with a stable address rank.
                if(values.indexOf(value)!==values.lastIndexOf(value))value="#"+(index+1)+" "+value.slice(-7)
                labels.set(x.id,value)
            })
        })
        return labels
    }
    function mappingLabel(id){return mappingLabels.get(id)||name(id)}
    function swapLabel(id){
        let label=mappingLabel(id)
        return numberAt(id)+" "+(mappingLabels.has(id)||label.length<=12?label:label.slice(0,11)+"…")
    }
    function mappedName(id){
        let p=pane(id),addr=host(p),label=name(id)
        if(isWeb(id)&&!p.name){let u=webPathName(p);if(u)return u}
        return addr&&label!==addr?label+" · "+addr:label
    }
    function layoutDescription(id){
        let incoming=preview(id)
        if(incoming===id)return cellDescription(id)+(host(pane(id))&&name(id)!==host(pane(id))?" · "+host(pane(id)):"")
        return tx("현재 칸 ")+numberAt(id)+" · "+mappedName(id)
            +" · "+tx("예정")+" "+numberAt(incoming)+" → "+numberAt(id)+" · "+mappedName(incoming)
            +(incoming===active?tx(" · 입력 중"):"")+(incoming===chosen?tx(" · 선택됨"):"")
    }
    function cellDescription(id){
        return tx("현재 칸 ")+numberAt(id)+" · "+name(id)+(id===active?tx(" · 입력 중"):"")+(id===chosen?tx(" · 선택됨"):"")
    }
    readonly property color lime:"#bcfa52"
    readonly property color accent:bright?"#315f09":lime
    readonly property color well:bright?"#f1f4ef":"#171a1c"
    readonly property color controlFill:bright?"#e4eae1":"#393e41"
    readonly property color controlDisabled:bright?"#edf0ec":"#303436"
    readonly property color lineColor:bright?"#d0d8cc":"#404649"
    readonly property color menuSurface:bright?panel:"#303436"
    readonly property color menuEdge:outline
    readonly property color tileSurface:"#2b2f31"
    readonly property color hoverFill:bright?"#dbe4d6":"#35393c"
    readonly property color chosenFill:bright?"#dfeccc":"#282e23"
    readonly property color primaryHover:"#d3ff86"
    readonly property color videoCanvas:"#0b0e10"
    readonly property color videoError:"#ffb6a7"
    readonly property color videoHint:"#cbd1d6"
    readonly property color toolsSurface:"#f0181a1c"
    readonly property color errorSurface:"#402923"
    readonly property color errorInk:bright?"#8c230f":"#ffb6a7"
    readonly property color buttonInk:bright?ink:"#e8eaed"
    property bool resizeMode:false
    readonly property color muted: bright?"#48544d":"#afb5bc"
    readonly property color panel: bright?"#ffffff":"#242729"
    readonly property color dockSurface:bright?"#f8faf6":"#1b1e21"
    readonly property color dockSection:bright?"#eef2eb":"#23272b"
    readonly property color dockHighlight:bright?"#ffffff":"#18ffffff"
    readonly property color dockBorder:bright?"#cfd8ca":"#16ffffff"
    readonly property color studioSurface:bright?"#e9ede6":"#111417"
    readonly property color studioSurfaceHover:bright?"#e1e7dd":"#161a1e"
    readonly property color studioBorder:bright?"#c6d0c2":"#16ffffff"
    readonly property color ink: "#111411"
    function dividers(n,path,x,y,w,h){
        if(!n||n.pane)return []
        let parts=n.children||[], sizes=n.sizes||parts.map(()=>1)
        let total=sizes.reduce((a,b)=>a+b,0),start=0,horiz=n.direction==="horizontal",out=[]
        parts.forEach((child,i)=>{
            let f=sizes[i]/total
            if(i)out.push({label:numberAt(geometry(parts[i-1],0,0,1,1).slice(-1)[0].id)+' ↔ '+numberAt(geometry(child,0,0,1,1)[0].id),id:path,index:i,horiz:horiz,x:x+(horiz?w*start:0),y:y+(!horiz?h*start:0),w:w,h:h,a:sizes[i-1]/total,b:f})
            out=out.concat(dividers(child,path.concat([i]),x+(horiz?w*start:0),y+(!horiz?h*start:0),horiz?w*f:w,horiz?h:h*f))
            start+=f
        })
        return out
    }
    function adjust(edge,delta){
        let size=edge.horiz?edge.w:edge.h
        edit("resize",{path:edge.id,index:edge.index,a:Math.round(edge.a*size),b:Math.round(edge.b*size),delta:Math.round(delta)})
    }
    Popup{id:ratio;modal:true;focus:true;anchors.centerIn:parent;width:420;height:248;padding:20
        property var edge
        property string problem:""
        property string caption:tx("앞 화면 비율 (%)")+" · "+(edge?.label||"")
        onOpened:{
            contentItem.parent.Accessible.name=caption
            problem=""
            ratioEntry.query=String(Math.round(100*edge.a/(edge.a+edge.b)))
            ratioEntry.selectText()
        }
        function applyValue(){
            let e=edge, value=Number(ratioEntry.query.trim())
            if(!Number.isFinite(value)||value<10||value>90){
                problem=tx("10에서 90 사이의 숫자를 입력하세요.")
                ratioEntry.selectText()
                return
            }
            adjust(e,((e.a+e.b)*value/100-e.a)*(e.horiz?e.w:e.h))
            close()
        }
        background:Rectangle{color:panel;border.color:outline;radius:12}
        Column{spacing:12
            T{text:ratio.caption;width:380;elide:Text.ElideRight;font.weight:700}
            Search{id:ratioEntry;symbol:"";hint:tx("앞 화면 비율 (%)");width:378;numeric:true;errorText:ratio.problem;onAccepted:ratio.applyValue();onQueryChanged:ratio.problem=""}
            T{text:ratio.problem||"10 – 90 %";color:ratio.problem?errorInk:muted;font.pixelSize:15}
            Row{spacing:8
                Btn{label:tx("적용");primary:true;onTap:ratio.applyValue()}
                Btn{label:tx("균등 배치");onTap:{ratio.close();edit("balance",{})}}
                Btn{label:tx("취소");onTap:ratio.close()}
            }
        }
    }
    function setAppearance(key,val){
        let d=clone();d.appearance=d.appearance||{};d.appearance[key]=val;save(d)
    }
    property string backgroundTarget: engineState.backgroundController||""
    property string capturedId: active||backgroundTarget

    property bool contentOnly:false
    property var panelFlags:[false,false]

    property var coverPaths: ({})
    property bool revealHidden:false
    property bool oneChord:false
    property bool pinBar:panelFlags[0]
    property bool expanded:!contentOnly||pinBar||peek.hovered||hintCurrent
    property bool bright:doc.appearance?.theme==="light"||(doc.appearance?.theme==="system"&&Qt.styleHints.colorScheme===Qt.Light)
    property string fontName:rtl?"Arial":doc.appearance?.font==="system"?"Malgun Gothic":"Pretendard Variable"
    property var prefs:doc.applicationPreferences?.[address]||{}
    property var presetItem: (doc.presets||[]).find(p=>p.id===presetEditor.editId)||{}
    property string lastError:""
    function appPref(id,key){
        let d=clone()
        d.applicationPreferences=d.applicationPreferences||{}
        let p=d.applicationPreferences[address]||{}
        if(key==="hidden"){
            let a=p.hidden||[]
            p.hidden=a.includes(id)?a.filter(x=>x!==id):a.concat([id])
        }else if(p.direct===id)delete p.direct
        else p.direct=id
        d.applicationPreferences[address]=p
        save(d)
    }
    function fetchCovers(offlineOnly){
        for(let item of apps)bridge.send(JSON.stringify({op:"cover",address:address,appId:item.id,offline:offlineOnly}))
    }
    function pinPanel(i){
        let v=panelFlags.slice();v[i]=!v[i]
        if(call("panels",{values:v}).ok)panelFlags=v
    }
    function showPreset(id){presetEditor.editId=id;presetName.query=presetItem.name||"";presetKey.query=presetItem.shortcut||"";presetEditor.open()}
    function updatePreset(replace,remove){
        let d=clone(),p=d.presets.find(x=>x.id===presetEditor.editId)
        if(!p)return
        if(remove)d.presets=d.presets.filter(x=>x.id!==p.id)
        else{
            let t=presetKey.query.trim()
            if(t){
                let r=call("shortcut",{text:t})
                if(!r.ok||[binding(d.menuShortcut||""),binding(d.fullscreenShortcut||""),"83/1","115/2"].includes(binding(t))||d.presets.some(x=>x.id!==p.id&&binding(x.shortcut||"")===binding(t))){presetHelp.text=tx("사용 중이거나 예약된 단축키입니다.");return}
                p.shortcut=t
            }else delete p.shortcut
            p.name=presetName.query.trim()||p.id
            if(replace)Object.assign(p,{layout:d.layout,panes:d.panes,defaults:d.defaults,activePane:chosen})
        }
        if(!save(d))return false
        presetEditor.close();return true
    }
    Timer{interval:Math.max(15000,(doc.discoveryIntervalSeconds||60)*1000);repeat:true;running:!!doc.discoverOnLan&&!offline
        onTriggered:if(!pending)request("scan")
    }
    Shortcut{sequence:"F2";enabled:!!host(pane(chosen))&&!app.active;onActivated:{openHost(host(pane(chosen)));page=8}}
    Shortcut{sequence:"F3";enabled:!app.active;onActivated:page=2}
    Shortcut{sequence:"F4";enabled:!app.active;onActivated:{if(directMode){page=2;Qt.callLater(()=>search.takeFocus())}else page=page===7?1:7}}
    Shortcut{sequence:"/";enabled:!app.active&&page<2;onActivated:{page=2;search.takeFocus()}}
    Shortcut{sequence:"F5";autoRepeat:false;enabled:!app.active&&(page===6?!!address:!!host(pane(chosen)));onActivated:{
        if(page!==6)openHost(host(pane(chosen)))
        beginPair()
    }}
    Shortcut{sequence:"F7";enabled:!app.active;onActivated:call("disconnect",{id:chosen})}
    Shortcut{sequence:"F8";enabled:!app.active;onActivated:call("connect",{id:chosen})}
    Shortcut{sequence:"F9";autoRepeat:false;enabled:!app.active&&page<2&&!technical.visible;onActivated:activate()}
    Shortcut{sequence:"Ctrl+S";enabled:!app.active;onActivated:editsPending?saveDraft():save(doc)}
    Instantiator{model:doc.presets||[];delegate:Shortcut{enabled:!!modelData.shortcut&&!app.active;sequence:modelData.shortcut||"";onActivated:edit("preset",{presetId:modelData.id})}}
    Popup{id:presetEditor;property string editId:"";modal:true;focus:true;anchors.centerIn:parent;width:500;height:310
        background:Rectangle{radius:14;color:panel}
        Column{spacing:12
            T{text:tx("저장한 배치 편집");font.pixelSize:24}
            Search{id:presetName;hint:tx("배치 이름");width:462}
            Search{id:presetKey;hint:tx("단축키 (예 · Ctrl+Shift+1)");width:462}
            T{id:presetHelp;color:muted;text:tx("비우면 단축키를 해제합니다.")}
            Row{spacing:4
                Btn{label:tx("저장");primary:true;onTap:updatePreset(false,false)}
                Btn{label:tx("현재 배치로 갱신");onTap:updatePreset(true,false)}
                Btn{label:tx("삭제");onTap:confirm("deletePreset")}
                Btn{label:tx("취소");onTap:presetEditor.close()}
            }
        }
    }
    property var requestedInput: null
    property var foregroundHint: null
    readonly property bool hintCurrent: !!foregroundHint && page<2 && !app.active &&
        doc.absoluteMouseMode===false && chosen===foregroundHint.id &&
        session(chosen).generation===foregroundHint.generation && !!session(chosen).ready
    onHintCurrentChanged: if(!hintCurrent) foregroundHint=null
    // The shell owns the main window caption, including with older packaged launchers.
    Binding{target:app.Window.window;property:"title";value:"Selene";when:!!app.Window.window}
    property bool isFull: false
    property var activationPress:null
    Connections{
        target:app.Window.window
        function onTitleChanged(){
            if(app.Window.window.title!=="Selene")app.Window.window.title="Selene"
        }
        function onVisibilityChanged(){
            if(!app.Window.window)return
            let visibility=app.Window.window.visibility
            isFull=visibility===Window.FullScreen
            if(visibility===Window.Minimized&&doc.layout){
                requestedInput=null
                call("focus",{focused:false})
            }
        }
        function onActiveChanged(){
            if(!app.Window.window.active){requestedInput=null;edgeZones.abort();seamLayer.abort()}
        }
    }
    function activate(press=null){
        if(press&&(press.id!==chosen||press.generation!==session(chosen).generation)){warn(tx("세션이 변경됐습니다. 입력을 다시 시작하세요."));return}
        if(bridge.holding()&&doc.holdTargetWhileKeysDown!==false){warn(tx("누르고 있는 키를 놓은 뒤 전환하세요."));return}
        requestedInput={id:chosen,generation:session(chosen).generation}
        if(active)bridge.unlock()
        switchTimer.start()
    }
    property string wantInput:""
    Timer{id:wantTimer;interval:30;repeat:true;property int n:0;onTriggered:{
        if(!wantInput||page>1){stop();wantInput="";return}
        if(chosen===wantInput){let id=wantInput,s=session(id);wantInput="";stop();if(s.ready)activate({id:id,generation:s.generation});return}
        if(++n>40){stop();wantInput=""}
    }}
    Timer{id:switchTimer;interval:30;repeat:true;onTriggered:{
        if(!requestedInput||page>1||requestedInput.id!==chosen||requestedInput.generation!==session(chosen).generation){stop();requestedInput=null;return}
        if(engineState.releasing)return
        let target=requestedInput;stop();requestedInput=null;bridge.chord(oneChord);oneChord=false
        foregroundHint=null
        bridge.useWindow(windowFor(target.id))
        call("activate",target)
    }}
    Shortcut{sequence:"F11";enabled:!app.active;onActivated:{isFull=!isFull;bridge.window(isFull?"fullscreen":"windowed")}}
    // ---- r22: content-only split view -------------------------------------------------
    readonly property bool stage:page===1&&!directMode&&!welcome&&!!doc.layout
    readonly property real dpr:Math.max(1,Screen.devicePixelRatio)
    readonly property bool modalOpen:dialog.visible||keysDialog.visible||ratio.visible||picker.visible||pathPicker.visible||shareOpen.visible||saveTarget.visible||presetEditor.visible||closeDraft.visible||help.visible||assignDialog.visible||technical.visible||commands.visible||portableDialog.visible||mappingDialog.visible||removeHidden.visible||hiddenPicker.visible||pairRetry.visible||recovery.visible
    property string zoomId:""
    property string menuKind:""
    property string menuTab:"layout"
    property var menuOrigin:null
    property var keepSet:({})
    property int keepTarget:0
    property string keepKind:""
    property var detachItems:({})
    property var detachWins:({})
    property int detachRev:0
    readonly property var stageData:stageCompute(width,height,dpr,doc.layout,zoomId)
    readonly property var stageCells:stageData.cells
    readonly property var stageSeams:stageData.seams
    // Integer physical-pixel rectangles. Neighbours share the same edge, the last child takes the rounding remainder.
    function stageCompute(w,h,r,layout,zoom){
        let PW=Math.ceil(w*r-1e-6),PH=Math.ceil(h*r-1e-6),cells=[],seams=[]
        function walk(n,l,t,rr,b,path){
            if(!n)return
            if(n.pane){cells.push({id:n.pane,l:l,t:t,r:rr,b:b});return}
            let parts=n.children||[],sizes=n.sizes||parts.map(()=>1),total=sizes.reduce((a,c)=>a+c,0)
            let horiz=n.direction==="horizontal",from=horiz?l:t,span=horiz?rr-l:b-t,acc=0,prev=from
            parts.forEach((p,i)=>{
                acc+=sizes[i]
                let edge=i===parts.length-1?(horiz?rr:b):Math.round(from+span*acc/total)
                if(i)seams.push({id:path,index:i,horiz:horiz,pos:prev,from:horiz?t:l,to:horiz?b:rr,a:sizes[i-1]/total,b:sizes[i]/total,w:rr-l,h:b-t})
                if(horiz)walk(p,prev,t,edge,b,path.concat([i]))
                else walk(p,l,prev,rr,edge,path.concat([i]))
                prev=edge
            })
        }
        walk(layout,0,0,PW,PH,[])
        if(zoom&&cells.some(c=>c.id===zoom))return {cells:[{id:zoom,l:0,t:0,r:PW,b:PH}],seams:[],pw:PW,ph:PH}
        return {cells:cells,seams:seams,pw:PW,ph:PH}
    }
    function stageGeom(id){
        for(let i=0;i<stageCells.length;i++){let c=stageCells[i];if(c.id===id)return {x:c.l/dpr,y:c.t/dpr,w:(c.r-c.l)/dpr,h:(c.b-c.t)/dpr,shown:true,z:i}}
        return {x:0,y:0,w:0,h:0,shown:false}
    }
    function isWeb(id){return !directMode&&pane(id).target?.kind==="web"}
    function connectAll(start){
        for(let c of cells){
            if(start&&host(pane(c.id))&&!session(c.id).id)call("connect",{id:c.id})
            if(!start&&session(c.id).id)call("disconnect",{id:c.id})
        }
    }
    function inputLine(){
        let sel=chosen?tx("선택")+"  "+commandName(chosen,true):tx("선택 없음")
        let inp=app.active?tx("입력")+"  "+commandName(app.active,true):tx("입력 대상 없음")
        return sel+"    ·    "+inp
    }
    function guardCapture(){
        if(!active||page!==1||!stage)return
        if(!stageCells.some(c=>c.id===active)&&!detachItems[active])bridge.unlock()
    }
    onStageCellsChanged:guardCapture()
    // The pane that has the input, or gave it up within this event (the shortcut releases it before opening the menu).
    property string inputPane:""
    property string resumePane:""
    onActiveChanged:if(active)inputPane=active;else Qt.callLater(()=>{if(!active)inputPane=""})
    // Mouse buttons the remote PC currently holds.
    property int remoteButtons:0
    function resumeInput(id){
        if(active||requestedInput||menuKind!==""||modalOpen||!stage||chosen!==id||detachItems[id]||!session(id).ready||
           !app.Window.window.active||!stageCells.some(c=>c.id===id))return
        wantInput=id;wantTimer.n=0;wantTimer.restart()
    }
    function openMenu(kind){
        if(!stage||modalOpen)return
        if(menuKind===kind)return
        if(menuKind==="")resumePane=inputPane
        wantInput=""
        let keepOrigin=menuKind===""
        bridge.unlock()
        if(keepOrigin)menuOrigin=app.Window.window.activeFocusItem
        menuKind=kind
        Qt.callLater(()=>menuLayer.focusFirst())
    }
    function closeMenu(restore=true){
        if(menuKind==="")return
        menuKind="";keepSet={}
        if(restore&&resumePane)Qt.callLater(resumeInput,resumePane)
        resumePane=""
        let o=menuOrigin;menuOrigin=null
        if(restore&&o&&o.visible!==false&&o.enabled!==false)o.forceActiveFocus();else app.forceActiveFocus()
    }
    function toggleMenu(){
        if(menuKind!==""){closeMenu();return}
        if(stage)openMenu("layout")
    }
    // Sharing is separate from selection (chosen), keyboard input (app.active) and audio.
    property string shareFrom:""
    property string shareTo:""
    property bool dropActive:false
    property string dropCell:""
    function shareRef(id){let s=session(id);return s.ready&&!isWeb(id)?{id:id,generation:s.generation,label:numberAt(id)+" "+name(id)}:null}
    function shareEnds(){
        let src=shareFrom?shareRef(shareFrom):null,dst=shareTo==="local"?null:shareRef(shareTo)
        if(!shareTo||(shareFrom&&!src)||(shareTo!=="local"&&!dst)){warn(tx("공유 대상을 다시 지정하세요"));return null}
        return {src:src,dst:dst}
    }
    function share(action,extra){
        let e=shareEnds()
        if(!e)return false
        return call("share",Object.assign({action:action,source:e.src,targets:[e.dst],confirmed:true},extra)).ok===true
    }
    function shareDropped(urls,ids){
        let paths=[],targets=[]
        for(let u of urls){let p=bridge.localPath(u,false);if(p)paths.push(p)}
        for(let id of ids){let r=shareRef(id);if(r)targets.push(r)}
        if(!paths.length||!targets.length){warn(tx("보낼 파일이나 연결된 칸이 없습니다"));return}
        call("share",{action:"send",source:null,targets:targets,paths:paths,confirmed:true})
    }
    function connectedIds(){return cells.filter(c=>!!shareRef(c.id)).map(c=>c.id)}
    function jobStatus(j){
        let moved=j.action==="moveTo"||j.action==="moveFrom"
        return ({queued:tx("대기"),running:tx("전송 중"),canceling:tx("취소 중"),canceled:tx("취소됨"),failed:tx("실패"),
                 stale:tx("세션 변경됨"),conflict:tx("클립보드 변경됨"),retained:tx("원본 유지"),unconfirmed:tx("확인 필요"),
                 done:moved?tx("이동 완료"):tx("복사 완료 · 원본 유지")})[j.status]||j.status
    }
    function shareSummary(){
        let j=engineState.sharing||[],run=j.filter(x=>x.status==="running"||x.status==="queued"||x.status==="canceling").length
        return run?tx("진행")+" "+run:j.length?jobStatus(j[j.length-1]):tx("대기 없음")
    }
    function presetCount(kind){return {single:1,lr:2,tb:2,big:3,four:4}[kind]||1}
    function presetTree(kind,ids){
        let L=id=>({pane:id}),H=(s,c)=>({direction:"horizontal",sizes:s,children:c}),V=(s,c)=>({direction:"vertical",sizes:s,children:c})
        if(kind==="single")return L(ids[0])
        if(kind==="lr")return H([1,1],[L(ids[0]),L(ids[1])])
        if(kind==="tb")return V([1,1],[L(ids[0]),L(ids[1])])
        if(kind==="big")return H([2,1],[L(ids[0]),V([1,1],[L(ids[1]),L(ids[2])])])
        return V([1,1],[H([1,1],[L(ids[0]),L(ids[1])]),H([1,1],[L(ids[2]),L(ids[3])])])
    }
    // Hidden sessions stay connected: only the layout changes. Fewer cells ask which ones to keep.
    // r25: when a preset changes the cell count, refill missing cells at their original pane
    // positions instead of appending them. A single-cell preset used to promote the chosen tile
    // to pane1, and returning to 4-up then silently swapped it with the first tile.
    function orderedIds(d,cur,n){
        let order=d.panes.map(p=>p.id),ids=cur.slice()
        for(let id of order){
            if(ids.length>=n)break
            if(ids.includes(id))continue
            let at=0
            for(let other of ids)if(order.indexOf(other)<order.indexOf(id))at++
            ids.splice(at,0,id)
        }
        return ids
    }
    function applyPreset(kind,keep){
        let n=presetCount(kind),cur=cells.map(c=>c.id)
        if(n===1&&cur.length===1){closeMenu();return}
        if(cur.length>n&&n>1&&!keep){beginKeep(kind,n);return}
        let d=clone()
        let ids=n===1?[chosen&&cur.includes(chosen)?chosen:cur[0]]:(keep?keep.slice():orderedIds(d,cur,n))
        for(let id of cur)if(ids.length<n&&!ids.includes(id))ids.push(id)
        let j=1
        while(ids.length<n){
            while(d.panes.some(p=>p.id==="pane"+j))j++
            d.panes.push({id:"pane"+j});ids.push("pane"+j)
        }
        ids=ids.slice(0,n)
        d.layout=presetTree(kind,ids)
        // Only the preceding tree still carries the user's order and split ratios.
        if(kind==="four"&&!keep&&cur.length===1&&undo&&undo.after===JSON.stringify(doc.layout)){
            let previous=geometry(undo.before,0,0,1,1).map(c=>c.id)
            if(previous.length===4&&previous.includes(cur[0])&&previous.every(id=>d.panes.some(p=>p.id===id))){
                ids=previous
                d.layout=clone(undo.before)
            }
        }
        if(!ids.includes(d.activePane))d.activePane=ids[0]
        let old=doc
        zoomId=""
        if(save(d))recordLayout(old)
        closeMenu()
    }
    function beginKeep(kind,n){
        keepKind=kind;keepTarget=n
        let ids=cells.map(c=>c.id),set={},left=n
        if(chosen&&ids.includes(chosen)){set[chosen]=true;left--}
        for(let id of ids)if(left>0&&!set[id]){set[id]=true;left--}
        keepSet=set
        menuKind="keep"
        Qt.callLater(()=>menuLayer.focusFirst())
    }
    function toggleKeep(id){
        let s=Object.assign({},keepSet),count=Object.keys(s).length
        if(s[id])delete s[id];else if(count<keepTarget)s[id]=true;else{warn(tx("남길 칸은 최대 ")+keepTarget+tx("개입니다."));return}
        keepSet=s
    }
    function keepReady(){return Object.keys(keepSet).length===keepTarget}
    function confirmKeep(){if(keepReady())applyPreset(keepKind,cells.map(c=>c.id).filter(id=>keepSet[id]))}
    function toggleZoom(id){
        if(!id)return
        if(zoomId===id)zoomId="";else{zoomId=id;if(chosen!==id)select(id)}
        closeMenu()
    }
    function showHidden(id){
        // Put a hidden session in the selected cell; the replaced one becomes hidden. No reconnect.
        let d=clone(),swap=n=>{if(n.pane===chosen)n.pane=id;else if(n.children)n.children.forEach(swap)}
        swap(d.layout);d.activePane=id
        let old=doc
        if(save(d))recordLayout(old)
        closeMenu()
    }
    function detachPane(id){
        if(!id||detachItems[id]||!pane(id).id||directMode)return
        bridge.unlock()
        detachModel.append({pid:id})
        closeMenu()
    }
    function mergePane(id){
        if(!detachItems[id])return
        if(app.active===id)bridge.unlock()
        let d=Object.assign({},detachItems),w=Object.assign({},detachWins)
        delete d[id];delete w[id]
        detachItems=d;detachWins=w;detachRev++
        Qt.callLater(()=>{for(let i=0;i<detachModel.count;i++)if(detachModel.get(i).pid===id){detachModel.remove(i);break}})
    }
    function windowFor(id){return detachWins[id]||null}
    ListModel{id:detachModel}
    ListModel{id:webModel}
    readonly property string webKey:directMode?"":panes.filter(p=>p.target?.kind==="web"&&p.target?.url).map(p=>p.id+"\t"+p.target.url).join("\n")
    onWebKeyChanged:syncWeb()
    function syncWeb(){
        let want=webKey?webKey.split("\n").map(s=>s.split("\t")):[]
        for(let i=webModel.count-1;i>=0;i--)if(!want.some(w=>w[0]===webModel.get(i).pid))webModel.remove(i)
        for(let w of want){
            let j=-1
            for(let i=0;i<webModel.count;i++)if(webModel.get(i).pid===w[0])j=i
            if(j<0)webModel.append({pid:w[0],url:w[1]})
            else if(webModel.get(j).url!==w[1])webModel.setProperty(j,"url",w[1])
        }
    }
    function studioWebRect(){return {x:body.x,y:body.y+big.y,w:big.width,h:big.height,shown:true}}
    property var temporaryPair:[]
    function visibleLayout(){
        if(page===1&&temporaryPair.length===2&&temporaryPair.every(id=>pane(id).id))
            return temporaryPair.map((id,i)=>({id:id,x:i/2,y:0,w:.5,h:1}))
        return geometry(doc.layout,0,0,1,1)
    }
    function showCommands(){
        if(commands.opened){commands.close();return}
        if(recovery.visible||dialog.visible||keysDialog.visible||ratio.visible||picker.visible||pathPicker.visible||presetEditor.visible||closeDraft.visible||help.visible)return
        commands.origin=app.Window.window.activeFocusItem
        commandQuery.query=""
        commands.open()
    }
    function runCommand(i){
        if(i<0||i>=commands.matches.length)return
        let op=commands.matches[i][0]
        commands.restoreFocus=false
        commands.close()
        if(op==="zoom")page=0
        else if(op==="two"){
            let other=geometry(doc.layout,0,0,1,1).find(c=>c.id!==chosen)
            if(other)temporaryPair=[chosen,other.id]
            else warn(tx("두 화면 이상이 필요합니다."))
            page=1
        }else if(op==="reset"){temporaryPair=[];page=1}
        else if(op==="rename"){if(host(pane(chosen))){openHost(host(pane(chosen)));page=8}else page=2}
        else if(op==="devices"||op==="library"){page=2;Qt.callLater(()=>search.takeFocus())}
        else if(op==="search"){page=2;Qt.callLater(()=>search.takeFocus())}
        else if(op==="layout"||op==="presets")page=3
        else if(op==="settings"){settings.local=true;page=4}
        else if(op==="general"){settings.local=false;page=4}
        else if(op==="connect"){for(let c of cells)if(host(pane(c.id))&&!session(c.id).id)call("connect",{id:c.id})}
        else if(op==="chrome"){page=1;contentOnly=!contentOnly}
        else if(op==="transfer"){page=7;Qt.callLater(()=>localPath.takeFocus())}
        else if(op==="full"){isFull=!isFull;bridge.window(isFull?"fullscreen":"windowed")}
        else if(op==="menu")page=7
    }
    Shortcut{sequence:"F10";autoRepeat:false;enabled:!app.active;onActivated:{if(directMode)showCommands();else page=page===4?0:4}}
    Dialog{id:commands;modal:true;focus:true;anchors.centerIn:parent;width:520;height:Math.min(510,app.height-48);padding:20
        property var origin
        property bool restoreFocus:true
        property var matches:[
            ["zoom",tx("선택 칸 확대")],["two",tx("두 칸 보기")],["reset",tx("원래 배치로 복귀")],
            ["rename",tx("표시 이름")+"    F2"],["devices",tx("기기")],["search",tx("PC 검색")+"    F4"],
            ["settings",tx("화면 설정")],["general",tx("설정")],["layout",tx("배치 편집")],["presets",tx("저장한 배치")],
            ["connect",tx("전체 연결")],["library",tx("PC 연결")+"    F3"],["transfer",tx("파일 및 텍스트 전송")],
            ["chrome",tx("화면만 보기")],["full",tx("전체 화면")+"    F11"],["menu",tx("관리")]
        ].filter(c=>c[1].toLowerCase().includes(commandQuery.query.trim().toLowerCase()))
        onOpened:{restoreFocus=true;contentItem.parent.Accessible.name=tx("명령 검색");commandList.currentIndex=0;commandQuery.takeFocus()}
        onClosed:if(restoreFocus&&origin)origin.forceActiveFocus()
        background:Rectangle{color:panel;radius:16;border.color:outline}
        contentItem:Column{spacing:12
            Search{id:commandQuery;symbol:"search";hint:tx("명령 검색");width:480;onAccepted:runCommand(commandList.currentIndex);onQueryChanged:commandList.currentIndex=0
                Keys.onDownPressed:commandList.incrementCurrentIndex()
                Keys.onUpPressed:commandList.decrementCurrentIndex()
            }
            ListView{id:commandList;width:480;height:commands.height-100;clip:true;model:commands.matches;ScrollBar.vertical:Rail{}
                delegate:Btn{x:rtl?48:0;width:commandList.width-48;label:modelData[1];active:commandList.currentIndex===index;onTap:runCommand(index)}
                T{visible:!commandList.count;text:tx("일치하는 명령이 없습니다");color:muted}
            }
        }
    }
    function rowCounts(n){return {4:[2,2],5:[2,3],6:[3,3],7:[2,2,3],8:[2,3,3],9:[3,3,3]}[n]}
    function presetRects(n){
        if(n===1)return [[0,0,1,1]]
        if(n===2)return [[0,0,.5,1],[.5,0,.5,1]]
        if(n===3)return [[0,0,.5,1],[.5,0,.5,.5],[.5,.5,.5,.5]]
        let rows=rowCounts(n),out=[]
        rows.forEach((count,y)=>{for(let x=0;x<count;x++)out.push([x/count,y/rows.length,1/count,1/rows.length])})
        return out
    }
    function template(n){
        resizeMode=false
        sourceId="";destId=""
        if(n<=4){edit("template",{count:n});return}
        let d=clone(),ids=cells.map(c=>c.id)
        for(let p of panes)if(!ids.includes(p.id))ids.push(p.id)
        let j=1
        while(ids.length<n){
            while(ids.includes("pane"+j))j++
            let id="pane"+j;ids.push(id);d.panes.push({id:id})
        }
        let rows=[]
        for(let size of rowCounts(n)){
            rows.push({direction:"horizontal",sizes:Array(size).fill(1),children:ids.splice(0,size).map(id=>({pane:id}))})
        }
        delete d.nativeRestoreStack
        if(!rows.some(r=>r.children.some(c=>c.pane===chosen)))d.activePane=rows[0].children[0].pane
        d.layout={direction:"vertical",sizes:rows.map(()=>1),children:rows}
        let old=doc
        if(save(d))recordLayout(old)
    }
    function numberAt(id){let i=cells.findIndex(c=>c.id===id);return i<0?tx("미배치"):String(i+1).padStart(2,"0")}
    function resolveEntry(raw,label){
        addressError="";message=""
        if(!raw.trim()||/[\s!?@#\/]/.test(raw.trim())){invalidAddress(tx("IP 주소 또는 호스트 이름을 확인하세요"));return}
        if(/^[a-z0-9][a-z0-9.-]*(:\d+)?$/i.test(raw.trim())&&/[a-z]/i.test(raw.trim())){add(raw,label);return}
        nickname.query=label;pending="resolve";call("resolve",{address:raw.trim()})
    }
    readonly property var hiddenPanes: panes.filter(p=>!cells.some(c=>c.id===p.id))
    function hiddenLabel(p){
        let label=name(p.id)
        return label===p.id?label:p.id+"  ·  "+label
    }
    function deletionTargets(){
        return hiddenPanes.map(p=>({pane:p,label:hiddenLabel(p),address:host(p)||p.target?.url||""}))
    }
    function askClearHidden(){
        if(!hiddenPanes.length||page!==3)return
        removeHidden.targets=clone(deletionTargets())
        hiddenPicker.close()
        removeHidden.open()
    }
    function clearHidden(){
        let targets=removeHidden.targets
        if(page!==3||!targets.length||JSON.stringify(deletionTargets())!==JSON.stringify(targets)){
            warn(tx("삭제 대상이 바뀌었습니다. 숨긴 화면을 다시 확인하세요."))
            return
        }
        let ids=new Set(targets.map(t=>t.pane.id))
        let d=clone()
        d.panes=d.panes.filter(p=>!ids.has(p.id))
        if(d.panes.length+targets.length!==panes.length)return
        delete d.nativeRestoreStack
        if(save(d)){sourceId="";destId="";undo=null}
    }
    Dialog{id:removeHidden;modal:true;focus:true;anchors.centerIn:parent;width:560;padding:20
        property var targets:[]
        readonly property string actionLabel:tx("숨긴 화면 %1개 삭제").arg(targets.length)
        height:clearContent.implicitHeight+40
        background:Rectangle{color:panel;border.color:outline;radius:16}
        onOpened:{contentItem.parent.Accessible.name=actionLabel;keepHidden.takeFocus();removalList.positionViewAtBeginning()}
        onAccepted:clearHidden()
        contentItem:Column{id:clearContent;spacing:16
            T{text:removeHidden.actionLabel;font.weight:700;font.pixelSize:22}
            T{width:parent.width;text:tx("삭제하면 즉시 저장되며 되돌릴 수 없습니다.");color:errorInk;wrapMode:Text.Wrap
                Accessible.role:Accessible.StaticText;Accessible.name:text}
            ListView{id:removalList;width:parent.width;height:Math.min(4,count)*58;spacing:4;clip:true;model:removeHidden.targets
                ScrollBar.vertical:Rail{visible:removalList.count>4}
                delegate:Rectangle{
                    x:rtl&&removalList.count>4?48:0;width:removalList.width-(removalList.count>4?48:0);height:54;radius:8;color:chosenFill
                    activeFocusOnTab:true;onActiveFocusChanged:if(activeFocus)removalList.positionViewAtIndex(index,ListView.Contain)
                    border.color:focusColor;border.width:activeFocus?2:0
                    Accessible.role:Accessible.ListItem;Accessible.name:modelData.label+" "+modelData.address
                    T{x:12;width:parent.width-24;y:modelData.address?4:15;text:modelData.label;elide:Text.ElideMiddle;font.weight:650;Accessible.ignored:true}
                    T{x:12;width:parent.width-24;y:29;font.pixelSize:14;color:muted;text:modelData.address;elide:Text.ElideMiddle;Accessible.ignored:true}
                }
            }
            Row{anchors.right:parent.right;spacing:12
                Btn{id:keepHidden;label:tx("취소");outlined:true;onTap:removeHidden.reject()}
                Btn{label:removeHidden.actionLabel;repeatKeys:false;outlined:true;onTap:removeHidden.accept()}
            }
        }
    }
    Dialog{id:hiddenPicker;modal:true;focus:true;anchors.centerIn:parent;width:500;height:360;padding:20
        // restore_hidden replaces the selected leaf with [selected, restored].
        readonly property int anchorIndex:cells.findIndex(c=>c.id===chosen)
        readonly property string inserted:String(anchorIndex+2).padStart(2,"0")
        readonly property string destination:tx("%1 옆에 복원 · %2에 추가").arg(numberAt(chosen)+" · "+shortName(chosen)).arg(inserted)
        background:Rectangle{color:panel;border.color:outline;radius:12}
        onOpened:{contentItem.parent.Accessible.name=destination;hiddenDismiss.takeFocus()}
        contentItem:Column{spacing:12
            T{text:hiddenPicker.destination;font.weight:700;font.pixelSize:20}
            ListView{id:hiddenList;width:460;height:220;clip:true;spacing:4;model:hiddenPanes;ScrollBar.vertical:Rail{}
                delegate:Rectangle{width:412;height:48;color:restoreHit.containsMouse?hoverFill:chosenFill;radius:8
                    property string caption:hiddenLabel(modelData)+"   "+(host(modelData)||modelData.target?.url||"")
                    T{anchors.verticalCenter:parent.verticalCenter;x:12;width:282;text:parent.caption;elide:Text.ElideMiddle}
                    T{anchors.right:parent.right;anchors.rightMargin:12;anchors.verticalCenter:parent.verticalCenter;text:tx("복원")+" "+hiddenPicker.inserted;color:accent}
                    Hit{id:restoreHit;objectName:parent.caption+" · "+hiddenPicker.destination;onActiveFocusChanged:if(activeFocus)hiddenList.positionViewAtIndex(index,ListView.Contain)
                        onClicked:{
                            if(page!==3||hiddenPicker.anchorIndex<0)return
                            let id=modelData.id,anchor=chosen
                            hiddenPicker.close()
                            if(anchor===chosen)edit("restore",{other:id})
                        }}
                }
            }
            Row{spacing:12
                Btn{id:hiddenDismiss;label:tx("취소");outlined:true;onTap:hiddenPicker.close()}
                Btn{label:tx("숨긴 화면 모두 삭제");onTap:askClearHidden()}
            }
        }
    }
    function recordLayout(old){
        undo={before:clone(old.layout),after:JSON.stringify(doc.layout)}
    }
    function undoLayout(){
        if(!undo)return
        if(JSON.stringify(doc.layout)!==undo.after || geometry(undo.before,0,0,1,1).some(c=>!pane(c.id).id)){
            warn(tx("화면 구성이 변경되어 이전 배치를 복원할 수 없습니다."));return
        }
        let d=clone()
        if(undo.from){
            function reverse(n){
                if(n.pane===undo.from)n.pane=undo.to
                else if(n.pane===undo.to)n.pane=undo.from
                else if(n.children)n.children.forEach(reverse)
            }
            reverse(d.layout)
        }else d.layout=undo.before
        let restored=geometry(d.layout,0,0,1,1)
        if(!restored.some(c=>c.id===chosen))d.activePane=restored[0].id
        if(save(d))undo=null
    }
    Rectangle{objectName:"releaseBanner";z:menuKind===""?99:15;visible:!!engineState.releasing||!!app.active&&page>=2||!!backgroundTarget;anchors.horizontalCenter:parent.horizontalCenter;y:stage?36:10;width:releaseText.width+48;height:52;radius:26;color:lime
        T{id:releaseText;anchors.centerIn:parent;color:ink;font.weight:700;text:name(engineState.releasing||capturedId)+(engineState.releasing?tx(" 입력 해제 중"):backgroundTarget?tx(" 게임패드 전용 · 해제"):tx(" 입력 중 · 해제"))}
        Hit{onClicked:bridge.unlock()}
    }
    property var doc: ({})
    property var engineState: ({})
    readonly property var hardwareCheck:engineState.hardwareProbe||{}
    readonly property string decoderNotice:{
        let status=hardwareCheck.status
        if(!hardwareCheck.warning||doc.configurationWarnings===false)return ""
        if(status==="timeout")return tx("H.264 디코더 검사 시간 초과 · 설정에서 디코더를 확인하세요.")
        if(status==="failed")return tx("H.264 디코더 검사 실패 · 영상이 나오지 않으면 소프트웨어 디코더를 선택하세요.")
        if(status==="error")return tx("H.264 디코더 검사 불가 · FFmpeg 설치를 확인하세요.")
        return ""
    }
    onDecoderNoticeChanged:{if(decoderNotice)probeTimer.restart();else probeTimer.stop()}
    Timer{id:probeTimer;interval:6500}

    property var frames: ({})
    property int page: directMode ? 1 : 0
    property string message: ""
    property string address: ""
    property string detail: ""
    property var apps: []
    property var discovered: []
    property int discoveryCount:-1
    property int runningApp: 0
    // One synchronous engine job. Keep the UI target separate from its canonical address.
    property var pairOwner:null
    property int pairSerial:0
    readonly property bool pairBusy:engineState.pair?.status==="pending"
    readonly property bool pairOwned:pairBusy&&!!pairOwner&&pairOwner.id===pairSerial&&pairOwner.canonical===engineState.pair.address
    readonly property bool pairHere:page===6&&pairOwned&&pairOwner.target===address
    readonly property string pin:pairHere?pairOwner.code:""
    property var pairNotes:({})
    // Normalize only the lookup key. Keep registered addresses and protocol input intact.
    function pairKey(target){
        let key=target.trim().toLowerCase()
        let match=/^(\[[^\]]+\]|[^:]+)(?::([0-9]+))?$/.exec(key)
        if(!match)return key
        let port=match[2]===undefined?47989:Number(match[2])
        return port>=1&&port<=65535?match[1]+":"+port:key
    }
    function needsReview(target){
        return Array.isArray(doc.pairReviewHosts)&&doc.pairReviewHosts.includes(pairKey(target))
    }
    function markReview(target,required){
        if(needsReview(target)===required)return true
        let d=clone(), key=pairKey(target)
        if(required){
            if(d.pairReviewHosts===undefined)d.pairReviewHosts=[]
            if(!Array.isArray(d.pairReviewHosts)){warn(tx("요청을 완료하지 못했습니다"));return false}
            d.pairReviewHosts.push(key)
        }else{
            d.pairReviewHosts=d.pairReviewHosts.filter(k=>k!==key)
            if(!d.pairReviewHosts.length)delete d.pairReviewHosts
        }
        return save(d)&&needsReview(target)===required
    }
    function finishPair(target,status){
        notePair(target,status)
        // A state notification can arrive inside another save. Use the latest document.
        if(status==="paired")Qt.callLater(()=>{
            if(!pairOwner||pairKey(pairOwner.target)!==pairKey(target))markReview(target,false)
        })
    }
    onAddressChanged:if(pairRetry.visible&&pairRetry.target!==address)pairRetry.close()

    function notePair(target,status){
        pairNotes[target]=status
        pairNotesChanged()
    }
    function syncPair(){
        let owner=pairOwner
        if(!owner||owner.id!==pairSerial||pairOwned)return
        pairOwner=null
        let job=engineState.pair
        if(job?.address===owner.canonical&&(job.status==="paired"||job.status==="failed"))
            finishPair(owner.target,job.status)
        if(page===6&&((owner.target===address&&cancelPairBtn.lastFocused)||backToPair.lastFocused))pairBtn.takeFocus()
    }
    function beginPair(){
        if(page!==6||!address||pairRetry.visible)return
        if(pairBusy){
            if(pairHere)pairBtn.takeFocus()
            else if(pairOwned)backToPair.takeFocus()
            return
        }
        let previous=needsReview(address)
        if(previous){
            pairRetry.target=address
            pairRetry.previous=previous
            pairRetry.open()
            return
        }
        sendPair(address,false)
    }
    function sendPair(target,previous){
        if(page!==6||!target||target!==address||pairBusy)return
        // Write the guard before network I/O so closing the client cannot lose it.
        if(needsReview(target)!==previous||!markReview(target,true))return
        // send() polls synchronously before returning. Never replace an existing job on failure.
        let result=JSON.parse(bridge.send(JSON.stringify({op:"pair",address:target})))
        if(!result.ok){
            if(!pairBusy)notePair(target,"failed")
            return
        }
        let job=engineState.pair
        detail=""
        notePair(target,"")
        if(job?.status==="pending"&&job.address&&result.pin){
            pairOwner={id:++pairSerial,target:target,canonical:job.address,code:String(result.pin)}
        }else finishPair(target,job?.status==="paired"?"paired":"failed")
        pairBtn.takeFocus()
    }
    function cancelOwnedPair(id){
        if(!pairHere||pairOwner.id!==id)return
        let target=pairOwner.target
        let result=call("cancelPair")
        if(result.ok&&engineState.pair?.status==="idle"){
            pairOwner=null
            notePair(target,"cancelled")
            pairBtn.takeFocus()
        }
    }
    property string pending: ""
    property string sourceId: ""
    property string destId: ""
    property var undo: null
    property var hosts: Object.keys(doc.registeredHosts||{}).sort((a,b)=>(engineState.history?.[b]||0)-(engineState.history?.[a]||0)||Number(!!doc.registeredHosts[b].favorite)-Number(!!doc.registeredHosts[a].favorite)||(doc.registeredHosts[a].name||a).localeCompare(doc.registeredHosts[b].name||b))
    property var panes: doc.panes||[]
    property var cells:visibleLayout()
    property string chosen: engineState.selected||doc.activePane||cells[0]?.id||""
    property string active: engineState.active||""
    property bool systemReduced:false
    property bool reduced: !!doc.reducedMotion||systemReduced
    property bool welcome: !!doc.layout && !doc.started && !hosts.length && !panes.some(p=>host(p)||p.target?.url) && page<2
    function geometry(node,x,y,w,h){
        if(!node) return []
        if(node.pane) return [{id:node.pane,x:x,y:y,w:w,h:h}]
        let horizontal=node.direction==="horizontal", parts=node.children||[], sizes=node.sizes||parts.map(()=>1)
        let total=sizes.reduce((a,b)=>a+b,0), result=[], offset=0
        parts.forEach((part,i)=>{
            let f=sizes[i]/total
            result=result.concat(horizontal?geometry(part,x+w*offset,y,w*f,h):geometry(part,x,y+h*offset,w,h*f))
            offset+=f
        })
        return result
    }
    function pane(id,d=doc){return (d.panes||[]).find(p=>p.id===id)||{}}
    function host(p){return p.target?.host||p.host||""}
    function webName(p){let m=/^https?:\/\/([^\/?#]+)/i.exec(p.target?.url||"");return m?m[1]:""}
    function webPathName(p){return String(p.target?.url||"").replace(/^https?:\/\//i,"").replace(/\/$/,"")}
    function name(id){let p=pane(id),addr=host(p);return doc.registeredHosts?.[addr]?.name||p.name||addr||webName(p)||tx("빈 화면")}
    function commandName(id,full=false){
        if(!id)return ""
        let pos=numberAt(id), n=name(id)
        if(full)return pos+" · "+mappedName(id)
        let limit=width<1100?((doc.appearance?.fontSize||16)>16||languageCode!=="ko"?3:5):7
        let short=mappingLabels.get(id)||n
        if(short.length>limit){
            let peers=cells.filter(c=>c.id!==id).map(c=>mappingLabel(c.id))
            let key=""
            for(let i=0;i<=short.length-limit+1;i++){
                let part=short.slice(i,i+limit-1).trim()
                if(part&&!peers.some(x=>x.includes(part))){key=i?"…"+part:part+"…";break}
            }
            short=key||short.slice(0,1)+"…"+short.slice(2-limit)
        }
        return (rtl?"\u2066"+pos+"\u2069":pos)+" "+short
    }
    // Number plus a readable name for chips: no scheme, preserve path/tail for same-host pages.
    function chipName(id){
        let n=String(mappedName(id)||"").replace(/^https?:\/\//i,"").replace(/\/$/,"")
        if(n.length>22){
            let slash=n.indexOf("/")
            if(slash>0&&slash<n.length-1){
                let h=n.slice(0,slash),path=n.slice(slash)
                let keepPath=path.length>12?"…"+path.slice(-11):path
                let keepHost=h.slice(0,Math.max(4,21-keepPath.length))+"…"
                n=keepHost+keepPath
            }else n=n.slice(0,11)+"…"+n.slice(-9)
        }
        return numberAt(id)+"  "+n
    }
    function shortName(id){let n=name(id);return n.length>6?n.slice(0,5)+"…":n}
    function num(id){return String(panes.findIndex(p=>p.id===id)+1).padStart(2,"0")}
    function matchedTitle(a){
        let needle=search.query.trim().toLowerCase()
        if(!needle)return ""
        let titles=(doc.cachedApplications?.[a]||[]).map(v=>v[1])
        for(let p of panes)if(host(p)===a)titles.push(p.target?.app||p.app||"",session(p.id).app||"")
        return titles.find(t=>t.toLowerCase().includes(needle))||""
    }
    function searchDevice(a){
        let titles=(doc.cachedApplications?.[a]||[]).map(v=>v[1])
        for(let p of panes)if(host(p)===a)titles.push(p.target?.app||p.app||"",session(p.id).app||"",p.name||"")
        return [a,doc.registeredHosts?.[a]?.name||"",...titles].join(" ").toLowerCase().includes(search.query.trim().toLowerCase())
    }
    function session(id){return (engineState.sessions||[]).find(s=>s.id===id&&!s.finished)||{}}
    function call(op,obj={}){
        let r=JSON.parse(bridge.send(JSON.stringify(Object.assign({op:op},obj))))
        if(op==="activate" && r.foregroundRejected && doc.absoluteMouseMode===false &&
                !app.active && obj.id===chosen && obj.generation===session(chosen).generation && session(chosen).ready){
            foregroundHint={id:obj.id,generation:obj.generation,reason:r.error}
        }else if(r.ok===false) warn(r.error)
        return r
    }
    function warn(s){message=s||tx("요청을 완료하지 못했습니다"); hide.restart()}
    function clone(obj=doc){return JSON.parse(JSON.stringify(obj))}
    function save(d){
        let r=call("save",{doc:d})
        if(!r.ok)return false
        doc=r.doc||d
        if(r.restarts?.length)warn(r.restarts.map(t=>name(t.id)+" · "+(t.error||tx("다시 연결 요청"))).join("\n"))
        return true
    }
    function edit(op,o){
        sourceId="";destId=""
        let old=doc,r=call(op,Object.assign({id:chosen},o))
        if(r.ok&&!save(r.doc))call("apply",{doc:old})
        else if(r.ok)recordLayout(old)
    }
    function select(id){if(call("select",{id:id}).ok)doc.activePane=id}
    function assign(addr,appName){
        let d=clone(),p=pane(chosen,d)
        p.host=addr;p.app=appName||"Desktop";p.target={kind:"stream",host:addr,app:p.app}
        d.activePane=chosen
        if(save(d)){page=directMode?1:0;return true}
        return false
    }
    function add(raw,label){
        let a=raw.trim()
        if(!a){invalidAddress(tx("주소를 입력하세요"));return}
        if(!a.includes(":"))a+=":47989"
        if(!/^(\[[\da-fA-F:]+\]|[\w.-]+):\d+$/.test(a)||Number(a.split(":").pop())>65535||Number(a.split(":").pop())<1){invalidAddress(tx("주소와 포트 번호를 확인하세요"));return}
        let d=clone();d.registeredHosts=d.registeredHosts||{}
        d.registeredHosts[a]=Object.assign({},d.registeredHosts[a]||{},label?{name:label}:{})
        if(save(d)){
            let pair=pairAfterAdd;pairAfterAdd=false
            addressError="";message="";firstAddress.query="";dlgAddress.query="";assignDialog.close();page=2;openHost(a);entry.query="";nickname.query=""
            if(pair)Qt.callLater(beginPair)
        }
    }
    readonly property string deviceName:doc.registeredHosts?.[address]?.name||discovered.find(h=>h.address===address)?.name||panes.find(p=>host(p)===address)?.name||""
    component DeviceTitle:Column{
        spacing:1
        readonly property string slots:cells.filter(c=>host(pane(c.id))===address).map(c=>numberAt(c.id)).join(", ")
        T{width:parent.width;text:(deviceName&&deviceName!==address?deviceName:tx("표시 이름 없음"))+"   ·   "+(parent.slots?tx("현재 칸 ")+parent.slots:tx("미배정"));elide:Text.ElideMiddle;font.pixelSize:24;font.weight:700;Accessible.role:Accessible.StaticText;Accessible.name:text}
        T{LayoutMirroring.enabled:false;horizontalAlignment:rtl?Text.AlignRight:Text.AlignLeft;width:parent.width;text:"\u2066"+address+"\u2069";elide:Text.ElideMiddle;font.pixelSize:16;color:muted;Accessible.role:Accessible.StaticText;Accessible.name:address}
    }
    function openHost(a){
        address=a;detail="";coverPaths={};apps=(doc.cachedApplications?.[a]||[]).map(v=>({id:v[0],name:v[1]}))
        runningApp=0;page=6;fetchCovers(true)
    }
    property bool sourceInList:false
    property bool destinationInList:false
    function focusSlot(id,fromList){
        if(page!==3||resizeMode)return
        let i=cells.findIndex(c=>c.id===id)
        if(i<0)return
        if(!fromList&&tiles.itemAt(i)?.canFocus)tiles.itemAt(i).takeFocus()
        else seek(mapping,i)
    }
    function layoutHit(id,fromList=false){
        if(page!==3||resizeMode)return
        focusSlot(id,fromList)
        if(cells.length===1)select(id)
        else if(!sourceId){sourceInList=fromList;select(id);sourceId=id}
        else if(sourceId===id){sourceId="";destId=""}
        else {destinationInList=fromList;destId=id}
    }
    function preview(id){return page===3?swapId(id):id}
    function swapId(id){return id===sourceId&&destId?destId:id===destId?sourceId:id}
    function commit(){
        let d=clone()
        function swap(n){if(n.pane)n.pane=swapId(n.pane);else n.children.forEach(swap)}
        swap(d.layout)
        let old=doc
        if(save(d)){undo={from:sourceId,to:destId,before:clone(old.layout),after:JSON.stringify(doc.layout)};sourceId="";destId="";return true}return false
    }
    function cancel(){
        if(edgeZones.origin){edgeZones.abort();return}
        if(seamLayer.dragging){seamLayer.abort();return}
        if(menuKind!==""){if(menuKind==="keep")menuKind="layout";else closeMenu();return}
        if(stage&&!capturedId&&!contentOnly)return
        if(contentOnly&&!capturedId){contentOnly=false;return}
        if(capturedId) bridge.unlock()
        else if(page===3&&sourceId){let origin=sourceId;sourceId="";destId="";Qt.callLater(()=>focusSlot(origin,sourceInList))}
        else if(page===8)page=6
        else if(page>=5)page=2
        else page=0
    }
    Keys.onEscapePressed: cancel()
    property int previousPage: -1
    property string carriedPane: ""
    property real arrival: 1
    NumberAnimation { id: followPane; target:app; property:"arrival"; from:0; to:1; duration:app.motion; easing.type:Easing.OutCubic }
    function trackPage(){
        followPane.stop()
        arrival=1
        carriedPane=""
        if(!reduced && previousPage===3 && page===1 && chosen){
            carriedPane=chosen
            followPane.start()
        }
        if(previousPage===6 && page===2)Qt.callLater(()=>devices.restoreRow())
        if(previousPage===8 && page===6)Qt.callLater(()=>{if(page===6)manageDevice.takeFocus()})
        previousPage=page
    }
    onReducedChanged:if(reduced){followPane.stop();arrival=1}
    onPageChanged: {trackPage();if(menuKind!=="")closeMenu(false);if(page!==1)temporaryPair=[];resizeMode=false;if(page!==6){if(pairRetry.visible)pairRetry.close();if(recovery.visible)recovery.close();if(launchRequest)pending="";launchRequest=null;waitingLaunch=null}message="";addressError="";if(page>1)contentOnly=false;requestedInput=null;bridge.unlock();app.forceActiveFocus();if(!destId)sourceId="";if(!reduced)fade.restart()}
    Timer{id:hide;interval:6500;onTriggered:message=""}
    Connections {
        target: bridge
        function onCloseRequested(){if(!closeDraft.visible)closeDraft.open()}
        function onCommand(action){
            if(removeHidden.visible||hiddenPicker.visible||pairRetry.visible||closeDraft.visible||keysDialog.visible||dialog.visible||help.visible||picker.visible||pathPicker.visible||ratio.visible||presetEditor.visible)return
            if(action==="localMenu"){toggleMenu();return}
            if(action==="menuShortcut"){if(stage||menuKind!=="")toggleMenu();else page=page===7?1:7}
            else if(action==="fullscreenShortcut"){isFull=!isFull;bridge.window(isFull?"fullscreen":"windowed")}
            else {let p=doc.presets?.[Number(action)];if(p)edit("preset",{presetId:p.id})}
        }
        function onChanged(raw){
            let old=engineState
            engineState=JSON.parse(raw)
            syncPair()
            mappingDialog.consumeCapture()
            if(old.release?.status!==engineState.release?.status&&engineState.release?.status==="disconnected")warn(tx("입력 대상의 연결이 종료되었습니다"))
            if((engineState.clipboardFailures||0)>(old.clipboardFailures||0))warn(tx("텍스트를 보내지 못해 붙여넣기를 취소했습니다. 다시 붙여넣으세요"))
        }
        function onFailed(error){warn(error)}
        function onMotionChanged(off){systemReduced=off}
        function onFrame(id,url,w,h){frames[id]={url:url,w:w,h:h};app.framesChanged()}
        function onCompleted(op,raw){
            let r=JSON.parse(raw)
            if(op==="hostStatus"){
                if(r.requestId!==checkBatch||hostChecks[r.address]!=="pending")return
                checksRunning--
                if(hosts.includes(r.address))hostChecks[r.address]=r.ok&&r.ready?"ok":"failed"
                else delete hostChecks[r.address]
                hostChecksChanged()
                pollNext()
                return
            }
            if(op==="cover"){
                if(r.ok&&address===r.address){coverPaths[r.appId]="file:///"+r.path.replace(/\\/g,"/");app.coverPathsChanged()}
                return
            }
            // A launch probe must not write the app cache or clear another request.
            if(r.requestId){
                let t=launchRequest
                if(!t||r.requestId!==t.requestId)return
                pending="";launchRequest=null
                if(page!==6||t.address!==address||t.pane!==chosen)return
                if(!r.ok){recovery.failed(t,op,r);return}
                if(t.verifying){recovery.verified(t,r);return}
                finishApplicationRequest(t,op,r)
                return
            }
            pending=""
            if(!r.ok){if(op==="init")lastError=r.error;warn(r.error);if(op==="resolve"){message="";invalidAddress(tx("주소를 확인할 수 없습니다. IP와 포트를 확인하세요."))}if(op!=="init")detail=r.error;return}
            if(op==="resolve"){add(r.address,nickname.query);return}
            if(op==="init"){
                lastError=""
                let d=r.doc
                if(!d.registeredHosts){d.registeredHosts={};for(let p of d.panes)if(host(p))d.registeredHosts[host(p)]={name:p.name||""}}
                doc=d

                if(doc.launchWindow)bridge.window(doc.launchWindow)
                if(!directMode&&panes.some(p=>p.target?.kind==="web"))page=1
                else if(hosts.length&&!panes.some(p=>host(p)))page=2
                else if(!directMode&&doc.started&&!hosts.length)page=1
                panelFlags=call("panels").values||[false,false]
                if(!offline&&(doc.connectOnOpen||connectVisible))for(let c of cells)if(host(pane(c.id)))call("connect",{id:c.id})
            }else if(op==="scan") {discovered=r.hosts;discoveryCount=r.hosts.length}
            else if(r.address===address){
                if(op==="apps"){apps=r.apps;runningApp=r.current||0;detail=tx("앱 ")+apps.length+tx("개");let d=clone();d.cachedApplications=d.cachedApplications||{};d.cachedApplications[address]=apps.map(a=>[a.id,a.name]);save(d);fetchCovers(false)}
                if(op==="ready")detail=tx("호스트가 응답했습니다")
                if(op==="probe")detail=(r.paired?tx("페어링됨 · "):"")+r.details
                if(op==="quitApp"){runningApp=0;detail=tx("종료 요청 완료")}
            }
        }
    }
    property int requestNumber:0
    property var launchRequest:null
    property var waitingLaunch:null
    // Compare only session identity. Frame counters and status strings change during a prompt.
    function launchSessions(a,id){
        let state=call("state")
        if(!state.ok)return null
        return state.sessions.filter(s=>!s.finished&&(s.address===a||host(pane(s.id))===a||s.id===id))
            .map(s=>({id:s.id,address:s.address,generation:s.generation,appId:s.appId,app:s.app}))
            .sort((a,b)=>a.id.localeCompare(b.id))
    }
    function launchValid(t,afterQuit=false){
        if(!t||page!==6)return false
        if(t.address!==address||t.pane!==chosen){
            warn(tx("앱 실행 상태가 변경됐습니다. 목록을 다시 확인하세요."));return false
        }
        let live=launchSessions(t.address,t.pane)
        // The confirmed host quit may have removed the corresponding session.
        if(!live||JSON.stringify(t.assignment)!==JSON.stringify(pane(chosen))||
            !(afterQuit?live.every(s=>t.local.some(p=>JSON.stringify(s)===JSON.stringify(p))):
              JSON.stringify(t.local)===JSON.stringify(live))){
            warn(tx("앱 실행 상태가 변경됐습니다. 목록을 다시 확인하세요."))
            return false
        }
        return true
    }
    function launchStep(t,op){
        t.requestId=++requestNumber;launchRequest=t;pending=op
        call(op,{address:t.address,appId:op==="quitApp"?t.current:undefined,requestId:t.requestId})
    }
    function startApp(item){
        if(pending||waitingLaunch||!item.id)return
        let local=launchSessions(address,chosen)
        if(!local)return
        launchStep({address:address,pane:chosen,id:item.id,name:item.name,
                    assignment:clone(pane(chosen)),local:local},"apps")
    }
    function assignOnly(appKey,title){
        if(pending||waitingLaunch)return
        let local=launchSessions(address,chosen)
        if(!local)return
        let live=local.find(s=>s.id===chosen)
        if(!live){assign(address,appKey);return}
        if(live.address===address&&(String(live.appId)===appKey||live.app===appKey)){
            page=directMode?1:0;return
        }
        waitingLaunch={address:address,pane:chosen,assignment:clone(pane(chosen)),
                       local:local,assignKey:appKey,name:title,
                       localName:num(chosen)+" · "+(live.app||tx("앱 미확인"))}
        confirm("replace")
    }
    function connectRequested(t){
        if(assign(t.address,String(t.id)))call(session(chosen).id?"reconnect":"connect",{id:chosen})
    }
    function confirmReplacement(){
        let t=waitingLaunch;waitingLaunch=null
        if(!launchValid(t))return
        if(t.assignKey){assign(t.address,t.assignKey);return}
        t.approved=true
        // An authenticated zero is not a quit target. Recheck credentials and state first.
        launchStep(t,t.current>0&&t.current!==t.id?"quitApp":"apps")
    }
    function finishApplicationRequest(t,op,r){
        if(r.address!==t.address||!launchValid(t,op==="quitApp"))return
        if(op==="quitApp"){runningApp=0;connectRequested(t);return}
        if(op!=="apps"||!Number.isInteger(r.current)||r.current<0||
           !r.apps.some(i=>i.id===t.id&&i.name===t.name)||(t.approved&&t.current!==r.current)){
            warn(tx("앱 실행 상태가 변경됐습니다. 목록을 다시 확인하세요."));return
        }
        runningApp=r.current
        if(t.approved){connectRequested(t);return}
        let same=t.local.find(s=>s.id===t.pane&&s.address===t.address&&s.appId===t.id)
        if(same&&(!r.current||r.current===t.id)){
            // Reuse a live stream. Some hosts would relaunch the same app on another launch.
            page=directMode?1:0;return
        }
        // A remembered assignment is a reason to ask, never proof of a running ID.
        let prior=t.assignment.target?.app||t.assignment.app
        let uncertain=!r.current&&host(t.assignment)===t.address&&prior&&
                      String(prior)!==String(t.id)&&prior!==t.name
        if(!t.local.length&&!uncertain&&(!r.current||r.current===t.id)){connectRequested(t);return}
        if(uncertain&&!t.local.length)
            t.priorName=r.apps.find(a=>String(a.id)===String(prior))?.name||String(prior)
        t.current=r.current
        let remote=r.apps.find(a=>a.id===r.current)
        t.runningName=r.current?(remote?.name||String(r.current)):tx("호스트 상태 미확인")
        t.localName=t.local.map(s=>num(s.id)+" · "+(s.app||tx("앱 미확인"))).join(", ")
        waitingLaunch=t
        confirm("replace")
    }
    property var hostChecks:({})
    property var checkQueue:[]
    property int checkBatch:0
    property int checksRunning:0
    function pollNext(){
        while(checksRunning<2 && checkQueue.length){
            let a=checkQueue.shift()
            if(!hosts.includes(a))continue
            checksRunning++
            call("hostStatus",{address:a,requestId:checkBatch})
        }
    }
    function refreshHosts(){
        if(checksRunning)return
        ++checkBatch
        let checks={}
        for(let a of hosts)checks[a]="pending"
        hostChecks=checks
        checkQueue=hosts.slice()
        pollNext()
    }
    function checkLabel(a){
        let v=hostChecks[a]
        return v==="pending"?tx("확인 중…"):v==="ok"?tx("응답 확인"):v==="failed"?tx("응답 확인 불가"):""
    }
    function request(op){
        if(!pairBusy&&page===6&&["probe","apps","ready"].includes(op))notePair(address,"")
        pending=op;call(op,{address:address,appId:runningApp,loopbackOnly:!!doc.discoverLoopbackOnly})
    }
        component T: Text {
        textFormat:Text.PlainText; color: bright?"#161b17":"#f4f6f8"; font.family: app.fontName; font.pixelSize:doc.appearance?.fontSize||16
        font.weight: 500; renderType: Text.QtRendering
    }
    component Icon: Image {
        Accessible.ignored:true
        property string glyph
        property int tone: 0
        width: 20; height: width
        source: glyph ? "assets/"+glyph+(bright?2:tone)+".svg" : ""
        sourceSize: Qt.size(width*2,height*2)
    }
    component Hit: MouseArea {
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
        activeFocusOnTab:enabled;Accessible.ignored:!enabled;Accessible.name:objectName;Accessible.role:Accessible.Button
        Accessible.pressed:pressed
        Accessible.onPressAction:if(enabled&&visible)clicked(null)
        property bool pressOverlay:true
        Rectangle{anchors.fill:parent;color:app.pressedFill;opacity:parent.pressOverlay&&parent.pressed?1:0;visible:opacity>0.01;radius:8
            Behavior on opacity { NumberAnimation { duration: app.motionFast } }
        }
        property bool repeatKeys:true
        Keys.onReturnPressed:event=>{if(enabled&&visible&&(repeatKeys||!event.isAutoRepeat))clicked(null)}
        Keys.onSpacePressed:event=>{if(enabled&&visible&&(repeatKeys||!event.isAutoRepeat))clicked(null)}
        Rectangle { anchors.fill: parent; color: "transparent"; radius: 7; border.color:app.focusColor; opacity: parent.activeFocus?1:0; visible: opacity>0.01; border.width:2
            Behavior on opacity { NumberAnimation { duration: app.motionFast } }
        }
    }
    function seek(list,index){
        if(index<0||index>=list.count||capturedId)return
        list.currentIndex=index
        list.positionViewAtIndex(index,ListView.Contain)
        let row=list.itemAtIndex(index)
        if(row)row.takeFocus();else Qt.callLater(()=>{if(list.visible&&list.currentIndex===index&&!capturedId)list.itemAtIndex(index)?.takeFocus()})
    }
    component LayoutHit: Hit {
        property bool inList:false
        repeatKeys:false
        Keys.onTabPressed:e=>{if(page===3&&destId)swapCancel.takeFocus();else e.accepted=false}
        Keys.onPressed:e=>{
            if(!enabled||capturedId||resizeMode||e.modifiers!==Qt.NoModifier)return
            let i=cells.findIndex(c=>c.id===slotId), step=0
            if(e.key===Qt.Key_Down||e.key===Qt.Key_Right)step=1
            else if(e.key===Qt.Key_Up||e.key===Qt.Key_Left)step=-1
            else if(e.key===Qt.Key_Home)step=-i
            else if(e.key===Qt.Key_End)step=cells.length-1-i
            else return
            e.accepted=true
            let j=Math.min(cells.length-1,Math.max(0,i+step))
            if(!inList&&[Qt.Key_Up,Qt.Key_Down,Qt.Key_Left,Qt.Key_Right].includes(e.key)){
                let vertical=e.key===Qt.Key_Up||e.key===Qt.Key_Down, here=cells[i],best=Infinity
                j=i
                cells.forEach((c,k)=>{
                    let dx=c.x+c.w/2-here.x-here.w/2,dy=c.y+c.h/2-here.y-here.h/2
                    let forward=(vertical?dy:dx)*step
                    let cost=forward+Math.abs(vertical?dx:dy)*3
                    if(forward>0.0001&&cost<best){best=cost;j=k}
                })
            }
            if(inList)seek(mapping,j)
            else if(tiles.itemAt(j)?.canFocus)tiles.itemAt(j).takeFocus()
            else if(page===3)seek(mapping,j)
        }
        required property string slotId
        readonly property string mapped:preview(slotId)
        readonly property string endpoint:host(pane(mapped))
        readonly property string prior:host(pane(slotId))
        objectName:layoutDescription(slotId)
        ToolTip.text:(prior&&prior!==endpoint?numberAt(slotId)+"  "+prior+"   →   ":"")+mappedName(mapped)
        ToolTip.delay:activeFocus?650:450
        ToolTip.visible:page===3&&visible&&enabled&&containsMouse&&!!endpoint&&!destId
    }
    component Rail: ScrollBar {
        width:44;implicitWidth:44;minimumSize:Math.min(1,44/Math.max(1,height));padding:0
        contentItem:Item{implicitWidth:44;implicitHeight:44;Rectangle{anchors.horizontalCenter:parent.horizontalCenter;width:8;height:parent.height;radius:4;color:parent.parent.pressed?accent:outline}}
    }
    component LayoutGlyph: Item {
        property bool filled:false
        property int preset:0
        property string kind: "single"
        property color ink: buttonInk
        width: 24; height: 16
        readonly property var rects: ({single:[[0,0,1,1]],lr:[[0,0,.5,1],[.5,0,.5,1]],tb:[[0,0,1,.5],[0,.5,1,.5]],big:[[0,0,.62,1],[.62,0,.38,.5],[.62,.5,.38,.5]],four:[[0,0,.5,.5],[.5,0,.5,.5],[0,.5,.5,.5],[.5,.5,.5,.5]]})
        Accessible.ignored: true
        Repeater { model: preset?presetRects(preset):rects[kind]||[]
            Rectangle { x:Math.round(modelData[0]*parent.width)+1; y:Math.round(modelData[1]*parent.height)+1
                width:Math.round(modelData[2]*parent.width)-2; height:Math.round(modelData[3]*parent.height)-2
                color:filled?ink:"transparent"; border.color:ink; border.width:filled?0:1.5; radius:preset?1:filled?3:1.5 }
        }
    }
    component Btn: Rectangle {
        id: btn
        function takeFocus(){hit.forceActiveFocus()}
        readonly property bool keyFocused:hit.activeFocus
        property alias repeatKeys:hit.repeatKeys
        property string accessibilityLabel:""
        property alias hitItem:hit
        property bool fitLabel:false
        readonly property bool labelClipped:buttonLabel.truncated
        ToolTip.text:accessibilityLabel
        ToolTip.delay:hit.activeFocus?150:450
        ToolTip.visible:visible&&enabled&&!!accessibilityLabel&&!label&&hit.containsMouse
        property string label
        property string glyph
        property bool primary: false
        property bool active: false
        property bool outlined: false
        property string shape
        property int preset:0
        signal beginPress()
        signal tap()
        width: Math.max(targetSize,content.width+(app.width<1080?20:32)); height: targetSize; radius: height/2
        color: primary ? (hit.containsMouse?primaryHover:lime) : hit.containsMouse?hoverFill:active?chosenFill:"transparent"
        border.color:app.outline; border.width: outlined?1:0
        opacity: enabled?1:0.39
        transformOrigin: Item.Center
        scale: enabled&&hit.pressed?0.97:(enabled&&hit.containsMouse?1.01:1.0)
        Behavior on scale { NumberAnimation { duration: app.motionFast; easing.type: Easing.OutCubic } }
        Behavior on color { ColorAnimation { duration: app.motionFast } }
        Row {
            id: content; anchors.centerIn: parent; spacing:2*unit
            LayoutGlyph { kind: btn.shape; preset:btn.preset;filled:!!preset&&btn.active;width:preset?30:24;height:preset?24:16;visible: !!btn.shape||!!preset; ink: primary?app.ink:active?accent:buttonInk; anchors.verticalCenter: parent.verticalCenter }
            Icon { glyph: btn.glyph; visible: !!glyph; tone: primary?2:active?1:0; anchors.verticalCenter: parent.verticalCenter }
            T { id:buttonLabel; text: label; visible: !!label
                width:btn.fitLabel?Math.min(implicitWidth,btn.width-16-(btn.shape||btn.glyph?32:0)):implicitWidth
                elide:Text.ElideRight; color: primary?ink:active?accent:buttonInk; font.weight: 650; anchors.verticalCenter: parent.verticalCenter }
        }
        Hit { id: hit; objectName: btn.accessibilityLabel||label||({left:tx("이전 화면"),right:tx("다음 화면"),close:tx("입력 지우기")})[btn.glyph]||btn.glyph;Accessible.selected:btn.active; onPressed:btn.beginPress();onClicked: btn.tap() }
    }
    component Search: Rectangle {
        id: box
        signal accepted()
        function takeFocus(){field.forceActiveFocus()}
        readonly property bool activeEditor:field.activeFocus
        function pasteText(){takeFocus();field.paste()}
        property bool numeric:false
        property bool identifier:false
        function selectText(){takeFocus();field.selectAll()}
        property string hint
        property string errorText:""
        property string symbol: ""
        readonly property int textInset:symbol?46:14
        property alias query: field.text
        width: 300; height: 48; radius: 9; color: panel
        border.color: field.activeFocus?accent:outline
        Icon { x: 15; y: 14; glyph: box.symbol }
        T { x:box.textInset; width:parent.width-x-14;elide:Text.ElideRight;anchors.verticalCenter: parent.verticalCenter; text: box.hint; visible: !field.text; color: muted }
        TextInput {
            id: field;LayoutMirroring.enabled:false;horizontalAlignment:box.identifier?TextInput.AlignLeft:(app.rtl?TextInput.AlignRight:TextInput.AlignLeft);inputMethodHints:box.numeric?Qt.ImhFormattedNumbersOnly:Qt.ImhNone;height:44;verticalAlignment:TextInput.AlignVCenter;activeFocusOnTab:true;Accessible.name:box.hint;Accessible.description:box.errorText
            onAccepted:if(!inputMethodComposing)box.accepted()
             objectName: box.hint; x:box.textInset; width:parent.width-x-46; anchors.verticalCenter: parent.verticalCenter
            font.family:app.fontName; font.pixelSize: 16; color: bright?ink:"white"; clip: true
            selectByMouse: true; Keys.onEscapePressed: { if(commands.opened)commands.close();else if(box.numeric)ratio.close();else if(keysDialog.opened)keysDialog.close();else if(assignDialog.opened)assignDialog.close();else {text=""; app.focus=true} }
        }
        Btn { width:targetSize;x:parent.width-46;anchors.verticalCenter:parent.verticalCenter; visible: !!field.text; glyph: "close"; onTap: field.clear() }
    }


    Item{anchors.top:parent.top;width:parent.width;height:80;z:1000;HoverHandler{id:peek;enabled:contentOnly&&!stage&&!app.active&&!modalOpen;blocking:false}}
    function sourceType(id){return isWeb(id)?tx("웹"):host(pane(id))?"PC":tx("빈 칸")}
    function sourceState(id){
        if(detachItems[id])return tx("창 분리")
        if(isWeb(id)){
            for(let i=0;i<webViews.count;i++){
                let view=webViews.itemAt(i)
                if(view?.pid===id)return tx(view.loadState||"불러오는 중")
            }
            return tx("불러오는 중")
        }
        let s=session(id)
        return isEmptyPane(id)?tx("미배정"):s.ready?tx("연결됨"):s.id?tx("연결 중"):tx("연결 대기")
    }
    component SourceBadge:Rectangle{
        required property string pid
        property real limit:240
        radius:6;height:28;width:Math.min(limit,badgeText.implicitWidth+22)
        color:isEmptyPane(pid)?controlFill:chosenFill
        T{id:badgeText;anchors.centerIn:parent;width:parent.width-16;elide:Text.ElideRight
            text:sourceType(pid)+"  ·  "+sourceState(pid);color:isEmptyPane(pid)?muted:accent;font.pixelSize:14;font.weight:650}
    }
    Item{id:studioOverlay;z:6;visible:page===0&&!welcome&&!!doc.layout;x:body.x;y:body.y;width:big.width;height:56
        Row{anchors.left:parent.left;anchors.verticalCenter:parent.verticalCenter;spacing:14
            T{anchors.verticalCenter:parent.verticalCenter;text:tx("칸 ")+numberAt(chosen);font.pixelSize:22;font.weight:700}
            SourceBadge{pid:chosen;anchors.verticalCenter:parent.verticalCenter}
            T{anchors.verticalCenter:parent.verticalCenter;width:Math.max(0,studioOverlay.width-tools.width-365)
                elide:Text.ElideMiddle;text:isEmptyPane(chosen)?"":name(chosen);font.pixelSize:19;font.weight:650}
        }
        Row{id:tools;anchors.right:parent.right;anchors.verticalCenter:parent.verticalCenter;spacing:8
            Btn{glyph:"left";enabled:cells.length>1;onTap:step(-1)}
            T{anchors.verticalCenter:parent.verticalCenter;text:numberAt(chosen)+"   /   "+cells.length}
            Btn{glyph:"right";enabled:cells.length>1;onTap:step(1)}
            Btn{primary:true;label:tx("분할 열기");glyph:"grid";onTap:page=1}
        }
        Telemetry{anchors.right:parent.right;anchors.rightMargin:16;y:72;streamInfo:big.s;visible:big.playing&&!!big.s.overlay}
    }
    Item {
        id:header;x:gutter;width:parent.width-2*gutter;height:78;visible:!compactSettings&&!!doc.layout&&!welcome&&expanded&&!stage
        Icon{anchors.left:parent.left;glyph:"moon";tone:1;width:34;y:22}
        T{anchors.left:parent.left;anchors.leftMargin:43;anchors.verticalCenter:parent.verticalCenter;text:"Selene";font.pixelSize:27;font.weight:720;font.letterSpacing:-0.8}
        Row{id:nav;anchors.centerIn:parent;spacing:4
            Repeater{model:[tx("스튜디오"),tx("분할"),tx("기기"),tx("배치"),tx("설정")]
                Btn{label:modelData;glyph:app.width<1140&&languageCode!=="ko"&&languageCode!=="en"?"":["screen","grid","devices","plan","settings"][index];active:page===index||(page>=5&&index===2);onTap:page=index}
            }
        }
        T{anchors.right:parent.right;anchors.verticalCenter:parent.verticalCenter;font.pixelSize:engineState.systemCapture?13:16;text:(engineState.systemCapture?"Win · ":"")+tx("연결 ")+(engineState.sessions||[]).filter(s=>s.ready&&!s.finished).length+tx("대");color:accent}
    }
    function failedAv1(s){return !!s?.finished&&/does not advertise av1|av1.*(unsupported|unavailable)/i.test(s.status||"")}
    function retryAuto(s){
        let current=(engineState.sessions||[]).find(c=>c.id===s.id&&c.generation===s.generation)
        if(!failedAv1(current))return
        let d=clone(), p=pane(s.id,d)
        p.overrides=p.overrides||{}
        p.overrides["video-codec"]="auto"
        if(save(d))call("connect",{id:s.id})
    }
    Dialog{id:technical;modal:true;focus:true;anchors.centerIn:parent;width:520;height:280;padding:20
        property string reason:""
        property bool fromInput:false
        onClosed:{if(fromInput && hintCurrent)focusDetails.takeFocus();fromInput=false}
        onOpened:{contentItem.parent.Accessible.name=tx("기술 상세");rawReason.forceActiveFocus()}
        background:Rectangle{color:panel;border.color:outline;radius:16}
        contentItem:Column{spacing:12
            T{text:tx("기술 상세");font.weight:700;font.pixelSize:20}
            TextEdit{id:rawReason;textFormat:TextEdit.PlainText;width:476;height:136;text:technical.reason;readOnly:true;selectByMouse:true;wrapMode:TextEdit.Wrap;color:buttonInk;font.pixelSize:16;clip:true}
            Btn{label:tx("닫기");onTap:technical.close()}
        }
    }
    component Failure: Rectangle{
        required property var stateInfo
        visible:failedAv1(stateInfo)
        color:videoCanvas
        Column{anchors.centerIn:parent;spacing:4
            T{anchors.horizontalCenter:parent.horizontalCenter;text:parent.parent.height<120?tx("AV1 미지원"):tx("이 PC는 AV1을 지원하지 않습니다.");color:videoError;font.pixelSize:15;font.weight:650}
            Row{spacing:8
                Btn{label:numberAt(stateInfo.id)+" · "+tx("자동 코덱 재시도");primary:true;onTap:retryAuto(stateInfo)}
                Btn{label:tx("상세");outlined:true;onTap:{technical.reason=stateInfo.status;technical.open()}}
            }
        }
    }
    component StreamNotice: Rectangle {
        required property var streamInfo
        readonly property bool recovery:streamInfo.qualityWarning===true&&doc.connectionWarnings!==false
        readonly property bool relative:!!engineState.rawMouse&&app.active===streamInfo.id
        visible:page<2&&streamInfo.ready===true&&!streamInfo.finished&&(recovery||(relative&&!stage))&&parent.width>=90
        enabled:false
        anchors.left:parent.left;anchors.leftMargin:8
        anchors.bottom:parent.bottom;anchors.bottomMargin:8
        width:Math.min(parent.width-16,statusText.implicitWidth+18)
        height:28;radius:6;color:"#ed101416"
        T{id:statusText;objectName:"streamNotice";x:9;y:5;width:parent.width-18
            color:parent.recovery?"#ffe397":lime;font.pixelSize:14;font.weight:650;elide:Text.ElideRight
            text:parent.recovery?tx("영상 복구 요청")+" · "+(streamInfo.recoveries??"–"):tx("상대 마우스")
            Accessible.role:Accessible.StaticText;Accessible.name:name(streamInfo.id)+" · "+text
        }
    }
    component Telemetry: Rectangle{
        required property var streamInfo
        visible:!!streamInfo?.overlay&&streamInfo.ready&&!streamInfo.finished
        color:"#eb101416";radius:6;height:compact?t1.implicitHeight+8:t1.implicitHeight+t2.implicitHeight+12
        readonly property bool compact:parent.width<500
        clip:true
        Accessible.role:Accessible.StaticText
        Accessible.name:t1.text+" · "+t2.text
        width:Math.min(parent.width-16,(compact?t1.implicitWidth:Math.max(t1.implicitWidth,t2.implicitWidth))+20)
        T{id:t1;x:10;y:3;font.pixelSize:14;color:"white";text:(parent.parent.width<280?"":(streamInfo.width||"–")+"×"+(streamInfo.height||"–"))+(compact?"   "+tx("디코딩")+" "+(streamInfo.decodedFps??"–")+" FPS · "+tx("목표")+" "+(streamInfo.fps??"–"):"   "+tx("목표")+" "+(streamInfo.fps??"–")+" FPS   "+tx("디코딩")+" "+(streamInfo.decodedFps??"–")+" FPS")}
        T{id:t2;visible:!compact;x:10;y:t1.implicitHeight+8;font.pixelSize:14;color:"white";text:(streamInfo.frames??"–")+tx(" 프레임")+"    "+tx("복구 요청")+" "+(streamInfo.recoveries??"–")+"    #"+(streamInfo.generation??"–")}
    }
    // Register a drawn generation once per visible image, including duplicate thumbnails.
    property int surfaceSerial:0
    property int hdrRev:0
    readonly property Component sceneOutput:Component{HdrOutput{target:app.Window.window}}
    function hdrOf(win){void hdrRev;return bridge.hdrState(win||null)}
    Connections{target:bridge;function onHdrChanged(){
        app.hdrRev++
        // Popups and tool tips live outside the workspace item.
        let o=app.Overlay.overlay
        if(!o)return
        o.layer.format=ShaderEffectSource.RGBA16F;o.layer.effect=app.sceneOutput
        o.layer.enabled=app.hdrOf(app.Window.window).linear
    }}
    // Turns a finished item tree into scRGB while its window has an HDR swap chain (hdr.py).
    component HdrOutput: ShaderEffect{
        property var target
        readonly property real white:hdrOf(target).output
        fragmentShader:"assets/hdr/window.frag.qsb"
    }
    component StreamImage: Image{
        id:streamImage
        property string url:""
        property real peak:1000
        readonly property bool pq:url.endsWith("pq")
        source:pq?"":url
        mipmap:true
        Image{id:packed;visible:false;cache:false;smooth:false;source:streamImage.pq?streamImage.url:""}
        ShaderEffect{
            visible:streamImage.pq&&packed.status===Image.Ready
            readonly property real fit:streamImage.fillMode===Image.PreserveAspectFit&&packed.implicitWidth>0?Math.min(parent.width/packed.implicitWidth,parent.height/packed.implicitHeight):0
            anchors.centerIn:parent
            width:fit?packed.implicitWidth*fit:parent.width;height:fit?packed.implicitHeight*fit:parent.height
            property var source:packed
            readonly property var out:hdrOf(streamImage.Window.window)
            readonly property real white:out.white
            readonly property real display:out.display
            readonly property real content:streamImage.peak
            blending:false
            fragmentShader:"assets/hdr/picture.frag.qsb"
        }
        property int token:0
        property bool inViewport:true
        readonly property string stream:visible && inViewport && width>0 && height>0 && (pq?packed.status:status)===Image.Ready
            ? url.split("/").slice(3,5).join("/") : ""
        onStreamChanged:if(token)bridge.surface(token,stream)
        Component.onCompleted:{token=++app.surfaceSerial;bridge.surface(token,stream)}
        Component.onDestruction:if(token&&bridge)bridge.surface(token,"")
    }
    component Video: Item{
        id:video
        property bool layoutPreview:false
        required property string pid
        property var s: (engineState.sessions||[]).find(item=>item.id===pid)||{}
        property var f: frames[pid]||{}
        property bool playing: !s.finished&&!!s.ready&&!!f.url&&f.url.includes("/"+s.slot+"/"+s.generation+"/")
        property bool captured: app.active===pid&&playing&&enabled
        clip:true
        Rectangle{anchors.fill:parent;color:videoCanvas}
        Rectangle{
            id:studioIdleCard
            anchors.fill:parent;anchors.margins:video.layoutPreview?0:6
            visible:!video.playing&&!video.web&&!video.layoutPreview
            radius:10
            color:idleHover.hovered?studioSurfaceHover:studioSurface
            border.width:1
            border.color:chosen===video.pid&&stage?"#55bcfa52":idleHover.hovered?"#2cffffff":studioBorder
            Behavior on color { ColorAnimation { duration: app.motionFast } }
            Behavior on border.color { ColorAnimation { duration: app.motionFast } }
            HoverHandler{id:idleHover;blocking:false}
            Rectangle{
                visible:studioIdleCard.width>=160&&studioIdleCard.height>=96
                x:12;y:12;height:28;radius:14
                width:Math.min(studioIdleCard.width-24,slotTagRow.implicitWidth+20)
                color:bright?"#12000000":"#14ffffff"
                border.width:1;border.color:bright?"#18000000":"#18ffffff"
                Row{
                    id:slotTagRow;anchors.centerIn:parent;spacing:7
                    Rectangle{
                        width:7;height:7;radius:3.5;anchors.verticalCenter:parent.verticalCenter
                        color:video.s.finished?videoError:(video.s.ready?lime:(video.s.id?"#f5b942":"#6b737b"))
                    }
                    T{
                        anchors.verticalCenter:parent.verticalCenter
                        font.pixelSize:13;font.weight:700
                        color:chosen===video.pid?accent:buttonInk
                        text:numberAt(video.pid)
                    }
                    T{
                        anchors.verticalCenter:parent.verticalCenter
                        width:Math.min(implicitWidth,Math.max(0,studioIdleCard.width-96))
                        elide:Text.ElideMiddle
                        font.pixelSize:13;font.weight:500;color:muted
                        text:name(video.pid)
                    }
                }
            }
        }
        readonly property real density: Screen.devicePixelRatio
        readonly property real pixels: density*app.scale
        readonly property point origin: {
            // Track position as well as size when a tile or the zoom viewport moves.
            for(let item=video;item;item=item.parent){void item.x;void item.y}
            let p=mapToItem(null,0,0)
            return Qt.point(p.x*density,p.y*density)
        }
        readonly property string fit:pane(pid).overrides?.["video-fit"]||doc.defaults?.["video-fit"]||"auto"
        readonly property var rectPx:Pixels.bounds(origin.x,origin.y,width*pixels,height*pixels,f.w,f.h,fit)
        property bool inViewport:true
        readonly property bool web:!directMode&&pane(pid).target?.kind==="web"
        StreamImage{id:screen;inViewport:video.inViewport;cache:false;url:video.playing?video.f.url:"";peak:video.s.hdrPeak||1000;fillMode:Image.Stretch
            x:(video.rectPx.l-video.origin.x)/video.pixels;y:(video.rectPx.t-video.origin.y)/video.pixels
            width:video.rectPx.w/video.pixels;height:video.rectPx.h/video.pixels
        }
        Column{
            id:notice;anchors.centerIn:parent;width:Math.min(420,parent.width-48);spacing:8;visible:!video.layoutPreview&&!video.playing&&!video.web&&parent.width>=110
            T{width:parent.width;horizontalAlignment:Text.AlignHCenter;wrapMode:Text.Wrap;maximumLineCount:2;elide:Text.ElideRight;font.pixelSize:video.s.finished?17:16;font.weight:video.s.finished?700:600;color:video.s.finished?videoError:buttonInk
                text:video.s.finished?(video.s.retry?tx("자동 재연결 대기"):tx("연결 종료")):video.s.status||(host(pane(video.pid))?tx("연결 대기"):tx("기기 미지정"))}
            T{visible:!!video.s.finished&&!!video.s.status&&notice.parent.height>=170;width:parent.width;horizontalAlignment:Text.AlignHCenter;wrapMode:Text.Wrap;maximumLineCount:4;elide:Text.ElideRight;font.pixelSize:13;color:muted;text:video.s.status||""}
            Btn{visible:!!video.s.finished&&!video.s.retry&&notice.parent.width>=200&&notice.parent.height>=120&&!!host(pane(video.pid));anchors.horizontalCenter:parent.horizontalCenter;primary:true;label:tx("다시 연결");accessibilityLabel:tx("다시 연결")+" "+numberAt(video.pid);onTap:{select(video.pid);call("connect",{id:video.pid})}}
        }
        TouchSurface{
            id:touchLayer;objectName:"videoTouchArea"
            anchors.fill:screen;z:2
            enabled:video.captured
            onTouchPacket:raw=>bridge.input(raw)
            onTouchCanceled:bridge.unlock()
        }
        MouseArea{
            anchors.fill:parent;anchors.margins:-1
            enabled:video.captured;hoverEnabled:true;acceptedButtons:Qt.LeftButton|Qt.RightButton|Qt.MiddleButton|Qt.BackButton|Qt.ForwardButton
            property int held:0
            onHeldChanged:app.remoteButtons=held
            property double epoch:video.s.generation||0
            onEpochChanged:held=0
            onEnabledChanged:if(!enabled)held=0
            function send(o){bridge.input(JSON.stringify(o))}
            function pixel(m){return Pixels.pixel(video.rectPx,video.origin.x+(m.x+x)*video.pixels,video.origin.y+(m.y+y)*video.pixels)}
            function move(m){
                // WM_INPUT owns relative deltas for the captured HWND and generation.
                if(doc.absoluteMouseMode===false||engineState.rawMouse)return
                let p=pixel(m)
                if(p)send({kind:"position",x:p.x,y:p.y})
            }
            function press(m,down){
                let code=[Qt.LeftButton,Qt.MiddleButton,Qt.RightButton,Qt.BackButton,Qt.ForwardButton].indexOf(m.button)+1
                if(!code || !enabled)return
                if(down){
                    if(!pixel(m)||(held&m.button))return
                    held|=m.button
                }else{
                    // Only a forwarded press owns a release, even beyond the image.
                    if(!(held&m.button))return
                    held&=~m.button
                }
                move(m)
                if(enabled)send({kind:"button",code:code,down:down})
            }
            onPositionChanged:m=>{if(bridge.mouseMotion()&&(held||(!m.buttons&&!m.button)))move(m)}
            onPressed:m=>press(m,true)
            onReleased:m=>press(m,false)
            onCanceled:{if(held){held=0;bridge.unlock()}}
            onWheel:w=>{if(pixel(w))send({kind:"wheel",horizontal:!!w.angleDelta.x,delta:w.angleDelta.x||w.angleDelta.y})}
        }
    }
    Item{
        id:body;visible:!welcome&&!!doc.layout;x:compactSettings?8:expanded?gutter:0;y:compactSettings?8:expanded?78:0;width:parent.width-2*x;height:compactSettings?parent.height-16:expanded?parent.height-(page<2||page===3?154:100)-(hintCurrent?focusBanner.height+12:0):app.height
        NumberAnimation{id:fade;target:header;property:"opacity";from:0.74;to:1;duration:app.motion;easing.type:Easing.OutExpo}
        Item{anchors.fill:parent;visible:page===0
            Video{id:big;y:56;width:parent.width;height:parent.height-y-96;pid:chosen
                Rectangle{anchors.fill:parent;visible:!directMode&&isEmptyPane(chosen);color:well;radius:12
                    Column{anchors.centerIn:parent;spacing:18
                        T{anchors.horizontalCenter:parent.horizontalCenter;text:tx("이 칸에 연결할 소스를 선택하세요");font.pixelSize:22;font.weight:700}
                        Row{spacing:14
                            Repeater{model:["web","pc"]
                                Rectangle{width:256;height:124;radius:12;color:startHit.containsMouse?chosenFill:panel
                                    border.color:startHit.containsMouse?accent:lineColor
                                    Icon{x:20;y:18;width:26;glyph:index?"devices":"network";tone:1}
                                    Icon{anchors.right:parent.right;anchors.rightMargin:16;y:20;glyph:"right"}
                                    T{id:startLabel;x:20;y:52;text:index?tx("PC 연결"):tx("웹 연결");font.weight:700;font.pixelSize:19}
                                    T{x:20;y:84;font.pixelSize:14;color:muted;text:index?tx("원격 PC와 앱 선택"):tx("웹 주소 입력")}
                                    Hit{id:startHit;objectName:startLabel.text;onClicked:openAssign(chosen,modelData)}
                                }
                            }
                        }
                    }
                }
                Btn{visible:!!detachItems[chosen];anchors.centerIn:parent;primary:true;label:tx("합치기");onTap:mergePane(chosen)}
                StreamNotice{streamInfo:big.s}
                Failure{anchors.fill:parent;stateInfo:big.s}
            }
            ListView{id:thumbList;cacheBuffer:2048;property int chosenIndex:cells.findIndex(c=>c.id===chosen)
                function reveal(){if(visible&&chosenIndex>=0&&chosenIndex<count){currentIndex=chosenIndex;positionViewAtIndex(chosenIndex,ListView.Contain)}}
                onChosenIndexChanged:Qt.callLater(reveal)
                onCountChanged:Qt.callLater(reveal)
                
                onVisibleChanged:if(visible)Qt.callLater(reveal)
                y:parent.height-82;width:parent.width;height:82;orientation:ListView.Horizontal;spacing:12;clip:true;model:page===0?cells:[]
                delegate:Rectangle{function takeFocus(){thumbHit.forceActiveFocus()} width:(body.width-36)/4;height:82;radius:10;color:chosen===modelData.id?chosenFill:panel;border.width:chosen===modelData.id?2:0;border.color:accent
                    Video{id:thumbVideo;visible:playing;inViewport:parent.x+x+width>thumbList.contentX && parent.x+x<thumbList.contentX+thumbList.width;x:10;y:12;width:68;height:56;pid:modelData.id}
                    T{x:14;y:24;width:60;horizontalAlignment:Text.AlignHCenter;visible:!thumbVideo.playing;text:numberAt(modelData.id);font.pixelSize:23;font.weight:700;color:chosen===modelData.id?accent:muted}
                    T{x:86;y:15;width:parent.width-x-12;text:name(modelData.id);font.weight:650;elide:Text.ElideMiddle}
                    T{x:86;y:45;width:parent.width-x-12;elide:Text.ElideRight;font.pixelSize:14;color:muted;text:sourceType(modelData.id)+" · "+sourceState(modelData.id)}
                    Hit{id:thumbHit
                        Keys.onRightPressed:seek(thumbList,index+(rtl?-1:1))
                        Keys.onLeftPressed:seek(thumbList,index+(rtl?1:-1))
                        Keys.onPressed:e=>{if(e.key===Qt.Key_Home||e.key===Qt.Key_End){e.accepted=true;seek(thumbList,e.key===Qt.Key_Home?0:thumbList.count-1)}}
                        
                        objectName:cellDescription(modelData.id);Accessible.selected:chosen===modelData.id;onClicked:select(modelData.id);onActiveFocusChanged:if(activeFocus)thumbList.positionViewAtIndex(index,ListView.Contain)}
                }
            }
        }
        Item{
            id:grid;visible:(page===1&&!stage)||page===3;width:parent.width-(page===3?inspector.width+16:0);height:parent.height-y;y:page===3?layoutHeader.height:0
            Rectangle{
                // An outline alone follows the selected slot. Video and input geometry never interpolate.
                property var c:cells.find(v=>v.id===carriedPane)
                property real t:1-arrival
                visible:page===1&&!!c&&carriedPane===chosen&&t>0&&!reduced
                z:2;enabled:false;Accessible.ignored:true;color:"transparent";border.color:accent;border.width:2;radius:9
                x:(c?.x||0)*(grid.width+12-246*t)
                y:108*t+(c?.y||0)*(grid.height+12-108*t)
                width:Math.max(0,(c?.w||0)*(grid.width+12-246*t)-12)
                height:Math.max(0,(c?.h||0)*(grid.height+12-108*t)-12)
                opacity:Math.min(1,t*5)
            }
            Repeater{id:tiles;model:grid.visible?cells:[]
                Rectangle{
                    id:tile
                    readonly property bool canFocus:tileHit.enabled
                    function takeFocus(){tileHit.forceActiveFocus()}
                    property string pid:preview(modelData.id)
                    x:modelData.x*(grid.width+12);y:modelData.y*(grid.height+12)
                    readonly property real availableWidth:modelData.w*(grid.width+12)
                    readonly property real availableHeight:modelData.h*(grid.height+12)
                    width:Math.max(0,Math.min(grid.width-x,availableWidth,Math.max(44,availableWidth-12)))
                    height:Math.max(0,Math.min(grid.height-y,availableHeight,Math.max(44,availableHeight-12)))
                    color:tileSurface;radius:9;clip:true
                    Rectangle{anchors.fill:parent;color:"transparent";radius:9;border.width:(sourceId?sourceId===modelData.id||destId===modelData.id:chosen===tile.pid)?2:0;border.color:accent}
                    Video{id:tileVideo;layoutPreview:page===3;x:3;y:3;width:parent.width-6;height:Math.max(0,parent.height-44);pid:tile.pid;enabled:page===1}
                    SourceBadge{visible:page===3&&tile.height>=78&&tile.width>=96;x:10;y:10;pid:tile.pid;limit:tile.width-20}
                    Icon{anchors.centerIn:tileVideo;visible:page===3&&!tileVideo.playing&&!mappingLabels.has(tile.pid)&&tile.height>=196&&tile.width>=116
                        width:34;opacity:.65;glyph:isWeb(tile.pid)?"network":isEmptyPane(tile.pid)?"grid":"devices"}
                    Rectangle{
                        visible:page===3&&mappingLabels.has(tile.pid)&&tile.height>=126&&tile.width>=116
                        x:8;y:44;radius:5;color:"#df101315";width:Math.min(tile.width-16,endpointText.implicitWidth+16);height:28
                        T{id:endpointText;objectName:"layoutEndpoint";anchors.centerIn:parent;text:parent.visible?mappingLabel(tile.pid):"";color:"white";font.pixelSize:14;font.weight:650}
                    }
                    StreamNotice{parent:tileVideo;streamInfo:tileVideo.s}
                    Telemetry{x:8;y:8;streamInfo:tileVideo.s;visible:page===1&&tileVideo.playing&&!!tileVideo.s.overlay}
                    Rectangle{x:2;y:parent.height-41;width:parent.width-4;height:39;radius:6;color:app.active===tile.pid?lime:"transparent"
                        readonly property real travel:page===1&&tile.pid===carriedPane&&chosen===tile.pid&&!reduced?1-arrival:0
                        Rectangle{anchors.fill:parent;radius:6;color:lime;opacity:parent.travel*.28;Accessible.ignored:true}
                        T{visible:parent.width>=184;anchors.left:parent.left;anchors.leftMargin:12;y:9;text:(page===3?String(index+1).padStart(2,"0"):numberAt(tile.pid))+"    "+name(tile.pid);width:parent.width-(page===3?tileStatus.width+36:90);elide:Text.ElideRight;color:app.active===tile.pid?ink:"white";font.weight:650}
                        T{anchors.centerIn:parent;visible:parent.width<184;text:numberAt(modelData.id);color:app.active===tile.pid?ink:"white"}
                        T{id:tileStatus;visible:parent.width>=184;anchors.right:parent.right;anchors.rightMargin:12;y:9;text:app.active===tile.pid?tx("입력 중"):destId&&tile.pid!==modelData.id?tx("예정"):sourceId===modelData.id?tx("옮길 화면"):destId===modelData.id?tx("교환 대상"):chosen===tile.pid?tx("선택됨"):tx("보기");color:app.active===tile.pid?ink:"white"}
                    }
                    LayoutHit{id:tileHit;activeFocusOnTab:enabled&&(page!==3||chosen===tile.pid);slotId:modelData.id;Accessible.selected:chosen===tile.pid
                        property bool dropped:false
                        onPressed:dropped=false
                        onReleased:m=>{
                            if(page!==3)return
                            let p=mapToItem(grid,m.x,m.y)
                            for(let i=0;i<tiles.count;i++){
                                let t=tiles.itemAt(i)
                                if(t===tile||!t||p.x<t.x||p.x>=t.x+t.width||p.y<t.y||p.y>=t.y+t.height)continue
                                dropped=true;select(modelData.id);sourceInList=false;destinationInList=false
                                sourceId=modelData.id;destId=cells[i].id;focusSlot(destId,false);break
                            }
                        }
                        onPositionChanged:m=>{
                            if(!isFull||page!==1||!doc.focusFollowsMouse||m.buttons||!bridge.mouseMotion()||chosen===tile.pid||!app.Window.window.active)return
                            if(app.active){
                                if(doc.absoluteMouseMode===false||!tileVideo.playing||engineState.rawMouse||bridge.holding()&&doc.holdTargetWhileKeysDown!==false)return
                                let pos=mapToItem(tileVideo,m.x,m.y)
                                if(!Pixels.pixel(tileVideo.rectPx,tileVideo.origin.x+pos.x*tileVideo.pixels,tileVideo.origin.y+pos.y*tileVideo.pixels))return
                            }
                            select(tile.pid)
                        }
                        enabled:!resizeMode&&tile.width>=44&&tile.height>=44&&app.active!==tile.pid&&!(chosen===tile.pid&&pane(tile.pid).target?.kind==="web"&&page===1);onClicked:{
                        if(!enabled||!visible||resizeMode)return
                        if(page===1)select(tile.pid)
                        else if(!dropped)layoutHit(modelData.id)
                    }}
                    Failure{x:3;y:3;width:tile.width-6;height:tile.height-44;stateInfo:tileVideo.s;visible:page===1&&failedAv1(tileVideo.s)}
                    Rectangle{
                        id:emptyChoice;objectName:"emptyChoice"
                        visible:page===1&&!directMode&&isEmptyPane(tile.pid)&&tile.width>=216&&tile.height>=128
                        x:3;y:3;width:tile.width-6;height:tile.height-44;color:videoCanvas;radius:6
                        Column{anchors.centerIn:parent;spacing:8
                            T{anchors.horizontalCenter:parent.horizontalCenter;text:tx("빈 칸 ")+numberAt(tile.pid);color:videoHint}
                            Row{anchors.horizontalCenter:parent.horizontalCenter;spacing:8
                                Btn{glyph:"network";label:tx("웹 연결");accessibilityLabel:tx("웹 연결")+" "+numberAt(tile.pid);primary:true;onTap:openAssign(tile.pid,"web")}
                                Btn{glyph:"devices";label:tx("PC 연결");accessibilityLabel:tx("PC 연결")+" "+numberAt(tile.pid);outlined:true;onTap:openAssign(tile.pid,"pc")}
                            }
                        }
                    }
                }
            }
        }
        Repeater{model:page===3&&resizeMode?dividers(doc.layout,[],0,0,grid.width+12,grid.height+12):[]
            MouseArea{id:divider;property real start:0;property real delta:0
                x:grid.x+modelData.x+(modelData.horiz?-6:modelData.w/2-6)-targetSize/2
                y:grid.y+modelData.y+(modelData.horiz?modelData.h/2-6:-6)-targetSize/2
                width:targetSize;height:targetSize
                Rectangle{anchors.centerIn:parent;width:32;height:32;radius:16;color:divider.pressed||divider.activeFocus||divider.containsMouse?lime:panel;border.color:divider.activeFocus?focusColor:outline
                    T{anchors.centerIn:parent;text:modelData.horiz?"↔":"↕";color:divider.pressed||divider.activeFocus||divider.containsMouse?ink:buttonInk;font.pixelSize:18}
                }
                                cursorShape:modelData.horiz?Qt.SplitHCursor:Qt.SplitVCursor
                hoverEnabled:true;activeFocusOnTab:true;Accessible.role:Accessible.Button;Accessible.name:tx("분할 비율 조절")+" "+(index+1);Accessible.onPressAction:{ratio.edge=modelData;ratio.open()}
                onPressed:m=>{start=modelData.horiz?m.x:m.y;delta=0}
                onPositionChanged:m=>{if(pressed)delta=(modelData.horiz?m.x:m.y)-start}
                onReleased:if(Math.abs(delta)>2)adjust(modelData,delta);else {ratio.edge=modelData;ratio.open()}
                Keys.onReturnPressed:{ratio.edge=modelData;ratio.open()}
                Rectangle{visible:divider.containsMouse||divider.activeFocus||divider.pressed;color:lime;radius:2
                    width:modelData.horiz?3:parent.width;height:modelData.horiz?parent.height:3
                    x:modelData.horiz?4+divider.delta:0;y:modelData.horiz?0:4+divider.delta}
            }
        }
        Rectangle{id:inspector;visible:page===3;width:app.width<1100?260:300
            anchors.right:parent.right;y:grid.y;height:grid.height;radius:12;color:panel
            readonly property var cell:cells.find(c=>c.id===chosen)
            Flickable{anchors.fill:parent;anchors.margins:12;clip:true;contentHeight:properties.height;boundsBehavior:Flickable.StopAtBounds
                ScrollBar.vertical:ScrollBar{width:10;policy:size<1?ScrollBar.AlwaysOn:ScrollBar.AlwaysOff}
                Column{id:properties;width:parent.width-14;spacing:inspector.height<470?5:12
                    Row{spacing:10
                        T{text:tx("칸 ")+numberAt(chosen);font.pixelSize:21;font.weight:700}
                        SourceBadge{pid:chosen;limit:inspector.width-124}
                    }
                    T{width:parent.width;text:mappingLabel(chosen);elide:Text.ElideMiddle;color:muted}
                    Rectangle{width:parent.width;height:1;color:lineColor}
                    T{text:tx("소스 배정");font.weight:700}
                    Row{spacing:8;visible:!directMode
                        Repeater{model:["web","pc"]
                            Btn{width:(properties.width-8)/2;radius:8;outlined:true;label:index?"PC":tx("웹");glyph:index?"devices":"network"
                                enabled:!destId;onTap:{sourceId="";resizeMode=false;openAssign(chosen,modelData)}}
                        }
                    }
                    Btn{visible:directMode;label:tx("기기");onTap:page=2}
                    T{width:parent.width;font.pixelSize:14;elide:Text.ElideRight;color:muted;text:tx("너비") + " "+Math.round((inspector.cell?.w||0)*100)+"%    "+tx("높이")+" "+Math.round((inspector.cell?.h||0)*100)+"%"}
                    Btn{width:parent.width;radius:8;fitLabel:true;visible:cells.length>1;glyph:"settings";label:resizeMode?tx("비율 편집 완료"):tx("비율 조절");active:resizeMode;outlined:true;onTap:{resizeMode=!resizeMode;sourceId="";destId=""}}
                    Rectangle{width:parent.width;height:1;color:lineColor}
                    T{visible:cells.length>1;text:tx("빠른 교환");font.weight:700}
                    GridView{id:mapping;visible:cells.length>1;width:parent.width;readonly property int columnsShown:inspector.height<470&&count>4?5:4
                        cellWidth:width/columnsShown;cellHeight:48
                        height:Math.min(3,Math.ceil(count/columnsShown))*cellHeight;clip:true;model:page===3?cells:[];keyNavigationEnabled:false
                        delegate:Rectangle{
                            function takeFocus(){listHit.forceActiveFocus()}
                            width:mapping.cellWidth-2;height:44;radius:7;color:chosen===modelData.id||destId===modelData.id?chosenFill:well
                            border.color:chosen===modelData.id||destId===modelData.id?accent:"transparent"
                            T{anchors.centerIn:parent;text:numberAt(modelData.id);color:parent.border.color===accent?accent:buttonInk}
                            LayoutHit{id:listHit;inList:true;slotId:modelData.id;enabled:!resizeMode;Accessible.selected:chosen===modelData.id
                                onActiveFocusChanged:if(activeFocus)mapping.positionViewAtIndex(index,GridView.Contain)
                                onClicked:{
                                    if(!sourceId&&chosen!==slotId){sourceId=chosen;sourceInList=true}
                                    layoutHit(slotId,true)
                                }
                            }
                        }
                    }
                    T{width:parent.width;wrapMode:Text.Wrap;color:muted;font.pixelSize:14;visible:cells.length>1&&inspector.height>=410
                        text:destId?swapLabel(sourceId)+" ↔ "+swapLabel(destId):tx("교환할 칸 번호를 선택하세요.")}
                }
            }
        }
        Item{id:layoutHeader;visible:page===3;width:parent.width;height:hasPresets?138:88
            readonly property bool hasPresets:!!(doc.presets||[]).length
            readonly property bool fourGrid:cells.length===4&&doc.layout?.children?.length===2&&doc.layout.children.every(r=>r.children?.length===2&&r.direction!==doc.layout.direction)
            Row{width:parent.width;spacing:6
                Repeater{model:9
                    Btn{width:(layoutHeader.width-toolsButton.width-54)/9;radius:8;preset:index+1
                        label:String(index+1)+(app.width>=1160&&languageCode==="ko"?tx("면"):"");accessibilityLabel:String(index+1)+tx("면");outlined:true
                        // Independent columns enumerate the same rectangles in column order.
                        active:cells.length===preset&&presetRects(preset).every(r=>cells.some(c=>
                            Math.abs(r[0]-c.x)<.01&&Math.abs(r[1]-c.y)<.01&&
                            Math.abs(r[2]-c.w)<.01&&Math.abs(r[3]-c.h)<.01))
                        border.color:active?accent:lineColor;onTap:template(preset)}
                }
                Btn{id:toolsButton;width:154;radius:8;glyph:"down";fitLabel:true;label:tx("배치 도구");active:layoutTools.visible;outlined:true;onTap:layoutTools.open()}
            }
            Popup{id:layoutTools;parent:toolsButton;x:rtl?0:toolsButton.width-width;y:toolsButton.height+6
                modal:true;focus:true;width:530;height:Math.min(layoutHeader.parent.height-54,toolGroups.height+24);padding:12
                background:Rectangle{color:panel;border.color:outline;radius:12}
                Flickable{anchors.fill:parent;contentHeight:toolGroups.height;clip:true;boundsBehavior:Flickable.StopAtBounds
                    ScrollBar.vertical:ScrollBar{width:10;policy:size<1?ScrollBar.AlwaysOn:ScrollBar.AlwaysOff}
                    Column{id:toolGroups;width:parent.width-14;spacing:app.height<690?5:8
                        Repeater{model:[
                            [tx("선택 칸 나누기"),["plan",tx("가로 분할"),tx("오른쪽에 빈 칸 추가"),"H"],["grid",tx("세로 분할"),tx("아래에 빈 칸 추가"),"V"]],
                            [tx("창과 칸"),["screen",detachItems[chosen]?tx("합치기"):tx("창 분리"),detachItems[chosen]?tx("선택 칸을 본창으로 복원"):tx("선택 칸을 새 창에서 보기"),"window"],["reset",tx("복원"),tx("숨긴 칸을 배치에 복원"),"R"]],
                            [tx("열과 행 정렬"),["plan",tx("독립 열"),tx("4면에서 열별 높이 조절"),"cols"],["grid",tx("독립 행"),tx("4면에서 행별 너비 조절"),"rows"]],
                            [tx("배치와 세션"),["check",tx("배치 저장"),tx("현재 구성을 프리셋에 추가"),"P"],["devices",tx("숨긴 화면")+" "+hiddenPanes.length,tx("숨긴 세션 선택 및 관리"),"hidden"]],
                            [tx("선택 칸 관리"),["down",tx("칸 숨기기"),tx("세션을 유지하고 배치에서 제외"),"M"],["settings",tx("균등 배치"),tx("모든 분할 비율 초기화"),"balance"]]
                        ]
                            Column{width:toolGroups.width;spacing:4
                                T{text:modelData[0];color:accent;font.pixelSize:14;font.weight:700}
                                Row{spacing:6
                                    Repeater{model:modelData.slice(1)
                                        Rectangle{width:(toolGroups.width-6)/2;height:app.height<690?54:56;color:action.containsMouse?hoverFill:well;radius:8
                                            readonly property string op:modelData[3]
                                            enabled:op==="window"?!directMode:op==="cols"||op==="rows"?layoutHeader.fourGrid:op==="hidden"||op==="R"?hiddenPanes.length>0:op==="M"||op==="balance"?cells.length>1:true
                                            opacity:enabled?1:.48
                                            Icon{x:10;y:17;glyph:modelData[0]}
                                            T{x:40;y:6;width:parent.width-46;elide:Text.ElideRight;text:modelData[1];font.weight:700;font.pixelSize:15}
                                            T{x:40;y:29;width:parent.width-46;elide:Text.ElideRight;text:modelData[2];color:muted;font.pixelSize:13}
                                            Hit{id:action;objectName:modelData[1]+" · "+modelData[2];onClicked:{
                                                layoutTools.close();resizeMode=false;sourceId="";destId=""
                                                if(op==="window"){if(detachItems[chosen])mergePane(chosen);else detachPane(chosen)}
                                                else if(op==="hidden")hiddenPicker.open()
                                                else if(op==="cols"||op==="rows")edit("independent",{rows:op==="rows"})
                                                else if(op==="balance")edit("balance",{})
                                                else edit("edit",{command:op})
                                            }}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ListView{visible:layoutHeader.hasPresets;y:52;height:44;width:parent.width;orientation:ListView.Horizontal;clip:true;spacing:8;model:doc.presets||[]
                delegate:Row{Btn{label:modelData.name||modelData.id;outlined:true;onTap:edit("preset",{presetId:modelData.id})}Btn{label:tx("편집");onTap:showPreset(modelData.id)}}
            }
            T{y:layoutHeader.height-34;width:parent.width;elide:Text.ElideRight;color:muted
                text:resizeMode?tx("조절점을 끌거나 선택해 비율을 입력하세요."):cells.length===1?tx("칸 수는 즉시 저장됩니다. 선택한 칸에 소스를 배정하세요."):tx("칸 수는 즉시 저장됩니다. 두 칸을 선택한 뒤 ‘교환 적용’을 눌러 저장하세요.")}
        }
        Item{anchors.fill:parent;visible:page===2
            T{anchors.left:parent.left;text:tx("기기");font.pixelSize:32;font.weight:700}
            T{anchors.left:parent.left;y:58;width:parent.width-260;elide:Text.ElideRight;color:muted;text:search.query?tx("검색 결과 ")+devices.count+tx("대   /   등록 ")+hosts.length+tx("대"):tx("등록 기기 ")+hosts.length+tx("대")+(discoveryCount<0?"":"  ·  LAN "+discoveryCount)}
            Row{anchors.right:parent.right;spacing:12
                Search{id:search;symbol:"search";width:Math.max(145,Math.min(300,body.width-(directMode?595:715)));hint:tx("이름, 주소 또는 앱 검색")}
                Btn{label:checksRunning?tx("확인 중…"):tx("전체 상태 확인");enabled:hosts.length>0&&!checksRunning;outlined:true;onTap:refreshHosts()}
                Btn{label:pending==="scan"?tx("검색 중…"):tx("LAN 검색");enabled:!pending;outlined:true;onTap:request("scan")}
                Btn{id:addPc;label:tx("PC 추가");primary:!panes.some(p=>host(p)&&session(p.id).ready);outlined:!primary;onTap:page=5}
                Btn{visible:!directMode;label:tx("화면 추가");primary:!addPc.primary;outlined:!primary;onTap:addScreen()}
            }
            Btn{anchors.right:parent.right;y:49;glyph:"swap";label:tx("파일 및 텍스트 전송");radius:7;onTap:page=7}
            ListView{id:devices
                function restoreRow(){if(page===2&&visible)seek(devices,model.indexOf(address))}
                LayoutMirroring.enabled:false;LayoutMirroring.childrenInherit:true;y:96;height:parent.height-y;width:parent.width;spacing:8;clip:true;ScrollBar.vertical:Rail{}
                model:hosts.concat(discovered.map(x=>x.address).filter(a=>!hosts.includes(a))).filter(a=>searchDevice(a))
                delegate:Rectangle{function takeFocus(){rowHit.forceActiveFocus()} LayoutMirroring.enabled:false;LayoutMirroring.childrenInherit:true;width:devices.width-44;height:84;radius:10;color:rowHit.pressed?(bright?"#cedfc9":"#393f41"):rowHit.containsMouse?hoverFill:panel
                    property string slotId:panes.find(p=>host(p)===modelData)?.id||""
                    property string matchText:matchedTitle(modelData)
                    property bool live:app.width>=1100&&!!session(slotId).ready
                    StreamImage{inViewport:parent.y+y+height>devices.contentY && parent.y+y<devices.contentY+devices.height;visible:live;x:8;y:7;width:102;height:57;cache:false;peak:session(slotId).hdrPeak||1000;url:live&&frames[slotId]?.url.includes("/"+session(slotId).slot+"/"+session(slotId).generation+"/")?frames[slotId].url:"";fillMode:Image.PreserveAspectFit}
                    T{x:20;y:live?61:31;font.pixelSize:live?14:16;text:slotId?tx("현재 칸 ")+numberAt(slotId):tx("미배정");color:muted}
                    T{x:122;y:17;width:parent.width-440;elide:Text.ElideRight;text:doc.registeredHosts?.[modelData]?.name||discovered.find(h=>h.address===modelData)?.name||modelData;font.weight:680}
                    T{x:122;y:47;width:parent.width-280;elide:Text.ElideMiddle;text:(doc.registeredHosts?.[modelData]?.favorite?tx("즐겨찾기   "):"")+(doc.registeredHosts?.[modelData]?.name||discovered.find(x=>x.address===modelData)?.name?(rtl?"\u2066"+modelData+"\u2069":modelData):tx("표시 이름 없음"));color:muted}
                    T{x:parent.width-410;y:17;width:280;elide:Text.ElideRight;text:checkLabel(modelData)+(matchText?"  "+tx("앱 일치 · ")+matchText:"");color:accent}
                    T{anchors.right:parent.right;anchors.rightMargin:26;y:30;text:hosts.includes(modelData)?(session(slotId).ready?tx("연결됨   ›"):tx("관리   ›")):tx("등록   ›");color:accent}
                    Hit{id:rowHit;Keys.onUpPressed:seek(devices,index-1);Keys.onDownPressed:seek(devices,index+1);pressOverlay:false;objectName:(doc.registeredHosts?.[modelData]?.name||tx("기기"))+" "+modelData+" "+checkLabel(modelData)+" "+matchText+" "+(slotId?cellDescription(slotId):tx("미배정"));onActiveFocusChanged:if(activeFocus)devices.positionViewAtIndex(index,ListView.Contain);onClicked:hosts.includes(modelData)?openHost(modelData):add(modelData,discovered.find(x=>x.address===modelData)?.name||"")}
                }
                T{visible:!devices.count;y:60;anchors.horizontalCenter:parent.horizontalCenter;color:muted;text:search.query?tx("일치하는 기기가 없습니다"):tx("‘PC 추가’를 눌러 첫 기기를 등록하세요")}
            }
        }
        Column{visible:page===5;anchors.centerIn:parent;spacing:20
            T{text:tx("PC 추가");font.pixelSize:30;font.weight:700}
            T{text:tx("PC 주소와 포트 (기본 47989)");color:muted}
            Search{id:entry;identifier:true;errorText:addressError;width:460;hint:tx("IP 주소 또는 호스트 이름");symbol:"network";onAccepted:resolveEntry(query,nickname.query)}
            T{visible:!!addressError;text:addressError;color:errorInk;font.pixelSize:14;width:460;wrapMode:Text.Wrap}
            Search{id:nickname;width:460;hint:tx("표시 이름 (선택)");symbol:"devices";onAccepted:resolveEntry(entry.query,query)}
            Row{spacing:2*unit;Btn{label:tx("취소");onTap:page=2}Btn{primary:true;label:tx("등록");onTap:resolveEntry(entry.query,nickname.query)}}
            onVisibleChanged:if(visible)entry.takeFocus()
        }
        Item{anchors.fill:parent;visible:page===6
            DeviceTitle{id:hostTitle;anchors.left:parent.left;anchors.right:backDevices.left;anchors.rightMargin:12}
            Btn{id:backDevices;anchors.right:parent.right;label:tx("기기 목록");glyph:"left";onTap:page=2}
            Row{id:hostActions;anchors.left:parent.left;y:Math.max(60,hostTitle.implicitHeight+8);spacing:8
                Btn{enabled:!pending;label:tx("상태 확인");outlined:true;onTap:request("probe")}
                Btn{id:pairBtn;repeatKeys:false;objectName:"pairAction";label:tx("페어링");outlined:true;enabled:!pairBusy||pairHere
                    accessibilityLabel:pairHere?label+" · "+tx("호스트 승인 대기 중"):label
                    onTap:beginPair()
                }
                Btn{enabled:!pending;label:tx("앱 목록");outlined:true;onTap:request("apps")}
                Btn{enabled:!pending;label:tx("화면 ")+numberAt(chosen)+tx("에 배정");primary:true;onTap:assignOnly("Desktop","Desktop")}
                Btn{id:manageDevice;enabled:!pending;label:tx("등록 관리");onTap:page=8}
            }
            Rectangle{
                id:pairInfo;y:hostActions.y+hostActions.height+12;width:parent.width
                readonly property string note:pairNotes[address]||""
                readonly property bool showNote:!pairBusy&&(note==="cancelled"||note==="failed")
                readonly property bool expandedInfo:pairBusy||showNote
                height:expandedInfo?Math.max(84,pairText.implicitHeight+28):48
                color:expandedInfo?panel:"transparent";radius:10
                Row{
                    id:pairDigits;objectName:"pairDigits";visible:!!pin;anchors.left:parent.left;anchors.leftMargin:16;anchors.verticalCenter:parent.verticalCenter
                    LayoutMirroring.enabled:false
                    Accessible.role:Accessible.StaticText;Accessible.name:visible?"PIN "+pin.split("").join(" "):"";Accessible.ignored:!visible
                    Repeater{model:pin.length
                        T{width:24;height:44;font.pixelSize:28;font.weight:650;color:accent;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;text:pin.charAt(index);Accessible.ignored:true}
                    }
                }
                T{
                    id:pairText;objectName:"pairStatus";anchors.left:parent.left;anchors.leftMargin:pairHere?132:pairInfo.expandedInfo?16:0
                    anchors.right:parent.right;anchors.rightMargin:pairBusy?(pairHere?cancelPairBtn.width:backToPair.width)+32:pairInfo.expandedInfo?16:0
                    anchors.verticalCenter:parent.verticalCenter;wrapMode:Text.Wrap;maximumLineCount:pairInfo.expandedInfo?8:2;elide:Text.ElideRight
                    color:pairInfo.expandedInfo?buttonInk:accent
                    text:pairHere?tx("호스트 승인 대기 중")+" · "+tx("호스트에서 PIN 입력    ").trim()+"\n"+tx("Esc는 뒤로만 이동합니다. 취소는 이 PC의 대기를 종료하며 호스트에는 요청이 남을 수 있습니다."):
                        pairBusy?tx("다른 PC의 페어링이 진행 중입니다. 해당 PC에서 요청을 확인하세요."):
                        pairInfo.showNote?(pairInfo.note==="cancelled"?tx("이 PC에서 페어링을 취소했습니다. 호스트에서는 승인을 기다리고 있을 수 있습니다.")+"\n"+tx("호스트에서 이전 요청을 취소하거나 만료를 기다린 뒤, 다시 페어링하고 새 PIN으로 승인하세요."):
                            tx("페어링을 완료하지 못했습니다.")+"\n"+tx("이전 요청을 이미 정리했다면 잠시 후 호스트 상태를 확인하세요. 다시 시도하려면 페어링을 누르고 새 요청 시작을 선택하세요.")):
                        pending?tx("응답 대기 중…"):detail||(pairInfo.note==="paired"?tx("페어링 완료"):tx("연결할 앱을 선택하거나 기본 데스크톱을 배정하세요."))
                    Accessible.role:Accessible.StaticText;Accessible.name:text
                }
                Btn{id:cancelPairBtn;repeatKeys:false;objectName:"pairCancel";visible:pairHere;anchors.right:parent.right;anchors.rightMargin:16;anchors.verticalCenter:parent.verticalCenter
                    property int request:0
                    property bool lastFocused:false
                    onKeyFocusedChanged:if(visible)lastFocused=keyFocused
                    label:tx("취소");outlined:true;accessibilityLabel:tx("페어링")+" · "+label
                    onBeginPress:request=pairOwner?.id||0
                    onTap:{let id=request||pairOwner?.id;request=0;cancelOwnedPair(id)}
                    onVisibleChanged:{request=0;if(visible)lastFocused=false}
                }
                Btn{id:backToPair;objectName:"pairReturn";visible:pairBusy&&!pairHere&&pairOwned;anchors.right:parent.right;anchors.rightMargin:16;anchors.verticalCenter:parent.verticalCenter
                    property bool lastFocused:false
                    onKeyFocusedChanged:if(visible)lastFocused=keyFocused
                    onVisibleChanged:if(visible)lastFocused=false
                    label:tx("대기 중인 PC");outlined:true;onTap:if(pairOwned){openHost(pairOwner.target);pairBtn.takeFocus()}
                }
            }
            Row{id:appActions;anchors.left:parent.left;y:pairInfo.y+pairInfo.height+6;spacing:2*unit
                Btn{label:revealHidden?tx("숨긴 앱 제외"):tx("숨긴 앱 표시");onTap:revealHidden=!revealHidden}
                Btn{label:tx("응답 확인");enabled:!pending;onTap:request("ready")}
                Btn{label:tx("기본 앱 연결");visible:!!prefs.direct;enabled:!pending;onTap:startApp(apps.find(a=>a.id===prefs.direct)||{id:prefs.direct,name:String(prefs.direct)})}
            }
            ListView{y:appActions.y+50;width:parent.width;height:Math.max(0,parent.height-y);clip:true;model:apps.filter(a=>revealHidden||!(prefs.hidden||[]).includes(a.id));spacing:8
                delegate:Rectangle{height:62;width:body.width;radius:10;color:panel
                    Image{x:8;y:4;width:44;height:54;source:coverPaths[modelData.id]||"";fillMode:Image.PreserveAspectFit}
                    T{x:62;y:20;text:modelData.name;width:parent.width-555;elide:Text.ElideRight}
                    Row{y:10;anchors.right:parent.right;spacing:8
                        Btn{label:(prefs.hidden||[]).includes(modelData.id)?tx("보기"):tx("숨기기");onTap:appPref(modelData.id,"hidden")}
                        Btn{label:prefs.direct===modelData.id?tx("기본 해제"):tx("기본 앱");onTap:appPref(modelData.id,"direct")}
                        Btn{visible:modelData.id===runningApp;label:tx("앱 종료");onTap:confirm("quitApp")}
                        Btn{label:tx("배정");onTap:assignOnly(String(modelData.id),modelData.name)}
                        Btn{label:tx("연결");primary:true;enabled:!pending;onTap:startApp(modelData)}
                    }
                }
            }
        }
        Flickable{id:manager;objectName:"managementView";visible:page===7;anchors.fill:parent;contentWidth:width;contentHeight:management.height+24;clip:true
            flickableDirection:Flickable.VerticalFlick
            boundsBehavior:Flickable.StopAtBounds
            Connections{
                target:app.Window.window
                function onActiveFocusItemChanged(){
                    if(!manager.visible)return
                    let item=app.Window.window.activeFocusItem
                    for(let ancestor=item;ancestor;ancestor=ancestor.parent){
                        if(ancestor!==management)continue
                        let top=item.mapToItem(management,0,0).y
                        if(top<manager.contentY)manager.contentY=Math.max(0,top-8)
                        else if(top+item.height>manager.contentY+manager.height)
                            manager.contentY=Math.min(manager.contentHeight-manager.height,top+item.height+8-manager.height)
                        break
                    }
                }
            }
            ScrollBar.vertical:Rail{id:manageRail;objectName:"managementRail"}
            Column{id:management;objectName:"managementContent";spacing:12
                readonly property real inset:manageRail.width+2*unit
                x:rtl?inset:0;width:manager.width-inset
                Rectangle{
                    visible:probeTimer.running&&!!decoderNotice&&!message
                    width:parent.width;height:probeMessage.height+20;radius:8;color:errorSurface
                    T{id:probeMessage;x:14;y:10;width:parent.width-28;text:decoderNotice;wrapMode:Text.Wrap;color:"white"}
                }
                readonly property bool wide:width>=1010
                readonly property bool busy:engineState.transfer?.status==="running"
                readonly property bool ready:!!session(chosen).ready&&!busy
                readonly property bool canSend:ready&&!!localPath.query.trim()
                readonly property bool canReceive:canSend&&!!remotePath.query.trim()
                readonly property int typeSize:doc.appearance?.fontSize||16
                component DeviceAction: Btn{
                    property bool quiet:false
                    width:parent.cellWidth;radius:7;fitLabel:true
                    color:!enabled?app.controlDisabled:primary?(hitItem.containsMouse?primaryHover:lime):
                        hitItem.containsMouse?hoverFill:active?chosenFill:quiet?"transparent":app.controlFill
                    opacity:enabled?1:0.62
                    ToolTip.text:accessibilityLabel||label;ToolTip.visible:hitItem.containsMouse&&labelClipped
                }
                component ActionRow: Grid{
                    width:parent.width;spacing:8;columns:2
                    readonly property real cellWidth:(width-(columns-1)*spacing)/columns
                }
                component DeviceSection: Rectangle{
                    id:card
                    required property string heading
                    required property string symbol
                    required property string guide
                    default property alias controls:stack.data
                    width:modules.cellWidth;height:Math.max(implicitHeight,stack.implicitHeight+36);radius:14;color:panel
                    children:[
                        Column{
                            id:stack;x:20;y:18;width:parent.width-40;spacing:10
                            Row{spacing:10
                                Icon{glyph:card.symbol;tone:1;width:22;anchors.verticalCenter:parent.verticalCenter}
                                T{text:card.heading;font.pixelSize:21;font.weight:700}
                            }
                            T{text:card.guide;color:muted;font.pixelSize:15;width:parent.width;wrapMode:Text.Wrap}
                        }
                    ]
                }
                component Caption:T{
                    width:parent.width;color:muted;font.pixelSize:14;font.weight:650;elide:Text.ElideRight
                }
                component Field:Search{
                    width:parent.width;radius:7;color:app.well
                    border.width:activeEditor?2:1;border.color:activeEditor?accent:app.lineColor
                }
                component PathLine:Row{
                    id:pathLine
                    required property string title
                    property bool saveFile:false
                    property alias query:entry.query
                    function takeFocus(){entry.takeFocus()}
                    width:parent.width;spacing:8
                    Field{id:entry;identifier:true;hint:pathLine.title;width:parent.width-browse.width-parent.spacing}
                    DeviceAction{id:browse;width:112;height:48;label:tx("찾아보기");accessibilityLabel:pathLine.title+" · "+label
                        onTap:{pathPicker.targetField=pathLine;pathPicker.fileMode=pathLine.saveFile?Files.FileDialog.SaveFile:Files.FileDialog.OpenFile;pathPicker.open()}}
                }
                Files.FileDialog{
                    id:pathPicker
                    property var targetField
                    title:targetField?.title||""
                    onAccepted:{
                        let url=selectedFile.toString()
                        if(!url.startsWith("file://"))return
                        let path=decodeURIComponent(url.slice(7))
                        if(/^\/[A-Za-z]:/.test(path))path=path.slice(1)
                        else if(!path.startsWith("/"))path="//"+path
                        targetField.query=path
                        if(targetField===localPath)remotePath.query=path.split("/").pop()
                    }
                }
                Row{width:parent.width;spacing:8
                    T{width:parent.width-utilities.width-parent.spacing;height:targetSize;verticalAlignment:Text.AlignVCenter;elide:Text.ElideMiddle
                        text:tx("현재 칸 ")+numberAt(chosen)+"    "+name(chosen);font.pixelSize:26;font.weight:700}
                    Row{id:utilities;spacing:4
                        Btn{radius:7;glyph:"devices";label:tx("기기 목록");onTap:page=2}
                        Btn{radius:7;label:tx("관리 단축키");onTap:showKeys()}
                        Btn{radius:7;objectName:"helpTrigger";label:tx("도움말");onTap:showHelp()}
                    }
                }
                ActionRow{columns:4
                    DeviceAction{glyph:"network";label:tx("전체 연결");primary:true;onTap:connectAll(true)}
                    DeviceAction{label:tx("전체 연결 해제");onTap:connectAll(false)}
                    DeviceAction{glyph:"settings";label:tx("화면 설정");onTap:{settings.local=true;page=4}}
                    DeviceAction{glyph:"screen";label:tx("전체 화면");onTap:{page=1;isFull=true;bridge.window("fullscreen")}}
                }
                Grid{
                    id:modules;width:parent.width;columns:management.wide?2:1;spacing:16
                    readonly property real cellWidth:(width-(columns-1)*spacing)/columns
                    DeviceSection{heading:tx("파일 전송");symbol:"swap"
                        guide:tx("보낼 파일을 고르거나 받을 파일의 저장 경로를 입력하세요.")
                        Caption{text:tx("로컬 파일")}
                        PathLine{id:localPath;title:tx("로컬 파일 경로")}
                        Caption{text:tx("원격 저장명")}
                        Field{id:remotePath;identifier:true;hint:tx("원격 파일 이름")}
                        ActionRow{
                            DeviceAction{label:tx("보내기");primary:enabled;enabled:management.canSend;onTap:confirmTransfer("send",label,false)}
                            DeviceAction{label:tx("받기");enabled:management.ready&&!!remotePath.query.trim();onTap:{saveTarget.mode="management";saveTarget.op="receive";saveTarget.currentFile=bridge.suggestFile(remotePath.query.trim());saveTarget.open()}}
                        }
                        ActionRow{
                            DeviceAction{quiet:true;label:tx("호스트로 이동");enabled:management.canSend;onTap:confirmTransfer("moveTo",label,false)}
                            DeviceAction{quiet:true;label:tx("이 PC로 이동");enabled:management.ready&&!!remotePath.query.trim();onTap:{saveTarget.mode="management";saveTarget.op="moveFrom";saveTarget.currentFile=bridge.suggestFile(remotePath.query.trim());saveTarget.open()}}
                        }
                    }
                    DeviceSection{heading:tx("텍스트 및 클립보드");symbol:"devices"
                        guide:tx("내용을 입력하거나 클립보드의 일반 텍스트를 전송하세요.")
                        Row{width:parent.width
                            Caption{width:parent.width-pasteText.width;height:targetSize;verticalAlignment:Text.AlignVCenter;text:tx("텍스트")}
                            DeviceAction{id:pasteText;width:124;quiet:true;label:tx("붙여넣기");onTap:transferString.pasteText()}
                        }
                        Field{id:transferString;hint:tx("보낼 텍스트 또는 수신한 내용");height:50}
                        ActionRow{
                            DeviceAction{label:tx("텍스트 보내기");primary:enabled;enabled:management.ready&&!!transferString.query;onTap:confirmTransfer("sendText",label,false)}
                            DeviceAction{label:tx("텍스트 받기");enabled:management.ready;onTap:confirmTransfer("receiveText",label,false)}
                        }
                        ActionRow{
                            DeviceAction{label:tx("클립보드 보내기");enabled:management.ready;onTap:confirmTransfer("sendText",label,true)}
                            DeviceAction{label:tx("클립보드 받기");enabled:management.ready;onTap:confirmTransfer("receiveText",label,true)}
                        }
                        ActionRow{
                            DeviceAction{quiet:true;label:tx("수신 확인");onTap:{let b=engineState.inbox||[],k=b.length?b[b.length-1].jobId:"";if(!k){warn(tx("수신한 텍스트가 없습니다"));return}let r=call("transferText",{jobId:k});if(r.ok)transferString.query=r.text}}
                            DeviceAction{quiet:true;label:tx("전송 취소");enabled:management.busy;onTap:call("cancelTransfer",{jobId:engineState.transfer?.jobId})}
                        }
                    }
                }
                T{width:parent.width;wrapMode:Text.Wrap;color:muted;font.pixelSize:15
                    text:engineState.transfer?.message||(management.ready?tx("전송할 대상과 경로를 확인하세요."):tx("전송하려면 현재 칸에 PC를 연결하세요."))}
                Grid{
                    width:parent.width;columns:modules.columns;spacing:modules.spacing
                    DeviceSection{heading:tx("작업 공간");symbol:"plan";implicitHeight:management.wide?appearanceCard.height:0
                        guide:tx("원본을 불러와 사본으로 저장하거나 현재 작업을 내보내세요.")
                        Caption{text:tx("불러올 작업 공간")}
                        PathLine{id:sourcePath;title:tx("가져올 원본")}
                        Caption{text:tx("저장 위치")}
                        PathLine{id:destPath;title:tx("새 파일 저장 경로");saveFile:true}
                        ActionRow{
                            DeviceAction{label:tx("가져온 사본 저장");enabled:!!sourcePath.query.trim()&&!!destPath.query.trim()
                                onTap:if(call("import",{path:sourcePath.query,dest:destPath.query}).ok)warn(tx("새 사본을 저장했습니다"))}
                            DeviceAction{label:tx("현재 작업 내보내기");primary:enabled;enabled:!!destPath.query.trim()
                                onTap:if(call("export",{path:destPath.query}).ok)warn(tx("내보내기를 마쳤습니다"))}
                        }
                        ActionRow{
                            DeviceAction{quiet:true;label:tx("이전 형식으로 내보내기");enabled:!!destPath.query.trim()
                                onTap:if(call("export",{path:destPath.query,legacy:true}).ok)warn(tx("내보내기를 마쳤습니다"))}
                            DeviceAction{quiet:true;label:tx("다른 이름으로 저장");enabled:!!destPath.query.trim()&&!pairBusy&&!pending&&!editsPending
                                onTap:{newProfilePath=destPath.query.trim();confirm("saveAs")}}
                        }
                        T{visible:!!text;width:parent.width;text:savedLocation;elide:Text.ElideMiddle;Accessible.name:text;color:muted}
                    }
                    DeviceSection{id:appearanceCard;heading:tx("화면 및 테마");symbol:"settings"
                        guide:tx("테마와 글꼴은 모든 화면에 적용됩니다.")
                        Rectangle{width:parent.width;height:52;radius:9;color:app.well
                            ActionRow{anchors.centerIn:parent;width:parent.width-8;columns:3;spacing:4
                                Repeater{model:["dark","light","system"]
                                    DeviceAction{quiet:true;label:[tx("어둡게"),tx("밝게"),tx("시스템")][index]
                                        active:(doc.appearance?.theme||"dark")===modelData;glyph:active?"check":""
                                        onTap:setAppearance("theme",modelData)}
                                }
                            }
                        }
                        ActionRow{
                            Column{width:parent.cellWidth;spacing:6
                                Caption{text:tx("글꼴")}
                                DeviceAction{width:parent.width;glyph:"swap";label:fontName==="Malgun Gothic"?tx("맑은 고딕"):"Pretendard"
                                    onTap:setAppearance("font",fontName==="Malgun Gothic"?"pretendard":"system")}
                            }
                            Column{width:parent.cellWidth;spacing:6
                                Caption{text:tx("글자 크기")}
                                Row{width:parent.width
                                    DeviceAction{width:52;label:"−";accessibilityLabel:tx("글자 작게");enabled:management.typeSize>14;onTap:setAppearance("fontSize",management.typeSize-1)}
                                    T{width:parent.width-104;height:targetSize;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;text:management.typeSize+" px"}
                                    DeviceAction{width:52;label:"+";accessibilityLabel:tx("글자 크게");enabled:management.typeSize<18;onTap:setAppearance("fontSize",management.typeSize+1)}
                                }
                            }
                        }
                        Row{visible:!directMode;width:parent.width;spacing:8
                            Field{id:webUrl;identifier:true;hint:tx("웹 주소 (https://…)");width:parent.width-assignWebButton.width-parent.spacing}
                            DeviceAction{id:assignWebButton;width:142;height:48;label:tx("웹 화면 배정");onTap:{let u=webCandidate(webUrl.query);if(!u){warn(tx("http:// 또는 https:// 웹 주소를 확인하세요"));return}let d=clone(),p=pane(chosen,d);p.target={kind:"web",url:u};delete p.host;delete p.app;d.started=true;if(save(d))page=1}}
                        }
                        ActionRow{
                            DeviceAction{quiet:true;active:panelFlags[0];label:active?tx("상단 고정 해제"):tx("상단 고정");onTap:pinPanel(0)}
                            DeviceAction{quiet:true;active:panelFlags[1];label:active?tx("하단 고정 해제"):tx("하단 고정");onTap:pinPanel(1)}
                            DeviceAction{quiet:true;label:tx("화면만 보기");onTap:{page=1;contentOnly=true}}
                            DeviceAction{quiet:true;label:tx("단축키 한 번 보내기");enabled:!!session(chosen).ready;onTap:{page=1;oneChord=true;activate()}}
                        }
                    }
                }
            }
        }
        Column{visible:page===8;spacing:20
            DeviceTitle{width:body.width}
            Search{id:aliasName;hint:tx("표시 이름");width:420}
            Search{id:mac;identifier:true;hint:tx("Wake-on-LAN MAC 주소");width:420}
            onVisibleChanged:if(visible){aliasName.query=doc.registeredHosts[address]?.name||"";mac.query=doc.registeredHosts[address]?.wakeMac||""}
            Row{spacing:2*unit
                Btn{primary:true;label:tx("저장");onTap:{if(saveAlias())page=6}}
                Btn{outlined:true;label:tx("PC 깨우기");onTap:if(call("wake",{address:address,mac:mac.query}).ok)warn(tx("깨우기 패킷을 전송했습니다"))}
                Btn{label:doc.registeredHosts?.[address]?.favorite?tx("즐겨찾기 해제"):tx("즐겨찾기");onTap:{let d=clone();d.registeredHosts[address].favorite=!d.registeredHosts[address].favorite;save(d)}}
                Btn{label:tx("뒤로");onTap:page=6}
            }
            Btn{label:tx("주소 복사");accessibilityLabel:label+" · "+deviceName+" · "+address;outlined:true;onTap:warn(bridge.copyEndpoint(address)?tx("주소를 복사했습니다"):tx("주소를 복사하지 못했습니다"))}
            Row{enabled:!(pairOwned&&pairOwner.target===address);Btn{label:tx("페어링 해제");onTap:confirm("forget")}Btn{label:tx("등록 삭제");onTap:confirm("remove")}}
        }
        Item{anchors.fill:parent;visible:page===4;id:settings
            property bool savedNote:false
            property var failedSessions:(engineState.sessions||[]).filter(s=>s.finished&&s.status)
            property int category:0
            property bool local:false
            property var effects:[tx("화면의 가로와 세로 픽셀 수"),tx("초당 표시할 영상 수"),tx("영상에 할당할 전송 대역폭"),tx("호스트에 요청할 압축 방식"),tx("영상 복호화에 사용할 장치"),tx("자동, 원본 비율, 꽉 채우기 또는 늘이기"),tx("SDR 출력 전용 · HDR 미지원"),tx("작은 글자와 색상 경계 선명도"),tx("화면 주사율과 표시 시점 맞추기"),tx("영상 표시 간격을 일정하게 유지"),tx("연결 중 원격 디스플레이 전환"),tx("스트리밍 중 절전 방지"),tx("실시간 영상 정보 표시"),tx("재생할 오디오 채널 구성"),tx("원격 PC 스피커로 함께 듣기"),tx("마우스 기본 버튼 변경"),tx("휠 입력 방향 바꾸기"),tx("한 번에 전송할 데이터 크기")]
            property var initial:["1920x1080",60,20000,"auto","auto","auto",false,false,false,false,false,false,false,"stereo",false,false,false,1024,"all",false,true,true,false,false,"local","F12",true,false,false,false,false,false,false,2,false,false,30,3,true,true,2000,10,5000,5000,"windowed",false,"system",true,false,false,false,false,true]
            function effect(row){
                if(row[1]==="configurationWarnings"){
                    let states={checking:tx("H.264 디코더 검사 중"),verified:tx("H.264 디코더 검사 통과"),failed:tx("H.264 디코더 검사 실패"),timeout:tx("H.264 디코더 검사 시간 초과"),error:tx("H.264 디코더 검사 불가")}
                    return doc.configurationWarnings!==false&&states[hardwareCheck.status]||tx("시작할 때 하드웨어 디코더 확인")
                }
                if(row[1]==="clipboardSync")return session(chosen).clipboardUnsupported?tx("선택한 PC가 지원하지 않습니다"):tx("입력 중인 PC와 일반 텍스트를 양방향으로 복사")
                if(row[1]==="hdr")return session(chosen).hdrUnsupported?tx("선택한 PC나 코덱이 HDR을 지원하지 않아 SDR로 표시합니다"):tx("HDR 모니터에는 HDR로, 다른 모니터에는 SDR로 변환해 표시")
                if(row[1]==="controllerInput"){
                    let pads=engineState.gamepads||[]
                    if(pads.length)return pads.map(p=>(p.name||tx("게임패드"))+(p.battery!=null?" ("+p.battery+"%)":"")).join(", ")
                    return tx("Xbox·PlayStation·Switch 및 일반 게임패드 입력·진동 지원")
                }
                if(row[1]==="touchTrackpad"){
                    let s=session(chosen)
                    if(doc.touchTrackpad!==true&&s.ready&&s.touchSupported===false)return tx("선택한 PC가 직접 터치를 지원하지 않아 터치패드 모드로 동작합니다")
                    return tx("지원 호스트에 다중 터치·압력·접촉 크기 전달 (미지원 시 터치패드 모드)")
                }
                if(row[1]==="gamepadMappings"){
                    let saved=Object.keys(doc.gamepadMappings||{}).length
                    return saved?tx("패드 종류별 사용자 매핑 저장됨")+(" ("+saved+")"):tx("버튼별 변경, 패드 종류별 저장·초기화·가져오기·내보내기")
                }
                if(row[1]==="connectionWarnings")return tx("영상 복구 요청 시 해당 화면에 표시")
                if(row[1]==="detectBlockedConnections")return tx("연결 실패 시 포트 차단 여부 확인")
                if(row[1]==="absoluteMouseMode")return tx("끄면 마우스 이동량을 전송합니다 · 입력 중 메뉴는 Ctrl+Alt+Space")
                return effects[catalog.findIndex(t=>t[1]===row[1])]||groups[row[0]]
            }
            function shown(row){
                if(row[1]==="gamepadMappings")return tx("편집")
                let v=value(row),i=catalog.findIndex(t=>t[1]===row[1])
                if(v===undefined||v===null)v=(local&&row[4]?doc.defaults?.[row[1]]:undefined)??initial[i]??false
                return labelFor(row,v)
            }
            property var catalog:[[0,"resolution",tx("해상도"),["1280x720","1920x1080","2560x1440","3840x2160"],true],[0,"fps",tx("프레임 속도"),["24","30","60","90","120","144"],true],[0,"bitrate",tx("비트레이트 (kbps)"),["8000","15000","20000","30000","50000","100000"],true],[0,"video-codec",tx("비디오 코덱"),["auto","H.264","HEVC","AV1"],true],[0,"video-decoder",tx("비디오 디코더"),["auto","hardware","software"],true],[0,"video-fit",tx("화면 맞춤"),["auto","contain","cover","stretch"],true],[0,"hdr",tx("HDR 출력"),["true","false"],true],[0,"yuv444",tx("전체 색차 해상도 (4:4:4)"),["true","false"],true],[0,"vsync",tx("수직 동기화"),["true","false"],true],[0,"frame-pacing",tx("프레임 간격 조정"),["true","false"],true],[0,"host-display-changes",tx("호스트 화면 변경 허용"),["true","false"],true],[0,"keep-awake",tx("디스플레이 켜기 유지"),["true","false"],true],[0,"performance-overlay",tx("스트리밍 통계"),["true","false"],true],[1,"audio-config",tx("스피커 구성"),["stereo","5.1","7.1"],true],[1,"audio-on-host",tx("호스트에서도 소리 재생"),["true","false"],true],[2,"mouse-buttons-swap",tx("좌우 버튼 교환"),["true","false"],true],[2,"reverse-scroll-direction",tx("스크롤 방향 반전"),["true","false"],true],[3,"packet-size",tx("패킷 크기 (바이트)"),["512","1024","1200","1392"],true],[1,"audioPolicy",tx("오디오 대상"),["selected","all","muted"],false],[1,"muteInBackground",tx("백그라운드 음소거"),[true,false],false],[2,"absoluteMouseMode",tx("절대 마우스 좌표"),[true,false],false],[2,"holdTargetWhileKeysDown",tx("키를 누르는 동안 입력 대상 고정"),[true,false],false],[2,"focusFollowsMouse",tx("전체 화면에서 마우스로 포커스 이동"),[true,false],false],[2,"touchTrackpad",tx("터치 입력 방식"),[false,true],false],[2,"systemKeys",tx("시스템 단축키"),["remote","fullscreen","local"],false],[2,"hostKey",tx("관리 단축키"),["F1","F2","F3","F4","F5","F6","F7","F8","F9","F10","F11","F12","F13","F14","F15","F16","F17","F18","F19","F20","F21","F22","F23","F24"],false],[2,"controllerInput",tx("컨트롤러 입력"),[true,false],false],[2,"forceGamepad",tx("게임패드 연결 유지"),[true,false],false],[2,"swapGamepadButtons",tx("게임패드 버튼 교환"),[true,false],false],[2,"gamepadMouse",tx("게임패드 마우스"),[true,false],false],[2,"backgroundGamepad",tx("백그라운드 게임패드 입력"),[true,false],false],[3,"connectOnOpen",tx("시작할 때 연결"),[true,false],false],[3,"autoReconnect",tx("자동 재연결"),[true,false],false],[3,"reconnectDelaySeconds",tx("재연결 대기 (초)"),[1,2,5,10,30,60],false],[3,"presetKeepConnections",tx("숨긴 화면 연결 유지"),[true,false],false],[3,"discoverOnLan",tx("LAN 자동 검색"),[true,false],false],[3,"discoveryIntervalSeconds",tx("검색 간격 (초)"),[15,30,60,120,300],false],[3,"connectionTimeoutSeconds",tx("연결 제한 시간 (초)"),[1,3,5,8,15,30,60],false],[3,"connectionWarnings",tx("연결 품질 경고"),[true,false],false],[3,"detectBlockedConnections",tx("포트 차단 검사"),[true,false],false],[3,"discoveryTimeoutMs",tx("주소 확인 제한 (ms)"),[200,1000,2000,5000,30000],false],[3,"discoveryRetries",tx("주소 확인 재시도"),[0,1,5,10,30],false],[3,"discoveryRetryMs",tx("준비 대기 (ms)"),[0,1000,5000,10000,60000],false],[3,"processStopTimeoutMs",tx("종료 대기 (ms)"),[100,1000,5000,10000,60000],false],[4,"launchWindow",tx("시작 창"),["windowed","borderless","maximized","fullscreen"],false],[4,"reducedMotion",tx("동작 줄이기"),[true,false],false],[4,"language",tx("언어"),["system","English","Français","简体中文","Deutsch","Norwegian Bokmål","русский","Español","日本語","Tiếng Việt","ภาษาไทย","한국어","Magyar","Nederlands","Svenska","Türkçe","Українська","繁體中文","Português","Português do Brasil","Ελληνικά","Italiano","हिन्दी, हिंदी","Język polski","Čeština","עִבְרִית","کرمانجیی خواروو","Lietuvių kalba","Eesti","Български","Esperanto","தமிழ்"],false],[4,"configurationWarnings",tx("설정 경고"),[true,false],false],[4,"quitAppAfter",tx("연결 해제 시 앱 종료"),[true,false],false],[4,"richPresence",tx("Discord 상태 표시"),[true,false],false],[4,"unlockBitrate",tx("비트레이트 제한 해제"),[true,false],false],[3,"discoverLoopbackOnly",tx("이 PC에서만 검색"),[true,false],false],[2,"clipboardSync",tx("텍스트 클립보드 자동 공유"),[true,false],false],[2,"gamepadMappings",tx("게임패드 버튼 매핑"),[],false]]
            property var groups:[tx("영상"),tx("오디오"),tx("입력 장치"),tx("네트워크"),tx("작업 공간")]
            function value(row){return row[4]?(local?pane(chosen).overrides:doc.defaults)?.[row[1]]:doc[row[1]]}
            function labelFor(row,v){if(row[1]==="touchTrackpad"&&v!==null&&v!==undefined)return v===true?tx("터치패드 모드"):tx("멀티터치 직접 전달");return label(v)}
            function label(v){let names={auto:tx("자동"),hardware:tx("하드웨어"),software:tx("소프트웨어"),contain:tx("원본 비율"),cover:tx("꽉 채우기 (가장자리 잘림)"),stretch:tx("늘이기"),stereo:tx("스테레오"),system:tx("시스템"),all:tx("전체"),selected:tx("선택 화면"),muted:tx("음소거"),windowed:tx("창 모드"),fullscreen:tx("전체 화면"),local:tx("이 PC"),remote:tx("원격 PC")};if(names[v])return names[v];return v===undefined||v===null?tx("기본값"):String(v)==="true"?tx("켜기"):String(v)==="false"?tx("끄기"):String(v)}
            // Match the stream engine's locked limit for both defaults and pane overrides.
            readonly property int bitrateLimit:150000
            function choicesFor(row){
                if(row[1]!=="bitrate")return row[3]
                let rates=row[3].concat(String(bitrateLimit))
                return doc.unlockBitrate===true?rates.concat("200000","300000"):rates
            }
            function apply(row,value){
                if(row[1]==="absoluteMouseMode"&&capturedId)bridge.unlock()
                let d=clone(),obj=d
                if(row[4]){
                    if(local){let p=pane(chosen,d);p.overrides=p.overrides||{};obj=p.overrides}
                    else {d.defaults=d.defaults||{};obj=d.defaults}
                }
                if(value===null)delete obj[row[1]]
                else obj[row[1]]=value
                if(row[1]==="unlockBitrate"&&value!==true){
                    for(let opts of [d.defaults,...(d.panes||[]).map(p=>p.overrides)]){
                        if(Number(opts?.bitrate)>bitrateLimit)opts.bitrate=String(bitrateLimit)
                    }
                }
                if(save(d)&&!message)settings.savedNote=true
            }
            T{visible:!compactSettings;anchors.left:parent.left;anchors.leftMargin:154;y:12;width:220;elide:Text.ElideRight;text:settings.failedSessions.length?shortName(settings.failedSessions[0].id)+" · "+tx("연결 종료"):settings.savedNote?tx("저장됨"):"";color:settings.failedSessions.length?errorInk:accent;font.pixelSize:14}
            T{x:0;y:366;width:202;height:Math.max(0,parent.height-y);visible:!compactSettings&&!!settings.failedSessions.length;wrapMode:Text.WrapAnywhere;color:errorInk;font.pixelSize:14;elide:Text.ElideRight;text:settings.failedSessions.map(s=>shortName(s.id)+" · "+s.status).join("\n")}
            T{anchors.left:parent.left;visible:!compactSettings;text:tx("설정");font.pixelSize:32;font.weight:720}
            Row{visible:!compactSettings;anchors.right:parent.right;spacing:2*unit
                Btn{label:tx("공통");active:!settings.local;onTap:settings.local=false}
                Btn{label:tx("화면 ")+numberAt(chosen);active:settings.local;onTap:settings.local=true}
                Search{id:find;symbol:"search";hint:tx("설정 검색")}
            }
            Row{visible:compactSettings;spacing:4
                Btn{glyph:"left";accessibilityLabel:tx("뒤로");onTap:page=0}
                Btn{label:settings.local?tx("화면 ")+numberAt(chosen):tx("공통");outlined:true;onTap:{settings.local=!settings.local;settings.category=0}}
                Btn{label:settings.groups[settings.category]+"  ▾";active:true;onTap:categories.open()}
                Btn{glyph:"search";accessibilityLabel:tx("설정 검색");onTap:compactSearch.open()}
            }
            Popup{id:categories;modal:true;focus:true;width:224;height:Math.min(bridge.portable?300:256,settings.height);padding:8
                anchors.centerIn:parent;background:Rectangle{color:panel;radius:12;border.color:outline}
                Column{spacing:4;Repeater{model:settings.groups
                    Btn{width:204;visible:!settings.local||index<4;label:modelData;active:settings.category===index;onTap:{find.query="";settings.category=index;categories.close()}}
                }Btn{visible:!!bridge.portable;width:204;label:tx("포터블 버전 안내");onTap:{categories.close();showPortable()}}}
            }
            Popup{id:compactSearch;modal:true;focus:true;width:348;height:92;anchors.centerIn:parent
                background:Rectangle{color:panel;radius:12;border.color:outline}
                onOpened:{mini.query=find.query;mini.takeFocus()}
                Search{id:mini;symbol:"search";hint:tx("설정 검색");onAccepted:{find.query=query;compactSearch.close()}}
            }
            Column{anchors.left:parent.left;visible:!compactSettings;y:82;spacing:8
                Repeater{model:settings.groups
                    Btn{width:184;visible:!settings.local||index<4;label:modelData;active:settings.category===index&&!find.query;onTap:{find.query="";settings.category=index}}
                }
            }
            Btn{objectName:"portableInfo";visible:!!bridge.portable&&!compactSettings&&!settings.failedSessions.length;x:0;y:448;width:184;label:tx("포터블 버전 안내");outlined:true;onTap:showPortable()}
            T{visible:!compactSettings&&!settings.failedSessions.length;x:0;y:366;width:202
                wrapMode:Text.WrapAnywhere;color:muted;font.pixelSize:14
                text:"Selene · "+(directMode?"Direct":"Default")+"\n"+buildId}
            ListView{id:options;LayoutMirroring.enabled:false;LayoutMirroring.childrenInherit:true;x:compactSettings||rtl?0:212;y:compactSettings?56:76;width:parent.width-(compactSettings?0:212);height:parent.height-y;clip:true;spacing:2*unit;cacheBuffer:5000
                function followScroll(){
                    if(!visible||picker.visible)return
                    let focusItem=Window.window.activeFocusItem
                    if(!focusItem||focusItem.parent?.parent!==contentItem)return
                    let top=focusItem.parent.y-contentY
                    if(top>=0&&top+focusItem.height<=height)return
                    let i=indexAt(1,contentY+(top<0?0:height-1))
                    if(i<0)i=indexAt(1,contentY+(top<0?spacing+1:height-spacing-1))
                    let next=itemAtIndex(i)
                    if(next&&next.y<contentY)next=itemAtIndex(i+1)
                    else if(next&&next.y+next.height>contentY+height)next=itemAtIndex(i-1)
                    if(next){following=true;next.focusRow();following=false}
                }
                property bool following:false
                onContentYChanged:followScroll()
                ScrollBar.vertical:Rail{}
                model:settings.catalog.filter(r=>(!settings.local||r[4])&&(find.query?(r[2]+" "+r[1]).toLowerCase().includes(find.query.toLowerCase()):r[0]===settings.category))
                onModelChanged:positionViewAtBeginning()
                delegate:Rectangle{
                    LayoutMirroring.enabled:app.rtl;LayoutMirroring.childrenInherit:true;width:options.width-44;height:compactSettings?104:68;radius:9;color:opt.containsMouse?hoverFill:panel
                    T{anchors.left:parent.left;anchors.leftMargin:18;y:compactSettings?8:13;width:parent.width-(compactSettings?26:220);elide:Text.ElideRight;text:modelData[2];font.weight:650}
                    T{anchors.left:parent.left;anchors.leftMargin:18;y:compactSettings?36:39;width:parent.width-(compactSettings?26:216);elide:Text.ElideRight;color:muted;font.pixelSize:14;text:settings.effect(modelData)+"   ·   "+(settings.value(modelData)!=null?(settings.local?tx("화면별 지정"):tx("공통 지정")):settings.local?tx("공통값 사용"):tx("기본 설정"))}
                    T{anchors.right:parent.right;anchors.rightMargin:44;y:compactSettings?68:22;color:accent;width:compactSettings?parent.width-62:154;horizontalAlignment:compactSettings?Text.AlignLeft:Text.AlignRight;elide:Text.ElideRight;text:settings.shown(modelData)}
                    Icon{glyph:"down";anchors.right:parent.right;anchors.rightMargin:16;y:compactSettings?68:24;tone:1}
                    function focusRow(){opt.forceActiveFocus()}
                    Hit{id:opt;Accessible.expandable:true;Accessible.expanded:picker.visible&&picker.owner===opt;Accessible.description:Accessible.expanded?tx("선택 목록 열림"):tx("선택 목록 닫힘");objectName:modelData[2]+" · "+settings.shown(modelData);onActiveFocusChanged:if(activeFocus&&!options.following)options.positionViewAtIndex(index,ListView.Contain)
                        onClicked:{if(modelData[1]==="gamepadMappings"){mappingDialog.owner=opt;mappingDialog.openEditor()}else{picker.row=modelData;picker.owner=opt;picker.open()}}
                    }
                }
                T{visible:!options.count;text:tx("일치하는 설정이 없습니다");color:muted;y:16}
            }
            Dialog{id:picker;title:picker.row[2]+tx(" 선택");header:Item{implicitHeight:28;T{x:16;y:7;font.pixelSize:15;color:buttonInk;text:picker.title}}modal:true;focus:true;anchors.centerIn:parent;width:320;height:Math.min(settings.height,choices.contentHeight+56);padding:12
                property var row:[0,"","",[],false]
                property var owner:null
                background:Rectangle{color:menuSurface;border.color:menuEdge;radius:12}
                onOpened:{picker.contentItem.parent.Accessible.name=picker.title;choices.currentIndex=Math.max(0,choices.model.indexOf(settings.value(row)));choices.forceActiveFocus()}
                onClosed:if(owner)owner.forceActiveFocus()
                contentItem:ListView{id:choices;clip:true;model:[null].concat(settings.choicesFor(picker.row))
                    function choose(i){settings.apply(picker.row,model[i]);picker.close()}
                    Keys.onReturnPressed:choose(currentIndex)
                    Keys.onEnterPressed:choose(currentIndex)
                    Keys.onTabPressed:incrementCurrentIndex()
                    Keys.onBacktabPressed:decrementCurrentIndex()
                    delegate:Rectangle{height:46;width:choices.width;radius:8;Accessible.role:Accessible.ListItem;Accessible.pressed:choiceHit.pressed;Accessible.name:settings.labelFor(picker.row,modelData);Accessible.selected:choices.currentIndex===index;Accessible.onPressAction:choices.choose(index);color:choices.currentIndex===index?lime:"transparent"
                        T{anchors.centerIn:parent;width:parent.width-18;horizontalAlignment:Text.AlignHCenter;elide:Text.ElideRight;text:settings.labelFor(picker.row,modelData);color:choices.currentIndex===index?ink:buttonInk}
                        T{x:10;y:10;visible:modelData===(settings.value(picker.row)??null);text:"✓";color:choices.currentIndex===index?ink:accent}
                        MouseArea{id:choiceHit;anchors.fill:parent;hoverEnabled:true;onClicked:choices.choose(index)}
                        Rectangle{anchors.fill:parent;radius:8;color:choiceHit.pressed?pressedFill:"transparent"}
                    }
                }
            }
            Dialog{id:mappingDialog;objectName:"gamepadMappingDialog";modal:true;focus:true;anchors.centerIn:parent
                width:Math.min(720,settings.width-24);height:Math.min(640,settings.height-24);padding:18
                property var owner:null
                property string selectedGuid:""
                property int selectedId:0
                property string selectedName:""
                property var draftBindings:({})
                property string statusNote:""
                property string activeCaptureControl:""
                property var controlRows:[
                    ["a","A / ×"],["b","B / ○"],["x","X / □"],["y","Y / △"],
                    ["leftshoulder","LB / L1"],["rightshoulder","RB / R1"],["lefttrigger","LT / L2"],["righttrigger","RT / R2"],
                    ["back","Back / Create / -"],["start","Start / Options / +"],["guide","Guide / PS / Home"],
                    ["leftstick","L3"],["rightstick","R3"],
                    ["dpup",tx("십자키 위")],["dpdown",tx("십자키 아래")],["dpleft",tx("십자키 왼쪽")],["dpright",tx("십자키 오른쪽")],
                    ["leftx",tx("왼쪽 스틱 X")],["lefty",tx("왼쪽 스틱 Y")],["rightx",tx("오른쪽 스틱 X")],["righty",tx("오른쪽 스틱 Y")],
                    ["misc1",tx("공유 / 캡처")],["paddle1",tx("패들 1")],["paddle2",tx("패들 2")],["paddle3",tx("패들 3")],["paddle4",tx("패들 4")],["touchpad",tx("터치패드 클릭")]
                ]
                function padEntries(){
                    let list=[],seen={}
                    for(let p of (engineState.gamepads||[])){
                        if(!p.guid||seen[p.guid])continue
                        seen[p.guid]=true
                        list.push({guid:p.guid,id:p.id,name:p.name||tx("게임패드"),connected:true,mapped:!!p.mapped,custom:!!(doc.gamepadMappings&&doc.gamepadMappings[p.guid]),bindings:p.bindings||{}})
                    }
                    let saved=doc.gamepadMappings||{}
                    for(let g of Object.keys(saved)){
                        if(seen[g])continue
                        let parts=String(saved[g]).split(",")
                        let map={}
                        for(let item of parts.slice(2)){let kv=item.split(":");if(kv.length===2&&kv[0]!=="platform")map[kv[0]]=kv[1]}
                        list.push({guid:g,id:0,name:parts[1]||tx("저장된 게임패드"),connected:false,mapped:true,custom:true,bindings:map})
                    }
                    return list
                }
                function selectPad(entry){
                    if(activeCaptureControl){call("gamepadCaptureCancel");activeCaptureControl=""}
                    if(!entry){selectedGuid="";selectedId=0;selectedName="";draftBindings={};return}
                    selectedGuid=entry.guid;selectedId=entry.id||0;selectedName=entry.name||tx("게임패드")
                    draftBindings=JSON.parse(JSON.stringify(entry.bindings||{}))
                    statusNote=""
                }
                function openEditor(){
                    let entries=padEntries()
                    let current=entries.find(e=>e.guid===selectedGuid)||entries[0]||null
                    selectPad(current)
                    open()
                }
                function saveMapping(){
                    if(!selectedGuid)return
                    let res=call("gamepadMappingFormat",{guid:selectedGuid,name:selectedName,bindings:draftBindings})
                    if(!res.ok){statusNote=res.error||tx("매핑을 저장하지 못했습니다");return}
                    let d=clone();d.gamepadMappings=Object.assign({},d.gamepadMappings||{})
                    d.gamepadMappings[res.guid]=res.mapping
                    if(save(d)){statusNote=tx("저장됨");settings.savedNote=true}
                }
                function resetMapping(){
                    if(!selectedGuid)return
                    let d=clone()
                    if(d.gamepadMappings){delete d.gamepadMappings[selectedGuid];if(!Object.keys(d.gamepadMappings).length)delete d.gamepadMappings}
                    if(save(d)){
                        statusNote=tx("기본 매핑으로 초기화했습니다")
                        let fresh=padEntries().find(e=>e.guid===selectedGuid)
                        if(fresh)draftBindings=JSON.parse(JSON.stringify(fresh.bindings||{}))
                        else selectPad(padEntries()[0]||null)
                    }
                }
                function startCapture(ctrl){
                    if(!selectedId){statusNote=tx("연결된 패드에서만 눌러서 지정할 수 있습니다");return}
                    activeCaptureControl=ctrl
                    let res=call("gamepadCaptureStart",{id:selectedId,control:ctrl})
                    if(res.ok){statusNote=tx("패드에서 원하는 버튼이나 스틱을 누르세요…");consumeCapture()}
                    else{activeCaptureControl="";statusNote=res.error||tx("입력을 시작하지 못했습니다")}
                }
                function importFromFile(){
                    let res=call("gamepadMappingImportFile",{path:mappingFilePath.query})
                    if(!res.ok){statusNote=res.error||tx("가져오기에 실패했습니다");return}
                    let d=clone();d.gamepadMappings=Object.assign({},d.gamepadMappings||{},res.mappings||{})
                    if(save(d)){statusNote=tx("매핑을 가져왔습니다")+" ("+res.count+")";selectPad(padEntries().find(e=>e.guid===selectedGuid)||padEntries()[0]||null)}
                }
                function importFromText(){
                    let res=call("gamepadMappingParse",{text:mappingPasteInput.query})
                    if(!res.ok){statusNote=res.error||tx("매핑 형식을 확인하세요");return}
                    let d=clone();d.gamepadMappings=Object.assign({},d.gamepadMappings||{},res.mappings||{})
                    if(save(d)){mappingPasteInput.query="";statusNote=tx("매핑을 가져왔습니다")+" ("+res.count+")";selectPad(padEntries().find(e=>e.guid===selectedGuid)||padEntries()[0]||null)}
                }
                function exportToFile(){
                    let toExport={}
                    if(selectedGuid&&Object.keys(draftBindings).length){
                        let fmt=call("gamepadMappingFormat",{guid:selectedGuid,name:selectedName,bindings:draftBindings})
                        if(fmt.ok)toExport[fmt.guid]=fmt.mapping
                    }
                    Object.assign(toExport,doc.gamepadMappings||{})
                    if(!Object.keys(toExport).length){statusNote=tx("내보낼 매핑이 없습니다");return}
                    let res=call("gamepadMappingExportFile",{path:mappingFilePath.query,mappings:toExport})
                    statusNote=res.ok?(tx("내보내기를 마쳤습니다")+" ("+res.count+")"):(res.error||tx("내보내기에 실패했습니다"))
                }
                function consumeCapture(){
                    if(!visible||!activeCaptureControl)return
                    let cap=engineState.mappingCapture
                    if(!cap)return
                    if(cap.status==="captured"&&cap.control===activeCaptureControl&&cap.token){
                        let next=Object.assign({},draftBindings)
                        next[cap.control]=cap.token
                        draftBindings=next
                        activeCaptureControl=""
                        statusNote=tx("입력을 지정했습니다")+": "+cap.token
                        call("gamepadCaptureCancel")
                    }else if(cap.status==="timeout"||cap.status==="error"){
                        activeCaptureControl=""
                        statusNote=cap.error||tx("입력 대기 시간이 지났습니다")
                    }
                }
                onClosed:{if(activeCaptureControl){call("gamepadCaptureCancel");activeCaptureControl=""}if(owner)owner.forceActiveFocus()}
                background:Rectangle{color:panel;border.color:outline;radius:14}
                contentItem:Column{spacing:10
                    Row{width:parent.width;spacing:8
                        T{text:tx("게임패드 버튼 매핑");font.pixelSize:20;font.weight:700;width:parent.width-100;elide:Text.ElideRight}
                        Btn{label:tx("닫기");onTap:mappingDialog.close()}
                    }
                    Row{width:parent.width;spacing:6;visible:mappingDialog.padEntries().length>0
                        Repeater{model:mappingDialog.padEntries()
                            Btn{label:modelData.name+(modelData.custom?" ★":"");active:mappingDialog.selectedGuid===modelData.guid;onTap:mappingDialog.selectPad(modelData)}
                        }
                    }
                    T{visible:mappingDialog.padEntries().length===0;color:muted;text:tx("연결된 패드가 없습니다. 패드를 연결하거나 아래에서 SDL 매핑을 가져오세요.");wrapMode:Text.WordWrap;width:parent.width}
                    Row{width:parent.width;spacing:10;visible:!!mappingDialog.selectedGuid
                        T{color:muted;font.pixelSize:12;text:"GUID: "+mappingDialog.selectedGuid;elide:Text.ElideRight;width:parent.width-120}
                        T{color:accent;font.pixelSize:12;text:(doc.gamepadMappings&&doc.gamepadMappings[mappingDialog.selectedGuid])?tx("사용자 지정"):tx("기본값")}
                    }
                    Rectangle{width:parent.width;height:34;radius:8;color:hoverFill;visible:!!mappingDialog.activeCaptureControl
                        Row{anchors.fill:parent;anchors.margins:6;spacing:8
                            T{text:tx("패드에서 원하는 버튼이나 스틱을 누르세요…");color:accent;anchors.verticalCenter:parent.verticalCenter}
                            Btn{label:tx("취소");onTap:{call("gamepadCaptureCancel");mappingDialog.activeCaptureControl="";mappingDialog.statusNote=""}}
                        }
                    }
                    ListView{id:mappingControls;width:parent.width;height:Math.max(160,mappingDialog.height-280);clip:true;spacing:4;visible:!!mappingDialog.selectedGuid
                        ScrollBar.vertical:Rail{}
                        model:mappingDialog.controlRows
                        delegate:Rectangle{width:mappingControls.width-14;height:40;radius:7;color:menuSurface
                            T{x:12;anchors.verticalCenter:parent.verticalCenter;width:190;elide:Text.ElideRight;text:modelData[1];font.weight:600}
                            T{x:210;anchors.verticalCenter:parent.verticalCenter;width:120;elide:Text.ElideRight;color:mappingDialog.draftBindings[modelData[0]]?accent:muted;text:mappingDialog.draftBindings[modelData[0]]||tx("미지정")}
                            Row{anchors.right:parent.right;anchors.rightMargin:8;anchors.verticalCenter:parent.verticalCenter;spacing:6
                                Btn{label:tx("변경");enabled:mappingDialog.selectedId>0&&!mappingDialog.activeCaptureControl;onTap:mappingDialog.startCapture(modelData[0])}
                                Btn{label:tx("해제");outlined:true;enabled:!!mappingDialog.draftBindings[modelData[0]];onTap:{let next=Object.assign({},mappingDialog.draftBindings);delete next[modelData[0]];mappingDialog.draftBindings=next}}
                            }
                        }
                    }
                    Row{width:parent.width;spacing:8
                        Search{id:mappingFilePath;objectName:"mappingFilePath";width:Math.max(180,parent.width-240);hint:tx("매핑 파일 경로 (.txt)")}
                        Btn{label:tx("가져오기");outlined:true;onTap:mappingDialog.importFromFile()}
                        Btn{label:tx("내보내기");outlined:true;onTap:mappingDialog.exportToFile()}
                    }
                    Row{width:parent.width;spacing:8
                        Search{id:mappingPasteInput;width:Math.max(180,parent.width-130);hint:tx("SDL 매핑 문자열 붙여넣기")}
                        Btn{label:tx("추가");outlined:true;onTap:mappingDialog.importFromText()}
                    }
                    Row{width:parent.width;spacing:8
                        T{text:mappingDialog.statusNote;color:accent;font.pixelSize:13;width:Math.max(120,parent.width-210);elide:Text.ElideRight;anchors.verticalCenter:parent.verticalCenter}
                        Btn{label:tx("초기화");outlined:true;enabled:!!mappingDialog.selectedGuid;onTap:mappingDialog.resetMapping()}
                        Btn{label:tx("저장");primary:true;enabled:!!mappingDialog.selectedGuid;onTap:mappingDialog.saveMapping()}
                    }
                }
            }
        }
    }
    function step(dir){let i=cells.findIndex(c=>c.id===chosen);select(cells[(i+dir+cells.length)%cells.length].id)}
    Dialog{
        id:pairRetry;objectName:"pairRetry";modal:true;focus:true;anchors.centerIn:parent
        property string target:""
        property bool previous:false
        readonly property string heading:tx("새 페어링 요청을 시작할까요?")
        readonly property string explanation:tx("이전 페어링 요청이 호스트에 남아 있을 수 있습니다. 호스트에서 이전 요청을 취소하거나 만료된 것을 확인한 뒤 새 요청을 시작하세요.")
        implicitWidth:Math.min(552,app.width-48);width:implicitWidth
        height:Math.max(280,retryBody.implicitHeight+136);padding:24
        closePolicy:Popup.CloseOnEscape
        background:Rectangle{color:panel;radius:16;border.color:outline}
        onOpened:{
            contentItem.parent.Accessible.name=heading
            retryDismiss.takeFocus()
        }
        onClosed:{
            let same=page===6&&target===address
            previous=false;target=""
            if(same)pairBtn.takeFocus()
        }
        contentItem:FocusScope{
            Keys.onBackPressed:pairRetry.close()
            Column{
                id:retryBody;width:parent.width;spacing:12
                T{width:parent.width;text:pairRetry.heading;font.weight:700;font.pixelSize:22;wrapMode:Text.Wrap}
                T{width:parent.width;text:"\u2066"+pairRetry.target+"\u2069";elide:Text.ElideMiddle;color:accent;Accessible.name:pairRetry.target}
                T{objectName:"retryExplanation";width:parent.width;text:pairRetry.explanation;wrapMode:Text.Wrap;lineHeight:1.2;Accessible.role:Accessible.StaticText;Accessible.name:text}
            }
            Row{
                anchors.bottom:parent.bottom;anchors.right:parent.right;spacing:12
                Btn{id:retryDismiss;objectName:"retryDismiss";label:tx("취소");outlined:true;repeatKeys:false;onTap:pairRetry.close()}
                Btn{id:retryStart;objectName:"retryStart";primary:true;repeatKeys:false;label:tx("새 요청 시작")
                    enabled:pairRetry.opened&&pairRetry.previous&&page===6&&pairRetry.target===address&&!pairBusy
                    onTap:{
                        if(!enabled)return
                        let target=pairRetry.target, previous=pairRetry.previous
                        pairRetry.close()
                        sendPair(target,previous)
                    }
                }
            }
        }
    }
    // A recovery check is read-only. A retry always starts a new request, without the old approval.
    Dialog{
        id:recovery;modal:true;focus:true;anchors.centerIn:parent
        width:600;height:348;padding:24
        property var target:null
        property string reason:""
        property string failureKind:""
        property bool verifiedHost:false
        property string observed:""
        readonly property bool checking:!!launchRequest?.verifying
        readonly property string heading:verifiedHost?tx("인증을 확인했습니다"):
            failureKind==="identity_unavailable"?tx("이 기기의 인증 정보를 열 수 없습니다"):
            failureKind==="authentication_failed"?tx("PC 인증에 실패했습니다"):
            failureKind==="quit_unconfirmed"?tx("앱 종료를 확인하지 못했습니다"):
            failureKind==="quit_denied"?tx("호스트가 앱 종료를 거절했습니다"):
            failureKind==="target_changed"?tx("호스트의 실행 앱이 바뀌었습니다"):
            tx("앱 요청을 완료하지 못했습니다")
        function failed(t,op,r){
            target=t;reason=r.error||tx("요청을 완료하지 못했습니다")
            failureKind=r.errorCode||"response_unknown"
            verifiedHost=false;observed=""
            if(!visible)open()
            else checkButton.takeFocus()
        }
        function verify(){
            if(!launchValid(target)){close();return}
            let t=clone(target)
            t.verifying=true;t.approved=false
            launchStep(t,"apps")
        }
        function verified(t,r){
            if(!visible||!launchValid(t)){close();return}
            if(!r.apps.some(a=>a.id===t.id&&a.name===t.name)){
                close();warn(tx("앱 실행 상태가 변경됐습니다. 목록을 다시 확인하세요."));return
            }
            verifiedHost=true
            observed=r.current>0?(r.apps.find(a=>a.id===r.current)?.name||String(r.current)):tx("호스트 상태 미확인")
            checkButton.takeFocus()
        }
        function retry(){
            let t=target
            close()
            if(launchValid(t))startApp({id:t.id,name:t.name})
        }
        onOpened:{contentItem.parent.Accessible.name=heading;dismissRecovery.takeFocus()}
        onHeadingChanged:if(visible)contentItem.parent.Accessible.name=heading
        onClosed:{if(launchRequest?.verifying){launchRequest=null;pending=""}target=null}
        background:Rectangle{color:panel;border.color:outline;radius:16}
        contentItem:Item{
            Column{width:parent.width;spacing:12
                T{width:parent.width;text:recovery.heading;font.weight:700;font.pixelSize:22;wrapMode:Text.Wrap}
                T{width:parent.width;elide:Text.ElideMiddle;color:muted;text:(recovery.target?.address||"")+"    ·    "+(recovery.target?.name||"")}
                T{width:parent.width;wrapMode:Text.Wrap;text:tx("이 클라이언트는 칸 배정을 바꾸거나 새 앱을 시작하지 않았습니다.")}
                T{width:parent.width;wrapMode:Text.Wrap;color:accent;text:recovery.verifiedHost?tx("호스트 보고")+"   "+recovery.observed:tx("현재 원격 앱 상태는 확인되지 않았습니다.")}
                T{width:parent.width;wrapMode:Text.Wrap;color:muted;text:recovery.verifiedHost?tx("다시 시도하면 앱 상태를 새로 확인합니다."):
                    recovery.failureKind==="quit_denied"?tx("호스트에서 종료 권한을 확인한 뒤 다시 시도하세요."):
                    recovery.failureKind==="identity_unavailable"?tx("이 기기의 인증 폴더와 읽기 권한을 확인하세요."):
                    tx("연결과 페어링 정보를 확인한 뒤 인증을 다시 확인하세요.")}
            }
            Btn{anchors.left:parent.left;anchors.bottom:parent.bottom;label:tx("기술 상세");outlined:true;onTap:{technical.reason=recovery.failureKind+"\n"+recovery.reason;technical.open()}}
            Row{anchors.right:parent.right;anchors.bottom:parent.bottom;spacing:12
                Btn{id:dismissRecovery;label:tx("닫기");outlined:true;onTap:recovery.close()}
                Btn{id:checkButton;label:recovery.checking?tx("응답 대기 중…"):recovery.verifiedHost?tx("다시 시도"):tx("인증 확인")
                    primary:true;enabled:!recovery.checking
                    onTap:if(recovery.verifiedHost)recovery.retry();else recovery.verify()
                }
            }
        }
    }
    property string newProfilePath:""
    Files.FileDialog{
        id:shareOpen;title:tx("보낼 파일");fileMode:Files.FileDialog.OpenFiles
        onAccepted:share("send",{paths:selectedFiles.map(u=>bridge.localPath(u,false)).filter(p=>!!p)})
    }
    Files.FileDialog{
        // Receiving always asks where to save; an existing file is never replaced.
        id:saveTarget;title:tx("받은 파일 저장");fileMode:Files.FileDialog.SaveFile
        property string mode:"share"
        property string op:"receive"
        onAccepted:{
            let p=bridge.localPath(selectedFile,true)
            if(!p){warn(tx("저장 위치를 확인하세요"));return}
            if(mode==="share")share("receive",{paths:[p],remote:shareRemote.query.trim()})
            else{localPath.query=p;confirmTransfer(op,op==="moveFrom"?tx("이 PC로 이동"):tx("받기"),false)}
        }
    }
    property string savedLocation:""
    property var transferIntent:null
    function confirmTransfer(op,caption,clipboard){
        transferIntent={id:chosen,generation:session(chosen).generation,clipboard:clipboard}
        dialog.operation=op
        dialog.caption=caption
        confirm("transfer")
    }
    function confirm(op){dialog.action=op;dialog.open()}
    Dialog{id:dialog;anchors.centerIn:parent;modal:true;focus:true;leftPadding:20;rightPadding:20;property string action;property string operation;property string caption
        title:action==="saveAs"?tx("새 파일로 저장하고 저장 위치를 바꿀까요?"):action==="replace"?tx("앱 교체")+" · "+(doc.registeredHosts?.[address]?.name||address):action==="deletePreset"?tx("이 배치를 삭제할까요?"):action==="transfer"?name(chosen)+" · "+caption+tx(" 진행할까요?"):action==="forget"?tx("페어링을 해제할까요?"):action==="remove"?tx("등록된 PC를 삭제할까요?"):tx("실행 중인 앱을 종료할까요?")
        readonly property bool forClipboard:action==="transfer"&&!!transferIntent?.clipboard
        width:action==="replace"?600:forClipboard?560:action==="saveAs"?560:420; height:action==="replace"?356:forClipboard?252:action==="saveAs"?222:164
        background:Rectangle{color:panel;radius:16;border.color:outline}
        header:Item{implicitHeight:62;T{x:20;y:18;text:dialog.title;width:parent.width-40;elide:Text.ElideMiddle;font.weight:700;font.pixelSize:20}}
        footer:Item{implicitHeight:72;Row{anchors.right:parent.right;anchors.rightMargin:20;spacing:12
            Btn{id:cancelAction;label:tx("취소");outlined:true;onTap:dialog.reject()}
            Btn{label:dialog.action!=="replace"?tx("계속"):waitingLaunch?.assignKey?tx("배정 변경"):tx("앱 교체");primary:true;onTap:dialog.accept()}
        }}
        onOpened:{contentItem.parent.Accessible.name=title;if(["replace","saveAs","transfer"].includes(action))cancelAction.takeFocus()}
        contentItem:Column{
        T{visible:dialog.forClipboard||dialog.action==="saveAs";width:dialog.width-40;elide:Text.ElideMiddle;wrapMode:Text.Wrap
            text:dialog.forClipboard?tx("일반 텍스트만 복사합니다. 같은 원격 계정을 사용하는 화면은 클립보드를 공유합니다. 대상과 방향을 확인하세요."):newProfilePath;Accessible.name:text}
            Column{width:parent.width;visible:dialog.action==="replace";spacing:8
            T{visible:dialog.action==="replace";width:parent.width;elide:Text.ElideMiddle;text:waitingLaunch?.address||"";color:muted}
            T{width:parent.width;elide:Text.ElideMiddle;visible:!!waitingLaunch?.localName;text:tx("연결된 칸")+"   "+(waitingLaunch?.localName||"")}
            T{width:parent.width;elide:Text.ElideMiddle;visible:!!waitingLaunch?.priorName;text:tx("저장된 앱")+"   "+(waitingLaunch?.priorName||"")}
            T{width:parent.width;elide:Text.ElideMiddle;visible:!waitingLaunch?.assignKey;text:tx("호스트 보고")+"   "+(waitingLaunch?.runningName||"")}
            T{width:parent.width;elide:Text.ElideMiddle;text:(waitingLaunch?.assignKey?tx("배정"):tx("시작할 앱"))+"   "+(waitingLaunch?.name||"");color:accent}
            Item{height:4;width:1}
            T{width:parent.width;wrapMode:Text.Wrap;font.weight:650;text:waitingLaunch?.assignKey?
                tx("배정을 바꾸면 현재 칸의 연결이 끊길 수 있습니다."):
                tx("앱을 교체하면 기존 앱이 종료될 수 있습니다.")}
            T{width:parent.width;wrapMode:Text.Wrap;color:muted;text:tx("저장하지 않은 작업이 있다면 취소하고 먼저 저장하세요.")}
        }
        }
        onRejected:waitingLaunch=null
        onAccepted:{
            if(action==="saveAs"){
                if(page!==7||pairBusy||pending||editsPending||newProfilePath!==destPath.query.trim())return
                let r=call("saveAs",{path:newProfilePath,doc:doc})
                if(r.ok){doc=r.doc;savedLocation=r.actualPath;destPath.query="";warn(tx("저장 위치를 변경했습니다"))}
            }
            else if(action==="replace")confirmReplacement()
            else if(action==="deletePreset")updatePreset(false,true)
            else if(action==="transfer"){
                let t=transferIntent
                if(page!==7||!t||chosen!==t.id||session(t.id).generation!==t.generation||!session(t.id).ready){warn(tx("세션이 변경됐습니다. 입력을 다시 시작하세요."));return}
                call("transfer",{id:t.id,generation:t.generation,action:operation,path:localPath.query,remote:remotePath.query,text:t.clipboard?"":transferString.query,confirmed:true,clipboard:t.clipboard})
            }
            else if(action==="remove"){let d=clone();delete d.registeredHosts[address];if(save(d)){notePair(address,"");page=2}}
            else if(action==="forget"){if(call("forget",{address:address}).ok){notePair(address,"");detail=""}}
            else request("quitApp")
        }
    }
    component PathCard: Rectangle {
        default property alias content: cardBody.data
        property string title
        width: parent.width; height: cardBody.implicitHeight+28; radius: 12; color: panel; border.color: outline; border.width: 1
        Column{id:cardBody;x:14;y:14;width:parent.width-28;spacing:8
            T{text:title;font.pixelSize:20;font.weight:700}
        }
    }
    Dialog{id:assignDialog;objectName:"assignDialog";anchors.centerIn:parent;width:Math.min(540,app.width-48);padding:20;modal:true;focus:true
        property string pid:""
        property string mode:"web"
        onOpened:{contentItem.parent.Accessible.name=tx("화면 연결");if(mode==="web")dlgWeb.takeFocus();else dlgAddress.takeFocus()}
        onClosed:{dlgWeb.query="";dlgAddress.query="";webError="";addressError=""}
        background:Rectangle{color:panel;border.color:outline;radius:16}
        contentItem:Column{spacing:10
            T{text:tx("화면 ")+numberAt(assignDialog.pid)+tx(" 연결");font.pixelSize:21;font.weight:700}
            T{text:tx("웹 UI 연결");font.weight:650}
            Row{spacing:8
                Search{id:dlgWeb;identifier:true;errorText:webError;hint:tx("웹 주소 (https://…)");symbol:"network";width:parent.parent.width-112;onAccepted:if(assignWeb(assignDialog.pid,query))assignDialog.close()}
                Btn{width:104;label:tx("웹 연결");primary:true;enabled:!!dlgWeb.query.trim();onTap:if(assignWeb(assignDialog.pid,dlgWeb.query))assignDialog.close()}
            }
            T{visible:!!webError;width:parent.width;wrapMode:Text.Wrap;text:webError;color:errorInk;font.pixelSize:14}
            T{text:tx("Sunshine PC 연결");font.weight:650}
            Row{spacing:8
                Search{id:dlgAddress;identifier:true;errorText:addressError;hint:tx("IP 주소 또는 호스트 이름");symbol:"devices";width:parent.parent.width-112;onAccepted:{pairAfterAdd=true;resolveEntry(query,"")}}
                Btn{width:104;label:tx("PC 연결");primary:true;enabled:!!dlgAddress.query.trim()&&!pending;onTap:{pairAfterAdd=true;resolveEntry(dlgAddress.query,"")}}
            }
            T{visible:!!addressError;width:parent.width;wrapMode:Text.Wrap;text:addressError;color:errorInk;font.pixelSize:14}
            Row{spacing:8
                Btn{visible:hosts.length>0;outlined:true;label:tx("등록된 PC에서 선택");onTap:{assignDialog.close();page=2}}
                Btn{label:tx("닫기");onTap:assignDialog.close()}
            }
        }
    }
    Item{visible:welcome;anchors.fill:parent
        Icon{x:32;y:22;glyph:"moon";tone:1;width:34}
        T{x:75;y:20;text:"Selene";font.pixelSize:27;font.weight:720}
        Btn{LayoutMirroring.enabled:false;anchors.right:parent.right;anchors.rightMargin:32;y:16;glyph:"settings";label:tx("설정");onTap:page=4}
        Rectangle{x:32;y:78;width:parent.width-540;height:parent.height-110;clip:true;radius:12;color:panel
            Image{anchors.fill:parent;source:"assets/intro.jpg";fillMode:Image.PreserveAspectCrop}
            Rectangle{anchors.fill:parent;radius:12;gradient:Gradient{GradientStop{position:0.45;color:"#000b1011"}GradientStop{position:0.75;color:"#660b1011"}GradientStop{position:1.0;color:"#cc0b1011"}}}
            T{x:28;width:parent.width-56;anchors.bottom:parent.bottom;anchors.bottomMargin:44;wrapMode:Text.Wrap;color:"white";text:directMode?tx("여러 대의 PC를 한 화면에."):tx("웹과 PC를 한 화면에.");font.pixelSize:29;font.weight:700}
        }
        Column{x:parent.width-448;anchors.verticalCenter:parent.verticalCenter;width:396;spacing:12
            T{text:tx("스튜디오 시작");font.pixelSize:34;font.weight:740}
            T{width:parent.width;wrapMode:Text.Wrap;text:directMode?tx("PC 주소를 입력하거나 같은 네트워크에서 찾으세요."):tx("연결할 대상을 고르세요. 나중에 칸마다 바꿀 수 있습니다.");color:muted;font.pixelSize:15}
            PathCard{objectName:"pathWeb";visible:!directMode;title:tx("웹 UI 연결")
                Row{spacing:8
                    Search{id:firstWeb;identifier:true;errorText:webError;hint:tx("웹 주소 (https://…)");symbol:"network";width:parent.parent.width-112;onAccepted:assignWeb(chosen,query)}
                    Btn{width:104;label:tx("웹 연결");primary:true;enabled:!!firstWeb.query.trim();onTap:assignWeb(chosen,firstWeb.query)}
                }
                T{width:parent.width;elide:Text.ElideRight;text:webError||tx("PC 등록이나 페어링 없이 바로 표시됩니다.");color:webError?errorInk:muted;font.pixelSize:14}
            }
            PathCard{objectName:"pathPc";title:tx("Sunshine PC 연결")
                Row{spacing:8
                    Search{id:firstAddress;identifier:true;errorText:addressError;hint:tx("IP 주소 또는 호스트 이름");symbol:"devices";width:parent.parent.width-112;onAccepted:{pairAfterAdd=!directMode;resolveEntry(query,"")}}
                    Btn{width:104;label:pending==="resolve"?tx("확인 중…"):directMode?tx("주소로 등록"):tx("PC 연결");primary:true;enabled:!!firstAddress.query.trim()&&!pending;onTap:{pairAfterAdd=!directMode;resolveEntry(firstAddress.query,"")}}
                }
                Row{spacing:8
                    T{width:parent.parent.width-128;elide:Text.ElideRight;anchors.verticalCenter:parent.verticalCenter;text:addressError||(directMode?tx("예 · studio.local 또는 192.0.2.14:47989"):tx("연결하면 PC에 입력할 PIN이 표시됩니다."));color:addressError?errorInk:muted;font.pixelSize:14}
                    Btn{width:120;label:tx("LAN 검색");glyph:"network";outlined:true;enabled:!pending;onTap:{page=2;request("scan")}}
                }
            }
            PathCard{objectName:"pathEmpty";visible:!directMode;title:tx("빈 작업공간 시작")
                Row{spacing:8
                    T{width:parent.parent.width-128;wrapMode:Text.Wrap;anchors.verticalCenter:parent.verticalCenter;text:tx("빈 칸에서 웹과 PC를 나중에 고릅니다.");color:muted;font.pixelSize:14}
                    Btn{width:120;label:tx("시작");outlined:true;onTap:startEmpty()}
                }
            }
            T{objectName:"controlsHint";visible:!directMode;width:parent.width;wrapMode:Text.Wrap;lineHeight:1.35;color:muted;font.pixelSize:14;text:tx("마우스를 맨 위로 옮기면 나타나는 ‘메뉴 열기’ 버튼을 클릭해 배치와 소스를 관리하세요. 칸 오른쪽 아래 모서리의 점 여섯 개를 끌면 자리가 바뀌고 경계를 끌면 크기가 바뀝니다. Ctrl+Alt+Space로 메뉴 열기 · F11 전체화면")}
        }
        onVisibleChanged:if(visible)Qt.callLater(()=>(directMode?firstAddress:firstWeb).takeFocus())
    }
    // ---- Stage: continuous content with independent controls ----------------------------------
    Item{id:stageView;objectName:"stageView";anchors.fill:parent;visible:stage||(page===0&&!directMode);z:1
        Rectangle{anchors.fill:parent;color:videoCanvas;visible:stage}
        Repeater{model:stage?stageCells.length:0
            Rectangle{
                id:st
                readonly property var c:stageCells[index]||({id:"",l:0,t:0,r:0,b:0})
                readonly property string pid:c.id
                readonly property bool web:isWeb(pid)
                readonly property bool away:!!detachItems[pid]
                objectName:"stageTile";z:index*2
                x:c.l/dpr;y:c.t/dpr;width:(c.r-c.l)/dpr;height:(c.b-c.t)/dpr
                color:videoCanvas;clip:true
                Video{id:stv;anchors.fill:parent;pid:st.pid;enabled:true;visible:!st.away}
                StreamNotice{parent:stv;streamInfo:stv.s}
                Telemetry{parent:stv;x:8;y:8;streamInfo:stv.s;visible:stv.playing&&!!stv.s.overlay}
                Failure{anchors.fill:parent;stateInfo:stv.s;visible:failedAv1(stv.s)}
                Rectangle{
                    objectName:"emptyChoice"
                    visible:!directMode&&isEmptyPane(st.pid)&&st.width>=216&&st.height>=128
                    anchors.fill:parent;color:videoCanvas
                    Rectangle{
                        anchors.fill:parent;anchors.margins:6;radius:10
                        color:emptyHover.hovered?studioSurfaceHover:studioSurface
                        border.width:1;border.color:chosen===st.pid?"#55bcfa52":emptyHover.hovered?"#2cffffff":studioBorder
                        Behavior on color { ColorAnimation { duration: app.motionFast } }
                        Behavior on border.color { ColorAnimation { duration: app.motionFast } }
                        HoverHandler{id:emptyHover;blocking:false}
                        Rectangle{
                            x:12;y:12;height:28;radius:14;width:emptyBadgeRow.implicitWidth+20
                            color:bright?"#12000000":"#14ffffff";border.width:1;border.color:bright?"#18000000":"#18ffffff"
                            Row{
                                id:emptyBadgeRow;anchors.centerIn:parent;spacing:7
                                Rectangle{width:7;height:7;radius:3.5;color:"#6b737b";anchors.verticalCenter:parent.verticalCenter}
                                T{text:numberAt(st.pid);font.pixelSize:13;font.weight:700;color:chosen===st.pid?accent:buttonInk;anchors.verticalCenter:parent.verticalCenter}
                                T{text:tx("빈 칸");font.pixelSize:13;font.weight:500;color:muted;anchors.verticalCenter:parent.verticalCenter}
                            }
                        }
                        Column{anchors.centerIn:parent;spacing:10;width:parent.width-32
                            T{anchors.horizontalCenter:parent.horizontalCenter;text:tx("빈 칸 ")+numberAt(st.pid);font.pixelSize:17;font.weight:700;color:buttonInk}
                            T{anchors.horizontalCenter:parent.horizontalCenter;text:tx("PC 또는 웹 소스를 연결하세요");font.pixelSize:13;color:muted}
                            Row{anchors.horizontalCenter:parent.horizontalCenter;spacing:8
                                Btn{glyph:"network";label:tx("웹 연결");accessibilityLabel:tx("웹 연결")+" "+numberAt(st.pid);primary:true;onTap:openAssign(st.pid,"web")}
                                Btn{glyph:"devices";label:tx("PC 연결");accessibilityLabel:tx("PC 연결")+" "+numberAt(st.pid);outlined:true;onTap:openAssign(st.pid,"pc")}
                            }
                        }
                    }
                }
                Rectangle{
                    objectName:"detachedNote";visible:st.away;anchors.fill:parent;color:videoCanvas
                    Column{anchors.centerIn:parent;spacing:10;width:parent.width-24
                        T{width:parent.width;horizontalAlignment:Text.AlignHCenter;elide:Text.ElideRight;color:videoHint;text:tx("별도 창에서 표시 중")+"  ·  "+name(st.pid)}
                        Btn{anchors.horizontalCenter:parent.horizontalCenter;primary:true;label:tx("합치기");accessibilityLabel:tx("합치기")+" "+numberAt(st.pid);onTap:mergePane(st.pid)}
                    }
                }
                // A click on a remote screen selects it and starts input; the starting click is not forwarded.
                MouseArea{
                    objectName:"stageHit";anchors.fill:parent;z:3
                    enabled:!st.web&&!st.away&&app.active!==st.pid&&!isEmptyPane(st.pid)&&!failedAv1(stv.s)&&menuKind===""
                    acceptedButtons:Qt.LeftButton
                    onPressed:{
                        select(st.pid)
                        // The engine reports the new selection a poll later; start input as soon as it does, so one click is enough.
                        wantInput=st.pid;wantTimer.n=0;wantTimer.restart()
                    }
                }
            }
        }
    // One live web page per pane. Moving or hiding a tile never reloads it; a detached window adopts the same item.
        Repeater{id:webViews;model:webModel
            WebPressScope{
                id:wd
                required property string pid
                required property string url
                readonly property var g:stage?stageGeom(pid):(page===0&&pid===chosen?studioWebRect():({x:0,y:0,w:0,h:0,shown:false}))
                readonly property Item home:{void detachRev;return detachItems[pid]||stageView}
                readonly property bool away:home!==stageView
                property real lastW:640
                property real lastH:420
                onGChanged:if(g.shown&&g.w>1&&g.h>1){lastW=g.w;lastH=g.h}
                objectName:"webPane:"+pid
                parent:home
                x:away?0:g.x;y:away?0:g.y
                width:away?home.width:(g.shown?g.w:lastW);height:away?home.height:(g.shown?g.h:lastH)
                visible:away||g.shown;z:away?0:(g.z||0)*2+1
                onUrlChanged:if(webLoader.item&&webLoader.item.url.toString()!==url)webLoader.item.url=url
                // The page view overscans one device-independent pixel right/below; the next cell (higher z) covers it.
                Loader{id:webLoader;x:0;y:0;width:wd.width+(wd.away?0:1);height:wd.height+(wd.away?0:1);source:webView;onLoaded:item.url=wd.url}
                readonly property string loadState:webLoader.item?.loadState||""
                function picked(){if(app.active){bridge.unlock();Qt.callLater(()=>{if(webLoader.item)webLoader.item.forceActiveFocus()})}if(!away&&chosen!==pid)select(pid)}
                onPressedHere: picked()
            }
        }
    }
    Instantiator{
        model:detachModel
        delegate:Window{
            id:dw
            required property string pid
            objectName:"detached:"+pid
            visible:true;color:"#0b0e10"
            width:Math.max(480,Math.round(app.width*.6));height:Math.max(320,Math.round(app.height*.6))
            title:"Selene"
            Item{id:dwBody;anchors.fill:parent
                layer.enabled:hdrOf(dw).linear;layer.format:ShaderEffectSource.RGBA16F;layer.effect:HdrOutput{target:dw}
                Video{anchors.fill:parent;pid:dw.pid;enabled:true}
                MouseArea{
                    anchors.fill:parent;z:3;acceptedButtons:Qt.LeftButton
                    enabled:!isWeb(dw.pid)&&app.active!==dw.pid&&!!session(dw.pid).ready&&!failedAv1(session(dw.pid))
                    onPressed:{select(dw.pid);let s=session(dw.pid);if(s.ready)activate({id:dw.pid,generation:s.generation})}
                }
            }
            onClosing:close=>{close.accepted=false;mergePane(pid)}
            Component.onCompleted:{
                let d=Object.assign({},detachItems),w=Object.assign({},detachWins)
                d[pid]=dwBody;w[pid]=dw
                detachItems=d;detachWins=w;detachRev++
                bridge.watch(dw)
            }
        }
    }
    Item{id:edgeZones;objectName:"edgeZones";anchors.fill:parent;z:10
        visible:stage&&menuKind===""&&!capturedId&&!modalOpen&&!seamLayer.dragging
        property string origin:""
        property string targetId:""
        function abort(){origin="";targetId=""}
        onVisibleChanged:if(!visible)abort()
        function track(p){
            let x=p.x*dpr,y=p.y*dpr
            let c=stageCells.find(c=>x>=c.l&&x<c.r&&y>=c.t&&y<c.b)
            targetId=c&&c.id!==origin?c.id:""
        }
        function navigate(pid,key){
            let from=stageCells.find(c=>c.id===(targetId||pid))
            if(!from)return
            let horizontal=key===Qt.Key_Left||key===Qt.Key_Right
            let best=null,overlap=0
            for(let c of stageCells){
                let touches=key===Qt.Key_Left?c.r===from.l:key===Qt.Key_Right?c.l===from.r:
                            key===Qt.Key_Up?c.b===from.t:c.t===from.b
                if(!touches)continue
                let shared=horizontal?Math.min(c.b,from.b)-Math.max(c.t,from.t):
                                      Math.min(c.r,from.r)-Math.max(c.l,from.l)
                if(shared>overlap){best=c;overlap=shared}
            }
            if(!best)return
            if(best.id===pid){abort();return}
            origin=pid;targetId=best.id
        }
        function drop(){
            let a=origin,b=targetId
            abort()
            if(!a||!b||!stageCells.some(c=>c.id===a)||!stageCells.some(c=>c.id===b))return
            sourceId=a;destId=b
            if(!commit()){sourceId="";destId=""}
        }
        DropArea{
            // External files only. Internal pane moves use MouseArea, not Drag, so they never match.
            id:fileDrop;objectName:"fileDrop";anchors.fill:parent;keys:["text/uri-list"]
            function cellAt(p){let x=p.x*dpr,y=p.y*dpr;return stageCells.find(c=>x>=c.l&&x<c.r&&y>=c.t&&y<c.b)}
            onEntered:drag=>{if(!drag.hasUrls){drag.accepted=false;return}app.dropActive=true;app.dropCell=""}
            onPositionChanged:drag=>{app.dropCell=drag.y<56?"*":(cellAt(Qt.point(drag.x,drag.y))?.id||"")}
            onExited:{app.dropActive=false;app.dropCell=""}
            onDropped:drop=>{
                let all=app.dropCell==="*",id=all?"":(cellAt(Qt.point(drop.x,drop.y))?.id||"")
                app.dropActive=false;app.dropCell=""
                if(!drop.hasUrls)return
                drop.accepted=true
                shareDropped(drop.urls,all?connectedIds():id?[id]:[])
            }
        }
        Item{
            opacity:app.dropActive?1:0;visible:opacity>0.01;anchors.fill:parent;enabled:false
            scale:app.dropActive?1.0:0.985;transformOrigin:Item.Center
            Behavior on opacity { NumberAnimation { duration: app.motionFast; easing.type: Easing.OutCubic } }
            Behavior on scale { NumberAnimation { duration: app.motionFast; easing.type: Easing.OutCubic } }
            Repeater{model:app.dropActive?stageCells:[]
                Rectangle{
                    x:modelData.l/dpr+2;y:modelData.t/dpr+2;width:(modelData.r-modelData.l)/dpr-4;height:(modelData.b-modelData.t)/dpr-4
                    radius:10;color:app.dropCell===modelData.id?"#42bcfa52":"#22212729";border.width:2
                    border.color:shareRef(modelData.id)?lime:"#80ffffff"
                    Behavior on color { ColorAnimation { duration: app.motionFast } }
                    T{anchors.centerIn:parent;width:parent.width-20;horizontalAlignment:Text.AlignHCenter;elide:Text.ElideMiddle;font.pixelSize:18;font.weight:700;color:"white"
                        text:numberAt(modelData.id)+" "+name(modelData.id)+(shareRef(modelData.id)?"":" · "+tx("연결 필요"))}
                }
            }
            Rectangle{
                x:12;y:6;width:parent.width-24;height:44;radius:10;color:app.dropCell==="*"?lime:"#ee153846";border.width:2;border.color:lime
                Behavior on color { ColorAnimation { duration: app.motionFast } }
                T{anchors.centerIn:parent;font.pixelSize:17;font.weight:700;color:app.dropCell==="*"?ink:"white";text:tx("전체 연결 칸에 보내기")}
            }
        }
        Repeater{model:edgeZones.visible&&!contentOnly&&stageCells.length>1?stageCells:[]
            delegate:Item{
                id:tileHandle
                required property int index
                required property var modelData
                readonly property string pid:modelData.id
                readonly property bool source:edgeZones.origin===pid
                readonly property bool target:edgeZones.targetId===pid
                x:modelData.l/dpr;y:modelData.t/dpr
                width:(modelData.r-modelData.l)/dpr;height:(modelData.b-modelData.t)/dpr
                Rectangle{
                    anchors.fill:parent;anchors.margins:2
                    visible:tileHandle.source||tileHandle.target
                    color:tileHandle.target?"#42bcfa52":tileHandle.source?"#44212729":"transparent"
                    border.width:3;border.color:tileHandle.source?"white":lime
                }
                MouseArea{
                    id:grip;objectName:"move-"+tileHandle.pid
                    anchors.right:parent.right;anchors.bottom:parent.bottom
                    anchors.margins:5
                    width:Math.min(36,parent.width-10)
                    height:Math.min(36,parent.height-5-(tileHandle.y===0?topEdge.height:5))
                    visible:width>=14&&height>=14
                    hoverEnabled:true;activeFocusOnTab:true
                    Accessible.role:Accessible.Button;Accessible.name:tx("칸 이동")+" "+(tileHandle.index+1)
                    readonly property bool hot:tileHandle.source||(!edgeZones.origin&&(containsMouse||activeFocus))
                    ToolTip.text:tx("칸 이동")
                    ToolTip.delay:650
                    ToolTip.visible:containsMouse&&!edgeZones.origin
                    Rectangle{
                        anchors.centerIn:parent;opacity:grip.hot?1:0.36
                        scale:grip.hot?1.08:1.0
                        Behavior on opacity { NumberAnimation { duration: app.motionFast } }
                        Behavior on scale { NumberAnimation { duration: app.motionFast; easing.type: Easing.OutCubic } }
                        width:Math.min(24,parent.width);height:Math.min(24,parent.height)
                        color:"#dc153846";radius:6
                        border.width:grip.hot?1:0;border.color:"#66bcfa52"
                        Grid{
                            anchors.centerIn:parent;columns:2;spacing:2
                            Repeater{model:6;Rectangle{width:3;height:3;radius:1.5;color:grip.hot?lime:"#c7efff"
                                Behavior on color { ColorAnimation { duration: app.motionFast } }
                            }}
                        }
                    }
                    cursorShape:pressed?Qt.ClosedHandCursor:Qt.OpenHandCursor
                    preventStealing:true
                    property point start
                    function updateDrag(m){
                        let p=mapToItem(edgeZones,m.x,m.y)
                        if(Math.abs(p.x-start.x)+Math.abs(p.y-start.y)<5)edgeZones.targetId=""
                        else edgeZones.track(p)
                    }
                    onPressed:m=>{
                        start=mapToItem(edgeZones,m.x,m.y)
                        edgeZones.origin=tileHandle.pid
                    }
                    onPositionChanged:m=>{if(pressed&&tileHandle.source)updateDrag(m)}
                    onReleased:m=>{if(tileHandle.source){updateDrag(m);edgeZones.drop()}}
                    onCanceled:edgeZones.abort()
                    Keys.onPressed:e=>{
                        if(e.key===Qt.Key_Left||e.key===Qt.Key_Right||e.key===Qt.Key_Up||e.key===Qt.Key_Down){
                            edgeZones.navigate(tileHandle.pid,e.key)
                            e.accepted=true
                        }
                    }
                    Keys.onReturnPressed:edgeZones.drop()
                    Keys.onSpacePressed:edgeZones.drop()
                    onActiveFocusChanged:if(!activeFocus&&tileHandle.source&&!pressed)edgeZones.abort()
                }
            }
        }
        MouseArea{
            anchors.fill:parent;visible:!!edgeZones.origin
            acceptedButtons:Qt.NoButton;hoverEnabled:true;cursorShape:Qt.ClosedHandCursor
        }
    }
    // Hovering the top edge only slides the menu button in; the menu itself needs a click.
    // The strip watches the pointer without taking it, so everything beside the button stays clickable.
    // While a PC has the input, the button waits for a 0.4 s rest within 6 px of the edge and gives way to any
    // press beside it. Relative mouse mode has no local pointer, so only the shortcut opens the menu there.
    Item{
        id:topEdge;objectName:"topEdge";z:10;width:parent.width;height:22
        readonly property bool remote:!!app.active
        visible:stage&&menuKind===""&&!modalOpen&&!seamLayer.dragging&&!edgeZones.origin&&!app.dropActive&&
                !(remote&&(doc.absoluteMouseMode===false||!!engineState.rawMouse))
        property bool shown:false
        property bool rested:false
        property bool busy:false
        readonly property bool near:edgeHover.hovered||topGrab.containsMouse||topGrab.pressed||topGrab.activeFocus
        readonly property bool wanted:near&&(!remote||rested)
        function clear(){rested=false;busy=false}
        function syncTouchState(){bridge.topEdgeState(topEdge.Window.window,visible,shown)}
        Component.onCompleted:syncTouchState()
        onShownChanged:syncTouchState()
        onVisibleChanged:{edgeHide.stop();edgeTouch.stop();shown=visible&&wanted;syncTouchState()}
        onNearChanged:if(!near)clear()
        onRemoteChanged:clear()
        onWantedChanged:{edgeTouch.stop();if(wanted){edgeHide.stop();shown=visible}else edgeHide.start()}
        HoverHandler{id:edgeHover;blocking:false}
        Item{width:parent.width;height:6;HoverHandler{id:thinHover;blocking:false}}
        Timer{interval:400;running:topEdge.visible&&topEdge.remote&&thinHover.hovered&&!topEdge.busy&&!app.remoteButtons
            onTriggered:topEdge.rested=true}
        Connections{target:app;function onRemoteButtonsChanged(){if(topEdge.near){topEdge.rested=false;topEdge.busy=true}}}
        // Touch cannot hover: tapping the top edge reveals the menu button (including during active touch input).
        Connections{target:bridge;function onTopEdgeTouch(win){
            if(topEdge.visible&&!topEdge.shown&&topEdge.Window.window===win){topEdge.shown=true;edgeTouch.restart()}
        }}
        Timer{id:edgeHide;interval:350;onTriggered:topEdge.shown=topEdge.wanted}
        Timer{id:edgeTouch;interval:3000;onTriggered:topEdge.shown=topEdge.wanted}
        MouseArea{
            id:topGrab;objectName:"topGrab"
            anchors.horizontalCenter:parent.horizontalCenter
            width:hintText.implicitWidth+36;height:28
            // Parked above the window while hidden, so it cannot take a click.
            y:hot?0:-height-2;opacity:hot?1:0
            hoverEnabled:true;cursorShape:Qt.PointingHandCursor
            activeFocusOnTab:true;Accessible.role:Accessible.Button;Accessible.name:tx("메뉴 열기")
            Accessible.onPressAction:openMenu("layout")
            Keys.onReturnPressed:openMenu("layout")
            Keys.onSpacePressed:openMenu("layout")
            onClicked:toggleMenu()
            readonly property bool hot:topEdge.shown
            Behavior on opacity { NumberAnimation { duration: app.motionFast; easing.type: Easing.OutCubic } }
            Behavior on y { NumberAnimation { duration: app.motionFast; easing.type: Easing.OutCubic } }
            Rectangle{
                anchors.fill:parent;color:topGrab.pressed?Qt.darker(lime,1.12):lime
                bottomLeftRadius:10;bottomRightRadius:10;border.width:1;border.color:"#40212729"
                T{id:hintText;anchors.centerIn:parent;text:tx("메뉴 열기")+"  ▾";font.pixelSize:13;font.weight:700;color:ink}
            }
        }
    }
    Shortcut{sequence:"Escape";enabled:!!edgeZones.origin;onActivated:{bridge.menuEscape();edgeZones.abort()}}
    // Resize without moving the surfaces until release.
    Item{id:seamLayer;objectName:"seamLayer";anchors.fill:parent;z:9
        visible:stage&&menuKind===""&&!capturedId&&!modalOpen&&!contentOnly&&!edgeZones.origin&&stageSeams.length>0
        property var hot:[]
        property var armed:[]
        property string hotKey:""
        property bool dragging:false
        property real shiftX:0
        property real shiftY:0
        function reset(){hot=[];hotKey="";armed=[]}
        onVisibleChanged:if(!visible){dragging=false;reset()}
        function track(p){
            if(dragging)return
            if(p.y<topEdge.height){reset();return}
            let px=p.x*dpr,py=p.y*dpr,hit=Math.max(3,Math.round(3*dpr)),best={},list=[]
            for(let s of stageSeams){
                let d=s.horiz?Math.abs(px-s.pos):Math.abs(py-s.pos),along=s.horiz?py:px
                if(d<=hit&&along>=s.from&&along<=s.to){let k=s.horiz?"v":"h";if(!best[k]||d<best[k].d)best[k]={d:d,s:s}}
            }
            if(best.v)list.push(best.v.s)
            if(best.h)list.push(best.h.s)
            let key=list.map(s=>JSON.stringify(s.id)+":"+s.index+":"+s.horiz).join("|")
            if(key===hotKey)return
            hotKey=key;hot=list;armed=list
        }
        function limit(s,delta){
            let size=s.horiz?s.w:s.h,lo=-(s.a*size)+Math.max(24,0.1*size*(s.a+s.b)),hi=s.b*size-Math.max(24,0.1*size*(s.a+s.b))
            return Math.max(lo,Math.min(hi,delta))
        }
        function percent(s,delta){
            let size=s.horiz?s.w:s.h,f=(s.a*size+limit(s,delta))/((s.a+s.b)*size)
            return Math.round(f*100)+" : "+(100-Math.round(f*100))
        }
        function abort(){dragging=false;shiftX=0;shiftY=0;reset()}
        Repeater{model:stageSeams
            delegate:Rectangle{
                required property var modelData
                readonly property var s:modelData
                readonly property bool lit:seamLayer.hot.some(h=>h.horiz===s.horiz&&h.pos===s.pos&&h.from===s.from&&h.to===s.to)
                x:s.horiz?s.pos/dpr-width/2:(s.from+s.to)/2/dpr-width/2
                y:s.horiz?(s.from+s.to)/2/dpr-height/2:s.pos/dpr-height/2
                visible:lit
                width:s.horiz?4:(s.to-s.from)/dpr
                height:s.horiz?(s.to-s.from)/dpr:4
                radius:2;color:lime;border.color:"#252a2e"
            }
        }
        HoverHandler{blocking:false;onPointChanged:seamLayer.track(point.position);onHoveredChanged:if(!hovered&&!seamLayer.dragging)seamLayer.reset()}
        MouseArea{
            id:seamGrab;objectName:"seamGrab"
            readonly property var v:seamLayer.armed.find(s=>s.horiz)
            readonly property var h:seamLayer.armed.find(s=>!s.horiz)
            enabled:seamLayer.armed.length>0;visible:enabled;hoverEnabled:true;acceptedButtons:Qt.LeftButton
            cursorShape:v&&h?Qt.SizeAllCursor:v?Qt.SizeHorCursor:Qt.SizeVerCursor
            x:v?v.pos/dpr-5:(h?h.from/dpr:0)
            y:h?h.pos/dpr-5:(v?v.from/dpr:0)
            width:v&&h?10:v?10:(h?(h.to-h.from)/dpr:0)
            height:v&&h?10:h?10:(v?(v.to-v.from)/dpr:0)
            property point start:Qt.point(0,0)
            onPressed:m=>{start=mapToItem(app,m.x,m.y);seamLayer.dragging=true;seamLayer.shiftX=0;seamLayer.shiftY=0}
            onPositionChanged:m=>{
                if(!seamLayer.dragging)return
                let p=mapToItem(app,m.x,m.y)
                seamLayer.shiftX=v?seamLayer.limit(v,(p.x-start.x)*dpr):0
                seamLayer.shiftY=h?seamLayer.limit(h,(p.y-start.y)*dpr):0
            }
            onReleased:{
                if(!seamLayer.dragging)return
                let sx=seamLayer.shiftX,sy=seamLayer.shiftY,a=seamLayer.armed.slice()
                seamLayer.abort()
                for(let s of a){let d=s.horiz?sx:sy;if(Math.abs(d)>=1)adjust(s,d)}
            }
            onCanceled:seamLayer.abort()
        }
        Rectangle{objectName:"seamGuideV";visible:seamLayer.dragging&&!!seamGrab.v;color:lime;width:2;x:seamGrab.v?(seamGrab.v.pos+seamLayer.shiftX)/dpr-1:0;y:seamGrab.v?seamGrab.v.from/dpr:0;height:seamGrab.v?(seamGrab.v.to-seamGrab.v.from)/dpr:0}
        Rectangle{objectName:"seamGuideH";visible:seamLayer.dragging&&!!seamGrab.h;color:lime;height:2;y:seamGrab.h?(seamGrab.h.pos+seamLayer.shiftY)/dpr-1:0;x:seamGrab.h?seamGrab.h.from/dpr:0;width:seamGrab.h?(seamGrab.h.to-seamGrab.h.from)/dpr:0}
        Rectangle{
            objectName:"seamRatio";visible:seamLayer.dragging
            radius:8;color:menuSurface;border.color:menuEdge;width:ratioText.implicitWidth+20;height:ratioText.implicitHeight+12
            x:Math.max(8,Math.min(app.width-width-8,(seamGrab.v?(seamGrab.v.pos+seamLayer.shiftX)/dpr:(seamGrab.h?seamGrab.h.from/dpr+(seamGrab.h.to-seamGrab.h.from)/dpr/2:0))-width/2))
            y:Math.max(8,Math.min(app.height-height-8,(seamGrab.h?(seamGrab.h.pos+seamLayer.shiftY)/dpr:(seamGrab.v?seamGrab.v.from/dpr+(seamGrab.v.to-seamGrab.v.from)/dpr/2:0))-height/2))
            T{id:ratioText;anchors.centerIn:parent;font.weight:700;text:seamLayer.dragging?(seamGrab.v?seamLayer.percent(seamGrab.v,seamLayer.shiftX):"")+(seamGrab.v&&seamGrab.h?"   ·   ":"")+(seamGrab.h?seamLayer.percent(seamGrab.h,seamLayer.shiftY):""):""}
        }
    }
    Shortcut{sequence:"Escape";enabled:seamLayer.dragging;onActivated:seamLayer.abort()}
    // Quick layout and source drawer. Overlays only; the content underneath never moves.
    FocusScope{
        id:menuLayer;objectName:"menuLayer";anchors.fill:parent;z:20;visible:menuKind!==""
        function within(it){for(let p=it;p;p=p.parent)if(p===menuLayer)return true;return false}
        function focusFirst(){let it=menuLayer.nextItemInFocusChain(true);if(it&&within(it))it.forceActiveFocus(Qt.TabFocusReason);else menuLayer.forceActiveFocus()}
        function cycle(fwd){
            let cur=app.Window.window.activeFocusItem,n=cur?cur.nextItemInFocusChain(fwd):null
            if(!n||!within(n)||n===menuLayer){
                if(fwd)n=menuLayer.nextItemInFocusChain(true)
                else{n=cur;let k=cur;for(let i=0;i<200&&k;i++){k=k.nextItemInFocusChain(true);if(!k||!within(k)||k===menuLayer)break;n=k}}
            }
            if(n)n.forceActiveFocus(Qt.TabFocusReason)
        }
        Keys.onPressed:e=>{
            if(e.key===Qt.Key_Escape){e.accepted=true;bridge.menuEscape();if(menuKind==="keep")menuKind="layout";else closeMenu()}
            else if(e.key===Qt.Key_Tab||e.key===Qt.Key_Backtab){e.accepted=true;cycle(e.key===Qt.Key_Tab&&!(e.modifiers&Qt.ShiftModifier))}
            else if(e.key>=Qt.Key_1&&e.key<=Qt.Key_9&&!(e.modifiers&(Qt.ControlModifier|Qt.AltModifier))&&menuKind==="layout"){
                e.accepted=true
                let c=cells[e.key-Qt.Key_1]
                if(c){select(c.id);zoomChips.itemAt(e.key-Qt.Key_1)?.takeFocus()}
            }
        }
        MouseArea{anchors.fill:parent;acceptedButtons:Qt.AllButtons;onPressed:closeMenu();onWheel:w=>w.accepted=true}
        Rectangle{
            id:layoutPanel;objectName:"layoutPanel";visible:menuKind==="layout"||menuKind==="keep"
            x:(parent.width-width)/2;y:10;width:Math.min(parent.width-24,920);height:Math.min(parent.height-20,layoutCol.height+28)
            radius:16;color:dockSurface;border.color:dockBorder;border.width:1
            transformOrigin:Item.Top
            Rectangle{
                anchors.top:parent.top;anchors.left:parent.left;anchors.right:parent.right
                anchors.leftMargin:16;anchors.rightMargin:16;height:1;color:dockHighlight
            }
            onVisibleChanged:{
                if(visible){
                    if(app.motionPanel>0)panelIn.restart()
                    else{opacity=1;y=10;scale=1}
                }
            }
            ParallelAnimation{
                id:panelIn
                NumberAnimation{target:layoutPanel;property:"opacity";from:0;to:1;duration:app.motionPanel;easing.type:Easing.OutCubic}
                NumberAnimation{target:layoutPanel;property:"y";from:-4;to:10;duration:app.motionPanel;easing.type:Easing.OutCubic}
                NumberAnimation{target:layoutPanel;property:"scale";from:0.985;to:1.0;duration:app.motionPanel;easing.type:Easing.OutCubic}
            }
            MouseArea{anchors.fill:parent;acceptedButtons:Qt.AllButtons;onWheel:w=>w.accepted=true}
            Flickable{
                id:panelScroll;anchors.fill:parent;anchors.margins:12;clip:true
                contentHeight:layoutCol.height+8;boundsBehavior:Flickable.StopAtBounds
                ScrollBar.vertical:ScrollBar{id:panelRail;policy:ScrollBar.AsNeeded}
                onVisibleChanged:if(visible)contentY=0
                Column{
                id:layoutCol;x:4;y:4;width:panelScroll.width-8-(panelScroll.contentHeight>panelScroll.height?panelRail.width:0);spacing:12
                Item{width:parent.width;height:targetSize
                    Icon{id:menuMoon;glyph:"moon";tone:1;width:26;anchors.verticalCenter:parent.verticalCenter}
                    T{id:menuTitle;anchors.left:menuMoon.right;anchors.leftMargin:10;anchors.verticalCenter:parent.verticalCenter;font.weight:700;font.pixelSize:19;text:menuKind==="keep"?tx("남길 칸 선택"):tx("빠른 제어")}
                    Rectangle{
                        anchors.right:menuClose.left;anchors.rightMargin:10;anchors.verticalCenter:parent.verticalCenter
                        height:30;radius:15;width:Math.min(Math.max(120,menuTitle.parent.width-menuTitle.x-menuTitle.width-menuClose.width-32),inputLineText.implicitWidth+24)
                        color:dockSection;border.width:1;border.color:dockBorder
                        T{id:inputLineText;objectName:"inputLine";anchors.centerIn:parent;width:parent.width-18;horizontalAlignment:Text.AlignHCenter;elide:Text.ElideMiddle;color:app.active?accent:muted;font.pixelSize:13;font.weight:600;text:menuKind==="keep"?inputLine():(tx("선택")+" "+numberAt(chosen)+" · "+tx("입력")+" "+(app.active?numberAt(app.active):"-")+" · "+tx("전송")+" "+shareSummary())}
                    }
                    Btn{id:menuClose;anchors.right:parent.right;glyph:"close";accessibilityLabel:tx("닫기");onTap:closeMenu()}
                }
                Rectangle{
                    id:dockTabs;visible:menuKind==="layout";width:parent.width;height:42;radius:10;color:dockSection;border.width:1;border.color:dockBorder
                    readonly property var activeTabItem:menuTab==="share"?tabShareBtn:(menuTab==="session"?tabSessionBtn:tabLayoutBtn)
                    Rectangle{
                        id:tabIndicator
                        y:4;height:parent.height-8;radius:7
                        x:dockTabs.activeTabItem.x;width:dockTabs.activeTabItem.width
                        color:bright?"#ffffff":panel;border.width:1;border.color:chosenFill
                        Behavior on x { NumberAnimation { duration: app.motionPanel; easing.type: Easing.OutCubic } }
                        Behavior on width { NumberAnimation { duration: app.motionPanel; easing.type: Easing.OutCubic } }
                    }
                    Row{
                        anchors.fill:parent;anchors.margins:4;spacing:4
                        readonly property real tabW:(width-8)/3
                        Item{
                            id:tabLayoutBtn;width:parent.tabW;height:parent.height
                            T{anchors.centerIn:parent;text:tx("배치");font.pixelSize:14;font.weight:700;color:menuTab==="layout"?accent:buttonInk
                                Behavior on color { ColorAnimation { duration: app.motionFast } }
                            }
                            Hit{objectName:"tabLayout";onClicked:{menuTab="layout"}}
                        }
                        Item{
                            id:tabSessionBtn;width:parent.tabW;height:parent.height
                            T{anchors.centerIn:parent;text:tx("세션");font.pixelSize:14;font.weight:700;color:menuTab==="session"?accent:buttonInk
                                Behavior on color { ColorAnimation { duration: app.motionFast } }
                            }
                            Hit{objectName:"tabSession";onClicked:{menuTab="session"}}
                        }
                        Item{
                            id:tabShareBtn;width:parent.tabW;height:parent.height
                            Row{anchors.centerIn:parent;spacing:6
                                T{text:tx("공유");font.pixelSize:14;font.weight:700;color:menuTab==="share"?accent:buttonInk
                                    Behavior on color { ColorAnimation { duration: app.motionFast } }
                                }
                                Rectangle{
                                    width:7;height:7;radius:3.5;anchors.verticalCenter:parent.verticalCenter
                                    visible:(engineState.inbox||[]).some(i=>i.unread)||(engineState.sharing||[]).some(j=>j.status==="running"||j.status==="queued")
                                    color:lime
                                }
                            }
                            Hit{objectName:"tabShare";onClicked:{menuTab="share"}}
                        }
                    }
                }
                component Tool:Btn{
                    radius:8;fitLabel:true
                    ToolTip.text:accessibilityLabel||label
                    ToolTip.visible:visible&&hitItem.containsMouse&&(labelClipped||!!accessibilityLabel)
                }
                component Strip:Grid{
                    width:parent.width;spacing:8;columns:4
                    readonly property real cellWidth:(width-spacing*(columns-1))/columns
                }
                component CellTool:Tool{width:parent.cellWidth}
                // ---- Tab 1: Layout ----
                Column{
                    width:parent.width;spacing:12;visible:menuKind==="layout"&&menuTab==="layout"
                    Strip{columns:5
                        Repeater{model:[["single","단일"],["lr","좌우"],["tb","상하"],["big","큰 칸 + 2"],["four","4칸"]]
                            Rectangle{
                                id:thumb
                                readonly property bool selected:!zoomId&&layoutKind()===modelData[0]
                                width:parent.cellWidth;height:96;radius:10
                                color:selected?chosenFill:thumbHit.containsMouse?hoverFill:dockSection
                                border.width:selected?2:1;border.color:selected?accent:dockBorder
                                transformOrigin:Item.Center
                                scale:thumbHit.pressed?0.97:(thumbHit.containsMouse?1.01:1.0)
                                Behavior on scale { NumberAnimation { duration: app.motionFast; easing.type: Easing.OutCubic } }
                                Behavior on color { ColorAnimation { duration: app.motionFast } }
                                Behavior on border.color { ColorAnimation { duration: app.motionFast } }
                                LayoutGlyph{anchors.horizontalCenter:parent.horizontalCenter;y:13;width:76;height:44
                                    kind:modelData[0];filled:true;ink:thumb.selected?accent:muted}
                                T{anchors.horizontalCenter:parent.horizontalCenter;y:64;text:tx(modelData[1]);font.pixelSize:14;font.weight:650;color:thumb.selected?accent:buttonInk}
                                Icon{visible:thumb.selected;glyph:"check";tone:1;x:parent.width-26;y:8;width:16}
                                Hit{id:thumbHit;objectName:tx("배치")+" "+tx(modelData[1]);Accessible.selected:thumb.selected;onClicked:applyPreset(modelData[0])}
                            }
                        }
                    }
                    Strip{columns:4
                        CellTool{label:tx("이전 배치");glyph:"reset";outlined:true;enabled:!!undo;onTap:{undoLayout();closeMenu()}}
                        CellTool{label:isFull?tx("창 모드"):tx("전체화면");glyph:"screen";outlined:true;active:isFull;onTap:{closeMenu();isFull=!isFull;bridge.window(isFull?"fullscreen":"windowed")}}
                        CellTool{label:contentOnly?tx("조작 표시"):tx("화면만 보기");glyph:"grid";outlined:true;active:contentOnly;onTap:{contentOnly=!contentOnly;closeMenu()}}
                        CellTool{label:tx("편집");glyph:"plan";outlined:true;onTap:{closeMenu(false);page=3}}
                    }
                    Rectangle{width:parent.width;height:1;color:dockBorder}
                    Strip{columns:6
                        CellTool{label:tx("스튜디오");glyph:"screen";onTap:{closeMenu(false);page=0}}
                        CellTool{label:tx("기기");glyph:"devices";onTap:{closeMenu(false);page=2}}
                        CellTool{label:tx("배치");glyph:"plan";onTap:{closeMenu(false);page=3}}
                        CellTool{label:tx("설정");glyph:"settings";onTap:{closeMenu(false);settings.local=false;page=4}}
                        CellTool{label:tx("관리");glyph:"mouse";onTap:{closeMenu(false);page=7}}
                        CellTool{label:tx("도움말");glyph:"search";onTap:{closeMenu(false);showHelp()}}
                    }
                }
                // ---- Tab 2: Session ----
                Column{
                    width:parent.width;spacing:12;visible:menuKind==="layout"&&menuTab==="session"
                    Rectangle{
                        width:parent.width;height:sourceStack.height+24;radius:12;color:dockSection;border.width:1;border.color:dockBorder
                        Column{
                            id:sourceStack;x:14;y:12;width:parent.width-28;spacing:10
                            Row{width:parent.width;spacing:12
                                T{id:currentNumber;text:tx("현재 칸 ")+numberAt(chosen);color:accent;font.weight:700;font.pixelSize:18}
                                T{width:parent.width-currentNumber.width-inputState.width-24;text:name(chosen);elide:Text.ElideMiddle;font.weight:700;font.pixelSize:18}
                                T{id:inputState;width:Math.min(implicitWidth,parent.width*.42);elide:Text.ElideMiddle;anchors.verticalCenter:parent.verticalCenter
                                    color:app.active?accent:muted;font.pixelSize:14;text:app.active?tx("입력")+"  "+commandName(app.active,true):tx("입력 대상 없음")}
                            }
                            Strip{columns:3
                                CellTool{glyph:"network";label:tx("웹으로 교체");primary:isWeb(chosen)||!host(pane(chosen));enabled:!!chosen;onTap:{closeMenu(false);openAssign(chosen,"web")}}
                                CellTool{glyph:"devices";label:tx("PC로 교체");primary:!isWeb(chosen)&&!!host(pane(chosen));enabled:!!chosen;onTap:{closeMenu(false);openAssign(chosen,"pc")}}
                                CellTool{glyph:"swap";label:tx("창 분리");outlined:true;enabled:!!chosen&&!detachItems[chosen];onTap:detachPane(chosen)}
                                CellTool{glyph:"mouse";label:active?tx("입력 중"):tx("입력 대상 지정");outlined:true;active:!!chosen&&app.active===chosen
                                    enabled:!!session(chosen).ready&&!isWeb(chosen);onTap:if(!active){closeMenu();activate({id:chosen,generation:session(chosen).generation})}}
                                CellTool{label:tx("입력 해제");outlined:true;enabled:!!app.active;onTap:{requestedInput=null;bridge.unlock()}}
                            }
                            Rectangle{visible:cells.length>1;width:parent.width;height:1;color:dockBorder}
                            Row{visible:cells.length>1;width:parent.width;spacing:8
                                T{width:110;height:targetSize;verticalAlignment:Text.AlignVCenter;text:tx("한 칸 크게");elide:Text.ElideRight;color:muted;font.pixelSize:14}
                                Strip{width:parent.width-118-(zoomId?128:0);columns:Math.min(3,Math.max(1,cells.length))
                                    Repeater{id:zoomChips;model:menuKind==="layout"?cells:[]
                                        CellTool{label:chipName(modelData.id);accessibilityLabel:(zoomId===modelData.id?tx("분할 복귀 ")+" ":tx("확대 "))+commandName(modelData.id,true)
                                            active:zoomId===modelData.id||(!zoomId&&chosen===modelData.id);glyph:isWeb(modelData.id)?"network":"devices";onTap:toggleZoom(modelData.id)}
                                    }
                                }
                                Tool{visible:!!zoomId;width:120;label:tx("분할 복귀");primary:true;onTap:toggleZoom(zoomId)}
                            }
                        }
                    }
                    Strip{columns:4
                        CellTool{glyph:"network";label:tx("웹 추가");outlined:true;onTap:{closeMenu(false);addScreen("web")}}
                        CellTool{glyph:"devices";label:tx("PC 추가");outlined:true;onTap:{closeMenu(false);addScreen("pc")}}
                        CellTool{label:tx("전체 연결");outlined:true;onTap:connectAll(true)}
                        CellTool{label:tx("전체 연결 해제");outlined:true;onTap:connectAll(false)}
                    }
                    Row{id:hiddenRow;width:parent.width;spacing:8;visible:usedHidden.length>0
                        readonly property var usedHidden:hiddenPanes.filter(p=>host(p)||p.target?.url||session(p.id).id)
                        T{width:96;height:36;verticalAlignment:Text.AlignVCenter;text:tx("숨긴 세션");color:muted;font.pixelSize:14;elide:Text.ElideRight}
                        Strip{width:parent.width-104;columns:3
                            Repeater{model:hiddenRow.usedHidden
                                CellTool{height:36;label:name(modelData.id);accessibilityLabel:tx("선택 칸에 표시 ")+hiddenLabel(modelData);onTap:showHidden(modelData.id)}
                            }
                        }
                    }
                    Strip{
                        visible:detached.count>0;columns:3
                        Repeater{id:detached;model:{void detachRev;return Object.keys(detachItems)}
                            CellTool{label:tx("합치기")+" "+name(modelData);onTap:mergePane(modelData)}
                        }
                    }
                }
                // ---- Tab 3: Share ----
                Rectangle{
                    id:sharePanel;objectName:"sharePanel";visible:menuKind==="layout"&&menuTab==="share"&&cells.length>0
                    width:parent.width;height:shareCol.height+24;radius:12;color:dockSection;border.width:1;border.color:dockBorder
                    Column{
                        id:shareCol;x:14;y:12;width:parent.width-28;spacing:10
                        T{objectName:"shareStatus";width:parent.width;elide:Text.ElideMiddle;color:muted;font.pixelSize:14;font.weight:650
                            text:tx("선택")+" "+numberAt(chosen)+" · "+tx("입력")+" "+(app.active?numberAt(app.active):"-")+" · "+tx("공유")+" "+
                                 (shareFrom?numberAt(shareFrom):tx("로컬"))+" → "+(shareTo==="local"?tx("로컬"):shareTo?numberAt(shareTo):"-")+" · "+tx("전송")+" "+shareSummary()}
                        Row{width:parent.width;spacing:8
                            T{width:56;height:targetSize;verticalAlignment:Text.AlignVCenter;text:tx("출발");color:muted;font.pixelSize:14}
                            Strip{width:parent.width-64;columns:Math.min(3,cells.length+1)
                                CellTool{label:tx("로컬");outlined:true;active:!shareFrom;onTap:{shareFrom="";if(shareTo==="local")shareTo=""}}
                                Repeater{model:menuKind==="layout"?cells:[]
                                    CellTool{label:chipName(modelData.id);outlined:true;accessibilityLabel:tx("공유 출발")+" "+commandName(modelData.id,true)
                                        active:shareFrom===modelData.id;enabled:!!shareRef(modelData.id)
                                        onTap:{shareFrom=modelData.id;if(shareTo===modelData.id)shareTo=""}}
                                }
                            }
                        }
                        Row{width:parent.width;spacing:8
                            T{width:56;height:targetSize;verticalAlignment:Text.AlignVCenter;text:tx("대상");color:muted;font.pixelSize:14}
                            Strip{width:parent.width-64;columns:Math.min(3,cells.length+1)
                                CellTool{visible:!!shareFrom;label:tx("로컬");outlined:true;active:shareTo==="local";onTap:{shareTo="local"}}
                                Repeater{model:menuKind==="layout"?cells:[]
                                    CellTool{label:chipName(modelData.id);outlined:true;accessibilityLabel:tx("공유 대상")+" "+commandName(modelData.id,true)
                                        active:shareTo===modelData.id;enabled:!!shareRef(modelData.id)&&shareFrom!==modelData.id
                                        onTap:{shareTo=modelData.id}}
                                }
                            }
                        }
                        Search{id:shareText;width:parent.width;radius:8;color:dockSurface;identifier:true;hint:tx("보낼 텍스트")
                            border.width:activeEditor?2:1;border.color:activeEditor?accent:dockBorder
                            onActiveEditorChanged:bridge.sharingPanel(activeEditor||shareRemote.activeEditor)}
                        Search{id:shareRemote;width:parent.width;radius:8;color:dockSurface;identifier:true;hint:tx("출발 칸의 파일 이름 (받기)")
                            border.width:activeEditor?2:1;border.color:activeEditor?accent:dockBorder
                            onActiveEditorChanged:bridge.sharingPanel(activeEditor||shareText.activeEditor)}
                        Strip{columns:3
                            CellTool{label:tx("텍스트 보내기");primary:enabled;enabled:!!shareTo&&!shareFrom&&shareTo!=="local"&&!!shareText.query
                                onTap:{if(share("sendText",{text:shareText.query}))shareText.query=""}}
                            CellTool{label:tx("클립보드 보내기");outlined:true;enabled:!!shareTo&&!shareFrom&&shareTo!=="local";onTap:{share("sendText",{clipboard:true})}}
                            CellTool{label:shareFrom&&shareTo&&shareTo!=="local"?tx("텍스트 중계"):tx("텍스트 받기");outlined:true;enabled:!!shareFrom&&!!shareTo
                                onTap:{share("receiveText",{})}}
                            CellTool{label:tx("파일 보내기");outlined:true;enabled:!!shareTo&&!shareFrom&&shareTo!=="local";onTap:{shareOpen.open()}}
                            CellTool{label:shareTo==="local"?tx("파일 받기"):tx("파일 중계");outlined:true;enabled:!!shareFrom&&!!shareTo&&!!shareRemote.query.trim()
                                onTap:{if(shareTo==="local"){saveTarget.mode="share";saveTarget.currentFile=bridge.suggestFile(shareRemote.query.trim());saveTarget.open()}
                                       else share("receive",{paths:[""],remote:shareRemote.query.trim()})}}
                            CellTool{label:tx("전체 전송 취소");outlined:true;enabled:(engineState.sharing||[]).some(j=>j.status==="running"||j.status==="queued")
                                onTap:{for(let j of (engineState.sharing||[]))if(j.status==="running"||j.status==="queued")call("cancelTransfer",{jobId:j.jobId})}}
                        }
                        T{visible:(engineState.inbox||[]).length>0;text:tx("수신함");color:muted;font.pixelSize:14;font.weight:650}
                        Repeater{model:menuKind==="layout"?(engineState.inbox||[]):[]
                            Row{width:shareCol.width;spacing:6;objectName:"inbox-"+modelData.jobId
                                T{width:parent.width-3*88-18;height:targetSize;verticalAlignment:Text.AlignVCenter;elide:Text.ElideMiddle;font.weight:modelData.unread?700:400
                                    text:(modelData.unread?"● ":"")+modelData.route}
                                CellTool{width:88;label:tx("읽기");onTap:{let r=call("transferText",{jobId:modelData.jobId});if(r.ok)shareText.query=r.text}}
                                CellTool{width:88;label:tx("복사");onTap:{call("copyReceived",{jobId:modelData.jobId})}}
                                CellTool{width:88;label:tx("삭제");onTap:{call("deleteReceived",{jobId:modelData.jobId})}}
                            }
                        }
                        T{visible:(engineState.sharing||[]).length>0;text:tx("전송 큐");color:muted;font.pixelSize:14;font.weight:650}
                        Repeater{model:menuKind==="layout"?(engineState.sharing||[]).slice(-12):[]
                            Row{width:shareCol.width;spacing:6;objectName:"job-"+modelData.jobId
                                readonly property bool live:modelData.status==="queued"||modelData.status==="running"
                                T{width:parent.width-(live?88:modelData.retryable?132:0)-6;height:targetSize;verticalAlignment:Text.AlignVCenter;elide:Text.ElideMiddle
                                    text:modelData.name+" · "+modelData.route+" · "+jobStatus(modelData)+
                                         (modelData.status==="running"&&modelData.bytesTotal?" "+Math.floor(100*modelData.bytesDone/modelData.bytesTotal)+"%":"")+
                                         (modelData.status==="failed"&&modelData.message?" · "+modelData.message:"")}
                                CellTool{visible:live;width:88;label:tx("취소");onTap:{call("cancelTransfer",{jobId:modelData.jobId})}}
                                CellTool{visible:!live&&!!modelData.retryable;width:132;label:tx("실패 대상 재시도");onTap:{call("retryGroup",{groupId:modelData.groupId})}}
                            }
                        }
                    }
                }
                T{visible:menuKind==="keep";width:parent.width;wrapMode:Text.Wrap;color:muted;text:tx("남길 ")+keepTarget+tx("칸을 고르세요. 나머지는 숨김 목록으로 이동하며 연결은 유지됩니다.")}
                Flow{
                    width:parent.width;spacing:6;visible:menuKind==="keep"
                    Repeater{model:menuKind==="keep"?cells:[]
                        Btn{label:chipName(modelData.id);accessibilityLabel:tx("남기기 ")+commandName(modelData.id,true);outlined:true;active:!!keepSet[modelData.id];glyph:keepSet[modelData.id]?"check":"";onTap:toggleKeep(modelData.id)}
                    }
                }
                Row{
                    visible:menuKind==="keep";spacing:8
                    Btn{label:tx("적용");primary:true;enabled:keepReady();onTap:confirmKeep()}
                    Btn{label:tx("취소");outlined:true;onTap:menuKind="layout"}
                }
                }
            }
        }
    }
    function layoutKind(){
        let n=doc.layout
        if(!n)return ""
        if(n.pane)return "single"
        let k=cells.length
        if(k===2)return n.direction==="horizontal"?"lr":"tb"
        if(k===3&&n.direction==="horizontal"&&n.children?.[0]?.pane&&n.children?.[1]?.direction==="vertical")return "big"
        if(k===4&&n.children?.length===2&&n.children.every(row=>row.children?.length===2&&row.direction!==n.direction))return "four"
        return ""
    }
    Rectangle{
        id:focusBanner;z:8;visible:hintCurrent && !welcome
        anchors.right:parent.right;anchors.rightMargin:gutter
        anchors.bottom:parent.bottom;anchors.bottomMargin:80
        width:Math.min(app.width-2*gutter,660);height:Math.max(targetSize,focusAdvice.height)+24
        radius:12;color:panel;border.color:outline
        MouseArea{anchors.fill:parent;acceptedButtons:Qt.AllButtons;onWheel:wheel=>wheel.accepted=true}
        T{id:focusAdvice;anchors.left:parent.left;anchors.leftMargin:16;anchors.verticalCenter:parent.verticalCenter
            width:parent.width-focusDetails.width-44;wrapMode:Text.Wrap
            text:tx("상대 입력을 시작하지 못했습니다. Selene 창을 클릭해 앞으로 가져온 뒤 입력 시작을 다시 누르세요.")
            Accessible.role:Accessible.StaticText;Accessible.name:text
        }
        Btn{id:focusDetails;anchors.right:parent.right;anchors.rightMargin:12;anchors.verticalCenter:parent.verticalCenter
            label:tx("상세");outlined:true;accessibilityLabel:label+" · "+tx("기술 상세")
            onTap:if(hintCurrent){technical.fromInput=true;technical.reason=foregroundHint.reason;technical.open()}
        }
    }
    Rectangle{
        visible:!welcome&&page===0&&!!doc.layout
        x:gutter;width:app.width-2*gutter;y:app.height-66;height:56;color:well;radius:10
        Row{id:studioManage;anchors.left:parent.left;anchors.leftMargin:8;anchors.verticalCenter:parent.verticalCenter;spacing:4
            Btn{glyph:"settings";label:tx("관리");onTap:page=7}
            Btn{glyph:"devices";label:tx("기기");visible:!app.active;onTap:page=2}
        }
        Row{anchors.left:studioManage.right;anchors.leftMargin:12;anchors.verticalCenter:parent.verticalCenter;spacing:4;visible:!isEmptyPane(chosen)&&!app.active
            Rectangle{width:1;height:24;y:10;color:lineColor}
            Btn{width:app.width<1080?106:134;fitLabel:true;label:tx("웹으로 교체");visible:!directMode;onTap:openAssign(chosen,"web")}
            Btn{width:app.width<1080?106:134;fitLabel:true;label:tx("PC로 교체");visible:!directMode;onTap:openAssign(chosen,"pc")}
        }
        Row{anchors.right:parent.right;anchors.rightMargin:8;anchors.verticalCenter:parent.verticalCenter;spacing:6
            Btn{glyph:"sound";visible:!!session(chosen).ready;accessibilityLabel:session(chosen).muted?tx("소리 켜기"):tx("음소거");active:!!session(chosen).muted;onTap:call("mute",{id:chosen,muted:!session(chosen).muted})}
            Btn{visible:!!host(pane(chosen));label:session(chosen).id?tx("연결 해제"):tx("연결");outlined:true;onTap:call(session(chosen).id?"disconnect":"connect",{id:chosen})}
            Btn{visible:!!host(pane(chosen));glyph:"reset";accessibilityLabel:tx("재연결");onTap:call("reconnect",{id:chosen})}
            Btn{visible:!!session(chosen).ready&&app.active!==chosen;primary:true;repeatKeys:false;label:app.active?tx("입력 전환"):tx("입력 시작");enabled:!engineState.releasing;onBeginPress:activationPress={id:chosen,generation:session(chosen).generation};onTap:{activate(activationPress);activationPress=null}}
            Btn{visible:!!app.active;label:commandName(app.active)+tx(" 입력 해제");primary:true;onTap:{requestedInput=null;bridge.unlock()}}
            Btn{visible:!app.active&&!host(pane(chosen));glyph:"plan";label:tx("배치");onTap:page=3}
        }
    }
    Item{visible:!welcome&&page===1&&!stage&&!!doc.layout&&(expanded||panelFlags[1]||!!capturedId||hintCurrent);x:32;y:app.height-66;width:parent.width-64;height:62
        T{Accessible.name:tx("선택    ")+commandName(chosen,true);anchors.left:parent.left;y:3;font.pixelSize:14;color:muted;text:tx("선택    ")+commandName(chosen);width:156;elide:Text.ElideMiddle}
        T{Accessible.name:app.active?tx("입력    ")+commandName(app.active,true):text;anchors.left:parent.left;y:29;font.pixelSize:14;color:app.active?accent:muted;text:app.active?tx("입력    ")+commandName(app.active):tx("입력 대기");width:156;elide:Text.ElideMiddle}
        Row{anchors.left:parent.left;anchors.leftMargin:160;spacing:unit
            Btn{label:tx("관리");onTap:page=7}
            Btn{label:tx("배정");visible:!app.active;onTap:page=2}
            Btn{visible:!app.active||app.width>=1100;label:session(chosen).muted?tx("소리 켜기"):tx("음소거");enabled:!!session(chosen).ready;onTap:call("mute",{id:chosen,muted:!session(chosen).muted})}
            Btn{accessibilityLabel:commandName(chosen,true)+(session(chosen).id?tx(" 연결 해제"):tx(" 연결"));label:commandName(chosen)+(session(chosen).id?tx(" 연결 해제"):tx(" 연결"));outlined:true;enabled:!!host(pane(chosen));onTap:call(session(chosen).id?"disconnect":"connect",{id:chosen})}
            Btn{accessibilityLabel:commandName(chosen,true)+tx(" 재연결");label:commandName(chosen)+tx(" 재연결");enabled:!!host(pane(chosen));onTap:call("reconnect",{id:chosen})}
            Item{width:12;height:44;visible:!!app.active}
            Btn{primary:true;repeatKeys:false;accessibilityLabel:commandName(chosen,true)+(app.active?tx(" 입력 시작 또는 전환"):" "+label);label:app.active&&app.active!==chosen?commandName(chosen)+tx(" 입력 전환"):(languageCode==="en"&&doc.hostKey!=="F9"?"Input F9":tx("입력 시작"));enabled:!!session(chosen).ready&&app.active!==chosen&&!engineState.releasing;onBeginPress:activationPress={id:chosen,generation:session(chosen).generation};onTap:{activate(activationPress);activationPress=null}}
            Btn{accessibilityLabel:commandName(app.active,true)+tx(" 입력 해제");label:app.active?commandName(app.active)+tx(" 입력 해제"):tx("입력 해제");outlined:true;enabled:!!app.active;onTap:{requestedInput=null;bridge.unlock()}}
        }
    }
    Item{
        visible:page===3;x:gutter;width:app.width-2*gutter;y:app.height-59;height:targetSize
        T{anchors.left:parent.left;anchors.right:layoutActions.left;anchors.rightMargin:16;anchors.verticalCenter:parent.verticalCenter
            elide:Text.ElideRight;visible:layoutActions.canSwap;text:destId?swapLabel(sourceId)+" ↔ "+swapLabel(destId)+tx("  교환 미리보기"):sourceId?tx("교환할 화면을 선택하세요"):tx("이동할 화면을 선택하세요")}
        Row{
            id:layoutActions;anchors.right:parent.right;spacing:8
            readonly property bool canSwap:!resizeMode&&cells.length>1
            Btn{width:112;radius:9;fitLabel:true;visible:parent.canSwap;label:tx("되돌리기");outlined:true;enabled:!!undo&&!sourceId;onTap:undoLayout()}
            Btn{id:swapCancel;width:88;radius:9;visible:parent.canSwap&&!!sourceId;outlined:true;label:tx("취소");enabled:!!sourceId;onTap:cancel()
                Connections{target:swapCancel.hitItem.Keys
                    function onBacktabPressed(event){if(destId){event.accepted=true;focusSlot(destId,destinationInList)}else event.accepted=false}
                }
            }
            Btn{id:swapApply;width:126;radius:9;fitLabel:true;visible:parent.canSwap;label:tx("교환 적용");repeatKeys:false;outlined:true;active:!!destId;enabled:!!destId;onTap:{let origin=sourceId;if(commit())Qt.callLater(()=>focusSlot(origin,sourceInList))}}
            Btn{width:180;radius:9;fitLabel:true;visible:!directMode;label:tx("분할 보기");primary:true;glyph:"check";enabled:!sourceId;onTap:{sourceId="";destId="";resizeMode=false;page=1}}
        }
    }
    Rectangle{
        z:8;visible:page!==7&&probeTimer.running&&!!decoderNotice&&!message
        enabled:false;color:errorSurface;radius:10;x:(app.width-width)/2;y:80
        width:Math.min(app.width-48,decoderText.implicitWidth+32);height:decoderText.height+24
        T{id:decoderText;objectName:"decoderNotice";x:16;y:12;width:parent.width-32;color:"white";wrapMode:Text.Wrap
            text:decoderNotice;Accessible.role:Accessible.StaticText;Accessible.name:text}
    }
    Rectangle{
        z:8;opacity:!!message?1:0;visible:opacity>0.01;enabled:false;color:errorSurface;radius:10
        x:app.width-width-20;width:Math.min(460,notice.implicitWidth+36);height:notice.height+20
        y:!!message?12:-44
        border.width:1;border.color:"#33ffffff"
        Behavior on opacity { NumberAnimation { duration: app.motionPanel; easing.type: Easing.OutCubic } }
        Behavior on y { NumberAnimation { duration: app.motionPanel; easing.type: Easing.OutCubic } }
        T{id:notice;color:"white";x:15;y:13;width:parent.width-32;text:message;wrapMode:Text.WrapAnywhere;maximumLineCount:5;elide:Text.ElideRight}
    }
    Row{visible:!doc.layout&&!!lastError;anchors.horizontalCenter:parent.horizontalCenter;y:parent.height/2+95;spacing:12
        Btn{outlined:true;label:tx("다시 시도");onTap:bridge.recover(false)}
        Btn{primary:true;label:tx("기본 설정으로 시작");onTap:bridge.recover(true)}
    }
    T{visible:!doc.layout;anchors.centerIn:parent;text:lastError?tx("작업 공간을 열 수 없습니다\n")+lastError:tx("작업 공간 여는 중…");width:parent.width-80;wrapMode:Text.Wrap;horizontalAlignment:Text.AlignHCenter}
}
