// raster.rs - the software 3D renderer: camera, depth-buffered triangles, per-pixel lighting,
// supersampling (SSAA) and glow effects (lasers, sparks, lightning). Everything runs inside WebAssembly.
use crate::math::*;
use crate::mesh::*;

pub const W: usize = 1024;
pub const H: usize = 576;
pub const SSMAX: usize = 2;
pub const SBUF: usize = W * SSMAX * H * SSMAX;

pub static mut SC: [u32; SBUF] = [0; SBUF];   // sample colours (premultiplied RGBA)
pub static mut SZ: [f32; SBUF] = [0.0; SBUF]; // sample depth as 1/z (bigger = closer)
pub static mut OUT: [u32; W * H] = [0; W * H]; // final picture handed to JavaScript
pub static mut SSN: usize = 2;
pub static mut SWD: usize = W * 2;
pub static mut SHD: usize = H * 2;
static mut R0: usize = 100000; static mut R1: usize = 0;   // sample rows touched this frame
static mut P0: usize = 100000; static mut P1: usize = 0;   // sample rows touched last frame
static mut O0: usize = 100000; static mut O1: usize = 0;   // output rows written last frame
// per-row x ranges (so we only clear / downsample what was really drawn)
const SHMAX: usize = H * SSMAX;
static mut RMN: [usize; SHMAX] = [100000; SHMAX]; static mut RMX: [usize; SHMAX] = [0; SHMAX];
static mut PMN: [usize; SHMAX] = [100000; SHMAX]; static mut PMX: [usize; SHMAX] = [0; SHMAX];
static mut OMN: [usize; H] = [100000; H]; static mut OMX: [usize; H] = [0; H];
pub static mut DIRTY0: usize = 0; pub static mut DIRTY1: usize = 0;

// ---- camera ----
pub static mut VM: [f32; 12] = [0.0; 12];
pub static mut FOC: f32 = 1000.0;
pub static mut CXS: f32 = 0.0; pub static mut CYS: f32 = 0.0;
static mut MV: [f32; 12] = [0.0; 12];
// lights in view space
static mut L1: [f32; 3] = [0.0; 3]; static mut L2: [f32; 3] = [0.0; 3]; static mut HV: [f32; 3] = [0.0; 3];
pub static mut AMB: [f32; 3] = [0.30, 0.30, 0.40];
pub static mut KEYC: [f32; 3] = [1.05, 0.97, 0.86];
pub static mut FILLC: [f32; 3] = [0.20, 0.30, 0.55];
pub static mut RIMC: [f32; 3] = [0.45, 0.60, 1.00];

// ---- material for the next draw_mesh ----
pub static mut MCOL: [f32; 3] = [0.8, 0.8, 0.8];
pub static mut MEMI: [f32; 3] = [0.0; 3];
pub static mut MKS: f32 = 0.3;
pub static mut MSH: u32 = 3;
pub static mut MRIM: f32 = 0.4;
pub static mut MFLASH: f32 = 0.0;
pub static mut MTWO: bool = false;
pub static mut MCHEAP: bool = false;
pub static mut DBG: u32 = 0;

const TMAX: usize = 1024;
static mut TSX: [f32; TMAX] = [0.0; TMAX]; static mut TSY: [f32; TMAX] = [0.0; TMAX]; static mut TIZ: [f32; TMAX] = [0.0; TMAX];
static mut TNX: [f32; TMAX] = [0.0; TMAX]; static mut TNY: [f32; TMAX] = [0.0; TMAX]; static mut TNZ: [f32; TMAX] = [0.0; TMAX];

pub fn mat(r: f32, g: f32, b: f32, ks: f32, shin: u32, rim: f32) {
    unsafe { MCOL[0] = r; MCOL[1] = g; MCOL[2] = b; MKS = ks; MSH = shin; MRIM = rim; MEMI[0] = 0.0; MEMI[1] = 0.0; MEMI[2] = 0.0; }
}
pub fn emis(r: f32, g: f32, b: f32) { unsafe { MEMI[0] = r; MEMI[1] = g; MEMI[2] = b; } }

