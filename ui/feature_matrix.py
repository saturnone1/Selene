# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import subprocess,os,sys
from pathlib import Path
build=sys.argv[1]
for case in sys.argv[2:]:
    for mode in (['Default'] if case=='edges' else ['Default','Direct']):
        rel=build+'/'+os.getenv('ML_RUN_TAG','')+case
        path=Path('handoff/ui')/rel;path.mkdir(exist_ok=True)
        env=dict(os.environ,ML_TEST_MODE=mode,ML_RECOVERY_TEST='1',ML_TEST_APPS='shipped',ML_GEOMETRY='contain',ML_FEATURE16=case,QT_SCALE_FACTOR='1.25' if case=='edges' else '1',ML_TEST_OUTPUT=rel,ML_TEST_DIR='builds',PYTHONUTF8='1')
        with (path/(mode+'-run.txt')).open('x') as f:
            ret=subprocess.run([sys.executable,'-B','-u','ui/public_live.py',build],env=env,stdout=f,stderr=subprocess.STDOUT)
        print(case,mode,ret.returncode,flush=True)
