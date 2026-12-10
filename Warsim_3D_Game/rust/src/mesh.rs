// mesh.rs - builds every 3D shape once at start-up (sphere, cylinder, limb, cone, rounded box, torus, star)
use crate::math::*;

pub const MAXV: usize = 9000;
pub const MAXI: usize = 52000;
pub static mut VP: [f32; MAXV * 3] = [0.0; MAXV * 3];
pub static mut VN: [f32; MAXV * 3] = [0.0; MAXV * 3];
pub static mut IDX: [u32; MAXI] = [0; MAXI];
pub static mut NV: usize = 0;
pub static mut NI: usize = 0;
pub static mut CUR_V0: usize = 0;

pub static mut MESH_V0: [usize; 16] = [0; 16];
pub static mut MESH_VN: [usize; 16] = [0; 16];
pub static mut MESH_I0: [usize; 16] = [0; 16];
pub static mut MESH_IN: [usize; 16] = [0; 16];
pub static mut NM: usize = 0;

// mesh ids
pub const M_SPHERE: usize = 0;
pub const M_CYL: usize = 1;     // radius 1, y from 0 to 1
pub const M_LIMB: usize = 2;    // hangs down: y from 0 (r=1) to -1 (r=0.72)
pub const M_CONE: usize = 3;    // base r=1 at y=0, tip at y=1
pub const M_BOX: usize = 4;     // rounded cube, half-size 1
pub const M_RING: usize = 5;    // thin torus, radius 1
pub const M_TORUS: usize = 6;   // thick torus, radius 1
pub const M_STAR: usize = 7;    // five point star in the XY plane
pub const M_HEX: usize = 8;     // hexagon plate (cylinder with 6 sides)
pub const M_BOXY: usize = 9;    // sharper box (exponent 8) for armour plates
pub const M_TAPER: usize = 11;  // cylinder y 0..1, narrower at the bottom (r 0.78 -> 1.0): torso / waist
pub const M_WIRE: usize = 10;   // very thin torus for glowing floor lines

fn addv(x: f32, y: f32, z: f32, nx: f32, ny: f32, nz: f32) -> usize {
    unsafe {
        let i = NV;
        VP[i * 3] = x; VP[i * 3 + 1] = y; VP[i * 3 + 2] = z;
        let l = rsqrt(nx * nx + ny * ny + nz * nz + 0.0000001);
        VN[i * 3] = nx * l; VN[i * 3 + 1] = ny * l; VN[i * 3 + 2] = nz * l;
        NV += 1;
        i
    }
}
// add a triangle; flips it if its winding disagrees with the vertex normals
fn addt(a: usize, b: usize, c: usize) {
    unsafe {
        let ux = VP[b * 3] - VP[a * 3]; let uy = VP[b * 3 + 1] - VP[a * 3 + 1]; let uz = VP[b * 3 + 2] - VP[a * 3 + 2];
        let vx = VP[c * 3] - VP[a * 3]; let vy = VP[c * 3 + 1] - VP[a * 3 + 1]; let vz = VP[c * 3 + 2] - VP[a * 3 + 2];
        let gx = uy * vz - uz * vy; let gy = uz * vx - ux * vz; let gz = ux * vy - uy * vx;
        let sx = VN[a * 3] + VN[b * 3] + VN[c * 3];
        let sy = VN[a * 3 + 1] + VN[b * 3 + 1] + VN[c * 3 + 1];
        let sz = VN[a * 3 + 2] + VN[b * 3 + 2] + VN[c * 3 + 2];
        let flip = gx * sx + gy * sy + gz * sz < 0.0;
        let (p, q) = if flip { (c, b) } else { (b, c) };
        IDX[NI] = (a - CUR_V0) as u32; IDX[NI + 1] = (p - CUR_V0) as u32; IDX[NI + 2] = (q - CUR_V0) as u32;
        NI += 3;
    }
}
fn begin() -> usize { unsafe { CUR_V0 = NV; NI } }
fn finish(i0: usize) -> usize {
    unsafe {
        let m = NM;
        MESH_V0[m] = CUR_V0; MESH_VN[m] = NV - CUR_V0; MESH_I0[m] = i0; MESH_IN[m] = NI - i0;
        NM += 1;
        m
    }
}