fn norm3(x: f32, y: f32, z: f32, k: usize, dst: usize) {
    // k selects which light vector to fill (1 = L1, 2 = L2); dst unused (kept simple)
    unsafe {
        let l = rsqrt(x * x + y * y + z * z + 0.0000001);
        if k == 1 { L1[0] = x * l; L1[1] = y * l; L1[2] = z * l; }
        else { L2[0] = x * l; L2[1] = y * l; L2[2] = z * l; }
        let _ = dst;
    }
}
fn to_view(x: f32, y: f32, z: f32, k: usize) {
    unsafe {
        let vx = VM[0] * x + VM[1] * y + VM[2] * z;
        let vy = VM[4] * x + VM[5] * y + VM[6] * z;
        let vz = VM[8] * x + VM[9] * y + VM[10] * z;
        norm3(vx, vy, vz, k, 0);
    }
}

// look-at camera. fov in radians (vertical).
pub fn set_view(ex: f32, ey: f32, ez: f32, tx: f32, ty: f32, tz: f32, fov: f32) {
    unsafe {
        let mut fx = tx - ex; let mut fy = ty - ey; let mut fz = tz - ez;
        let fl = rsqrt(fx * fx + fy * fy + fz * fz); fx *= fl; fy *= fl; fz *= fl;
        // right = normalize(cross(f, up(0,1,0)))
        let mut rx = fy * 0.0 - fz * 1.0; let mut ry = fz * 0.0 - fx * 0.0; let mut rz = fx * 1.0 - fy * 0.0;
        let rl = rsqrt(rx * rx + ry * ry + rz * rz + 0.0000001); rx *= rl; ry *= rl; rz *= rl;
        // up = cross(r, f)
        let ux = ry * fz - rz * fy; let uy = rz * fx - rx * fz; let uz = rx * fy - ry * fx;
        VM[0] = rx; VM[1] = ry; VM[2] = rz; VM[3] = -(rx * ex + ry * ey + rz * ez);
        VM[4] = ux; VM[5] = uy; VM[6] = uz; VM[7] = -(ux * ex + uy * ey + uz * ez);
        VM[8] = fx; VM[9] = fy; VM[10] = fz; VM[11] = -(fx * ex + fy * ey + fz * ez);
        CXS = (SWD as f32) * 0.5; CYS = (SHD as f32) * 0.5;
        // focal length from vertical fov: (H/2)/tan(fov/2)
        let t = fsin(fov * 0.5) / fcos(fov * 0.5);
        FOC = (SHD as f32) * 0.5 / t;
        to_view(-0.45, 0.80, 0.55, 1);
        to_view(0.65, 0.25, 0.55, 2);
        // half vector between key light and the view direction (0,0,-1)
        let hx = L1[0]; let hy = L1[1]; let hz = L1[2] - 1.0;
        let hl = rsqrt(hx * hx + hy * hy + hz * hz + 0.0000001);
        HV[0] = hx * hl; HV[1] = hy * hl; HV[2] = hz * hl;
    }
}

// ---- projection helper for effects ----
pub static mut PSX: f32 = 0.0; pub static mut PSY: f32 = 0.0; pub static mut PIZ: f32 = 0.0;
pub fn project(x: f32, y: f32, z: f32) -> bool {
    unsafe {
        let px = VM[0] * x + VM[1] * y + VM[2] * z + VM[3];
        let py = VM[4] * x + VM[5] * y + VM[6] * z + VM[7];
        let pz = VM[8] * x + VM[9] * y + VM[10] * z + VM[11];
        if pz < 0.2 { return false; }
        let iz = 1.0 / pz;
        PSX = CXS + FOC * px * iz; PSY = CYS - FOC * py * iz; PIZ = iz;
        true
    }
}

