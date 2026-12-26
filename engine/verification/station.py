# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Launch a test in a brand-new, noninteractive Win32 window station.
No clipboard operation unless the test and observer verify the station."""
import ctypes as c,uuid,sys,subprocess as sp
from ctypes import wintypes as w
u=c.WinDLL('user32',use_last_error=True)
def api(name,ret,*args):
    f=getattr(u,name); f.restype=ret;f.argtypes=args;return f
P=c.c_void_p
def current():
    h=api('GetProcessWindowStation',w.HANDLE)()
    name=c.create_unicode_buffer(256)
    assert api('GetUserObjectInformationW',w.BOOL,w.HANDLE,c.c_int,P,w.DWORD,P)(h,2,name,c.sizeof(name),None)
    return name.value
def launch(script,name):
    old=api('GetProcessWindowStation',w.HANDLE)()
    create=api('CreateWindowStationW',w.HANDLE,w.LPCWSTR,w.DWORD,w.DWORD,P)
    station=create(name,0,0x37f,None)
    assert station,c.get_last_error()
    switch=api('SetProcessWindowStation',w.BOOL,w.HANDLE)
    assert switch(station),c.get_last_error()
    try:
        assert current()==name
        desktop=api('CreateDesktopW',w.HANDLE,w.LPCWSTR,P,P,w.DWORD,w.DWORD,P)('Fixture',None,None,0,0x1ff,None)
        assert desktop,c.get_last_error()
        from ctypes.wintypes import DWORD,HANDLE,LPWSTR
        class Startup(c.Structure):
            _fields_=[('cb',DWORD),('lpReserved',LPWSTR),('lpDesktop',LPWSTR),('lpTitle',LPWSTR),*[(n,DWORD) for n in ['x','y','w','h','cx','cy','attr','flags']],('show',w.WORD),('res',w.WORD),('data',P),('stdin',HANDLE),('stdout',HANDLE),('stderr',HANDLE)]
        class Info(c.Structure):
            _fields_=[('proc',HANDLE),('thread',HANDLE),('pid',DWORD),('tid',DWORD)]
        si=Startup();si.cb=c.sizeof(si);si.lpDesktop=name+'\\Fixture'
        pi=Info()
        k=c.WinDLL('kernel32',use_last_error=True)
        cmd=c.create_unicode_buffer(sp.list2cmdline([sys.executable,'-B',script,'child',name]))
        f=k.CreateProcessW;f.argtypes=[LPWSTR,LPWSTR,P,P,w.BOOL,DWORD,P,LPWSTR,P,P]
        assert f(sys.executable,cmd,None,None,False,0x08000000,None,None,c.byref(si),c.byref(pi)),c.get_last_error()
        assert k.WaitForSingleObject(HANDLE(pi.proc),150000)==0
    finally:
        assert switch(old)

