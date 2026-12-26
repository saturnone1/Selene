# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Add the Qt-specific navigation labels to the shipped per-language catalogs."""
import json
from pathlib import Path
folder=Path(__file__).resolve().parent
data=json.loads((folder.parent/'engine/src/legacy_locales.json').read_text('utf8'))
for line in """bg|Студио|Мрежа|Устройства|Подредба|Настройки
ckb|ستۆدیۆ|دابەشکردن|ئامێرەکان|ڕێکخستن|ڕێکخستنەکان
cs|Studio|Mřížka|Zařízení|Rozložení|Nastavení
de|Studio|Raster|Geräte|Layout|Optionen
el|Στούντιο|Πλέγμα|Συσκευές|Διάταξη|Ρυθμίσεις
eo|Studio|Krado|Aparatoj|Aranĝo|Agordoj
es|Estudio|Dividir|Equipos|Diseño|Ajustes
et|Stuudio|Ruudustik|Seadmed|Paigutus|Sätted
fr|Studio|Grille|Appareils|Plan|Réglages
he|סטודיו|פיצול|מכשירים|פריסה|הגדרות
hi|स्टूडियो|ग्रिड|डिवाइस|लेआउट|सेटिंग
hu|Stúdió|Rács|Eszközök|Elrendezés|Beállítások
it|Studio|Griglia|Dispositivi|Layout|Opzioni
ja|スタジオ|分割|デバイス|配置|設定
lt|Studija|Tinklelis|Įrenginiai|Išdėstymas|Nuostatos
nb_no|Studio|Rutenett|Enheter|Oppsett|Innstillinger
nl|Studio|Raster|Apparaten|Indeling|Instellingen
pl|Studio|Siatka|Urządzenia|Układ|Opcje
pt|Estúdio|Grelha|Dispositivos|Disposição|Opções
pt_br|Estúdio|Grade|Dispositivos|Layout|Ajustes
ru|Студия|Сетка|Устройства|Макет|Настройки
sv|Studio|Rutnät|Enheter|Layout|Inställningar
ta|ஸ்டுடியோ|பிரிவு|சாதனங்கள்|அமைப்பு|அமைப்புகள்
th|สตูดิโอ|แบ่งจอ|อุปกรณ์|เค้าโครง|ตั้งค่า
tr|Stüdyo|Izgara|Cihazlar|Düzen|Ayarlar
uk|Студія|Сітка|Пристрої|Макет|Параметри
vi|Studio|Chia|Thiết bị|Bố cục|Cài đặt
zh_cn|工作室|分屏|设备|布局|设置
zh_tw|工作室|分割|裝置|配置|設定""".splitlines():
    code,*labels=line.split('|')
    data[code].update(zip(('Studio','Split','Devices','Layout','Settings'),labels,strict=True))
for line in (folder/'rtl.tsv').read_text('utf8').splitlines():
    if not line:continue
    key,he,ckb=line.split('|')
    data['he'][key]=he
    data['ckb'][key]=ckb
(folder/'assets/legacy_locales.json').write_text(json.dumps(data,ensure_ascii=False,indent=1)+'\n',encoding='utf8')
