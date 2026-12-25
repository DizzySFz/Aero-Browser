"""Gera o ícone próprio multi-tamanho do Aero (PNGs embutidos em ICO).
Design original: asa/delta minimalista em azul-petróleo sobre quadrado arredondado escuro.
"""
import math
import os
import struct
import zlib


def make_png(width: int, height: int, rgba_bytes: bytes) -> bytes:
    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(rgba_bytes[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


def in_triangle(px, py, ax, ay, bx, by, cx, cy):
    d1 = (px - bx) * (ay - by) - (ax - bx) * (py - by)
    d2 = (px - cx) * (by - cy) - (bx - cx) * (py - cy)
    d3 = (px - ax) * (cy - ay) - (cx - ax) * (py - ay)
    has_neg = (d1 < 0) or (d2 < 0) or (d3 < 0)
    has_pos = (d1 > 0) or (d2 > 0) or (d3 > 0)
    return not (has_neg and has_pos)


def rounded_rect_sdf(px, py, rx, ry, r):
    dx = max(abs(px - 0.5) - (rx - r), 0.0)
    dy = max(abs(py - 0.5) - (ry - r), 0.0)
    return math.hypot(dx, dy) - r


def render_icon(size: int) -> bytes:
    ss = 2 if size >= 48 else 4
    buf = bytearray(size * size * 4)
    for y in range(size):
        for x in range(size):
            r_acc = g_acc = b_acc = a_acc = 0.0
            for sy in range(ss):
                for sx in range(ss):
                    u = (x + (sx + 0.5) / ss) / size
                    v = (y + (sy + 0.5) / ss) / size
                    d = rounded_rect_sdf(u, v, 0.46, 0.46, 0.19)
                    if d <= 0.0:
                        # Fundo gradiente escuro azul-ardósia
                        t = v * 0.7 + u * 0.3
                        cr = 15 + 10 * t
                        cg = 23 + 18 * t
                        cb = 30 + 26 * t
                        ca = 1.0
                        # Delta principal (asa direita clara)
                        if in_triangle(u, v, 0.50, 0.19, 0.80, 0.76, 0.50, 0.61):
                            gt = max(0.0, min(1.0, (v - 0.19) / 0.57))
                            cr = 45 - 25 * gt
                            cg = 212 - 48 * gt
                            cb = 191 - 35 * gt
                        # Delta esquerdo (sombra azul-petróleo)
                        elif in_triangle(u, v, 0.50, 0.19, 0.20, 0.76, 0.50, 0.61):
                            gt = max(0.0, min(1.0, (v - 0.19) / 0.57))
                            cr = 15 - 4 * gt
                            cg = 148 - 30 * gt
                            cb = 136 - 24 * gt
                        # Recorte central luminoso sutil
                        if in_triangle(u, v, 0.50, 0.46, 0.60, 0.66, 0.50, 0.61):
                            cr = 230
                            cg = 252
                            cb = 248
                    else:
                        cr = cg = cb = ca = 0.0
                    r_acc += cr * ca
                    g_acc += cg * ca
                    b_acc += cb * ca
                    a_acc += ca
            n = ss * ss
            idx = (y * size + x) * 4
            a = a_acc / n
            if a > 0:
                buf[idx] = int(max(0, min(255, round(r_acc / a_acc))))
                buf[idx + 1] = int(max(0, min(255, round(g_acc / a_acc))))
                buf[idx + 2] = int(max(0, min(255, round(b_acc / a_acc))))
                buf[idx + 3] = int(max(0, min(255, round(a * 255))))
    return make_png(size, size, bytes(buf))


def main():
    sizes = [16, 24, 32, 48, 64, 256]
    pngs = [(s, render_icon(s)) for s in sizes]
    out_path = os.path.join(
        os.path.dirname(__file__), "..", "crates", "aero", "assets", "aero.ico"
    )
    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    header = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    entries = bytearray()
    payload = bytearray()
    for s, data in pngs:
        b = 0 if s >= 256 else s
        entries.extend(struct.pack("<BBBBHHII", b, b, 0, 0, 1, 32, len(data), offset))
        payload.extend(data)
        offset += len(data)
    with open(out_path, "wb") as f:
        f.write(header + bytes(entries) + bytes(payload))
    print(f"Gerado {out_path} ({os.path.getsize(out_path)} bytes)")


if __name__ == "__main__":
    main()