fn touch(y0: usize, y1: usize) { unsafe { if y0 < R0 { R0 = y0; } if y1 > R1 { R1 = y1; } } }
fn row(y: usize, x0: usize, x1: usize) { unsafe { if x0 < RMN[y] { RMN[y] = x0; } if x1 > RMX[y] { RMX[y] = x1; } } }

// ---- frame control ----
pub fn frame_begin() {
    unsafe {
        if P1 >= P0 {
            let mut y = P0;
            while y <= P1 && y < SHD {
                if PMN[y] <= PMX[y] {
                    let mut i = y * SWD + PMN[y]; let e = y * SWD + PMX[y] + 1;
                    while i < e { SC[i] = 0; SZ[i] = 0.0; i += 1; }
                }
                y += 1;
            }
        }
        R0 = 100000; R1 = 0;
    }
}

pub fn frame_end() {
    unsafe {
        let ssn = SSN; let swd = SWD;
        let mut a = 100000; let mut b = 0;
        if R1 >= R0 { a = R0 / ssn; b = R1 / ssn; }
        if O1 >= O0 { if O0 < a { a = O0; } if O1 > b { b = O1; } }
        if a > b { DIRTY0 = 0; DIRTY1 = 0; P0 = 100000; P1 = 0; return; }
        if b >= H { b = H - 1; }
        let mut oy = a;
        while oy <= b {
            // x range (output pixels) drawn this frame on this output row
            let mut clo = 100000; let mut chi = 0;
            let mut k = 0;
            while k < ssn {
                let sy = oy * ssn + k;
                if RMN[sy] <= RMX[sy] {
                    let lo = RMN[sy] / ssn; let hi = RMX[sy] / ssn;
                    if lo < clo { clo = lo; } if hi > chi { chi = hi; }
                }
                k += 1;
            }
            let mut lo = clo; let mut hi = chi;
            if OMN[oy] <= OMX[oy] { if OMN[oy] < lo { lo = OMN[oy]; } if OMX[oy] > hi { hi = OMX[oy]; } }
            if lo <= hi {
                if hi >= W { hi = W - 1; }
                let orow = oy * W;
                let mut ox = lo;
                if ssn == 2 {
                    let r0 = oy * 2 * swd;
                    while ox <= hi {
                        let i = r0 + ox * 2;
                        let s0 = SC[i]; let s1 = SC[i + 1]; let s2 = SC[i + swd]; let s3 = SC[i + swd + 1];
                        if (s0 | s1 | s2 | s3) == 0 { OUT[orow + ox] = 0; }
                        else if ((s0 & s1 & s2 & s3) >> 24) == 255 {
                            let r = ((s0 & 255) + (s1 & 255) + (s2 & 255) + (s3 & 255)) >> 2;
                            let g = (((s0 >> 8) & 255) + ((s1 >> 8) & 255) + ((s2 >> 8) & 255) + ((s3 >> 8) & 255)) >> 2;
                            let bl = (((s0 >> 16) & 255) + ((s1 >> 16) & 255) + ((s2 >> 16) & 255) + ((s3 >> 16) & 255)) >> 2;
                            OUT[orow + ox] = r | (g << 8) | (bl << 16) | 0xff000000;
                        } else {
                            let sa = (s0 >> 24) + (s1 >> 24) + (s2 >> 24) + (s3 >> 24);
                            let sr = (s0 & 255) + (s1 & 255) + (s2 & 255) + (s3 & 255);
                            let sg = ((s0 >> 8) & 255) + ((s1 >> 8) & 255) + ((s2 >> 8) & 255) + ((s3 >> 8) & 255);
                            let sb = ((s0 >> 16) & 255) + ((s1 >> 16) & 255) + ((s2 >> 16) & 255) + ((s3 >> 16) & 255);
                            if sa == 0 { OUT[orow + ox] = 0; }
                            else {
                                let mut r = sr * 255 / sa; let mut g = sg * 255 / sa; let mut bl = sb * 255 / sa;
                                if r > 255 { r = 255; } if g > 255 { g = 255; } if bl > 255 { bl = 255; }
                                OUT[orow + ox] = r | (g << 8) | (bl << 16) | ((sa >> 2) << 24);
                            }
                        }
                        ox += 1;
                    }
                } else {
                    let r0 = oy * swd;
                    while ox <= hi { OUT[orow + ox] = SC[r0 + ox]; ox += 1; }
                }
            }
            OMN[oy] = clo; OMX[oy] = chi;
            oy += 1;
        }
        DIRTY0 = a; DIRTY1 = b;
        O0 = 100000; O1 = 0;
        if R1 >= R0 { O0 = R0 / ssn; O1 = R1 / ssn; }
        // remember what was drawn so the next frame can clean it up
        P0 = R0; P1 = R1;
        if R1 >= R0 {
            let mut y = R0;
            while y <= R1 && y < SHD { PMN[y] = RMN[y]; PMX[y] = RMX[y]; RMN[y] = 100000; RMX[y] = 0; y += 1; }
        }
    }
}

