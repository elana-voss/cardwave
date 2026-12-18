"""Measures the icons Windows has for the open windows of programs, which the taskbar draws (fix 14 of 246).

`python tools/window_icon.py [program.exe ...] [--save DIR]`, default cardwave.exe: for each visible top-level
window of those programs a line per icon it holds (WM_GETICON big, small, small2; the class's big and small):
its size in pixels and the box its drawing fills (pixels not fully transparent), as a share of the side.
`--save DIR` also writes each icon as a PNG there. Windows only; stdlib only (ctypes, zlib), no Pillow.

Traps: a window answers WM_GETICON only while its thread runs messages, hence SendMessageTimeout. The icon
handles are the window's, never destroyed here; the bitmaps GetIconInfo makes are.
"""

import ctypes
import os
import struct
import sys
import zlib
from ctypes import wintypes

user32, gdi32, kernel32 = ctypes.windll.user32, ctypes.windll.gdi32, ctypes.windll.kernel32
user32.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM,
                                       wintypes.UINT, wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
user32.GetClassLongPtrW.restype = ctypes.c_size_t
user32.GetClassLongPtrW.argtypes = [wintypes.HWND, ctypes.c_int]
# 64-bit handles: without these, ctypes passes them as 32-bit ints and fails.
user32.GetDC.restype = wintypes.HDC
user32.GetDC.argtypes = [wintypes.HWND]
user32.ReleaseDC.argtypes = [wintypes.HWND, wintypes.HDC]
gdi32.GetObjectW.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p]
gdi32.GetDIBits.argtypes = [wintypes.HDC, wintypes.HBITMAP, wintypes.UINT, wintypes.UINT, ctypes.c_void_p,
                            ctypes.c_void_p, wintypes.UINT]
gdi32.DeleteObject.argtypes = [wintypes.HANDLE]
WM_GETICON, SOURCES = 0x7F, (("big", 1), ("small", 0), ("small2", 2))
CLASS_SOURCES = (("class big", -14), ("class small", -34))


class ICONINFO(ctypes.Structure):
    _fields_ = [("fIcon", wintypes.BOOL), ("xHotspot", wintypes.DWORD), ("yHotspot", wintypes.DWORD),
                ("hbmMask", wintypes.HBITMAP), ("hbmColor", wintypes.HBITMAP)]


class BITMAP(ctypes.Structure):
    _fields_ = [("bmType", wintypes.LONG), ("bmWidth", wintypes.LONG), ("bmHeight", wintypes.LONG),
                ("bmWidthBytes", wintypes.LONG), ("bmPlanes", wintypes.WORD), ("bmBitsPixel", wintypes.WORD),
                ("bmBits", ctypes.c_void_p)]


def program(hwnd):
    """The file name of the program owning the window, lower case; '' when it cannot be read."""
    pid = wintypes.DWORD()
    user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
    handle = kernel32.OpenProcess(0x1000, False, pid.value)  # PROCESS_QUERY_LIMITED_INFORMATION
    if not handle:
        return ""
    try:
        buf, size = ctypes.create_unicode_buffer(1024), wintypes.DWORD(1024)
        ok = kernel32.QueryFullProcessImageNameW(handle, 0, buf, ctypes.byref(size))
        return os.path.basename(buf.value).lower() if ok else ""
    finally:
        kernel32.CloseHandle(handle)


def windows(names):
    """(program, title, hwnd) of every visible, titled top-level window of the named programs."""
    found = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def each(hwnd, _):
        if user32.IsWindowVisible(hwnd) and user32.GetWindowTextLengthW(hwnd):
            name = program(hwnd)
            if name in names:
                title = ctypes.create_unicode_buffer(256)
                user32.GetWindowTextW(hwnd, title, 256)
                found.append((name, title.value, hwnd))
        return True

    user32.EnumWindows(each, 0)
    return found


def pixels(hicon):
    """(width, height, BGRA bytes top-down) of an icon handle, or None when it cannot be read."""
    info = ICONINFO()
    if not user32.GetIconInfo(wintypes.HICON(hicon), ctypes.byref(info)):
        return None
    try:
        if not info.hbmColor:
            return None  # a monochrome icon: none of the windows measured here has one
        bm = BITMAP()
        gdi32.GetObjectW(info.hbmColor, ctypes.sizeof(bm), ctypes.byref(bm))
        w, h = bm.bmWidth, bm.bmHeight
        header = struct.pack("<IiiHHIIiiII", 40, w, -h, 1, 32, 0, 0, 0, 0, 0, 0)  # BITMAPINFOHEADER, top-down
        bmi = ctypes.create_string_buffer(header + b"\0" * 16)
        out = ctypes.create_string_buffer(w * h * 4)
        dc = user32.GetDC(None)
        try:
            rows = gdi32.GetDIBits(dc, info.hbmColor, 0, h, out, bmi, 0)
        finally:
            user32.ReleaseDC(None, dc)
        return (w, h, out.raw) if rows == h else None
    finally:
        for bitmap in (info.hbmMask, info.hbmColor):
            if bitmap:
                gdi32.DeleteObject(bitmap)


def drawn(w, h, data):
    """The width and height of the box holding every pixel not fully transparent."""
    xs, ys = [], []
    for y in range(h):
        for x in range(w):
            if data[(y * w + x) * 4 + 3]:
                xs.append(x)
                ys.append(y)
    return (max(xs) - min(xs) + 1, max(ys) - min(ys) + 1) if xs else (0, 0)


def png(path, w, h, data):
    """Writes BGRA pixels as an RGBA PNG."""
    rows = []
    for y in range(h):
        row = bytearray(b"\0")
        for x in range(w):
            b, g, r, a = data[(y * w + x) * 4:(y * w + x) * 4 + 4]
            row += bytes((r, g, b, a))
        rows.append(bytes(row))
    raw = b"".join(rows)

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))


def icons(hwnd):
    """(source, icon handle) of each icon the window holds."""
    held = []
    for source, kind in SOURCES:
        result = ctypes.c_size_t()
        # SMTO_ABORTIFHUNG, 1 s: a hung window gives no icon rather than stopping the measure.
        if user32.SendMessageTimeoutW(hwnd, WM_GETICON, kind, 0, 0x2, 1000, ctypes.byref(result)) and result.value:
            held.append((source, result.value))
    for source, index in CLASS_SOURCES:
        handle = user32.GetClassLongPtrW(hwnd, index)
        if handle:
            held.append((source, handle))
    return held


def main(args):
    save = None
    if "--save" in args:
        at = args.index("--save")
        save, args = args[at + 1], args[:at] + args[at + 2:]
        os.makedirs(save, exist_ok=True)
    names = {a.lower() for a in args} or {"cardwave.exe"}
    found = windows(names)
    if not found:
        print(f"no visible window of {', '.join(sorted(names))}")
        return 1
    for name, title, hwnd in found[:6]:
        parts = []
        for source, hicon in icons(hwnd):
            read = pixels(hicon)
            if read is None:
                parts.append(f"{source} unreadable")
                continue
            w, h, data = read
            dw, dh = drawn(w, h, data)
            parts.append(f"{source} {w}x{h} drawn {dw}x{dh} ({100 * max(dw, dh) // w}%)")
            if save:
                png(os.path.join(save, f"{name}-{hwnd}-{source.replace(' ', '-')}.png"), w, h, data)
        print(f"{name} '{title[:30]}': " + ("; ".join(parts) or "no icon"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
