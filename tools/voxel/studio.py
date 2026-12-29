"""CPU model turntables and animation frames. Coordinates match voxels.assemble."""
from functools import lru_cache

import numpy as np
from numba import njit
from PIL import Image

from voxels import Palette


def _unit(x):
    return x / np.maximum(np.linalg.norm(x, axis=-1, keepdims=True), 1.e-12)


def _camera(eye):
    right = _unit(np.cross([0., 1., 0.], eye))
    return np.stack([right, np.cross(right, eye), eye])


def _materials():
    pal = Palette()
    c = np.asarray(pal.rgb) / 255.
    linear = np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
    matte = ("soil", "wood", "grass", "leaf", "stone", "bark", "hair", "skin")
    gloss = [.25 if name.startswith(matte) else 1. for name in pal.names]
    return np.column_stack((linear, pal.glow, gloss))


_PALETTE = _materials()
_INK = np.column_stack((np.asarray(Palette().rgb)/255., _PALETTE[:,3]))
_LUT = np.linspace(0., 1., 4097)
_SRGB = (255 * np.where(_LUT <= .0031308, 12.92 * _LUT, 1.055 * _LUT ** (1 / 2.4) - .055)
         + .5).astype(np.uint8)
_CORNERS = np.array([[x, y, z, 1] for x in (0, 1) for y in (0, 1) for z in (0, 1)])


@lru_cache(maxsize=512)
def _mesh(shape, data, smooth):
    """Cache rigid parts across frames. Each exposed face has four outward-wound corners."""
    g = np.frombuffer(data, np.uint8).reshape(shape)
    if g.max(initial=0) >= len(_PALETTE):
        raise ValueError("voxel colour is missing from the palette")
    solid = np.pad(g != 0, 1)
    frame = np.eye(3, dtype=int)
    points, normals, colours, occlusion = [], [], [], []
    for i in range(3):
        for side in (-1, 1):
            n = frame[i] * side
            u, v = frame[(i + side) % 3], frame[(i - side) % 3]
            free = ~np.roll(solid, -side, axis=i)[1:-1, 1:-1, 1:-1]
            cell = np.argwhere(free & (g != 0))
            start = cell + np.maximum(n, 0)
            points.append(start[:, None, :] + np.array([n*0, u, u+v, v]))
            normals.append(np.broadcast_to(n, (len(start), 4, 3)))
            colours.append(g[tuple(cell.T)])
            # Two side neighbours and one diagonal darken each exposed corner.
            outer = cell + n + 1
            fade = []
            for du, dv in ((-u, -v), (u, -v), (u, v), (-u, v)):
                a = solid[tuple((outer + du).T)]
                b = solid[tuple((outer + dv).T)]
                c = solid[tuple((outer + du + dv).T)]
                fade.append(1. - .17 * (a.astype(float) + b + (c | (a & b))))
            seed = (cell @ np.array([31, 83, 131])) * 1103515245
            grain = .97 + .06 * ((seed >> 16) & 255) / 255.
            occlusion.append(np.array(fade).T * grain[:, None])
    p, n, c, ao = map(np.concatenate, (points, normals, colours, occlusion))
    if smooth and len(c):
        return _round(g, p, c)
    q = np.concatenate([p, n, ao[..., None]], -1)
    return np.ascontiguousarray(q, np.float32), c


def _round(g, p, c):
    """The game's surface net. Use the same shared nodes, displacement cap,
    normal filter, sharpened vertex pigments and short-diagonal split."""
    home, index = np.unique(p.reshape(-1, 3), return_inverse=True, axis=0)
    ids = index.reshape(p.shape[:2])
    count = np.bincount(ids.ravel())[:, None]
    home = home.astype(float)

    def accumulate(values):
        sums = np.zeros((len(home),values.shape[-1]))
        np.add.at(sums, ids, values)
        return sums

    def mean_neighbours(values):
        q = values[ids]
        return accumulate(np.roll(q, 1, 1) + np.roll(q, -1, 1)) * (.5/count)

    small = len(home)<90
    cap, rate = (.42,.48) if small else (1.15,.72)
    pos = home.copy()
    for _ in range(2 if small else 6):
        delta = pos + rate*(mean_neighbours(pos)-pos) - home
        pos = home + delta / np.maximum(1,np.linalg.norm(delta,axis=1,keepdims=True)/cap)
    q = pos[ids]
    ac, bd = q[:,2]-q[:,0],q[:,3]-q[:,1]
    normal = accumulate(np.cross(ac,bd)[:,None,:])
    ring = accumulate(normal[ids].sum(axis=1,keepdims=True))
    normal = _unit(normal + ring*(.55/count))
    normal[np.linalg.norm(normal,axis=1)<1.e-7] = (0,1,0)
    pigment = accumulate(_INK[c,None,:])/count
    rgb = pigment[:,:3]
    rgb = np.rint(np.clip(rgb+.85*(rgb-mean_neighbours(rgb)),0,1)*255)/255
    rgb = np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)
    light = np.rint(pigment[:,3]*127.5)/127.5
    ao = np.clip(1.-.25*((home-pos)*normal).sum(axis=1),.72,1.)
    nodes = np.column_stack((pos,normal,ao,rgb,light))
    flip = (ac*ac).sum(axis=1)>=(bd*bd).sum(axis=1)
    ids[flip] = np.roll(ids[flip],-1,axis=1)
    return np.ascontiguousarray(nodes[ids],np.float32), c