pub fn set_ss(n: usize) {
    unsafe {
        let mut n2 = n; if n2 < 1 { n2 = 1; } if n2 > 2 { n2 = 2; }
        // wipe everything so no stale samples remain
        let mut i = 0;
        while i < SBUF { SC[i] = 0; SZ[i] = 0.0; i += 1; }
        i = 0;
        while i < W * H { OUT[i] = 0; i += 1; }
        SSN = n2; SWD = W * n2; SHD = H * n2;
        i = 0;
        while i < SHMAX { RMN[i] = 100000; RMX[i] = 0; PMN[i] = 100000; PMX[i] = 0; i += 1; }
        i = 0;
        while i < H { OMN[i] = 0; OMX[i] = W - 1; i += 1; }
        P0 = 100000; P1 = 0; O0 = 0; O1 = H - 1; R0 = 100000; R1 = 0;
    }
}

// ---- triangle rasteriser ----
fn raster_tri(a: usize, b: usize, c: usize) {
    unsafe {
        let iz0 = TIZ[a]; let iz1 = TIZ[b]; let iz2 = TIZ[c];
        if iz0 <= 0.0 || iz1 <= 0.0 || iz2 <= 0.0 { return; }
        let ax = TSX[a]; let ay = TSY[a]; let bx = TSX[b]; let by = TSY[b]; let cx = TSX[c]; let cy = TSY[c];
        let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        let mut ns = 1.0;
        if area == 0.0 { return; }
        if area >= 0.0 { if !MTWO { return; } ns = -1.0; }   // front faces have a negative area (y points down)
        let mut minx = fmin(fmin(ax, bx), cx); let mut maxx = fmax(fmax(ax, bx), cx);
        let mut miny = fmin(fmin(ay, by), cy); let mut maxy = fmax(fmax(ay, by), cy);
        if minx < 0.0 { minx = 0.0; } if miny < 0.0 { miny = 0.0; }
        let wl = (SWD - 1) as f32; let hl = (SHD - 1) as f32;
        if maxx > wl { maxx = wl; } if maxy > hl { maxy = hl; }
        if maxx < minx || maxy < miny { return; }
        let x0 = minx as usize; let x1 = maxx as usize; let y0 = miny as usize; let y1 = maxy as usize;
        touch(y0, y1);
        let swd = SWD;

        let inv = 1.0 / area;
        let px = (x0 as f32) + 0.5; let py = (y0 as f32) + 0.5;
        let l0dx = -(cy - by) * inv; let l0dy = (cx - bx) * inv;
        let l1dx = -(ay - cy) * inv; let l1dy = (ax - cx) * inv;
        let l2dx = -(by - ay) * inv; let l2dy = (bx - ax) * inv;
        let mut l0r = ((cx - bx) * (py - by) - (cy - by) * (px - bx)) * inv;
        let mut l1r = ((ax - cx) * (py - cy) - (ay - cy) * (px - cx)) * inv;
        let mut l2r = ((bx - ax) * (py - ay) - (by - ay) * (px - ax)) * inv;

        let n0x = TNX[a] * ns; let n0y = TNY[a] * ns; let n0z = TNZ[a] * ns;
        let n1x = TNX[b] * ns; let n1y = TNY[b] * ns; let n1z = TNZ[b] * ns;
        let n2x = TNX[c] * ns; let n2y = TNY[c] * ns; let n2z = TNZ[c] * ns;
        let izdx = l0dx * iz0 + l1dx * iz1 + l2dx * iz2; let izdy = l0dy * iz0 + l1dy * iz1 + l2dy * iz2;
        let nxdx = l0dx * n0x + l1dx * n1x + l2dx * n2x; let nxdy = l0dy * n0x + l1dy * n1x + l2dy * n2x;
        let nydx = l0dx * n0y + l1dx * n1y + l2dx * n2y; let nydy = l0dy * n0y + l1dy * n1y + l2dy * n2y;
        let nzdx = l0dx * n0z + l1dx * n1z + l2dx * n2z; let nzdy = l0dy * n0z + l1dy * n1z + l2dy * n2z;
        let mut izr = l0r * iz0 + l1r * iz1 + l2r * iz2;
        let mut nxr = l0r * n0x + l1r * n1x + l2r * n2x;
        let mut nyr = l0r * n0y + l1r * n1y + l2r * n2y;
        let mut nzr = l0r * n0z + l1r * n1z + l2r * n2z;

        // material + lights into locals
        let (br, bg, bb) = (MCOL[0], MCOL[1], MCOL[2]);
        let (er, eg, eb) = (MEMI[0], MEMI[1], MEMI[2]);
        let ks = MKS; let shin = MSH; let rimk = MRIM; let flash = MFLASH; let cheap = MCHEAP;
        let (l1x, l1y, l1z) = (L1[0], L1[1], L1[2]);
        let (l2x, l2y, l2z) = (L2[0], L2[1], L2[2]);
        let (hx, hy, hz) = (HV[0], HV[1], HV[2]);
        let (ar, ag, ab) = (AMB[0], AMB[1], AMB[2]);
        let (kr, kg, kb) = (KEYC[0], KEYC[1], KEYC[2]);
        let (fr, fg, fb) = (FILLC[0], FILLC[1], FILLC[2]);
        let (rr, rg, rb) = (RIMC[0], RIMC[1], RIMC[2]);

        let mut y = y0;
        while y <= y1 {
            row(y, x0, x1);
            let mut l0 = l0r; let mut l1 = l1r; let mut l2 = l2r;
            let mut iz = izr; let mut nx = nxr; let mut ny = nyr; let mut nz = nzr;
            let mut idx = y * swd + x0;
            let mut x = x0;
            while x <= x1 {
                if l0 >= -0.00002 && l1 >= -0.00002 && l2 >= -0.00002 {
                    if iz > SZ[idx] {
                        if DBG == 1 { SC[idx] = 0xff3366cc; SZ[idx] = iz; l0 += l0dx; l1 += l1dx; l2 += l2dx; iz += izdx; nx += nxdx; ny += nydx; nz += nzdx; x += 1; idx += 1; continue; }
                        let mut r; let mut g; let mut bl;
                        if cheap {
                            let t = 0.62 + 0.38 * ny;
                            r = br * t + er; g = bg * t + eg; bl = bb * t + eb;
                        } else {
                            let nxn = nx; let nyn = ny; let nzn = nz;   // vertex normals are unit length; skipping the per-pixel normalise is much faster
                            let mut d1 = nxn * l1x + nyn * l1y + nzn * l1z; if d1 < 0.0 { d1 = 0.0; }
                            let mut d2 = nxn * l2x + nyn * l2y + nzn * l2z; if d2 < 0.0 { d2 = 0.0; }
                            let hemi = 0.55 + 0.45 * nyn;
                            let mut sp = nxn * hx + nyn * hy + nzn * hz;
                            if sp < 0.0 { sp = 0.0; }
                            sp = sp * sp; sp = sp * sp;
                            if shin > 3 { sp = sp * sp; }
                            if shin > 4 { sp = sp * sp; }
                            sp = sp * ks;
                            let mut rm = 1.0 + nzn; if rm < 0.0 { rm = 0.0; }
                            rm = rm * rm * rm * rimk;
                            r = br * (ar * hemi + kr * d1 + fr * d2) + sp + rm * rr + er;
                            g = bg * (ag * hemi + kg * d1 + fg * d2) + sp + rm * rg + eg;
                            bl = bb * (ab * hemi + kb * d1 + fb * d2) + sp + rm * rb + eb;
                        }
                        if flash > 0.0 { r += flash; g += flash; bl += flash; }
                        let mut ri = (r * 255.0) as u32; let mut gi = (g * 255.0) as u32; let mut bi = (bl * 255.0) as u32;
                        if ri > 255 { ri = 255; } if gi > 255 { gi = 255; } if bi > 255 { bi = 255; }
                        SC[idx] = ri | (gi << 8) | (bi << 16) | 0xff000000;
                        SZ[idx] = iz;
                    }
                }
                l0 += l0dx; l1 += l1dx; l2 += l2dx; iz += izdx; nx += nxdx; ny += nydx; nz += nzdx;
                x += 1; idx += 1;
            }
            l0r += l0dy; l1r += l1dy; l2r += l2dy; izr += izdy; nxr += nxdy; nyr += nydy; nzr += nzdy;
            y += 1;
        }
    }
}

