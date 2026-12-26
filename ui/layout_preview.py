# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Use real isolated launchers with synthetic offline assignments."""
import json,os,tempfile
from pathlib import Path
cases=['empty','mixed','same']
def fixture(case):
    seq='CBDA' if case=='same' else 'ABCD'
    hosts={'192.0.2.1:47989':{'name':'Studio'},'192.0.2.2:47989':{'name':'Studio'}}
    panes=[dict(id=k) for k in 'ABCD']
    if case!='empty':panes[0].update(host=next(iter(hosts)),app='Desktop')
    if case=='same':panes[2].update(host=list(hosts)[1],app='Desktop')
    return dict(version=1,language='ko',activePane='A',panes=panes,defaults={},layout=dict(direction='vertical',children=[dict(direction='horizontal',children=[dict(pane=i) for i in row]) for row in [seq[:2],seq[2:]]]),registeredHosts=hosts,presets=[])
def ids(node):
    return node['pane'] if 'pane' in node else ''.join(ids(x) for x in node['children'])
def run(mode,case):
    from desktop import Client,out,build
    with tempfile.TemporaryDirectory() as temp:
        folder=Path(temp);doc=fixture(case)
        os.environ['ML_TEST_TRACE_SUFFIX']='-'+case
        (folder/'work.json').write_text(json.dumps(doc))
        v=Client(folder,mode)
        try:
            initial=v.path.read_bytes()
            def stage(tag):
                v.snap(case+'-'+tag)
                current=v.doc()
                order=ids(current['layout'])
                print(mode,case,tag,order,flush=True)
                with (out/(mode+'-'+case+'.jsonl')).open('a') as f:
                    print(json.dumps(dict(tag=tag,order=order,originalBytes=v.path.read_bytes()==initial,assignments=[(x['id'],x.get('host')) for x in current['panes']])),file=f)
                return order
            v.click(580,34)
            orig=stage('start')
            v.click(160,255);v.click(480,460)
            assert stage('draft')==orig and v.path.read_bytes()==initial
            v.click(655,600)
            assert stage('cancel')==orig and v.path.read_bytes()==initial
            v.click(805,215);v.click(805,426)
            assert stage('list')==orig and v.path.read_bytes()==initial
            v.click(740,600)
            assert stage('applied')==orig[-1]+orig[1:3]+orig[0]
            after=v.doc()
            v.click(586,600)
            assert stage('undo')==orig
            restored=v.doc()
            assert after['panes']==restored['panes'] and restored['registeredHosts']==after['registeredHosts']
        finally:v.close()
if __name__=='__main__':
    for mode in ('Default','Direct'):
        for case in cases:run(mode,case)
