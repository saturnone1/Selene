# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Correlate PrintWindow samples, window state and independent Qt frameSwapped."""
import csv,json,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]/'handoff/ui'
build=sys.argv[1] if len(sys.argv)>1 else '151-r05'
out=root/build
with (out/'transitions.csv').open('w',encoding='utf8',newline='') as f:
    w=csv.writer(f)
    w.writerow(['build','launcher','frames','black_indices','minimized_indices','black_not_minimized_at_end','overlap_focus_restore','qt_swaps_during_black','first_slot_generation_frames','last_slot_generation_frames'])
    for run in ('151-r05-compare-r04',build):
        for mode in ('Default','Direct'):
            p=root/run
            samples=list(csv.DictReader((p/(mode+'-recorder.csv')).open()))
            black=[int(t['index']) for t in samples if t['black']=='1']
            mini=[int(t['index']) for t in samples if t['minimized']=='1']
            visible_black=set(black)-set(mini)
            trace=[json.loads(line) for line in (p/(mode+'-trace.jsonl')).read_text().splitlines()]
            restores=[t['at'] for prev,t in zip(trace,trace[1:]) if not prev['focused'] and t['focused'] and t['fullscreen']]
            overlaps=[i for i in visible_black if any(int(samples[i]['start_ms'])<=time<=int(samples[i]['end_ms']) for time in restores)]
            swapped=[]
            if run==build and black:
                t0=int(samples[min(black)]['start_ms'])
                t1=int(samples[max(black)]['end_ms'])
                swapped=[t.split() for t in (p/(mode+'-trace.jsonl.render')).read_text().splitlines() if t0<=int(t.split()[0])<=t1]
            w.writerow(['151-r04' if 'compare' in run else run,mode,len(samples),black,mini,len(visible_black),overlaps,len(swapped) if run==build else 'not instrumented',swapped[0][1:] if swapped else '',swapped[-1][1:] if swapped else ''])
            assert not visible_black-set(overlaps)
            assert (p/(mode+'-live.mp4')).stat().st_size>50000
            trace=[json.loads(line) for line in (p/(mode+'-trace.jsonl')).read_text().splitlines()]
            assert any(t['active']=='B' and t['selected']=='C' for t in trace)
            assert any(not t['focused'] and not t['active'] and t['fullscreen'] for t in trace)
