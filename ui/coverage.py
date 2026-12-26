# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import csv,sys
from pathlib import Path
base=Path(__file__).resolve().parents[1]
out=base/'handoff/ui'/sys.argv[1]
sources=list(csv.DictReader((base/'handoff/qa/feature-parity-matrix.csv').open(encoding='utf-8-sig')))
observed={1:'-before.png',2:'-modules.txt',5:'-cli.txt',6:'-cli.txt',8:'-later-host.png',10:'-restart.png',28:'-assigned.png',34:'-draft.png',35:'-undo.png',44:'-options.png',47:'-live.mp4',48:'-trace.jsonl',53:'-settings-release.png',55:'-split-active.png',58:'-pointer.json',60:'-pointer.json',71:'-QHD.png',89:'-QHD.png',90:'-reduce.png',100:'-restart.png',110:'-modules.txt',111:'-modules.txt',114:'-trace.jsonl',115:'-live.mp4',116:'-pointer.json',117:'-draft.png'}
paths=[
(3,'CMD → main.run → Bridge.start → init / connect-visible'),
(4,'main.run stream HOST APP, ephemeral apply'),
(7,'CMD → moon151-cli.exe'),
(11,'firstAddress / entry → resolveEntry → save'),
(14,'Devices → request scan / discovery timer'),
(16,'Devices → host → probe / ready'),
(18,'Devices → search / aliasName / favorite'),
(19,'Devices → 등록 관리 → wake'),
(20,'Devices → 등록 관리 → remove'),
(24,'Devices → pair / cancelPair / forget'),
(27,'Devices → apps / cachedApplications / cover / appPref'),
(32,'Devices → assign / connect / quitApp'),
(37,'Layout → template / geometry / divider / edit'),
(42,'Layout → preset / edit / updatePreset'),
(43,'F11 / bridge.window'),
(44,'Hit / Key handling / Tab / picker'),
(45,'SessionLog → profile.connections.json → Devices by successful connection timestamp'),
(52,'Session toolbar → engineState / connect / reconnect / disconnect'),
(54,'Main.qml editsPending / closeDraft → Bridge.eventFilter → saveDraft / finishClose'),
(62,'select / activate / Bridge.eventFilter / Video / input'),
(63,'관리 → 단축키 한 번 보내기'),
(64,'Bridge.management → Main.qml keysDialog / saveBindings / command'),
(66,'Shortcut / host_key / preset shortcut'),
(67,'MultiPointTouchArea → touch'),
(70,'Bridge.frames → gamepad / backgroundController'),
(86,'Settings → catalog / settings.apply / save / restarts'),
(87,'SessionLog.samples → Telemetry / session overlay, fps, frames, recoveries, generation'),
(88,'Bridge.frames → image provider'),
(90,'Settings → common or selected pane'),
(91,'관리 → pinPanel / contentOnly'),
(92,'관리 → setAppearance / reducedMotion'),
(94,'resolveLocale / systemLocale / legacy_locales.json → tx / LayoutMirroring'),
(95,'F1 or Management → Help / buildId / configured shortcuts'),
(96,'Settings → richPresence'),
(97,'Bridge.window → launchWindow'),
(99,'Qt Quick DPI, 960x640 minimum'),
(100,'Bridge.start / save / shutdown'),
(101,'관리 → import'),
(102,'onCompleted init error'),
(103,'관리 → export'),
(105,'관리 → web target / Web.qml / legacy export'),
(109,'관리 → transfer / cancelTransfer / transferText'),
(112,'Build.ps1 / manifest.csv / ui/desktop.py / ui/public_live.py'),
(117,'Bridge.call / poll / frames / input / edit')]
gaps={
2:'Isolated process profile only, registry not assessed',5:'App list verified, PIN stdin untested',6:'Capture exit code verified, file contents untested',7:'Internal fixtures deliberately excluded',11:'Names may be saved before successful resolution',13:'No known advertiser test in GUI',14:'Disabled by offline startup',16:'Details line elided',23:'Ephemeral test identity only',28:'Assignment persisted, no remote launch on synthetic address',30:'Replace confirmation not implemented',33:'Grid templates and independent axes, no arbitrary templates',37:'12px draggable split region',40:'Preset shortcut conflict checks limited',43:'Fullscreen workspace only',45:'Active pane proxy, no timestamped history',48:'Disconnect then connect, no reconnect fault injection',52:'Warnings incomplete',54:'Immediate save, no close prompt',56:'Generation checks on activation and input, press race not comprehensively tested',57:'Settings and Esc only, OS focus-loss not checked',58:'Button received, edges untested',59:'Relative within image only',60:'Button only',61:'Explicit switch guard only',62:'OS shortcut interception not implemented',64:'Partial bindings',65:'Partial, F6 fixture omitted',67:'No physical touch test',68:'No physical controller test',69:'No physical controller test',70:'No physical controller test',71:'QHD persisted offline only',78:'SDR-only renderer, no HDR playback',86:'Qt compositor pacing untested',87:'Basic counters only',88:'No benchmark',90:'Offline settings roundtrip only',91:'Partial hide/pin controls',92:'Font and theme coverage incomplete',93:'Korean UI, language persisted only',94:'No runtime translation',95:'Inline help only',96:'No external integration test',98:'OS text scaling untested',99:'No multi-monitor test',100:'Same mode restart, unknown data retained',101:'New copy only',102:'Errors shown, no repair flow',103:'New copy export only',104:'Web rendering untested',105:'Mixed export untested',106:'Explicit text entry only',107:'File path entry, no fixture transfer',108:'Move not tested',109:'Transfer cancellation not tested',110:'SkipEngine with pinned DLL',111:'File manifest, no signature',112:'Local incremental build',113:'No direct malformed ABI tests',114:'Mode and generation observed',115:'Visual frames only',116:'B pointer only',117:'Swap undo only'}
observed.update({4:'-stream.png',13:'-loopback.png',18:'-search-title.png',30:'-replacement.txt',33:'-main-two.png',52:'-av1-failed.png',53:'-F4.png',57:'-trace.jsonl',62:'-remote-foreground-denied.png',65:'-F4.png',66:'-F9.png',75:'-av1-recovered.png',93:'-english-settings.png',94:'-english.png',102:'-recovered.png'})
gaps.update({
4:'Loopback Desktop only. -stream.txt contains the ready generation and profile comparison.',
5:'Private stdin --pair and --applist, see -pair.txt and -cli.txt.',
13:'Local advertiser only, discoverLoopbackOnly=true. Real LAN untested.',
18:'Delta App belongs to Alpha in the synthetic app cache.',
30:'Desktop retained on cancellation and quit failure. Second replaced Desktop after approval. One loopback host.',
33:'Main plus two stored on disk. Arbitrary templates not tested.',
37:'Separate 44px divider controls and numeric dialog. Process tree only, no physical touch.',
52:'AV1 unavailable on host. Persistent cause plus F8 recovery. Other warnings untested.',
57:'Settings, Escape and minimization checked, no physical focus switch.',
62:'Engine declined Win32 foreground grant. Local policy and release observed. Win and Alt+Tab interception untested.',
65:'F4 management. F6 is fixture-only (shipped main.rs 1893 and 2209), deliberately excluded from public bindings.',
66:'F7, F8 and F9 observed. F6 restricted to shipped test fixture.',
75:'Failed AV1 negotiation followed by H264 frames. Other codecs not assessed.',
91:'Panel controls in management. Full persistence and all panel combinations untested.',
93:'English profile and settings. Translation coverage of other locales or all dynamic errors unverified.',
94:'English profile read without mutation. Multi-process locale isolation not assessed.',
98:'Process font stress only. No OS-wide setting change.',
102:'Malformed source retained. New profile created in separate directory.',
110:'Staged installer with pinned engine/bin copy. See -runtime.txt and -cli-modules.txt.',
112:'Fresh QA build differs from r02. No byte reproducibility assertion.'})
observed.update({45:'-recent-reopen.png',54:'-close-question.png',64:'-host-menu.png',87:'-split-active.png',93:'-locale-he-settings.png',94:'-locale-en.png',95:'-help.png'})
gaps.update({
45:'-history.json: newest generation B first, unrelated timestamp 30 retained, registration alone no history.',
54:'Rename cancel/discard/save and restart checked. Other pending forms not exhaustively tested.',
64:'F24+M/F through both launchers. Offscreen reserved keys and duplicate validation. Ctrl+Y custom mapping dispatched once.',
87:'Actual B-only stats and reconnect generation. Recovery request injection tested by engine only, see handoff/engine/r05.',
93:'System, Korean, English, Hebrew, Kurdish and Traditional Chinese samples. Fallback to English for missing legacy entries.',
94:'Concurrent matched profile pairs via locale_test.py. Non-exhaustive string coverage.',
95:'F1 dialog and dismissal. See ui-help-bindings.png for configured bindings.'})
if sys.argv[1]=='151-r06':
    observed.update({28:'-app-state.jsonl',30:'-app-state.jsonl',37:'-layout-1280.png',64:'-keys-reopened.png',65:'-F10.png',101:'-import.txt'})
    gaps.update({28:'Replacement preflight, cancel and failed quit unchanged. Desktop→2 only after confirmation.',
        30:'Disk assignment, live generation and PID recorded before confirmation, on cancel, failed quit and success.',
        37:'See edges.jsonl and Qt tree captures for 10/90 sizing and edit-mode action exclusion.',
        60:'Only left down/up verified end to end. Right/side receiver interoperability remains failed per handoff/engine/qa060.',
        64:'F24+M/F plus reserved and duplicate rejection and persisted two bindings through both CMD. Ctrl+Y dispatch tested offscreen.',
        65:'Default F10 settings. Direct F10 command search and F4 device search. F6 legacy fixture only.',
        101:'JSON, JSON plus companion INI and overwrite rejection through both CMD. Source bytes unchanged.'})
with (out/'ui-coverage.csv').open('w',encoding='utf-8-sig',newline='') as f:
    w=csv.writer(f)
    w.writerow(['ID','feature','launcher','route','scope','engineering evidence','limitation'])
    for row in sources:
        n=int(row['ID'][3:])
        for mode in ['Default','Direct']:
            path=next(p for upper,p in paths if n<=upper)
            proof=mode+observed[n] if n in observed else ''
            if n in [104,105] and mode=='Direct':path='Direct v1 only'
            if proof:assert (out/proof).exists(),proof
            w.writerow([row['ID'],row['Feature'],mode,path,'Observed subset' if proof else 'Not verified through launcher',proof,gaps.get(n,'Full case pending independent QA')])
assert len(sources)==117