// draw mesh m with the matrix on top of the stack and the current material
pub fn draw_mesh(m: usize) {
    unsafe {
        let top = SP;
        let mut r = 0;
        while r < 3 {
            let a0 = VM[r * 4]; let a1 = VM[r * 4 + 1]; let a2 = VM[r * 4 + 2]; let a3 = VM[r * 4 + 3];
            let mut c = 0;
            while c < 3 {
                MV[r * 4 + c] = a0 * MS[top][c] + a1 * MS[top][4 + c] + a2 * MS[top][8 + c];
                c += 1;
            }
            MV[r * 4 + 3] = a0 * MS[top][3] + a1 * MS[top][7] + a2 * MS[top][11] + a3;
            r += 1;
        }
        let (a, b, c) = (MV[0], MV[1], MV[2]);
        let (d, e, f) = (MV[4], MV[5], MV[6]);
        let (g, h, i) = (MV[8], MV[9], MV[10]);
        let c00 = e * i - f * h; let c01 = f * g - d * i; let c02 = d * h - e * g;
        let c10 = c * h - b * i; let c11 = a * i - c * g; let c12 = b * g - a * h;
        let c20 = b * f - c * e; let c21 = c * d - a * f; let c22 = a * e - b * d;
        let v0 = MESH_V0[m]; let vn = MESH_VN[m]; let i0 = MESH_I0[m]; let inn = MESH_IN[m];
        let foc = FOC; let cx = CXS; let cy = CYS;
        let mut k = 0;
        while k < vn {
            let vi = (v0 + k) * 3;
            let x = VP[vi]; let y = VP[vi + 1]; let z = VP[vi + 2];
            let pz = MV[8] * x + MV[9] * y + MV[10] * z + MV[11];
            if pz < 0.2 { TIZ[k] = 0.0; }
            else {
                let px = MV[0] * x + MV[1] * y + MV[2] * z + MV[3];
                let py = MV[4] * x + MV[5] * y + MV[6] * z + MV[7];
                let iz = 1.0 / pz;
                TSX[k] = cx + foc * px * iz; TSY[k] = cy - foc * py * iz; TIZ[k] = iz;
                let nx = VN[vi]; let ny = VN[vi + 1]; let nz = VN[vi + 2];
                TNX[k] = -(c00 * nx + c01 * ny + c02 * nz);   // minus: our view space is left-handed
                TNY[k] = -(c10 * nx + c11 * ny + c12 * nz);
                TNZ[k] = -(c20 * nx + c21 * ny + c22 * nz);
            }
            k += 1;
        }
        // normalise the transformed normals once per vertex
        k = 0;
        while k < vn {
            let l = rsqrt(TNX[k] * TNX[k] + TNY[k] * TNY[k] + TNZ[k] * TNZ[k] + 0.000000001);
            TNX[k] *= l; TNY[k] *= l; TNZ[k] *= l;
            k += 1;
        }
        let mut t = 0;
        while t < inn {
            raster_tri(IDX[i0 + t] as usize, IDX[i0 + t + 1] as usize, IDX[i0 + t + 2] as usize);
            t += 3;
        }
    }
}

