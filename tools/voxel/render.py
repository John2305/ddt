"""A small ray tracer for voxel parts: warm sun from the upper left, cool sky, soft shadows.

Runs on the processor, at most four threads. scene = list of (grid, matrix) pairs.
"""
import os

os.environ.setdefault("NUMBA_NUM_THREADS", "4")

import numba as nb
import numpy as np
from numba import njit, prange
from PIL import Image
from scipy.ndimage import gaussian_filter

if os.name == "nt":  # stay out of the way of whoever uses the computer
    import ctypes
    ctypes.windll.kernel32.SetPriorityClass(ctypes.windll.kernel32.GetCurrentProcess(), 0x4000)

SUN = np.array([-0.52, 0.66, 0.54])
SUN = SUN / np.linalg.norm(SUN)
SUN_COLOUR = np.array([1.16, 1.02, 0.80])
SKY_COLOUR = np.array([0.36, 0.43, 0.56])
GROUND_COLOUR = np.array([0.20, 0.19, 0.15])
CELL = 12.0


def linear(rgb):
    c = np.asarray(rgb, float) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


@njit(cache=True, fastmath=True)
def one(vox, off, size, inv, i, ox, oy, oz, dx, dy, dz, best):
    """Nearest cube of part i in front of `best`: (t, axis, sign, colour, cube index hash)."""
    m = inv[i]
    px = m[0, 0] * ox + m[0, 1] * oy + m[0, 2] * oz + m[0, 3]
    py = m[1, 0] * ox + m[1, 1] * oy + m[1, 2] * oz + m[1, 3]
    pz = m[2, 0] * ox + m[2, 1] * oy + m[2, 2] * oz + m[2, 3]
    vx = m[0, 0] * dx + m[0, 1] * dy + m[0, 2] * dz
    vy = m[1, 0] * dx + m[1, 1] * dy + m[1, 2] * dz
    vz = m[2, 0] * dx + m[2, 1] * dy + m[2, 2] * dz
    sx, sy, sz = size[i, 0], size[i, 1], size[i, 2]
    if abs(vx) < 1e-9: vx = 1e-9
    if abs(vy) < 1e-9: vy = 1e-9
    if abs(vz) < 1e-9: vz = 1e-9
    ix, iy, iz = 1.0 / vx, 1.0 / vy, 1.0 / vz
    ax, bx = -px * ix, (sx - px) * ix
    ay, by = -py * iy, (sy - py) * iy
    az, bz = -pz * iz, (sz - pz) * iz
    if ax > bx: ax, bx = bx, ax
    if ay > by: ay, by = by, ay
    if az > bz: az, bz = bz, az
    t = ax; axis = 0
    if ay > t: t = ay; axis = 1
    if az > t: t = az; axis = 2
    end = min(bx, by, bz, best)
    if t < 0.0: t = 0.0
    if t >= end:
        return best, -1, 0, 0, 0
    e = t + 1e-7
    x, y, z = int(np.floor(px + vx * e)), int(np.floor(py + vy * e)), int(np.floor(pz + vz * e))
    x = min(max(x, 0), sx - 1); y = min(max(y, 0), sy - 1); z = min(max(z, 0), sz - 1)
    gx, gy, gz = (1 if vx > 0 else -1), (1 if vy > 0 else -1), (1 if vz > 0 else -1)
    nx = ((x + (gx > 0)) - px) * ix
    ny = ((y + (gy > 0)) - py) * iy
    nz = ((z + (gz > 0)) - pz) * iz
    ux, uy, uz = abs(ix), abs(iy), abs(iz)
    base = off[i]
    while True:
        c = vox[base + (x * sy + y) * sz + z]
        if c:
            s = -gx if axis == 0 else (-gy if axis == 1 else -gz)
            return t, axis, s, c, (x * 73856093) ^ (y * 19349663) ^ (z * 83492791)
        if nx < ny and nx < nz:
            t = nx; nx += ux; x += gx; axis = 0
            if x < 0 or x >= sx: break
        elif ny < nz:
            t = ny; ny += uy; y += gy; axis = 1
            if y < 0 or y >= sy: break
        else:
            t = nz; nz += uz; z += gz; axis = 2
            if z < 0 or z >= sz: break
        if t >= end: break
    return best, -1, 0, 0, 0