// sphere; boxy = 0 for a sphere, otherwise a rounded box using that exponent (4 or 8)
fn gen_sphere(seg: usize, ring: usize, boxy: i32) {
    let mut j = 0;
    while j <= ring {
        let phi = PI * (j as f32) / (ring as f32);
        let y = fcos(phi); let r = fsin(phi);
        let mut i = 0;
        while i <= seg {
            let th = TAU * (i as f32) / (seg as f32);
            let x = r * fcos(th); let z = r * fsin(th);
            if boxy == 0 {
                addv(x, y, z, x, y, z);
            } else if boxy == 4 {
                let s = x * x * x * x + y * y * y * y + z * z * z * z;
                let t = rsqrt(fsqrt(s));
                addv(x * t, y * t, z * t, x * x * x * t * t * t, y * y * y * t * t * t, z * z * z * t * t * t);
            } else {
                let x2 = x * x; let y2 = y * y; let z2 = z * z;
                let s = x2 * x2 * x2 * x2 + y2 * y2 * y2 * y2 + z2 * z2 * z2 * z2;
                let t = rsqrt(fsqrt(fsqrt(s)));
                let px = x * t; let py = y * t; let pz = z * t;
                addv(px, py, pz, px * px * px * px * px * px * px, py * py * py * py * py * py * py, pz * pz * pz * pz * pz * pz * pz);
            }
            i += 1;
        }
        j += 1;
    }
    j = 0;
    while j < ring {
        let mut i = 0;
        while i < seg {
            let a = unsafe { CUR_V0 } + j * (seg + 1) + i;
            let b = a + 1; let c = a + seg + 1; let d = c + 1;
            addt(a, c, b); addt(b, c, d);
            i += 1;
        }
        j += 1;
    }
}

// cylinder / cone / limb along Y from y0 to y1; radius r0 at y0, r1 at y1
fn gen_cyl(seg: usize, y0: f32, y1: f32, r0: f32, r1: f32, cap0: bool, cap1: bool) {
    let dy = y1 - y0;
    let mut i = 0;
    let base = unsafe { NV };
    while i <= seg {
        let th = TAU * (i as f32) / (seg as f32);
        let c = fcos(th); let s = fsin(th);
        let ny = (r0 - r1) / dy;
        addv(r0 * c, y0, r0 * s, c, ny, s);
        addv(r1 * c, y1, r1 * s, c, ny, s);
        i += 1;
    }
    i = 0;
    while i < seg {
        let a = base + i * 2; let b = a + 1; let c = a + 2; let d = a + 3;
        addt(a, c, b); addt(b, c, d);
        i += 1;
    }
    if cap0 {
        let ctr = addv(0.0, y0, 0.0, 0.0, -1.0, 0.0);
        let first = unsafe { NV };
        i = 0;
        while i <= seg {
            let th = TAU * (i as f32) / (seg as f32);
            addv(r0 * fcos(th), y0, r0 * fsin(th), 0.0, -1.0, 0.0);
            i += 1;
        }
        i = 0;
        while i < seg { addt(ctr, first + i, first + i + 1); i += 1; }
    }
    if cap1 && r1 > 0.0 {
        let ctr = addv(0.0, y1, 0.0, 0.0, 1.0, 0.0);
        let first = unsafe { NV };
        i = 0;
        while i <= seg {
            let th = TAU * (i as f32) / (seg as f32);
            addv(r1 * fcos(th), y1, r1 * fsin(th), 0.0, 1.0, 0.0);
            i += 1;
        }
        i = 0;
        while i < seg { addt(ctr, first + i, first + i + 1); i += 1; }
    }
}

