# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Explicit Windows plain Unicode transfers. Never log text or replace newer clipboard data."""
import ctypes as c
from contextlib import contextmanager

u=c.WinDLL('user32',use_last_error=True)
k=c.WinDLL('kernel32',use_last_error=True)
P=c.c_void_p
U=c.c_uint

def proto(lib,name,result,*args):
    api=getattr(lib,name)
    api.argtypes=args
    api.restype=result
    return api

open_clip=proto(u,'OpenClipboard',c.c_int,P)
close_clip=proto(u,'CloseClipboard',c.c_int)
formats=proto(u,'EnumClipboardFormats',U,U)
sequence=proto(u,'GetClipboardSequenceNumber',U)
get_data=proto(u,'GetClipboardData',P,U)
set_data=proto(u,'SetClipboardData',P,U,P)
empty=proto(u,'EmptyClipboard',c.c_int)
size=proto(k,'GlobalSize',c.c_size_t,P)
alloc=proto(k,'GlobalAlloc',P,U,c.c_size_t)
free=proto(k,'GlobalFree',P,P)
lock=proto(k,'GlobalLock',P,P)
unlock=proto(k,'GlobalUnlock',c.c_int,P)

def validate(text):
    if '\x00' in text or len(text.encode('utf8'))>65536:
        raise ValueError('Invalid or oversized text')
    return text

@contextmanager
def plain(hwnd):
    if not open_clip(hwnd):
        raise ValueError('Clipboard busy')
    try:
        fmt=0
        while True:
            c.set_last_error(0)
            fmt=formats(fmt)
            if not fmt:
                if c.get_last_error():
                    raise ValueError('Cannot verify clipboard formats')
                break
            if fmt not in (1,7,13,16):
                raise ValueError('Only plain text clipboard formats are supported')
        yield
    finally:
        close_clip()

def read(hwnd):
    with plain(hwnd):
        data=get_data(13)
        n=size(data) if data else 0
        if not 2<=n<=131074:
            raise ValueError('Missing or oversized Unicode text')
        ptr=lock(data)
        if not ptr:
            raise ValueError('Clipboard unavailable')
        try:
            raw=c.string_at(ptr,n//2*2)
        finally:
            unlock(data)
        for i in range(0,len(raw),2):
            if raw[i:i+2]==b'\0\0':
                return validate(raw[:i].decode('utf-16-le'))
        raise ValueError('Invalid Unicode text')

def publish(hwnd,expected,text):
    raw=(validate(text)+'\0').encode('utf-16-le')
    with plain(hwnd):
        if not expected or sequence()!=expected:
            raise ValueError('Local clipboard changed. Received text discarded.')
        data=alloc(2,len(raw))
        if not data:
            raise ValueError('Clipboard allocation failed')
        try:
            ptr=lock(data)
            if not ptr:
                raise ValueError('Clipboard unavailable')
            try:
                c.memmove(ptr,raw,len(raw))
            finally:
                unlock(data)
            if not empty() or not set_data(13,data):
                raise ValueError('Clipboard write failed')
            data=None
        finally:
            if data:
                free(data)