@njit(cache=True, fastmath=True)
def cast(sc, ox, oy, oz, dx, dy, dz, far, anyhit):
    vox, off, size, inv, start, items, lo, dims = sc
    best, axis, sign, col, who, seed = far, -1, 0, 0, -1, 0
    # stay inside the height of the scene
    t = 0.0
    if abs(dy) > 1e-9:
        a, b = (lo[1] - oy) / dy, (lo[3] - oy) / dy
        if a > b: a, b = b, a
        t = max(t, a)
        far2 = min(far, b)
    else:
        far2 = far
    if t >= far2:
        return best, axis, sign, col, who, seed
    px, pz = (ox + dx * t - lo[0]) / CELL, (oz + dz * t - lo[2]) / CELL
    vx, vz = dx / CELL, dz / CELL
    if abs(vx) < 1e-9: vx = 1e-9
    if abs(vz) < 1e-9: vz = 1e-9
    x, z = int(np.floor(px)), int(np.floor(pz))
    gx, gz = (1 if vx > 0 else -1), (1 if vz > 0 else -1)
    nx = t + ((x + (gx > 0)) - px) / vx
    nz = t + ((z + (gz > 0)) - pz) / vz
    ux, uz = abs(1 / vx), abs(1 / vz)
    nX, nZ = dims[0], dims[1]
    while True:
        if 0 <= x < nX and 0 <= z < nZ:
            c = x * nZ + z
            for k in range(start[c], start[c + 1]):
                i = items[k]
                r = one(vox, off, size, inv, i, ox, oy, oz, dx, dy, dz, best)
                if r[1] >= 0:
                    best, axis, sign, col, seed = r[0], r[1], r[2], r[3], r[4]
                    who = i
                    if anyhit:
                        return best, axis, sign, col, who, seed
        elif (x < 0 and gx < 0) or (x >= nX and gx > 0) or (z < 0 and gz < 0) or (z >= nZ and gz > 0):
            break
        if nx < nz:
            t = nx; nx += ux; x += gx
        else:
            t = nz; nz += uz; z += gz
        if t > best or t > far2:
            break
    return best, axis, sign, col, who, seed


@njit(cache=True)
def step(s):
    s ^= (s << np.uint32(13)); s ^= (s >> np.uint32(17)); s ^= (s << np.uint32(5))
    return s, (s & np.uint32(0xFFFFFF)) / 16777216.0


@njit(cache=True, fastmath=True)
def normal_of(nrm, who, axis, sign):
    return nrm[who, 0, axis] * sign, nrm[who, 1, axis] * sign, nrm[who, 2, axis] * sign