fn gen_torus(maj: usize, min: usize, r: f32) {
    let mut i = 0;
    while i <= maj {
        let u = TAU * (i as f32) / (maj as f32);
        let mut j = 0;
        while j <= min {
            let v = TAU * (j as f32) / (min as f32);
            let cu = fcos(u); let su = fsin(u); let cv = fcos(v); let sv = fsin(v);
            addv((1.0 + r * cv) * cu, r * sv, (1.0 + r * cv) * su, cv * cu, sv, cv * su);
            j += 1;
        }
        i += 1;
    }
    i = 0;
    while i < maj {
        let mut j = 0;
        while j < min {
            let a = unsafe { CUR_V0 } + i * (min + 1) + j;
            let b = a + 1; let c = a + min + 1; let d = c + 1;
            addt(a, c, b); addt(b, c, d);
            j += 1;
        }
        i += 1;
    }
}

fn gen_star() {
    let t = 0.14;
    let mut k = 0;
    // front and back faces
    let fc = addv(0.0, 0.0, t, 0.0, 0.0, 1.0);
    let bc = addv(0.0, 0.0, -t, 0.0, 0.0, -1.0);
    let f0 = unsafe { NV };
    while k < 10 {
        let a = PI * 0.5 + PI * (k as f32) / 5.0;
        let r = if k % 2 == 0 { 1.0 } else { 0.42 };
        addv(r * fcos(a), r * fsin(a), t, 0.0, 0.0, 1.0);
        k += 1;
    }
    let b0 = unsafe { NV };
    k = 0;
    while k < 10 {
        let a = PI * 0.5 + PI * (k as f32) / 5.0;
        let r = if k % 2 == 0 { 1.0 } else { 0.42 };
        addv(r * fcos(a), r * fsin(a), -t, 0.0, 0.0, -1.0);
        k += 1;
    }
    k = 0;
    while k < 10 {
        let n = (k + 1) % 10;
        addt(fc, f0 + k, f0 + n);
        addt(bc, b0 + k, b0 + n);
        k += 1;
    }
    // sides (flat shaded)
    k = 0;
    while k < 10 {
        let n = (k + 1) % 10;
        let a = PI * 0.5 + PI * (k as f32) / 5.0; let a2 = PI * 0.5 + PI * (n as f32) / 5.0;
        let r1 = if k % 2 == 0 { 1.0 } else { 0.42 }; let r2 = if n % 2 == 0 { 1.0 } else { 0.42 };
        let x1 = r1 * fcos(a); let y1 = r1 * fsin(a); let x2 = r2 * fcos(a2); let y2 = r2 * fsin(a2);
        let nx = y2 - y1; let ny = x1 - x2;
        let v0 = addv(x1, y1, t, nx, ny, 0.0); let v1 = addv(x2, y2, t, nx, ny, 0.0);
        let v2 = addv(x1, y1, -t, nx, ny, 0.0); let v3 = addv(x2, y2, -t, nx, ny, 0.0);
        addt(v0, v1, v2); addt(v1, v3, v2);
        k += 1;
    }
}

pub fn build_meshes() {
    unsafe { NV = 0; NI = 0; NM = 0; }
    let mut i0 = begin(); gen_sphere(28, 18, 0); finish(i0);                       // 0 sphere
    i0 = begin(); gen_cyl(28, 0.0, 1.0, 1.0, 1.0, true, true); finish(i0);        // 1 cylinder
    i0 = begin(); gen_cyl(24, -1.0, 0.0, 0.72, 1.0, true, true); finish(i0);      // 2 limb
    i0 = begin(); gen_cyl(28, 0.0, 1.0, 1.0, 0.0, true, false); finish(i0);       // 3 cone
    i0 = begin(); gen_sphere(24, 16, 4); finish(i0);                              // 4 rounded box
    i0 = begin(); gen_torus(36, 8, 0.05); finish(i0);                             // 5 thin ring
    i0 = begin(); gen_torus(32, 12, 0.22); finish(i0);                            // 6 thick torus
    i0 = begin(); gen_star(); finish(i0);                                         // 7 star
    i0 = begin(); gen_cyl(6, 0.0, 1.0, 1.0, 1.0, true, true); finish(i0);         // 8 hex plate
    i0 = begin(); gen_sphere(24, 16, 8); finish(i0);                              // 9 sharp box
    i0 = begin(); gen_torus(96, 5, 0.012); finish(i0);                            // 10 wire ring
    i0 = begin(); gen_cyl(28, 0.0, 1.0, 0.78, 1.0, true, true); finish(i0);       // 11 taper
}
