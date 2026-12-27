// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import QtQuick
import QtQuick.Controls.Basic

Flickable {
    id: viewport
    width:1280;height:840
    property real zoom: bridge.textScale()
    contentWidth: Math.ceil(workspace.width*zoom)
    contentHeight: Math.ceil(workspace.height*zoom)
    boundsBehavior:Flickable.StopAtBounds
    interactive:zoom>1 && !workspace.active
    clip:true
    layer.enabled:workspace.hdrOf(viewport.Window.window).linear
    layer.format:ShaderEffectSource.RGBA16F
    layer.effect:workspace.sceneOutput
    ScrollBar.vertical:ScrollBar{policy:viewport.contentHeight>viewport.height?ScrollBar.AlwaysOn:ScrollBar.AlwaysOff}
    ScrollBar.horizontal:ScrollBar{policy:viewport.contentWidth>viewport.width?ScrollBar.AlwaysOn:ScrollBar.AlwaysOff}
    Main {
        id:workspace
        objectName:"workspace"
        width:compactSettings?viewport.width/viewport.zoom:Math.max(960,viewport.width/viewport.zoom)
        height:compactSettings?viewport.height/viewport.zoom:Math.max(640,viewport.height/viewport.zoom)
        transformOrigin:Item.TopLeft
        scale:viewport.zoom
    }
    Connections{target:bridge;function onTextScaleChanged(value){viewport.zoom=value}}
    Connections{target:viewport.Window.window;function onActiveFocusItemChanged(){
        Qt.callLater(viewport.revealFocus)
    }}
    function revealFocus(){
        let f=viewport.Window.window?.activeFocusItem
        if(!f||f===workspace||zoom<=1)return
        let p=f.mapToItem(contentItem,0,0,f.width,f.height)
        contentX=p.width>=width-20?Math.max(0,p.x-8):Math.max(0,Math.min(contentWidth-width,p.x<contentX? p.x-10:Math.max(contentX,p.x+p.width-width+10)))
        contentY=Math.max(0,Math.min(contentHeight-height,p.y<contentY? p.y-10:Math.max(contentY,p.y+p.height-height+10)))
    }
}
