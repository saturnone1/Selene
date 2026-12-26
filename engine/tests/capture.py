# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Capture only the client area of our disposable native window (Windows, Pillow)."""
import ctypes as c
from ctypes import wintypes as w
import json
from pathlib import Path
import subprocess
import tempfile
import time
from PIL import Image

u, g = c.windll.user32, c.windll.gdi32
def bind(dll,name,result,*args):
    f=getattr(dll,name)
    f.restype=result
    f.argtypes=args
    return f
dc=bind(u,"GetDC",w.HDC,w.HWND)
create_dc=bind(g,"CreateCompatibleDC",w.HDC,w.HDC)
bitmap=bind(g,"CreateCompatibleBitmap",w.HANDLE,w.HDC,c.c_int,c.c_int)
select=bind(g,"SelectObject",w.HANDLE,w.HDC,w.HANDLE)
print_window=bind(u,"PrintWindow",w.BOOL,w.HWND,w.HDC,w.UINT)
bits=bind(g,"GetDIBits",c.c_int,w.HDC,w.HANDLE,w.UINT,w.UINT,c.c_void_p,c.c_void_p,w.UINT)
delete=bind(g,"DeleteObject",w.BOOL,w.HANDLE)
delete_dc=bind(g,"DeleteDC",w.BOOL,w.HDC)
release=bind(u,"ReleaseDC",c.c_int,w.HWND,w.HDC)
def main():
    base=Path(__file__).resolve().parents[1]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        doc={"version":1,"defaults":{},"panes":[{"id":"A"},{"id":"B","target":{"kind":"web"}},{"id":"C"}],"layout":{"direction":"horizontal","sizes":[3,2],"children":[{"pane":"A"},{"direction":"vertical","sizes":[2,3],"children":[{"pane":"B"},{"pane":"C"}]}]}}
        profile=root/"example.json"
        profile.write_text(json.dumps(doc),encoding="utf-8")
        p=subprocess.Popen([base/"target/release/moonlight-workspace.exe","--profile",profile],cwd=root)
        windows=[]
        @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
        def own(h,_):
            pid=w.DWORD()
            u.GetWindowThreadProcessId(h,c.byref(pid))
            if pid.value==p.pid and u.IsWindowVisible(h):
                windows.append(h)
            return True
        try:
            for _ in range(100):
                u.EnumWindows(own,0)
                if windows: break
                time.sleep(.05)
            h=windows[0]
            r=w.RECT()
            u.GetClientRect(h,c.byref(r))
            width,height=r.right,r.bottom
            screen=dc(h)
            mem=create_dc(screen)
            bmp=bitmap(screen,width,height)
            old=select(mem,bmp)
            try:
                assert print_window(h,mem,1)
                select(mem,old)
                header=(c.c_int32*10)(40,width,-height,32<<16|1)
                data=c.create_string_buffer(width*height*4)
                assert bits(mem,bmp,0,height,data,header,0)==height
                picture=Image.frombytes("RGB",(width,height),data.raw,"raw","BGRX")
                assert picture.getpixel((width//4,height//2))!=picture.getpixel((3*width//4,height//2))
                picture.save(base/"evidence/native-window.png")
                print(f"PASS private HWND {width}x{height}, distinct selected pane pixels")
            finally:
                delete(bmp)
                delete_dc(mem)
                release(h,screen)
            u.PostMessageW(h,0x10,0,0)
            assert p.wait(5)==0
        finally:
            if p.poll() is None:
                p.kill()
                p.wait()
if __name__=="__main__":
    main()