@njit(cache=True, fastmath=True)
def _raster(quads, colours, matrix, normal, depth, buffer, shadow, smooth):
    """Orthographic camera or light. Larger z wins. Store only the closest fragments."""
    h, w = depth.shape
    q = np.empty((4, 7))
    for fi in range(len(quads)):
        for k in range(4):
            v = quads[fi, k]
            for i in range(3):
                q[k, i] = (matrix[i, 0]*v[0] + matrix[i, 1]*v[1]
                           + matrix[i, 2]*v[2] + matrix[i, 3])
                if not shadow:
                    q[k, 3+i] = normal[i, 0]*v[3] + normal[i, 1]*v[4] + normal[i, 2]*v[5]
            q[k, 6] = v[6]
        for half in range(2):
            a, b, c = q[0], q[1+half], q[2+half]
            bx, by, cx, cy = b[0]-a[0], b[1]-a[1], c[0]-a[0], c[1]-a[1]
            det = bx*cy - by*cx
            if det >= -1.e-9:
                continue
            colour = colours[fi]
            if smooth:
                va, vb, vc = quads[fi, 0], quads[fi, 1+half], quads[fi, 2+half]
            x0 = max(0, int(np.ceil(min(a[0], b[0], c[0]))))
            x1 = min(w - 1, int(np.floor(max(a[0], b[0], c[0]))))
            y0 = max(0, int(np.ceil(min(a[1], b[1], c[1]))))
            y1 = min(h - 1, int(np.floor(max(a[1], b[1], c[1]))))
            for y in range(y0, y1+1):
                for x in range(x0, x1+1):
                    dx, dy = x-a[0], y-a[1]
                    u, v = (dx*cy-dy*cx)/det, (dy*bx-dx*by)/det
                    t = 1.-u-v
                    if min(t, u, v) < -1.e-6:
                        continue
                    z = t*a[2]+u*b[2]+v*c[2]
                    if z <= depth[y, x]:
                        continue
                    depth[y, x] = z
                    if not shadow:
                        for i in range(4):
                            buffer[y, x, i] = t*a[i+3]+u*b[i+3]+v*c[i+3]
                        buffer[y, x, 4] = colour
                        if smooth:
                            for k in range(4):
                                buffer[y,x,6+k] = t*va[7+k]+u*vb[7+k]+v*vc[7+k]
                        buffer[y, x, 5] = smooth


@njit(cache=True, fastmath=True)
def _visibility(smap, light, x, y, z, nx, ny, nz, dot, rays, density, smooth):
    # Receiver-plane bias against acne on a tilted face. One 3x3 tent per fragment.
    u = light[0, 0]*x + light[0, 1]*y + light[0, 2]*z + light[0, 3]
    v = light[1, 0]*x + light[1, 1]*y + light[1, 2]*z + light[1, 3]
    bias = .065 + smooth * (.12 + .26 / (density * max(.12, dot)))
    d = light[2, 0]*x + light[2, 1]*y + light[2, 2]*z + light[2, 3] + bias
    dx = (rays[0, 0]*nx + rays[0, 1]*ny + rays[0, 2]*nz) / (density * max(.15, dot))
    dy = (rays[1, 0]*nx + rays[1, 1]*ny + rays[1, 2]*nz) / (density * max(.15, dot))
    lit = 0.
    for j in range(int(v+.5)-1, int(v+.5)+2):
        for i in range(int(u+.5)-1, int(u+.5)+2):
            if 0 <= j < smap.shape[0] and 0 <= i < smap.shape[1]:
                if smap[j, i] <= d + (u-i)*dx + (v-j)*dy:
                    lit += (1.5-abs(i-u)) * (1.5-abs(j-v))
    return lit / ((2.5-abs(u-int(u+.5))) * (2.5-abs(v-int(v+.5))))