// ---- additive glow blob (sparks, muzzle flashes, lightning) ----
fn add_px(idx: usize, r: f32, g: f32, b: f32) {
    unsafe {
        let d = SC[idx];
        let mut nr = (d & 255) + ((r * 255.0) as u32); let mut ng = ((d >> 8) & 255) + ((g * 255.0) as u32);
        let mut nb = ((d >> 16) & 255) + ((b * 255.0) as u32);
        if nr > 255 { nr = 255; } if ng > 255 { ng = 255; } if nb > 255 { nb = 255; }
        let mut na = d >> 24;
        let mut m = nr; if ng > m { m = ng; } if nb > m { m = nb; }
        if m > na { na = m; }
        SC[idx] = nr | (ng << 8) | (nb << 16) | (na << 24);
    }
}

pub fn splat_add(cx: f32, cy: f32, rad: f32, r: f32, g: f32, b: f32, k: f32) {
    unsafe {
        if rad < 0.5 { return; }
        let mut minx = cx - rad; let mut maxx = cx + rad; let mut miny = cy - rad; let mut maxy = cy + rad;
        if minx < 0.0 { minx = 0.0; } if miny < 0.0 { miny = 0.0; }
        let wl = (SWD - 1) as f32; let hl = (SHD - 1) as f32;
        if maxx > wl { maxx = wl; } if maxy > hl { maxy = hl; }
        if maxx < minx || maxy < miny { return; }
        let x0 = minx as usize; let x1 = maxx as usize; let y0 = miny as usize; let y1 = maxy as usize;
        touch(y0, y1);
        let r2 = 1.0 / (rad * rad);
        let mut y = y0;
        while y <= y1 {
            row(y, x0, x1);
            let dy = (y as f32) + 0.5 - cy;
            let mut x = x0;
            while x <= x1 {
                let dx = (x as f32) + 0.5 - cx;
                let f = 1.0 - (dx * dx + dy * dy) * r2;
                if f > 0.0 {
                    let w = f * f * k;
                    add_px(y * SWD + x, r * w, g * w, b * w);
                }
                x += 1;
            }
            y += 1;
        }
    }
}

