// math.rs - tiny maths library (no libm needed) + the 3x4 matrix stack
pub const PI: f32 = 3.14159265;
pub const TAU: f32 = 6.2831853;

pub fn fabs(x: f32) -> f32 { if x < 0.0 { -x } else { x } }
pub fn fmin(a: f32, b: f32) -> f32 { if a < b { a } else { b } }
pub fn fmax(a: f32, b: f32) -> f32 { if a > b { a } else { b } }
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { if x < lo { lo } else if x > hi { hi } else { x } }
pub fn floorf(x: f32) -> f32 { let i = x as i32; let f = i as f32; if f > x { f - 1.0 } else { f } }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smooth(t: f32) -> f32 { let u = clampf(t, 0.0, 1.0); u * u * (3.0 - 2.0 * u) }
// 0 before a, 1 after b, smooth in between
pub fn seg(t: f32, a: f32, b: f32) -> f32 { smooth((t - a) / (b - a)) }

pub fn fsin(x: f32) -> f32 {
    let a = x - TAU * floorf(x * 0.15915494 + 0.5);          // wrap into -pi..pi
    let b = 1.27323954 * a - 0.405284735 * a * fabs(a);
    0.225 * (b * fabs(b) - b) + b
}
pub fn fcos(x: f32) -> f32 { fsin(x + 1.5707963) }

pub fn rsqrt(x: f32) -> f32 {
    let xh = 0.5 * x;
    let i: u32 = unsafe { *(&x as *const f32 as *const u32) };
    let j: u32 = 0x5f3759df - (i >> 1);
    let mut y: f32 = unsafe { *(&j as *const u32 as *const f32) };
    y = y * (1.5 - xh * y * y);
    y = y * (1.5 - xh * y * y);
    y
}
pub fn fsqrt(x: f32) -> f32 { if x <= 0.000001 { 0.0 } else { x * rsqrt(x) } }

// ---- random numbers (xorshift) ----
pub static mut RNG: u32 = 2463534242;
pub fn rnd() -> f32 {
    unsafe {
        RNG ^= RNG << 13;
        RNG ^= RNG >> 17;
        RNG ^= RNG << 5;
        ((RNG >> 8) as f32) * (1.0 / 16777216.0)
    }
}
pub fn rnd2() -> f32 { rnd() * 2.0 - 1.0 }

// ---- matrix stack: row-major 3x4 (rotation/scale + translation) ----
pub static mut MS: [[f32; 12]; 24] = [[0.0; 12]; 24];
pub static mut SP: usize = 0;

pub fn m_reset() {
    unsafe {
        SP = 0;
        let mut k = 0;
        while k < 12 { MS[0][k] = 0.0; k += 1; }
        MS[0][0] = 1.0; MS[0][5] = 1.0; MS[0][10] = 1.0;
    }
}
pub fn m_push() {
    unsafe {
        let mut k = 0;
        while k < 12 { MS[SP + 1][k] = MS[SP][k]; k += 1; }
        SP += 1;
    }
}
pub fn m_pop() { unsafe { SP -= 1; } }
pub fn m_translate(x: f32, y: f32, z: f32) {
    unsafe {
        let m = SP;
        MS[m][3] += MS[m][0] * x + MS[m][1] * y + MS[m][2] * z;
        MS[m][7] += MS[m][4] * x + MS[m][5] * y + MS[m][6] * z;
        MS[m][11] += MS[m][8] * x + MS[m][9] * y + MS[m][10] * z;
    }
}
pub fn m_scale(sx: f32, sy: f32, sz: f32) {
    unsafe {
        let m = SP;
        let mut r = 0;
        while r < 3 {
            MS[m][r * 4] *= sx; MS[m][r * 4 + 1] *= sy; MS[m][r * 4 + 2] *= sz;
            r += 1;
        }
    }
}
pub fn m_rotx(a: f32) {
    unsafe {
        let m = SP; let c = fcos(a); let s = fsin(a);
        let mut r = 0;
        while r < 3 {
            let c1 = MS[m][r * 4 + 1]; let c2 = MS[m][r * 4 + 2];
            MS[m][r * 4 + 1] = c * c1 + s * c2;
            MS[m][r * 4 + 2] = -s * c1 + c * c2;
            r += 1;
        }
    }
}
pub fn m_roty(a: f32) {
    unsafe {
        let m = SP; let c = fcos(a); let s = fsin(a);
        let mut r = 0;
        while r < 3 {
            let c0 = MS[m][r * 4]; let c2 = MS[m][r * 4 + 2];
            MS[m][r * 4] = c * c0 - s * c2;
            MS[m][r * 4 + 2] = s * c0 + c * c2;
            r += 1;
        }
    }
}
pub fn m_rotz(a: f32) {
    unsafe {
        let m = SP; let c = fcos(a); let s = fsin(a);
        let mut r = 0;
        while r < 3 {
            let c0 = MS[m][r * 4]; let c1 = MS[m][r * 4 + 1];
            MS[m][r * 4] = c * c0 + s * c1;
            MS[m][r * 4 + 1] = -s * c0 + c * c1;
            r += 1;
        }
    }
}
// turn the local +Y axis so it points along (dx,dy,dz)
pub fn m_look_y(dx: f32, dy: f32, dz: f32) {
    unsafe {
        let l = rsqrt(dx * dx + dy * dy + dz * dz + 0.0000001);
        let yx = dx * l; let yy = dy * l; let yz = dz * l;
        let (hx, hy, hz) = if fabs(yz) < 0.9 { (0.0, 0.0, 1.0) } else { (1.0, 0.0, 0.0) };
        // x = normalize(cross(h, y))
        let mut xx = hy * yz - hz * yy; let mut xy = hz * yx - hx * yz; let mut xz = hx * yy - hy * yx;
        let xl = rsqrt(xx * xx + xy * xy + xz * xz + 0.0000001);
        xx *= xl; xy *= xl; xz *= xl;
        // z = cross(x, y)
        let zx = xy * yz - xz * yy; let zy = xz * yx - xx * yz; let zz = xx * yy - xy * yx;
        let m = SP;
        let mut r = 0;
        while r < 3 {
            let c0 = MS[m][r * 4]; let c1 = MS[m][r * 4 + 1]; let c2 = MS[m][r * 4 + 2];
            MS[m][r * 4] = c0 * xx + c1 * xy + c2 * xz;
            MS[m][r * 4 + 1] = c0 * yx + c1 * yy + c2 * yz;
            MS[m][r * 4 + 2] = c0 * zx + c1 * zy + c2 * zz;
            r += 1;
        }
    }
}

pub fn seed(a: u32) { unsafe { RNG = a ^ 2463534242; if RNG == 0 { RNG = 1; } } }