@njit(cache=True, parallel=True, fastmath=True)
def draw(sc, nrm, albedo, glow, eye, ex, ey, view, w, h, spp, sun, sunc, skyc, gndc, back, grain, flat):
    img = np.zeros((h, w, 3), np.float32)
    shine = np.zeros((h, w, 3), np.float32)
    cover = np.zeros((h, w), np.float32)
    side = int(np.sqrt(spp))
    for j in prange(h):
        for i in range(w):
            s = np.uint32((j * 7919 + i * 104729 + 1) * 2654435761 % 4294967291 + 1)
            r = g = b = 0.0
            hit = 0
            for n in range(side * side):
                s, u1 = step(s); s, u2 = step(s)
                fx = (i + (n % side + u1) / side) / w - 0.5
                fy = 0.5 - (j + (n // side + u2) / side) / h
                ox = eye[0] + ex[0] * fx + ey[0] * fy
                oy = eye[1] + ex[1] * fx + ey[1] * fy
                oz = eye[2] + ex[2] * fx + ey[2] * fy
                t, axis, sign, col, who, seed = cast(sc, ox, oy, oz, view[0], view[1], view[2], 1e6, False)
                if axis < 0:
                    r += back[0]; g += back[1]; b += back[2]
                    continue
                hit += 1
                if flat:
                    r += albedo[col, 0]; g += albedo[col, 1]; b += albedo[col, 2]
                    continue
                nx, ny, nz = normal_of(nrm, who, axis, sign)
                px, py, pz = ox + view[0] * t + nx * 0.002, oy + view[1] * t + ny * 0.002, oz + view[2] * t + nz * 0.002
                lr = lg = lb = 0.0
                # sun, slightly soft
                s, u1 = step(s); s, u2 = step(s); s, u3 = step(s)
                sx, sy, sz = sun[0] + (u1 - 0.5) * 0.07, sun[1] + (u2 - 0.5) * 0.07, sun[2] + (u3 - 0.5) * 0.07
                d = nx * sx + ny * sy + nz * sz
                if d > 0 and cast(sc, px, py, pz, sx, sy, sz, 1e5, True)[1] < 0:
                    lr += sunc[0] * d; lg += sunc[1] * d; lb += sunc[2] * d
                # sky, with one bounce
                s, u1 = step(s); s, u2 = step(s)
                u1 = ((n % side) + u1) / side; u2 = ((n // side) + u2) / side
                q = np.sqrt(u1); a = 6.2831853 * u2
                if abs(ny) < 0.9: tx, ty, tz = -nz, 0.0, nx
                else: tx, ty, tz = 0.0, nz, -ny
                l = 1 / np.sqrt(tx * tx + ty * ty + tz * tz); tx *= l; ty *= l; tz *= l
                bx, by, bz = ny * tz - nz * ty, nz * tx - nx * tz, nx * ty - ny * tx
                c1, c2, c3 = q * np.cos(a), q * np.sin(a), np.sqrt(max(0.0, 1 - u1))
                dx, dy, dz = tx * c1 + bx * c2 + nx * c3, ty * c1 + by * c2 + ny * c3, tz * c1 + bz * c2 + nz * c3
                t2, ax2, sg2, co2, wh2, sd2 = cast(sc, px, py, pz, dx, dy, dz, 400.0, False)
                if ax2 < 0:
                    k = 0.5 + 0.5 * dy
                    lr += gndc[0] + (skyc[0] - gndc[0]) * k; lg += gndc[1] + (skyc[1] - gndc[1]) * k; lb += gndc[2] + (skyc[2] - gndc[2]) * k
                else:
                    mx, my, mz = normal_of(nrm, wh2, ax2, sg2)
                    k = 0.5 + 0.5 * my
                    er, eg, eb = 0.45 * skyc[0] * k, 0.45 * skyc[1] * k, 0.45 * skyc[2] * k
                    d = mx * sun[0] + my * sun[1] + mz * sun[2]
                    if d > 0:
                        qx, qy, qz = px + dx * t2 + mx * 0.002, py + dy * t2 + my * 0.002, pz + dz * t2 + mz * 0.002
                        if cast(sc, qx, qy, qz, sun[0], sun[1], sun[2], 1e5, True)[1] < 0:
                            er += sunc[0] * d; eg += sunc[1] * d; eb += sunc[2] * d
                    lr += albedo[co2, 0] * (er * 0.8 + glow[co2] * 1.2)
                    lg += albedo[co2, 1] * (eg * 0.8 + glow[co2] * 1.2)
                    lb += albedo[co2, 2] * (eb * 0.8 + glow[co2] * 1.2)
                k = 1.0 + grain * ((((seed * 2654435761) >> 8) & 255) / 127.5 - 1.0)
                gl = glow[col]
                if gl > 0:
                    lr = lr * 0.35 + gl; lg = lg * 0.35 + gl; lb = lb * 0.35 + gl
                    shine[j, i, 0] += albedo[col, 0] * gl
                    shine[j, i, 1] += albedo[col, 1] * gl
                    shine[j, i, 2] += albedo[col, 2] * gl
                r += albedo[col, 0] * lr * k; g += albedo[col, 1] * lg * k; b += albedo[col, 2] * lb * k
            m = side * side
            img[j, i, 0] = r / m; img[j, i, 1] = g / m; img[j, i, 2] = b / m
            cover[j, i] = hit / m
            for c in range(3): shine[j, i, c] /= m
    return img, shine, cover


def pack(scene):
    grids, off, size, inv, nrm, box = [], [], [], [], [], []
    at = 0
    for grid, m in scene:
        filled = np.argwhere(grid)
        if not len(filled):
            continue
        lo, hi = filled.min(0), filled.max(0) + 1
        grid = grid[lo[0]:hi[0], lo[1]:hi[1], lo[2]:hi[2]]
        m = m.copy()
        m[:3, 3] = m[:3, :3] @ lo + m[:3, 3]
        if abs(np.linalg.det(m[:3, :3])) < 1e-9:
            continue
        grids.append(np.ascontiguousarray(grid).ravel())
        off.append(at); at += grid.size
        size.append(grid.shape)
        inv.append(np.linalg.inv(m)[:3])
        n = np.linalg.inv(m[:3, :3]).T
        nrm.append(n / np.linalg.norm(n, axis=0))
        c = np.array([[x, y, z, 1] for x in (0, grid.shape[0]) for y in (0, grid.shape[1]) for z in (0, grid.shape[2])], float)
        c = (m @ c.T).T[:, :3]
        box.append((c.min(0), c.max(0)))
    box = np.array(box)
    lo, hi = box[:, 0].min(0) - 0.01, box[:, 1].max(0) + 0.01
    nx, nz = int((hi[0] - lo[0]) // CELL) + 1, int((hi[2] - lo[2]) // CELL) + 1
    lists = [[] for _ in range(nx * nz)]
    for i, (a, b) in enumerate(box):
        for x in range(int((a[0] - lo[0]) // CELL), int((b[0] - lo[0]) // CELL) + 1):
            for z in range(int((a[2] - lo[2]) // CELL), int((b[2] - lo[2]) // CELL) + 1):
                lists[x * nz + z].append(i)
    start = np.cumsum([0] + [len(v) for v in lists]).astype(np.int64)
    items = np.array([i for v in lists for i in v] or [0], np.int64)
    sc = (np.concatenate(grids), np.array(off, np.int64), np.array(size, np.int64), np.array(inv), start, items,
          np.array([lo[0], lo[1], lo[2], hi[1]]), np.array([nx, nz], np.int64))
    return sc, np.array(nrm), lo, hi


def shoot(scene, palette, width, height, scale, target, pitch=55.0, yaw=0.0, spp=16, back=None, grain=0.03,
          bloom=0.35, black=False):
    """Parallel camera, like the game's. scale = pixels for one voxel, target = the world point in the middle,
    pitch = degrees above the horizon, yaw = degrees the camera has walked round (0 = from the front)."""
    sc, nrm, lo, hi = pack(scene)
    p, y = np.radians(pitch), np.radians(yaw)
    view = -np.array([np.cos(p) * np.sin(y), np.sin(p), np.cos(p) * np.cos(y)])
    right = np.array([np.cos(y), 0, -np.sin(y)])
    up = np.cross(right, view)
    eye = np.asarray(target, float) - view * 3000
    albedo = linear(np.array(palette.rgb))
    if black:
        albedo[:] = 0.012
    glow = np.array(palette.glow)
    bg = linear(back) if back is not None else np.zeros(3)
    img, shine, cover = draw(sc, nrm, albedo, glow, eye, right * width / scale, up * height / scale, view, width, height,
                             spp, SUN, SUN_COLOUR, SKY_COLOUR, GROUND_COLOUR, bg, grain, black)
    if bloom and shine.any():
        for sigma, weight in ((1.2 * scale, 0.5), (4.0 * scale, 0.5)):
            img += bloom * weight * np.stack([gaussian_filter(shine[..., c], sigma) for c in range(3)], -1)
    # a soft shoulder, so that bright things do not clip into flat white
    over = np.maximum(img - 0.75, 0)
    img = np.where(img > 0.75, 0.75 + 0.35 * (1 - np.exp(-over / 0.35)), img)
    out = (srgb(img) * 255 + 0.5).astype(np.uint8)
    if back is None:
        return Image.fromarray(np.dstack([out, (cover * 255).astype(np.uint8)]), "RGBA")
    return Image.fromarray(out)
