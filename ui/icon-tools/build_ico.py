# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import struct, sys, io, hashlib
from PySide6.QtCore import QBuffer, QIODevice
sys.path.insert(0,'.')
from render import render
S=[16,24,32,48,64,128,256]
ims=[]
for n in S:
    im=render("moonlight-moon-small.svg" if n<=32 else "moonlight-moon.svg",n)
    b=QBuffer(); b.open(QIODevice.WriteOnly); im.save(b,"PNG"); ims.append(bytes(b.data()))
hdr=struct.pack("<HHH",0,1,len(S)); off=6+16*len(S); ent=b""; body=b""
for n,d in zip(S,ims):
    ent+=struct.pack("<BBBBHHII",n%256,n%256,0,0,1,32,len(d),off+len(body)); body+=d
open("moonlight.ico","wb").write(hdr+ent+body)
for n in (256,64,32,16):
    open(f"moonlight-{n}.png","wb").write(ims[S.index(n)])
