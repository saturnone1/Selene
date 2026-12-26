# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Serial public launcher runs. UI owns one dedicated capture port set."""
import os,sys,subprocess
from pathlib import Path
base=Path(__file__).resolve().parents[1]
os.chdir(base)
build=sys.argv[1]
for fit in ('contain','stretch'):
    for scale in ('1','1.25','1.5','2'):
        for mode in ('Default','Direct'):
            rel=build+'/'+fit+'-'+scale
            folder=base/'handoff/ui'/rel
            folder.mkdir(exist_ok=True)
            log=folder/(mode+'-run.txt')
            if log.exists():continue
            env=dict(os.environ,ML_TEST_MODE=mode,ML_RECOVERY_TEST='1',ML_TEST_APPS='shipped',ML_GEOMETRY=fit,QT_SCALE_FACTOR=scale,ML_TEST_OUTPUT=rel,ML_TEST_DIR='builds',PYTHONUTF8='1')
            with log.open('x') as f:
                ret=subprocess.run([sys.executable,'-B','-u','ui/public_live.py',build],env=env,stdout=f,stderr=subprocess.STDOUT)
            print(rel,mode,ret.returncode,flush=True)
