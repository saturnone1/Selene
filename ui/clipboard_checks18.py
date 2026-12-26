# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import sys
sys.path.insert(0,'ui')
import plain_clipboard as clip
from unittest.mock import patch
# Disallow every real clipboard API. Supply in-memory format and sequence fixtures only.
with patch.multiple(clip,open_clip=lambda h:1,close_clip=lambda:1,formats=lambda x:0,sequence=lambda:9):
 for case,fn in [('changed',lambda:clip.publish(1,8,'abc')),('nul',lambda:clip.validate('a\x00')),('oversize',lambda:clip.validate('A'*65537))]:
    try:fn()
    except ValueError:print(case,'rejected')
    else:raise AssertionError(case)
 assert len(clip.validate('A'*65536))==65536
 with patch.object(clip,'formats',lambda x:15):
    try:clip.read(1)
    except ValueError:print('nontext rejected')
    else:raise AssertionError('nontext')
print('64 KiB accepted. No live clipboard access.')
