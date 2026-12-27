# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Commands of the Selene program: pair, list, stream, quit and open.

pair, list and quit finish without a window. stream and open go on to the workspace window.
Option names follow the command line of the Moonlight Qt client.
"""
import argparse
import csv
import ctypes
import json
import os
import re
import sys
import time

import hostos

RESOLUTIONS = {"720": "1280x720", "1080": "1920x1080", "1440": "2560x1440", "4K": "3840x2160"}
# Option: help. The first group is stored per stream, the second for the workspace.
STREAM_FLAGS = {
    "vsync": "V-Sync",
    "frame-pacing": "frame pacing",
    "hdr": "HDR",
    "yuv444": "YUV 4:4:4",
    "audio-on-host": "sound on the host as well",
    "mouse-buttons-swap": "swapped mouse buttons",
    "reverse-scroll-direction": "reversed scroll direction",
    "host-display-changes": "display mode changes on the host",
    "keep-awake": "keep this display awake",
    "performance-overlay": "stream statistics",
}
WORKSPACE_FLAGS = {
    "quit-after": ("quitAppAfter", "quit the app on the host when disconnecting"),
    "absolute-mouse": ("absoluteMouseMode", "absolute mouse position, for desktops"),
    "touchscreen-trackpad": ("touchTrackpad", "touch screen as a trackpad"),
    "mute-on-focus-loss": ("muteInBackground", "mute in the background"),
    "background-gamepad": ("backgroundGamepad", "gamepad input in the background"),
    "swap-gamepad-buttons": ("swapGamepadButtons", "swapped A/B and X/Y"),
}
# These belong to the workspace of the user, not to its settings.
CONTENT = {"version", "panes", "layout", "presets", "activePane", "started"}


class Failure(Exception):
    pass


def number(low, high):
    def parse(text):
        if not text.isdecimal() or not low <= int(text) <= high:
            raise argparse.ArgumentTypeError(f"expected a number from {low} to {high}")
        return int(text)
    return parse


def resolution(text):
    match = re.fullmatch(r"(\d{3,4})x(\d{3,4})", text)
    if not match or any(int(n) % 2 for n in match.groups()):
        raise argparse.ArgumentTypeError("expected WIDTHxHEIGHT with even numbers")
    return text


def pin(text):
    if not re.fullmatch(r"[0-9]{4}", text):
        raise argparse.ArgumentTypeError("expected four digits")
    return text


def parser():
    root = argparse.ArgumentParser(prog="Selene", allow_abbrev=False)
    commands = root.add_subparsers(dest="name", required=True, metavar="COMMAND")

    def command(name, text, host=True):
        made = commands.add_parser(name, help=text, description=text, allow_abbrev=False)
        if host:
            made.add_argument("host", help="address, address:port, or the name of a registered PC")
        return made

    pair = command("pair", "Pair with a host")
    pair.add_argument("--pin", type=pin, help="four digits to enter on the host (default: random)")
    listing = command("list", "List the apps of a paired host")
    listing.add_argument("--csv", action="store_true", help="name, ID and whether it runs, as CSV")
    command("quit", "Quit the app that runs on a paired host")
    stream = command("stream", "Stream an app in a window of its own")
    stream.add_argument("app", help="app name as in 'list'")
    size = stream.add_mutually_exclusive_group()
    for flag, value in RESOLUTIONS.items():
        size.add_argument(f"--{flag}", dest="resolution", action="store_const", const=value, help=value)
    size.add_argument("--resolution", type=resolution, metavar="WxH")
    stream.add_argument("--fps", type=number(10, 480))
    stream.add_argument("--bitrate", type=number(500, 500000), metavar="KBPS")
    stream.add_argument("--packet-size", type=number(512, 1392), metavar="BYTES")
    stream.add_argument("--video-codec", choices=["auto", "H.264", "HEVC", "AV1"])
    stream.add_argument("--video-decoder", choices=["auto", "software", "hardware"])
    stream.add_argument("--audio-config", choices=["stereo", "5.1-surround", "7.1-surround"])
    stream.add_argument("--display-mode", choices=["windowed", "borderless", "maximized", "fullscreen"])
    stream.add_argument("--capture-system-keys", choices=["never", "fullscreen", "always"])
    for flag, text in [*STREAM_FLAGS.items(), *((k, v[1]) for k, v in WORKSPACE_FLAGS.items())]:
        stream.add_argument(f"--{flag}", action=argparse.BooleanOptionalAction, help=text)
    workspace = command("open", "Open the workspace, optionally with a saved layout", host=False)
    workspace.add_argument("layout", nargs="?", help="name of a saved layout")
    workspace.add_argument("--connect", action="store_true", help="connect the visible panes")
    return root


def settings(options):
    """Stream options as (per-stream defaults, workspace settings)."""
    given = {k.replace("_", "-"): v for k, v in vars(options).items() if v is not None}
    stream = {k: str(given[k]) for k in ("resolution", "fps", "bitrate", "packet-size", "video-codec", "video-decoder") if k in given}
    if "audio-config" in given:
        stream["audio-config"] = given["audio-config"].removesuffix("-surround")
    stream.update({k: "true" if given[k] else "false" for k in STREAM_FLAGS if k in given})
    workspace = {key: given[k] for k, (key, _) in WORKSPACE_FLAGS.items() if k in given}
    if "display-mode" in given:
        workspace["launchWindow"] = given["display-mode"]
    if "capture-system-keys" in given:
        workspace["systemKeys"] = dict(never="local", fullscreen="fullscreen", always="remote")[given["capture-system-keys"]]
    return stream, workspace


class Engine:
    """The engine without a window. It reads the profile; only `register` writes it."""

    def __init__(self, folder, profile, identity, mode):
        self.library, self.keep = hostos.load_engine(folder)
        self.library.ml_call.argtypes = [ctypes.c_char_p]
        self.library.ml_call.restype = ctypes.c_char_p
        profile.parent.mkdir(parents=True, exist_ok=True)
        self.start = dict(op="init", profile=str(profile), identity=str(identity), mode=mode)

    def __enter__(self):
        self.doc = self.call(**self.start)["doc"]
        return self

    def __exit__(self, *_):
        self.call(op="shutdown")

    def call(self, **request):
        result = json.loads(self.library.ml_call(json.dumps(request, ensure_ascii=False).encode()))
        if not result.get("ok"):
            raise Failure(result.get("error") or "The engine rejected the request")
        return result

    def address(self, host):
        named = [a for a, entry in (self.doc.get("registeredHosts") or {}).items()
                 if (entry.get("name") or "").casefold() == host.casefold()]
        if len(named) > 1:
            raise Failure(f"Several registered PCs are named {host}. Use the address: {', '.join(named)}")
        return named[0] if named else self.call(op="resolve", address=host)["address"]

    def paired(self, host):
        address = self.address(host)
        if not self.call(op="paired", address=address)["paired"]:
            raise Failure(f"{host} is not paired. Pair with it first: Selene pair {host}")
        return address

    def register(self, address, name):
        """Show the PC on the Devices page."""
        hosts = dict(self.doc.get("registeredHosts") or {})
        if address not in hosts:
            for pane in self.doc.get("panes", []):
                target = pane.get("target") or {}
                known = target.get("host") or pane.get("host")
                if known and known not in hosts:
                    hosts[known] = dict(name=pane.get("name") or "")
            hosts[address] = dict(name=name)
            self.doc = self.call(op="save", doc=dict(self.doc, registeredHosts=hosts)).get("doc", self.doc)


def pair(engine, options):
    address = engine.address(options.host)
    if engine.call(op="paired", address=address)["paired"]:
        print(f"Already paired with {options.host}.")
        return
    request = dict(op="pair", address=address)
    if options.pin:
        request["pin"] = options.pin
    print(f"Enter this PIN on {options.host}: {engine.call(**request)['pin']}", flush=True)
    while (state := engine.call(op="state")["pair"])["status"] == "pending":
        time.sleep(.1)
    if state["status"] != "paired":
        raise Failure(f"Pairing failed: {state.get('error') or state['status']}")
    literal = re.fullmatch(r"[\d.]+(:\d+)?|\[?[0-9A-Fa-f:]+\]?(:\d+)?", options.host)
    engine.register(address, "" if literal else options.host)
    print(f"Paired with {options.host}.")
    if os.environ.get("SELENE_PORTABLE"):  # See portable.py. The window shows this at its first start.
        print("This is a portable copy: anyone who has its data folder can connect to this host.")


def listing(engine, options):
    result = engine.call(op="apps", address=engine.paired(options.host))
    if options.csv:
        table = csv.writer(sys.stdout, lineterminator="\n")
        table.writerow(["Name", "ID", "Running"])
        table.writerows([a["name"], a["id"], str(a["id"] == result["current"]).lower()] for a in result["apps"])
    else:
        for app in result["apps"]:
            print(app["name"])


def leave(engine, options):
    address = engine.paired(options.host)
    result = engine.call(op="apps", address=address)
    if not result["current"]:
        print(f"No app is running on {options.host}.")
        return
    engine.call(op="quitApp", address=address, appId=result["current"])
    print(next((a["name"] for a in result["apps"] if a["id"] == result["current"]), "The app") + " was quit.")


def stream(engine, options):
    address = engine.paired(options.host)
    apps = engine.call(op="apps", address=address)["apps"]
    app = next((a["name"] for a in apps if a["name"].casefold() == options.app.casefold()), None)
    if app is None:
        raise Failure(f"{options.host} has no app named {options.app}. It has: {', '.join(a['name'] for a in apps)}")
    base = {k: v for k, v in engine.doc.items() if k not in CONTENT}
    per_stream, workspace = settings(options)
    base.update(workspace, defaults={**(base.get("defaults") or {}), **per_stream})
    return address, app, base


def layout(engine, options):
    if options.layout is None:
        return None
    presets = engine.doc.get("presets") or []
    found = [p["id"] for p in presets if (p.get("name") or "").casefold() == options.layout.casefold()]
    if not found:
        names = ", ".join(p.get("name") or "" for p in presets)
        raise Failure(f"There is no saved layout named {options.layout}." + (f" Saved layouts: {names}" if names else ""))
    return found[0]


def run(words, open_engine):
    """Run a command. Returns (exit code or None, what the window needs or None, error or None)."""
    options = parser().parse_args(words)
    try:
        with open_engine() as engine:
            if options.name == "stream":
                address, app, doc = stream(engine, options)
                return None, dict(stream=(address, app), doc=doc), None
            if options.name == "open":
                return None, dict(layout=layout(engine, options), connect=options.connect), None
            dict(pair=pair, list=listing, quit=leave)[options.name](engine, options)
            return 0, None, None
    except KeyboardInterrupt:
        return 130, None, None
    except (Failure, OSError) as error:
        print(error, file=sys.stderr)
        return 1, dict(window=options.name in ("stream", "open")), str(error)