// soft shadow / smoke: normal alpha blending of a dark ellipse
pub fn splat_shade(cx: f32, cy: f32, rx: f32, ry: f32, r: f32, g: f32, b: f32, a: f32) {
    unsafe {
        if rx < 0.5 || ry < 0.5 { return; }
        let mut minx = cx - rx; let mut maxx = cx + rx; let mut miny = cy - ry; let mut maxy = cy + ry;
        if minx < 0.0 { minx = 0.0; } if miny < 0.0 { miny = 0.0; }
        let wl = (SWD - 1) as f32; let hl = (SHD - 1) as f32;
        if maxx > wl { maxx = wl; } if maxy > hl { maxy = hl; }
        if maxx < minx || maxy < miny { return; }
        let x0 = minx as usize; let x1 = maxx as usize; let y0 = miny as usize; let y1 = maxy as usize;
        touch(y0, y1);
        let irx = 1.0 / (rx * rx); let iry = 1.0 / (ry * ry);
        let mut y = y0;
        while y <= y1 {
            row(y, x0, x1);
            let dy = (y as f32) + 0.5 - cy;
            let mut x = x0;
            while x <= x1 {
                let dx = (x as f32) + 0.5 - cx;
                let f = 1.0 - (dx * dx * irx + dy * dy * iry);
                if f > 0.0 {
                    let w = f * a;
                    let idx = y * SWD + x;
                    let d = SC[idx];
                    let k = 1.0 - w;
                    let nr = (r * w * 255.0) as u32 + (((d & 255) as f32) * k) as u32;
                    let ng = (g * w * 255.0) as u32 + ((((d >> 8) & 255) as f32) * k) as u32;
                    let nb = (b * w * 255.0) as u32 + ((((d >> 16) & 255) as f32) * k) as u32;
                    let na = (w * 255.0) as u32 + (((d >> 24) as f32) * k) as u32;
                    SC[idx] = nr | (ng << 8) | (nb << 16) | (na << 24);
                }
                x += 1;
            }
            y += 1;
        }
    }
}

