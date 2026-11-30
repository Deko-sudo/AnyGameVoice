"""Compare Chromium's 8-bit PNGs with a bounded subpixel rasterization tolerance."""
import struct
import zlib


def pixels(png):
    assert png[:8] == b"\x89PNG\r\n\x1a\n"
    offset, compressed = 8, bytearray()
    while offset < len(png):
        length = struct.unpack_from(">I", png, offset)[0]
        kind, body = png[offset + 4:offset + 8], png[offset + 8:offset + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", body)
            assert depth == 8 and color in (2, 6) and interlace == 0
        if kind == b"IDAT":
            compressed.extend(body)
        offset += length + 12
    channels = 3 if color == 2 else 4
    stride = width * channels
    raw = zlib.decompress(compressed)
    previous, decoded = bytearray(stride), bytearray()
    for row in range(height):
        start = row * (stride + 1)
        filter_type = raw[start]
        values = bytearray(raw[start + 1:start + 1 + stride])
        for i in range(stride):
            left = values[i - channels] if i >= channels else 0
            up = previous[i]
            corner = previous[i - channels] if i >= channels else 0
            if filter_type == 0:
                predictor = 0
            elif filter_type == 1:
                predictor = left
            elif filter_type == 2:
                predictor = up
            elif filter_type == 3:
                predictor = (left + up) // 2
            elif filter_type == 4:
                p = left + up - corner
                distances = (abs(p - left), abs(p - up), abs(p - corner))
                predictor = (left, up, corner)[distances.index(min(distances))]
            else:
                raise AssertionError(f"Invalid PNG filter {filter_type}")
            values[i] = (values[i] + predictor) & 255
        decoded.extend(values)
        previous = values
    return (width, height, channels), decoded


def equivalent(before, after):
    if before == after:
        return True
    shape_a, a = pixels(before)
    shape_b, b = pixels(after)
    if shape_a != shape_b:
        return False
    # Chromium may rasterize rounded control corners a little differently between
    # two pages. Bound both the channel delta and the affected image area.
    limit = min(128, max(4, shape_a[0] * shape_a[1] // 2000))
    changed = set()
    for i, (left, right) in enumerate(zip(a, b)):
        if left != right:
            if abs(left - right) > 2:
                return False
            changed.add(i // shape_a[2])
            if len(changed) > limit:
                return False
    return True
