# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""A wired Xbox 360 pad made with Linux uinput, for tests. Needs write access to /dev/uinput."""
import fcntl
import os
import struct
import threading

EV_SYN, EV_KEY, EV_ABS, EV_FF, EV_UINPUT = 0, 1, 3, 0x15, 0x0101
FF_RUMBLE, FF_GAIN = 0x50, 0x60
SOUTH, EAST = 0x130, 0x131
KEYS = (SOUTH, EAST, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e)
STICK, TRIGGER, HAT = (-32768, 32767), (0, 255), (-1, 1)
AXES = {0: STICK, 1: STICK, 2: TRIGGER, 3: STICK, 4: STICK, 5: TRIGGER, 0x10: HAT, 0x11: HAT}
EVENT = "qqHHi"
EFFECT = "HhHHHHHxxHH28x"  # struct ff_effect with its rumble member
UPLOAD = "Ii" + EFFECT + "48x"


class VirtualPad:
    def __init__(self):
        self.rumbles, self.effects = [], {}
        self.fd = os.open("/dev/uinput", os.O_RDWR)
        for request, codes in ((0x40045564, (EV_KEY, EV_ABS, EV_FF)), (0x40045565, KEYS),
                               (0x40045567, AXES), (0x4004556b, (FF_RUMBLE,))):
            for code in codes:
                fcntl.ioctl(self.fd, request, code)
        for code, (low, high) in AXES.items():
            fcntl.ioctl(self.fd, 0x401c5504, struct.pack("Hxx6i", code, 0, low, high, 0, 0, 0))
        fcntl.ioctl(self.fd, 0x405c5503, struct.pack("4H80sI", 3, 0x045e, 0x028e, 0x0114, b"Selene test pad", 16))
        fcntl.ioctl(self.fd, 0x5501)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        """Answer the kernel's rumble requests, as a pad driver does."""
        while True:
            try:
                data = os.read(self.fd, struct.calcsize(EVENT))
            except OSError:
                return
            _, _, kind, code, value = struct.unpack(EVENT, data)
            if kind == EV_UINPUT and code == 1:
                block = bytearray(struct.pack("I100x", value))
                fcntl.ioctl(self.fd, 0xc06855c8, block)
                fields = struct.unpack(UPLOAD, block)
                self.effects[fields[3]] = fields[-2:]
                fcntl.ioctl(self.fd, 0x406855c9, block)
            elif kind == EV_UINPUT and code == 2:
                block = bytearray(struct.pack("I8x", value))
                fcntl.ioctl(self.fd, 0xc00c55ca, block)
                fcntl.ioctl(self.fd, 0x400c55cb, block)
            elif kind == EV_FF and code < FF_GAIN and value:
                self.rumbles.append(self.effects.get(code))

    def send(self, kind, code, value):
        for event in ((kind, code, value), (EV_SYN, 0, 0)):
            os.write(self.fd, struct.pack(EVENT, 0, 0, *event))

    def key(self, code, down):
        self.send(EV_KEY, code, int(down))

    def close(self):
        fcntl.ioctl(self.fd, 0x5502)
        os.close(self.fd)