@njit(cache=True, fastmath=True)
def _resolve(depth, buf, smap, rays, light, density, eye, half, palette, srgb, ss):
    h, w = depth.shape[0] // ss, depth.shape[1] // ss
    out = np.zeros((h, w, 4), np.uint8)
    rgb = np.empty(3)
    for j in range(h):
        for i in range(w):
            rgb[:] = 0.
            count = 0
            for y in range(j*ss, (j+1)*ss):
                for x in range(i*ss, (i+1)*ss):
                    z = depth[y, x]
                    if z < -1.e15:
                        continue
                    count += 1
                    f = buf[y, x]
                    nx, ny, nz = f[0], f[1], f[2]
                    inv = 1. / np.sqrt(max(1.e-12, nx*nx + ny*ny + nz*nz))
                    nx, ny, nz = nx*inv, ny*inv, nz*inv
                    mat = palette[int(f[4])]
                    sun = nx*rays[2, 0] + ny*rays[2, 1] + nz*rays[2, 2]
                    vis = 0.
                    if sun > 0:
                        vis = _visibility(smap, light, x, y, z, nx, ny, nz, sun, rays, density, f[5])
                    direct = max(0., sun) * vis
                    facing = max(0., nx*eye[0]+ny*eye[1]+nz*eye[2])
                    spec = max(0., nx*half[0]+ny*half[1]+nz*half[2])
                    gloss = mat[4] * (.12 + .88*f[5])
                    sparkle = gloss * vis * (.38*spec**48 + .08*spec**10)
                    edge = (.025 + .105*gloss) * (1.-facing)**3
                    for k in range(3):
                        warm = (1.16, 1.02, .80)[k]
                        ambient = (.36, .398, .464)[k] + ny*(.09, .13, .19)[k] + .055*facing
                        intensity = (direct*warm + ambient) * f[3]
                        glow = f[9] if f[5] else mat[3]
                        if glow > 0.:
                            intensity = intensity*.36 + glow
                        ink = f[6+k] if f[5] else mat[k]
                        rgb[k] += ink*intensity + sparkle*warm + edge*(.57, .78, 1.)[k]
            if count:
                for k in range(3):
                    value = max(0., rgb[k]/count)
                    if value > .78:
                        value = .78 + .32 * (1.-np.exp(-3.125*(value-.78)))
                    out[j, i, k] = srgb[min(4096, int(value*4096+.5))]
                out[j, i, 3] = int(255 * count / (ss*ss) + .5)
    return out


def shot(scene, width, height, scale, target, pitch=10, yaw=0, ss=2):
    """Render (uint8 grid, 4x4 world matrix, smooth) triples to a transparent PIL image.

    Scale is pixels per cube. Pitch is degrees above the horizontal, yaw orbits +y.
    Pass ss=1 for quick motion tests, ss=3 or 4 for stills.
    """
    if min(width, height, scale, ss) <= 0 or int(ss) != ss:
        raise ValueError("width, height and scale must be positive, ss a positive integer")
    ss = int(ss)
    p, a = np.deg2rad([pitch, yaw])
    right = np.array([np.cos(a), 0., -np.sin(a)])
    front = np.array([np.sin(a), 0., np.cos(a)])
    eye = front*np.cos(p) + np.array([0., np.sin(p), 0.])
    camera = np.stack([right, np.cross(right, eye), eye])
    rays = _camera(_unit(-.52*right + .54*front + [0., .66, 0.]))
    parts, bounds = [], []
    for grid, matrix, smooth in scene:
        mat = np.asarray(matrix, float)
        det = np.linalg.det(mat[:3, :3])
        if abs(det) < 1.e-10:
            continue
        q, c = _mesh(grid.shape, np.asarray(grid, np.uint8).tobytes(), bool(smooth))
        if len(c):
            if det < 0:
                q = np.ascontiguousarray(q[:, [0, 3, 2, 1]])
            parts.append((q, c, mat, bool(smooth)))
            bounds.append((_CORNERS * (*grid.shape, 1)) @ mat[:3].T @ rays[:2].T)
    if not parts:
        return Image.new("RGBA", (width, height))
    bounds = np.concatenate(bounds)
    lo, span = bounds.min(0), np.ptp(bounds, axis=0)
    density = min(4., 1024. / max(1., span.max()))
    light = np.eye(4)
    light[:3, :3] = rays
    light[:2] *= density
    light[:2, 3] = 3. - lo*density
    w, h = width*ss, height*ss
    view = np.eye(4)
    view[:3, :3] = camera
    view[:2] *= scale*ss
    view[:3, 3] = [(w-1)*.5, (h-1)*.5, 0.] - view[:3, :3] @ target
    depth = np.full((h, w), -1.e20, np.float32)
    smap = np.full(np.ceil(span[::-1]*density + 7).astype(int), -1.e20, np.float32)
    buf = np.empty((h, w, 10), np.float32)
    for q, c, mat, smooth in parts:
        normal = np.linalg.inv(mat[:3, :3]).T
        _raster(q, c, view @ mat, normal, depth, buf, False, smooth)
        _raster(q, c, light @ mat, normal, smap, buf, True, smooth)
    rgba = _resolve(depth, buf, smap, rays, light @ np.linalg.inv(view), density,
                    eye, _unit(eye + rays[2]), _PALETTE, _SRGB, ss)
    return Image.fromarray(rgba)