// glowing line (laser beam, lightning). core = bright centre radius, glow = soft outer radius (sample pixels)
pub fn capsule_add(x0: f32, y0: f32, x1: f32, y1: f32, core: f32, glow: f32, r: f32, g: f32, b: f32, k: f32) {
    unsafe {
        let mut minx = fmin(x0, x1) - glow; let mut maxx = fmax(x0, x1) + glow;
        let mut miny = fmin(y0, y1) - glow; let mut maxy = fmax(y0, y1) + glow;
        if minx < 0.0 { minx = 0.0; } if miny < 0.0 { miny = 0.0; }
        let wl = (SWD - 1) as f32; let hl = (SHD - 1) as f32;
        if maxx > wl { maxx = wl; } if maxy > hl { maxy = hl; }
        if maxx < minx || maxy < miny { return; }
        let ix0 = minx as usize; let ix1 = maxx as usize; let iy0 = miny as usize; let iy1 = maxy as usize;
        touch(iy0, iy1);
        let dx = x1 - x0; let dy = y1 - y0;
        let il2 = 1.0 / (dx * dx + dy * dy + 0.0001);
        let g2 = 1.0 / (glow * glow); let c2 = 1.0 / (core * core);
        let mut y = iy0;
        while y <= iy1 {
            row(y, ix0, ix1);
            let py = (y as f32) + 0.5;
            let mut x = ix0;
            while x <= ix1 {
                let px = (x as f32) + 0.5;
                let mut t = ((px - x0) * dx + (py - y0) * dy) * il2;
                if t < 0.0 { t = 0.0; } if t > 1.0 { t = 1.0; }
                let qx = x0 + t * dx - px; let qy = y0 + t * dy - py;
                let d2 = qx * qx + qy * qy;
                let f = 1.0 - d2 * g2;
                if f > 0.0 {
                    let mut w = f * f * k;
                    let cf = 1.0 - d2 * c2;
                    let mut cr = r; let mut cg = g; let mut cb = b;
                    if cf > 0.0 { cr += (1.0 - cr) * cf; cg += (1.0 - cg) * cf; cb += (1.0 - cb) * cf; w += cf * k; }
                    add_px(y * SWD + x, cr * w, cg * w, cb * w);
                }
                x += 1;
            }
            y += 1;
        }
    }
}
