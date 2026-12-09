// rig.rs - draws the fighters: 16 characters, 3 armours, 3 weapons. Everything is built from 3D primitives.
// character ids: 0 Captain America, 1 Hulk, 2 Spider-Man, 3 Red Skull, 4 Thanos, 5 Loki,
//   6 Iron Man, 7 Thor, 8 Black Panther, 9 Doctor Strange, 10 Captain Marvel,
//   11 Ultron, 12 Hela, 13 Green Goblin, 14 Killmonger, 15 Venom
use crate::math::*;
use crate::mesh::*;
use crate::raster::*;

// pose channels (filled in by game.rs every frame)
pub const P_LEAN: usize = 0;    // body lean forward
pub const P_TWIST: usize = 1;   // torso twist
pub const P_NP: usize = 2;      // near arm (weapon arm): raise forward
pub const P_NR: usize = 3;      //   roll outward
pub const P_NE: usize = 4;      //   elbow bend
pub const P_OP: usize = 5;      // other arm
pub const P_OR: usize = 6;
pub const P_OE: usize = 7;
pub const P_LA: usize = 8;      // leg A hip
pub const P_LB: usize = 9;
pub const P_KA: usize = 10;     // knees
pub const P_KB: usize = 11;
pub const P_CROUCH: usize = 12;
pub const P_WR: usize = 13;     // wrist
pub const P_HEAD: usize = 14;   // head pitch
pub const P_FALL: usize = 15;   // fall over backwards
pub const P_SWAY: usize = 16;   // cape sway
pub static mut PO: [[f32; 20]; 2] = [[0.0; 20]; 2];
pub static mut HAND: [[f32; 6]; 2] = [[0.0; 6]; 2];   // world position + forearm direction of the weapon hand
pub static mut HIDE_W: [bool; 2] = [false; 2];        // weapon is flying / thrown
pub static mut CHAR_OF: [usize; 2] = [0, 3];
pub static mut WPN_OF: [usize; 2] = [0, 1];
pub static mut ARM_OF: [usize; 2] = [0, 0];
pub static mut ARMF: [f32; 2] = [1.0, 1.0];            // armour health 0..1
pub static mut FLASH_OF: [f32; 2] = [0.0; 2];
pub static mut CHARGE: [f32; 2] = [0.0; 2];            // weapon glows while charging
pub static mut HEADP: [[f32; 3]; 2] = [[0.0; 3]; 2];   // head world pos for the HUD

// colour table: skin, chest, abs, legs, upper arm, forearm, hand, boot, trim  (r,g,b each)
static PALT: [[f32; 27]; 16] = [
    [0.93,0.74,0.58, 0.08,0.20,0.62, 0.08,0.20,0.62, 0.07,0.15,0.50, 0.08,0.20,0.62, 0.70,0.08,0.10, 0.70,0.08,0.10, 0.50,0.07,0.08, 0.93,0.93,0.96], // 0 Cap
    [0.22,0.60,0.20, 0.22,0.60,0.20, 0.22,0.60,0.20, 0.33,0.17,0.50, 0.22,0.60,0.20, 0.22,0.60,0.20, 0.22,0.60,0.20, 0.20,0.52,0.18, 0.10,0.30,0.10], // 1 Hulk
    [0.75,0.06,0.08, 0.75,0.06,0.08, 0.75,0.06,0.08, 0.07,0.14,0.55, 0.75,0.06,0.08, 0.75,0.06,0.08, 0.75,0.06,0.08, 0.60,0.05,0.07, 0.04,0.04,0.05], // 2 Spider-Man
    [0.78,0.10,0.07, 0.10,0.10,0.12, 0.10,0.10,0.12, 0.08,0.08,0.10, 0.10,0.10,0.12, 0.10,0.10,0.12, 0.05,0.05,0.06, 0.05,0.05,0.06, 0.88,0.68,0.16], // 3 Red Skull
    [0.52,0.36,0.70, 0.80,0.60,0.14, 0.20,0.12,0.38, 0.20,0.12,0.38, 0.52,0.36,0.70, 0.52,0.36,0.70, 0.52,0.36,0.70, 0.30,0.14,0.12, 0.88,0.68,0.16], // 4 Thanos
    [0.90,0.80,0.72, 0.07,0.38,0.22, 0.07,0.07,0.08, 0.07,0.07,0.08, 0.07,0.38,0.22, 0.08,0.08,0.09, 0.05,0.05,0.06, 0.06,0.06,0.07, 0.88,0.68,0.16], // 5 Loki
    [0.80,0.70,0.60, 0.62,0.05,0.07, 0.90,0.68,0.14, 0.62,0.05,0.07, 0.62,0.05,0.07, 0.90,0.68,0.14, 0.62,0.05,0.07, 0.90,0.68,0.14, 0.95,0.72,0.16], // 6 Iron Man
    [0.93,0.74,0.58, 0.22,0.24,0.30, 0.14,0.12,0.12, 0.15,0.14,0.14, 0.93,0.74,0.58, 0.65,0.68,0.74, 0.90,0.72,0.56, 0.18,0.12,0.09, 0.78,0.80,0.86], // 7 Thor
    [0.35,0.22,0.15, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.04,0.04,0.06, 0.04,0.04,0.06, 0.75,0.78,0.85], // 8 Black Panther
    [0.88,0.70,0.56, 0.10,0.22,0.50, 0.08,0.16,0.38, 0.07,0.10,0.25, 0.10,0.22,0.50, 0.10,0.22,0.50, 0.88,0.70,0.56, 0.15,0.10,0.07, 0.88,0.66,0.15], // 9 Doctor Strange
    [0.90,0.72,0.58, 0.08,0.20,0.62, 0.72,0.08,0.10, 0.07,0.15,0.50, 0.72,0.08,0.10, 0.72,0.08,0.10, 0.72,0.08,0.10, 0.70,0.07,0.09, 0.95,0.72,0.16], // 10 Captain Marvel
    [0.60,0.63,0.70, 0.55,0.58,0.65, 0.30,0.32,0.38, 0.45,0.48,0.55, 0.55,0.58,0.65, 0.40,0.42,0.48, 0.35,0.37,0.42, 0.30,0.32,0.38, 0.90,0.10,0.10], // 11 Ultron
    [0.88,0.88,0.90, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.15,0.85,0.45], // 12 Hela
    [0.30,0.55,0.22, 0.35,0.12,0.45, 0.18,0.07,0.24, 0.22,0.10,0.30, 0.20,0.45,0.20, 0.20,0.45,0.20, 0.25,0.50,0.20, 0.15,0.10,0.07, 0.85,0.45,0.10], // 13 Green Goblin
    [0.30,0.18,0.12, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.06,0.06,0.08, 0.05,0.05,0.06, 0.05,0.05,0.06, 0.90,0.70,0.18], // 14 Killmonger
    [0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.05,0.05,0.07, 0.95,0.95,0.95]  // 15 Venom
];
static SCALE: [f32; 16] = [1.0, 1.32, 0.95, 1.0, 1.40, 1.0, 1.04, 1.10, 0.98, 1.0, 1.0, 1.18, 1.05, 0.98, 1.02, 1.28];
static BULK: [f32; 16] = [1.0, 1.55, 0.82, 0.92, 1.45, 0.86, 1.08, 1.25, 0.95, 0.88, 0.95, 1.05, 0.88, 0.90, 1.0, 1.40];
static METAL: [f32; 16] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
pub fn char_scale(c: usize) -> f32 { SCALE[c] }
static mut CC: usize = 0;   // character being drawn

// ---------- small drawing helpers ----------
fn ball(r: f32) { m_push(); m_scale(r, r, r); draw_mesh(M_SPHERE); m_pop(); }
fn ellip(x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32) { m_push(); m_translate(x, y, z); m_scale(rx, ry, rz); draw_mesh(M_SPHERE); m_pop(); }
fn blk(x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32) { m_push(); m_translate(x, y, z); m_scale(sx, sy, sz); draw_mesh(M_BOX); m_pop(); }
fn blk8(x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32) { m_push(); m_translate(x, y, z); m_scale(sx, sy, sz); draw_mesh(M_BOXY); m_pop(); }
fn limb(r: f32, len: f32) { m_push(); m_scale(r, len, r); draw_mesh(M_LIMB); m_pop(); }
fn limb_at(y: f32, r: f32, len: f32) { m_push(); m_translate(0.0, y, 0.0); m_scale(r, len, r); draw_mesh(M_LIMB); m_pop(); }
fn taper(x: f32, y: f32, z: f32, rx: f32, h: f32, rz: f32) { m_push(); m_translate(x, y, z); m_scale(rx, h, rz); draw_mesh(M_TAPER); m_pop(); }
fn cyl(x: f32, y: f32, z: f32, r: f32, h: f32) { m_push(); m_translate(x, y, z); m_scale(r, h, r); draw_mesh(M_CYL); m_pop(); }
fn cone(x: f32, y: f32, z: f32, r: f32, h: f32) { m_push(); m_translate(x, y, z); m_scale(r, h, r); draw_mesh(M_CONE); m_pop(); }
fn ring(x: f32, y: f32, z: f32, rx: f32, rz: f32) { m_push(); m_translate(x, y, z); m_scale(rx, rx, rz); draw_mesh(M_RING); m_pop(); }
// tilted cone / spike: base at (x,y,z), rotated about z by rz and x by rx
fn spike(x: f32, y: f32, z: f32, rz: f32, rx: f32, r: f32, h: f32) { m_push(); m_translate(x, y, z); m_rotz(rz); m_rotx(rx); cone(0.0, 0.0, 0.0, r, h); m_pop(); }

// material from the colour table: slot 0 skin, 1 chest, 2 abs, 3 legs, 4 upper arm, 5 forearm, 6 hand, 7 boot, 8 trim
fn pc(k: usize) -> (f32, f32, f32) { unsafe { (PALT[CC][k * 3], PALT[CC][k * 3 + 1], PALT[CC][k * 3 + 2]) } }
fn m(k: usize) {
    unsafe {
        let (r, g, b) = pc(k);
        if METAL[CC] > 0.5 { mat(r, g, b, 1.1, 5, 0.55); }
        else if k == 8 { mat(r, g, b, 0.9, 5, 0.5); }
        else if k == 0 { mat(r, g, b, 0.22, 3, 0.35); }
        else if r + g + b < 0.4 { mat(r, g, b, 0.6, 4, 0.8); }
        else { mat(r, g, b, 0.32, 3, 0.35); }
    }
}
fn rgb(r: f32, g: f32, b: f32, ks: f32) { mat(r, g, b, ks, 4, 0.45); }
fn gold() { mat(0.95, 0.72, 0.16, 1.1, 5, 0.6); }
fn steel() { mat(0.62, 0.65, 0.72, 1.1, 5, 0.6); }
fn dark() { mat(0.04, 0.04, 0.05, 0.4, 3, 0.4); }
fn gem(r: f32, g: f32, b: f32) { mat(r, g, b, 1.2, 5, 0.5); emis(r * 0.9, g * 0.9, b * 0.9); }
fn glowc(r: f32, g: f32, b: f32) { mat(r, g, b, 0.9, 5, 0.5); emis(r, g, b); }

// armour materials: type 0 nano suit, 1 vibranium weave, 2 hulkbuster; f = armour health
fn plate(a: usize, f: f32) {
    let d = 0.5 + 0.5 * f;
    if a == 0 { mat(0.15 * d, 0.17 * d, 0.22 * d, 1.0, 5, 0.6); }
    else if a == 1 { mat(0.17 * d, 0.09 * d, 0.27 * d, 0.9, 5, 0.6); }
    else { mat(0.78 * d, 0.07 * d, 0.07 * d, 1.0, 5, 0.5); }
}
fn glow(a: usize, f: f32) {
    let k = 0.25 + 0.75 * f;
    if a == 0 { emis(0.05 * k, 0.85 * k, 1.0 * k); }
    else if a == 1 { emis(0.60 * k, 0.22 * k, 1.0 * k); }
    else { emis(0.45 * k, 0.80 * k, 1.0 * k); }
}


// ---------- armours 3..7: 3 Asgardian plate, 4 kinetic habit, 5 tactical kevlar, 6 sorcerer's mantle, 7 adamantium plating ----------
fn plate_n(a: usize, f: f32) {
    let d = 0.5 + 0.5 * f;
    if a == 3 { mat(0.58 * d, 0.61 * d, 0.68 * d, 1.1, 5, 0.6); }
    else if a == 4 { mat(0.05 * d, 0.05 * d, 0.07 * d, 0.7, 4, 0.7); }
    else if a == 5 { mat(0.25 * d, 0.30 * d, 0.19 * d, 0.4, 3, 0.4); }
    else if a == 6 { mat(0.62 * d, 0.08 * d, 0.10 * d, 0.3, 3, 0.4); }
    else { mat(0.78 * d, 0.80 * d, 0.84 * d, 1.2, 5, 0.6); }
}
fn trim_n(a: usize, f: f32) {
    let k = 0.25 + 0.75 * f;
    if a == 3 || a == 6 { gold(); }
    else if a == 4 { mat(0.9, 0.9, 1.0, 0.9, 5, 0.5); emis(0.7 * k, 0.7 * k, 0.95 * k); }
    else if a == 5 { rgb(0.10, 0.08, 0.06, 0.3); }
    else { mat(1.0, 0.6, 0.1, 0.9, 5, 0.5); emis(1.0 * k, 0.5 * k, 0.05 * k); }
}
fn ar_head(a: usize, f: f32) {
    plate_n(a, f);
    if a == 3 {
        ellip(0.0, 0.12, -0.04, 0.3, 0.24, 0.3);
        spike(-0.27, 0.17, 0.0, 1.2, 0.0, 0.04, 0.22); spike(0.27, 0.17, 0.0, -1.2, 0.0, 0.04, 0.22);
        gold(); ring(0.0, 0.18, 0.0, 0.31, 0.31);
    } else if a == 4 {
        trim_n(a, f); ring(0.0, -0.27, 0.0, 0.2, 0.2);
    } else if a == 5 {
        ellip(0.0, 0.15, -0.02, 0.3, 0.2, 0.3);
        rgb(0.1, 0.1, 0.1, 0.3); blk(0.0, 0.2, 0.27, 0.2, 0.04, 0.03);
    } else if a == 6 {
        blk8(0.0, -0.22, -0.17, 0.34, 0.3, 0.06);
        gold(); ring(0.0, -0.27, 0.0, 0.24, 0.24);
    } else {
        ellip(0.0, 0.13, -0.05, 0.315, 0.25, 0.315);
        trim_n(a, f); ring(0.0, 0.19, 0.0, 0.32, 0.32);
    }
}
fn ar_torso(a: usize, f: f32, bk: f32) {
    plate_n(a, f);
    if a == 3 {
        blk8(0.0, 0.88, 0.06 * bk, 0.46 * bk, 0.4, 0.29 * bk);
        blk8(0.0, 0.4, 0.04, 0.3 * bk, 0.25, 0.2 * bk);
        gold(); m_push(); m_translate(0.0, 0.92, 0.33 * bk); ball(0.07); m_pop();
        blk(-0.17 * bk, 1.0, 0.33 * bk, 0.05, 0.05, 0.02); blk(0.17 * bk, 1.0, 0.33 * bk, 0.05, 0.05, 0.02);
        blk(0.0, 0.2, 0.22 * bk, 0.3 * bk, 0.04, 0.02);
    } else if a == 4 {
        blk8(0.0, 0.88, 0.05 * bk, 0.4 * bk, 0.4, 0.27 * bk);
        trim_n(a, f);
        blk(0.0, 0.7, 0.3 * bk, 0.012, 0.36, 0.01);
        blk(-0.14 * bk, 0.98, 0.3 * bk, 0.1, 0.012, 0.01); blk(0.14 * bk, 0.98, 0.3 * bk, 0.1, 0.012, 0.01);
        blk(-0.1 * bk, 0.5, 0.2 * bk, 0.012, 0.18, 0.01); blk(0.1 * bk, 0.5, 0.2 * bk, 0.012, 0.18, 0.01);
    } else if a == 5 {
        blk8(0.0, 0.9, 0.08 * bk, 0.41 * bk, 0.38, 0.27 * bk);
        blk8(-0.2 * bk, 0.7, 0.3 * bk, 0.09, 0.07, 0.05); blk8(0.0, 0.7, 0.3 * bk, 0.09, 0.07, 0.05); blk8(0.2 * bk, 0.7, 0.3 * bk, 0.09, 0.07, 0.05);
        trim_n(a, f);
        blk(-0.3 * bk, 1.1, 0.0, 0.05, 0.04, 0.25); blk(0.3 * bk, 1.1, 0.0, 0.05, 0.04, 0.25);
        blk(0.0, 0.3, 0.2 * bk, 0.32 * bk, 0.04, 0.03);
    } else if a == 6 {
        blk8(0.0, 0.9, 0.05 * bk, 0.43 * bk, 0.4, 0.28 * bk);
        blk(0.0, 0.6, 0.28 * bk, 0.3 * bk, 0.4, 0.02);
        gold(); ring(0.0, 0.94, 0.3 * bk, 0.09, 0.03); blk(0.0, 0.3, 0.22 * bk, 0.3 * bk, 0.04, 0.02);
        gem(0.2, 1.0, 0.4); m_push(); m_translate(0.0, 0.94, 0.31 * bk); ball(0.05); m_pop();
    } else {
        blk8(0.0, 0.88, 0.06 * bk, 0.52 * bk, 0.44, 0.34 * bk);
        blk8(0.0, 0.58, 0.04, 0.4 * bk, 0.09, 0.24 * bk); blk8(0.0, 0.4, 0.04, 0.38 * bk, 0.09, 0.24 * bk); blk8(0.0, 0.22, 0.04, 0.36 * bk, 0.09, 0.24 * bk);
        trim_n(a, f);
        blk(0.0, 0.7, 0.4 * bk, 0.012, 0.4, 0.01); blk(0.0, 0.98, 0.4 * bk, 0.3 * bk, 0.012, 0.01);
        m_push(); m_translate(0.0, 0.84, 0.42 * bk); ball(0.06); m_pop();
    }
}
fn ar_shoulder(a: usize, f: f32, side: f32, bk: f32) {
    plate_n(a, f);
    if a == 3 { ellip(side * 0.06, 0.07, 0.0, 0.24 * bk, 0.15, 0.23 * bk); gold(); ring(side * 0.06, 0.0, 0.0, 0.24 * bk, 0.23 * bk); }
    else if a == 4 { ellip(side * 0.04, 0.05, 0.0, 0.19 * bk, 0.1, 0.18 * bk); trim_n(a, f); ring(side * 0.04, 0.0, 0.0, 0.19 * bk, 0.18 * bk); }
    else if a == 5 { ellip(side * 0.04, 0.05, 0.0, 0.19 * bk, 0.1, 0.18 * bk); trim_n(a, f); blk(side * 0.04, 0.12, 0.0, 0.1, 0.02, 0.18); }
    else if a == 6 { ellip(side * 0.08, 0.06, 0.0, 0.28 * bk, 0.14, 0.26 * bk); gold(); ring(side * 0.08, 0.0, 0.0, 0.28 * bk, 0.26 * bk); }
    else { ellip(side * 0.1, 0.1, 0.0, 0.3 * bk, 0.2, 0.28 * bk); trim_n(a, f); ring(side * 0.1, 0.0, 0.0, 0.3 * bk, 0.28 * bk); }
}
fn ar_limb(a: usize, f: f32, bk: f32, part: i32) {
    plate_n(a, f);
    let r = if a == 3 { 0.17 } else if a == 4 { 0.145 } else if a == 5 { 0.15 } else if a == 6 { 0.16 } else { 0.21 };
    if part == 0 { limb_at(-0.1, r * bk, 0.34); }
    else {
        limb_at(-0.05, (r + 0.01) * bk, 0.4);
        trim_n(a, f); ring(0.0, -0.4, 0.0, (r + 0.012) * bk, (r + 0.012) * bk);
    }
}
fn ar_leg(a: usize, f: f32, bk: f32, part: i32) {
    if a == 6 { return; }
    plate_n(a, f);
    let r = if a == 3 { 0.2 } else if a == 4 { 0.185 } else if a == 5 { 0.2 } else { 0.25 };
    if part == 0 { limb_at(-0.05, r * bk, 0.5); }
    else {
        limb_at(-0.1, (r - 0.02) * bk, 0.5);
        trim_n(a, f);
        if a == 5 { ring(0.0, 0.0, 0.0, (r + 0.01) * bk, (r + 0.01) * bk); } else { ring(0.0, -0.5, 0.0, (r - 0.015) * bk, (r - 0.015) * bk); }
    }
}
pub fn is_beam(w: usize) -> bool { w == 1 || w == 5 || w == 6 || w == 8 }

// ---------- weapons ----------
pub fn shield_model() {
    // axis = +Y (outward face is the top). radius 0.85
    unsafe { mat(0.75, 0.06, 0.08, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.85, 0.09);
    unsafe { mat(0.93, 0.93, 0.96, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.66, 0.115);
    unsafe { mat(0.75, 0.06, 0.08, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.48, 0.135);
    unsafe { mat(0.08, 0.18, 0.62, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.33, 0.155);
    unsafe { mat(0.93, 0.93, 0.96, 1.2, 5, 0.6); }
    m_push(); m_translate(0.0, 0.16, 0.0); m_rotx(-1.5707963); m_scale(0.27, 0.27, 0.27); draw_mesh(M_STAR); m_pop();
    steel();
    m_push(); m_translate(0.0, 0.04, 0.0); m_scale(0.855, 0.855, 0.855); draw_mesh(M_RING); m_pop();
}
pub fn hammer_model() {
    // handle along Y, the head is at the bottom (y = -0.9 .. -1.5)
    unsafe { mat(0.28, 0.17, 0.09, 0.4, 3, 0.4); }
    cyl(0.0, -0.95, 0.0, 0.055, 1.25);
    steel();
    blk(0.0, -1.0, 0.0, 0.5, 0.27, 0.27);
    unsafe { mat(0.42, 0.45, 0.52, 1.0, 5, 0.5); }
    blk(0.0, -1.0, 0.0, 0.53, 0.2, 0.2);
    unsafe { mat(0.30, 0.18, 0.09, 0.5, 3, 0.4); }
    blk(0.0, -0.74, 0.0, 0.075, 0.06, 0.075);
    gold();
    cyl(0.0, -0.5, 0.0, 0.07, 0.05);
    ball(0.08);
}

pub fn claws_model() {
    // Vibranium claws: three blades from the fist, pointing along -Y
    rgb(0.12, 0.10, 0.14, 0.4); blk(0.0, 0.0, 0.07, 0.11, 0.05, 0.05);
    steel();
    spike(-0.07, -0.04, 0.07, 3.14159, 0.0, 0.032, 0.8);
    spike(0.0, -0.04, 0.07, 3.14159, 0.0, 0.032, 0.9);
    spike(0.07, -0.04, 0.07, 3.14159, 0.0, 0.032, 0.8);
    mat(0.55, 0.3, 1.0, 1.0, 5, 0.5); emis(0.25, 0.1, 0.5);
    blk(0.0, -0.6, 0.07, 0.008, 0.02, 0.008);
}
pub fn axe_model() {
    // Stormbreaker: long handle, broad double blade, blue rune glow
    unsafe { mat(0.20, 0.13, 0.08, 0.4, 3, 0.4); }
    cyl(0.0, -1.4, 0.0, 0.05, 1.7);
    steel();
    mat(0.78, 0.80, 0.9, 1.1, 5, 0.6); ellip(0.3, -1.25, 0.0, 0.32, 0.3, 0.04);
    ellip(-0.2, -1.25, 0.0, 0.2, 0.22, 0.04);
    unsafe { mat(0.42, 0.45, 0.52, 1.0, 5, 0.5); }
    blk(0.0, -1.25, 0.0, 0.07, 0.12, 0.06);
    spike(0.0, -1.35, 0.0, 3.14159, 0.0, 0.05, 0.22);
    glowc(0.3, 0.6, 1.0); m_push(); m_translate(0.3, -1.25, 0.05); ball(0.045); m_pop();
    gold(); cyl(0.0, -0.5, 0.0, 0.065, 0.05);
}
pub fn staff_model() {
    // mystic staff: brass shaft and a ring with a glowing core
    gold();
    cyl(0.0, -1.7, 0.0, 0.04, 2.0);
    ring(0.0, -1.75, 0.0, 0.22, 0.04);
    glowc(1.0, 0.55, 0.12); m_push(); m_translate(0.0, -1.75, 0.0); ball(0.09); m_pop();
    gold(); cyl(0.0, -0.5, 0.0, 0.06, 0.05);
}
pub fn spear_model() {
    // vibranium spear: long shaft and a steel head
    unsafe { mat(0.16, 0.12, 0.10, 0.4, 3, 0.4); }
    cyl(0.0, -1.8, 0.0, 0.04, 2.1);
    steel();
    spike(0.0, -1.78, 0.0, 3.14159, 0.0, 0.07, 0.55);
    gold(); cyl(0.0, -1.76, 0.0, 0.055, 0.04);
    mat(0.55, 0.3, 1.0, 1.0, 5, 0.5); emis(0.25, 0.1, 0.5);
    blk(0.0, -0.5, 0.0, 0.06, 0.012, 0.06);
}
fn shooter_hand(s: usize) {
    // web shooter strapped on the wrist
    unsafe {
        let ch = CHARGE[s];
        rgb(0.62, 0.62, 0.68, 0.7);
        m_push(); m_translate(0.0, 0.1, 0.0); m_scale(0.18, 0.12, 0.18); draw_mesh(M_LIMB); m_pop();
        rgb(0.15, 0.15, 0.18, 0.5);
        ellip(0.0, 0.05, 0.1, 0.07, 0.09, 0.06);
        mat(0.95, 0.97, 1.0, 1.0, 5, 0.5); emis(0.5 + ch, 0.5 + ch, 0.6 + ch * 0.4);
        m_push(); m_translate(0.0, -0.08, 0.12); ball(0.04 + 0.04 * ch); m_pop();
    }
}
fn gauntlet_hand(s: usize) {
    unsafe {
        let ch = CHARGE[s];
        gold();
        m_push(); m_translate(0.0, 0.12, 0.0); m_scale(0.20, 0.28, 0.20); draw_mesh(M_LIMB); m_pop();
        mat(0.75, 0.07, 0.07, 0.9, 5, 0.5);
        ellip(0.0, -0.07, 0.0, 0.17, 0.2, 0.17);
        mat(0.9, 0.95, 1.0, 1.0, 5, 0.5); emis(0.4 + ch, 0.8 + ch * 0.3, 1.0);
        m_push(); m_translate(0.0, -0.18, 0.12); ball(0.075 + 0.05 * ch); m_pop();
    }
}

// ---------- heads (centre of the head at the origin, face towards +Z, radius about 0.29) ----------
// a realistic human face: skull, jaw, nose, ears, brows, eyes with iris, lips
fn face(ir: f32, ig: f32, ib: f32, br: f32, bg: f32, bb: f32, lips: f32) {
    m(0);
    ellip(0.0, 0.01, 0.0, 0.262, 0.30, 0.285);                 // skull
    ellip(0.0, -0.13, 0.07, 0.205, 0.17, 0.2);                 // jaw
    ellip(0.0, -0.2, 0.13, 0.115, 0.075, 0.1);                 // chin
    ellip(0.0, -0.035, 0.27, 0.036, 0.075, 0.05);              // nose bridge
    ellip(0.0, -0.085, 0.3, 0.05, 0.03, 0.04);                 // nose tip
    ellip(-0.268, -0.01, 0.0, 0.035, 0.075, 0.05);             // ears
    ellip(0.268, -0.01, 0.0, 0.035, 0.075, 0.05);
    ellip(-0.125, 0.02, 0.215, 0.07, 0.05, 0.05);              // eye sockets (soft shading)
    ellip(0.125, 0.02, 0.215, 0.07, 0.05, 0.05);
    rgb(br, bg, bb, 0.3);
    blk(-0.105, 0.098, 0.255, 0.075, 0.013, 0.02); blk(0.105, 0.098, 0.255, 0.075, 0.013, 0.02);       // brows
    rgb(0.96, 0.96, 0.95, 0.9);
    ellip(-0.105, 0.04, 0.262, 0.05, 0.032, 0.022); ellip(0.105, 0.04, 0.262, 0.05, 0.032, 0.022);
    rgb(ir, ig, ib, 0.9);
    ellip(-0.105, 0.04, 0.279, 0.026, 0.026, 0.012); ellip(0.105, 0.04, 0.279, 0.026, 0.026, 0.012);
    rgb(0.02, 0.02, 0.03, 0.9);
    ellip(-0.105, 0.04, 0.288, 0.012, 0.012, 0.006); ellip(0.105, 0.04, 0.288, 0.012, 0.012, 0.006);
    rgb(0.55 * lips + 0.3, 0.22, 0.22, 0.4);
    ellip(0.0, -0.145, 0.265, 0.062, 0.013, 0.02);             // lips
}
fn hair_cap(r: f32, g: f32, b: f32) { rgb(r, g, b, 0.5); ellip(0.0, 0.07, -0.05, 0.285, 0.28, 0.3); }

fn head(c: usize, s: usize) {
    unsafe {
        let hs = if c == 1 { 0.92 } else if c == 4 { 0.98 } else if c == 15 { 1.06 } else { 1.0 };
        m_push(); m_scale(hs, hs, hs);
        let a = ARM_OF[s]; let f = ARMF[s];
        if c == 0 {            // Captain America: open cowl with A and wings
            face(0.25, 0.45, 0.8, 0.45, 0.32, 0.18, 0.2);
            m(1); ellip(0.0, 0.06, -0.075, 0.285, 0.29, 0.27); ellip(0.0, -0.08, -0.14, 0.27, 0.24, 0.2);
            rgb(0.95, 0.95, 0.97, 0.9); blk(0.0, 0.2, 0.262, 0.045, 0.03, 0.012);
            spike(-0.27, 0.12, 0.0, 1.25, 0.0, 0.05, 0.17); spike(0.27, 0.12, 0.0, -1.25, 0.0, 0.05, 0.17);
            m(1); blk(-0.275, -0.05, 0.02, 0.012, 0.08, 0.05);
        } else if c == 1 {     // Hulk
            m(0); ball(0.31);
            ellip(0.0, -0.17, 0.12, 0.23, 0.14, 0.17);
            ellip(-0.275, -0.01, 0.0, 0.04, 0.085, 0.055); ellip(0.275, -0.01, 0.0, 0.04, 0.085, 0.055);
            ellip(0.0, -0.03, 0.29, 0.045, 0.06, 0.05); ellip(0.0, -0.07, 0.31, 0.065, 0.03, 0.045);
            rgb(0.1, 0.3, 0.09, 0.2); blk(-0.11, 0.108, 0.245, 0.11, 0.03, 0.04); blk(0.11, 0.108, 0.245, 0.11, 0.03, 0.04);   // heavy brow
            rgb(0.05, 0.05, 0.06, 0.45);
            ellip(0.0, 0.14, -0.06, 0.32, 0.25, 0.31); ellip(0.0, 0.2, 0.08, 0.28, 0.1, 0.2); ellip(-0.13, 0.22, 0.05, 0.1, 0.07, 0.12); ellip(0.13, 0.22, 0.05, 0.1, 0.07, 0.12);
            rgb(0.9, 0.97, 0.85, 0.7); emis(0.25, 0.55, 0.2);
            ellip(-0.105, 0.04, 0.268, 0.048, 0.03, 0.025); ellip(0.105, 0.04, 0.268, 0.048, 0.03, 0.025);
            rgb(0.1, 0.25, 0.1, 0.2); blk(0.0, -0.135, 0.285, 0.1, 0.012, 0.02);
            rgb(0.9, 0.92, 0.85, 0.5); blk(-0.05, -0.145, 0.282, 0.012, 0.018, 0.01); blk(0.05, -0.145, 0.282, 0.012, 0.018, 0.01);
        } else if c == 2 {     // Spider-Man: full mask
            m(1); ellip(0.0, 0.0, 0.0, 0.275, 0.31, 0.29); ellip(0.0, -0.15, 0.06, 0.2, 0.17, 0.2);
            ellip(0.0, -0.035, 0.27, 0.03, 0.07, 0.04);
            dark();
            ring(0.0, 0.14, 0.0, 0.282, 0.292); ring(0.0, -0.04, 0.0, 0.286, 0.296); ring(0.0, -0.18, 0.0, 0.22, 0.24);
            m_push(); m_rotx(1.5707963); ring(0.0, 0.0, 0.0, 0.292, 0.31); m_pop();
            m_push(); m_roty(1.5707963); ring(0.0, 0.0, 0.0, 0.3, 0.29); m_pop();
            let mut k = 0;
            while k < 2 {
                let sx = if k == 0 { -1.0 } else { 1.0 };
                m_push(); m_translate(sx * 0.125, 0.07, 0.25); m_rotz(-sx * 0.5);
                dark(); ellip(0.0, 0.0, 0.0, 0.125, 0.082, 0.04);
                rgb(0.97, 0.98, 1.0, 1.0); emis(0.28, 0.28, 0.32); ellip(0.0, 0.0, 0.012, 0.106, 0.066, 0.035);
                m_pop();
                k += 1;
            }
        } else if c == 3 {     // Red Skull
            m(0); ball(0.285);
            ellip(0.0, -0.15, 0.1, 0.19, 0.14, 0.17);
            rgb(0.05, 0.01, 0.01, 0.2);
            ellip(-0.105, 0.04, 0.245, 0.065, 0.078, 0.04); ellip(0.105, 0.04, 0.245, 0.065, 0.078, 0.04);
            ellip(0.0, -0.05, 0.285, 0.03, 0.05, 0.025);
            mat(0.60, 0.07, 0.05, 0.2, 3, 0.3);
            ellip(-0.175, -0.04, 0.2, 0.055, 0.06, 0.05); ellip(0.175, -0.04, 0.2, 0.055, 0.06, 0.05);   // cheekbones
            rgb(0.92, 0.9, 0.82, 0.5);
            let mut k = 0;
            while k < 8 { blk(-0.105 + 0.03 * (k as f32), -0.145, 0.262, 0.012, 0.03, 0.012); k += 1; }
            dark(); blk(0.0, -0.117, 0.266, 0.11, 0.009, 0.01);
            ellip(-0.268, -0.01, 0.0, 0.03, 0.07, 0.045); ellip(0.268, -0.01, 0.0, 0.03, 0.07, 0.045);
            m(1); cyl(0.0, 0.17, 0.0, 0.31, 0.14);
            dark(); m_push(); m_translate(0.0, 0.17, 0.12); m_scale(0.31, 0.03, 0.25); draw_mesh(M_CYL); m_pop();
            gold(); m_push(); m_translate(0.0, 0.24, 0.31); ball(0.045); m_pop();
        } else if c == 4 {     // Thanos
            m(0); ball(0.30);
            ellip(0.0, -0.19, 0.1, 0.22, 0.16, 0.18); ellip(0.0, -0.31, 0.2, 0.05, 0.05, 0.03);
            ellip(-0.285, -0.01, 0.0, 0.04, 0.08, 0.055); ellip(0.285, -0.01, 0.0, 0.04, 0.08, 0.055);
            ellip(0.0, -0.035, 0.285, 0.04, 0.075, 0.05); ellip(0.0, -0.095, 0.315, 0.055, 0.032, 0.04);
            rgb(0.16, 0.08, 0.28, 0.2);
            blk(-0.105, 0.1, 0.262, 0.09, 0.015, 0.02); blk(0.105, 0.1, 0.262, 0.09, 0.015, 0.02);
            blk(-0.03, 0.15, 0.285, 0.012, 0.045, 0.01); blk(0.03, 0.15, 0.285, 0.012, 0.045, 0.01);
            rgb(1.0, 0.85, 0.3, 0.8); emis(0.5, 0.35, 0.05);
            ellip(-0.105, 0.04, 0.265, 0.042, 0.028, 0.02); ellip(0.105, 0.04, 0.265, 0.042, 0.028, 0.02);
            rgb(0.12, 0.06, 0.2, 0.2); blk(0.0, -0.125, 0.285, 0.11, 0.012, 0.02);
            gold(); ellip(0.0, 0.11, -0.08, 0.33, 0.27, 0.32);
            gold(); blk8(0.0, 0.38, -0.03, 0.05, 0.11, 0.36);
            gold(); blk8(-0.27, 0.0, 0.0, 0.03, 0.2, 0.18); blk8(0.27, 0.0, 0.0, 0.03, 0.2, 0.18);
        } else if c == 5 {     // Loki
            face(0.2, 0.62, 0.42, 0.05, 0.05, 0.05, 0.2);
            rgb(0.03, 0.03, 0.04, 0.6); ellip(0.0, 0.1, -0.1, 0.29, 0.29, 0.28); ellip(0.0, -0.12, -0.2, 0.2, 0.55, 0.12);
            blk(-0.255, 0.0, 0.06, 0.02, 0.2, 0.06); blk(0.255, 0.0, 0.06, 0.02, 0.2, 0.06);
            gold(); ring(0.0, 0.2, -0.04, 0.3, 0.3); gold(); blk(0.0, 0.2, 0.25, 0.04, 0.045, 0.02);
            gold(); blk(0.0, 0.24, 0.25, 0.015, 0.1, 0.02);
            let mut k = 0;
            while k < 2 {
                let sx = if k == 0 { -1.0 } else { 1.0 };
                m_push(); m_translate(sx * 0.2, 0.28, -0.04); m_rotz(-sx * 0.5); gold(); cone(0.0, 0.0, 0.0, 0.07, 0.45);
                m_translate(0.0, 0.42, 0.0); m_rotz(sx * 0.8); cone(0.0, 0.0, 0.0, 0.045, 0.3); m_pop();
                k += 1;
            }
        } else if c == 6 {     // Iron Man helmet
            gold(); ellip(0.0, 0.0, 0.0, 0.275, 0.31, 0.295);
            rgb(0.62, 0.05, 0.07, 1.0); ellip(0.0, 0.1, -0.03, 0.285, 0.24, 0.3); ellip(-0.18, -0.02, 0.0, 0.1, 0.22, 0.22); ellip(0.18, -0.02, 0.0, 0.1, 0.22, 0.22);
            gold(); ellip(0.0, -0.06, 0.15, 0.2, 0.22, 0.17);   // faceplate
            ellip(0.0, -0.08, 0.27, 0.03, 0.12, 0.03);           // nose ridge
            glowc(0.7, 0.95, 1.0); blk(-0.1, 0.045, 0.285, 0.075, 0.017, 0.012); blk(0.1, 0.045, 0.285, 0.075, 0.017, 0.012);
            dark(); blk(0.0, -0.2, 0.275, 0.07, 0.007, 0.01); blk(0.0, -0.17, 0.28, 0.05, 0.007, 0.01);
            rgb(0.62, 0.05, 0.07, 1.0); cyl(0.0, -0.37, 0.0, 0.13, 0.12);
        } else if c == 7 {     // Thor
            face(0.3, 0.55, 0.85, 0.5, 0.38, 0.2, 0.2);
            rgb(0.85, 0.68, 0.3, 0.5);
            ellip(0.0, 0.08, -0.06, 0.29, 0.27, 0.3); ellip(0.0, -0.25, -0.17, 0.26, 0.5, 0.13);   // hair, long at the back
            ellip(-0.2, -0.02, 0.1, 0.07, 0.12, 0.11); ellip(0.2, -0.02, 0.1, 0.07, 0.12, 0.11);   // sideburns
            ellip(0.0, -0.18, 0.2, 0.11, 0.07, 0.09);                                               // beard
            ellip(-0.075, -0.2, 0.14, 0.07, 0.1, 0.1); ellip(0.075, -0.2, 0.14, 0.07, 0.1, 0.1);
            ellip(0.0, 0.17, 0.2, 0.2, 0.05, 0.1);
            rgb(0.55, 0.15, 0.1, 0.4); ellip(0.0, -0.145, 0.275, 0.05, 0.01, 0.015);
        } else if c == 8 {     // Black Panther
            m(1); ellip(0.0, 0.0, 0.0, 0.265, 0.305, 0.285); ellip(0.0, -0.14, 0.07, 0.2, 0.17, 0.2); ellip(0.0, -0.035, 0.27, 0.03, 0.07, 0.04);
            spike(-0.17, 0.22, 0.0, 0.25, -0.1, 0.075, 0.2); spike(0.17, 0.22, 0.0, -0.25, -0.1, 0.075, 0.2);
            rgb(0.95, 0.97, 1.0, 1.0); emis(0.5, 0.52, 0.56);
            m_push(); m_translate(-0.105, 0.045, 0.268); m_rotz(0.35); m_scale(0.07, 0.022, 0.03); draw_mesh(M_BOX); m_pop();
            m_push(); m_translate(0.105, 0.045, 0.268); m_rotz(-0.35); m_scale(0.07, 0.022, 0.03); draw_mesh(M_BOX); m_pop();
            m(8); ring(0.0, -0.3, 0.0, 0.17, 0.17); blk(0.0, -0.03, 0.288, 0.02, 0.06, 0.012);
        } else if c == 9 {     // Doctor Strange
            face(0.4, 0.28, 0.15, 0.1, 0.08, 0.07, 0.3);
            rgb(0.08, 0.06, 0.06, 0.5); ellip(0.0, 0.1, -0.07, 0.275, 0.26, 0.29);
            rgb(0.62, 0.62, 0.65, 0.5); ellip(-0.2, 0.03, 0.04, 0.07, 0.12, 0.12); ellip(0.2, 0.03, 0.04, 0.07, 0.12, 0.12);
            rgb(0.1, 0.07, 0.06, 0.5); ellip(0.0, -0.205, 0.23, 0.07, 0.06, 0.04);
            ellip(0.0, -0.13, 0.285, 0.07, 0.009, 0.012); blk(-0.08, -0.14, 0.26, 0.01, 0.05, 0.02); blk(0.08, -0.14, 0.26, 0.01, 0.05, 0.02);
        } else if c == 10 {    // Captain Marvel
            face(0.35, 0.55, 0.8, 0.55, 0.4, 0.2, 0.3);
            rgb(0.88, 0.7, 0.3, 0.5); ellip(0.0, 0.08, -0.06, 0.285, 0.28, 0.3); ellip(0.0, -0.08, -0.17, 0.26, 0.28, 0.13);
            ellip(0.0, 0.2, 0.12, 0.26, 0.1, 0.17); ellip(-0.17, 0.12, 0.18, 0.1, 0.09, 0.1); ellip(0.17, 0.12, 0.18, 0.1, 0.09, 0.1);
            m(8); ring(0.0, 0.25, -0.05, 0.28, 0.28);
        } else if c == 11 {    // Ultron
            m(1); ellip(0.0, 0.0, 0.0, 0.265, 0.315, 0.29);
            m(2); ellip(0.0, -0.17, 0.1, 0.2, 0.15, 0.17);
            m(1); blk8(0.0, 0.14, 0.14, 0.2, 0.06, 0.2);
            dark(); blk(-0.105, 0.05, 0.26, 0.085, 0.045, 0.03); blk(0.105, 0.05, 0.26, 0.085, 0.045, 0.03);
            glowc(1.0, 0.1, 0.08); blk(-0.105, 0.05, 0.285, 0.07, 0.022, 0.012); blk(0.105, 0.05, 0.285, 0.07, 0.022, 0.012);
            dark(); blk(0.0, -0.17, 0.27, 0.12, 0.05, 0.03);
            steel(); blk(-0.07, -0.17, 0.295, 0.012, 0.045, 0.01); blk(0.0, -0.17, 0.295, 0.012, 0.045, 0.01); blk(0.07, -0.17, 0.295, 0.012, 0.045, 0.01);
            m(2); blk8(-0.275, 0.0, 0.0, 0.03, 0.14, 0.14); blk8(0.275, 0.0, 0.0, 0.03, 0.14, 0.14);
            spike(0.0, 0.28, -0.05, 0.0, 0.0, 0.04, 0.12);
        } else if c == 12 {    // Hela
            face(0.2, 0.9, 0.5, 0.05, 0.05, 0.06, 0.0);
            glowc(0.15, 0.95, 0.5);
            ellip(-0.105, 0.04, 0.277, 0.028, 0.026, 0.012); ellip(0.105, 0.04, 0.277, 0.028, 0.026, 0.012);
            rgb(0.03, 0.03, 0.04, 0.6); ellip(0.0, 0.1, -0.08, 0.29, 0.28, 0.29); ellip(0.0, -0.3, -0.19, 0.25, 0.7, 0.12);
            rgb(0.02, 0.02, 0.02, 0.3); ellip(0.0, -0.145, 0.265, 0.062, 0.015, 0.02);
            ellip(-0.105, 0.04, 0.268, 0.065, 0.048, 0.01); ellip(0.105, 0.04, 0.268, 0.065, 0.048, 0.01);
            glowc(0.15, 0.95, 0.5); ellip(-0.105, 0.04, 0.28, 0.028, 0.026, 0.012); ellip(0.105, 0.04, 0.28, 0.028, 0.026, 0.012);
            mat(0.05, 0.22, 0.12, 0.8, 5, 0.6);
            ring(0.0, 0.22, -0.04, 0.3, 0.3);
            spike(-0.15, 0.26, -0.04, 0.35, 0.0, 0.055, 0.72); spike(0.15, 0.26, -0.04, -0.35, 0.0, 0.055, 0.72);
            spike(-0.24, 0.5, -0.04, 1.0, 0.0, 0.04, 0.42); spike(0.24, 0.5, -0.04, -1.0, 0.0, 0.04, 0.42);
            spike(-0.32, 0.66, -0.04, 0.8, 0.0, 0.035, 0.34); spike(0.32, 0.66, -0.04, -0.8, 0.0, 0.035, 0.34);
        } else if c == 13 {    // Green Goblin
            m(0); ellip(0.0, 0.0, 0.0, 0.27, 0.31, 0.29); ellip(0.0, -0.14, 0.1, 0.2, 0.17, 0.2); ellip(0.0, -0.22, 0.17, 0.12, 0.08, 0.1);
            ellip(0.0, -0.01, 0.31, 0.035, 0.08, 0.06); ellip(0.0, -0.1, 0.34, 0.04, 0.035, 0.05);
            spike(-0.26, 0.0, 0.0, 1.35, 0.0, 0.06, 0.38); spike(0.26, 0.0, 0.0, -1.35, 0.0, 0.06, 0.38);
            rgb(0.1, 0.25, 0.08, 0.2); blk(-0.11, 0.115, 0.25, 0.1, 0.02, 0.04); blk(0.11, 0.115, 0.25, 0.1, 0.02, 0.04);
            rgb(1.0, 0.85, 0.2, 0.9); emis(0.6, 0.45, 0.05); ellip(-0.105, 0.04, 0.27, 0.052, 0.032, 0.02); ellip(0.105, 0.04, 0.27, 0.052, 0.032, 0.02);
            dark(); ellip(-0.105, 0.04, 0.285, 0.008, 0.026, 0.01); ellip(0.105, 0.04, 0.285, 0.008, 0.026, 0.01);
            rgb(0.1, 0.03, 0.03, 0.3); ellip(0.0, -0.16, 0.28, 0.13, 0.03, 0.03);
            rgb(0.95, 0.92, 0.7, 0.5);
            let mut k = 0;
            while k < 7 { blk(-0.09 + 0.03 * (k as f32), -0.145, 0.295, 0.009, 0.025, 0.01); blk(-0.09 + 0.03 * (k as f32), -0.175, 0.295, 0.009, 0.02, 0.01); k += 1; }
            rgb(0.35, 0.12, 0.45, 0.4); ellip(0.0, 0.1, -0.12, 0.29, 0.27, 0.27); ellip(0.0, -0.1, -0.2, 0.26, 0.28, 0.12);
        } else if c == 14 {    // Killmonger
            face(0.15, 0.1, 0.07, 0.04, 0.03, 0.03, 0.1);
            rgb(0.03, 0.03, 0.03, 0.5); ellip(0.0, 0.1, -0.03, 0.28, 0.22, 0.27);
            let mut k = 0;
            while k < 11 {
                let a2 = (k as f32) * 0.57 - 2.85;
                ellip(fsin(a2) * 0.26, 0.2 + fsin(a2 * 0.5) * 0.04, fcos(a2) * 0.2 - 0.04, 0.05, 0.1, 0.05);
                k += 1;
            }
            ellip(0.0, -0.215, 0.205, 0.075, 0.045, 0.05);
            ellip(-0.1, -0.15, 0.19, 0.05, 0.05, 0.06); ellip(0.1, -0.15, 0.19, 0.05, 0.05, 0.06);
            gold(); blk(-0.015, -0.145, 0.275, 0.008, 0.012, 0.008); blk(0.015, -0.145, 0.275, 0.008, 0.012, 0.008);
        } else {               // 15 Venom
            dark(); ellip(0.0, 0.0, 0.0, 0.3, 0.32, 0.3); ellip(0.0, -0.12, 0.08, 0.26, 0.2, 0.24);
            let mut k = 0;
            while k < 2 {
                let sx = if k == 0 { -1.0 } else { 1.0 };
                m_push(); m_translate(sx * 0.14, 0.09, 0.24); m_rotz(-sx * 0.65);
                rgb(0.98, 0.98, 1.0, 0.8); emis(0.5, 0.5, 0.55); ellip(0.0, 0.0, 0.0, 0.15, 0.065, 0.06);
                m_pop();
                k += 1;
            }
            rgb(0.02, 0.02, 0.03, 0.2); ellip(0.0, -0.16, 0.22, 0.2, 0.065, 0.07);
            rgb(0.97, 0.97, 0.95, 0.6);
            k = 0;
            while k < 8 {
                let tx = -0.15 + 0.043 * (k as f32);
                spike(tx, -0.13, 0.27, 3.14159, 0.0, 0.013, 0.07 + 0.02 * fsin((k as f32) * 1.3));
                spike(tx, -0.2, 0.27, 0.0, 0.0, 0.013, 0.06);
                k += 1;
            }
            rgb(0.75, 0.1, 0.15, 0.7); ellip(0.0, -0.3, 0.2, 0.05, 0.14, 0.04);
        }
        // armour helmets
        if a == 1 { gold(); ring(0.0, 0.16, 0.0, 0.33, 0.33); gem(0.6, 0.2, 1.0); m_push(); m_translate(0.0, 0.16, 0.34); ball(0.03); m_pop(); }
        if a == 2 {
            plate(2, f); ellip(0.0, 0.1, -0.09, 0.345, 0.3, 0.33);
            gold(); ring(0.0, 0.2, 0.0, 0.34, 0.34);
            gold(); blk8(0.0, 0.4, -0.04, 0.04, 0.09, 0.28);
        }
        if a == 0 { glow(0, f); rgb(0.1, 0.1, 0.12, 0.9); ring(0.0, -0.27, 0.0, 0.26, 0.26); }
        if a >= 3 { ar_head(a, f); }
        m_pop();
    }
}

// ---------- hands: palm, four finger knuckles and a thumb ----------
fn hand(side: f32, hr: f32) {
    m_push(); m_scale(hr, hr, hr);
    ellip(0.0, -0.075, 0.0, 0.085, 0.1, 0.055);
    let mut k = 0;
    while k < 4 { ellip(-0.058 + 0.039 * (k as f32), -0.165, 0.032, 0.026, 0.034, 0.03); k += 1; }
    ellip(-side * 0.07, -0.1, 0.045, 0.028, 0.05, 0.03);
    m_pop();
}

// ---------- arms ----------
// side: +1 = character's left (+X), -1 = right. near = this is the weapon arm
fn arm(s: usize, side: f32, pitch: f32, roll: f32, elbow: f32, near: bool) {
    unsafe {
        let c = CHAR_OF[s]; let bk = BULK[c] * (if ARM_OF[s] == 2 { 1.12 } else { 1.0 });
        let a = ARM_OF[s]; let f = ARMF[s];
        let hide = near && HIDE_W[s];
        m_push();
        m_translate(side * (0.52 * bk + 0.07), 1.02, 0.0);
        // pauldrons / shoulder gear
        if c == 4 { gold(); ellip(side * 0.02, 0.06, 0.0, 0.29 * bk, 0.19, 0.27 * bk); }
        else if c == 5 { gold(); ellip(side * 0.02, 0.04, 0.0, 0.21 * bk, 0.11, 0.2 * bk); }
        else if c == 3 { gold(); blk(side * 0.03, 0.12, 0.0, 0.17, 0.03, 0.14); }
        else if c == 7 { steel(); ellip(side * 0.03, 0.06, 0.0, 0.22 * bk, 0.12, 0.2 * bk); }
        else if c == 11 { m(2); ellip(side * 0.03, 0.07, 0.0, 0.23 * bk, 0.15, 0.21 * bk); }
        else if c == 13 { m(4); ellip(side * 0.03, 0.08, 0.0, 0.2 * bk, 0.12, 0.19 * bk); spike(side * 0.06, 0.14, 0.0, side * -0.4, 0.0, 0.04, 0.16); }
        else if c == 12 { m(8); spike(side * 0.05, 0.1, 0.0, side * -0.5, 0.0, 0.05, 0.32); }
        else if c == 6 { m(8); ellip(side * 0.03, 0.06, 0.0, 0.2 * bk, 0.11, 0.2 * bk); }
        else if c == 14 { gold(); ellip(side * 0.03, 0.04, 0.0, 0.17 * bk, 0.07, 0.17 * bk); }
        m(4);
        ball(0.17 * bk);
        if a == 0 { plate(0, f); ellip(side * 0.04, 0.05, 0.0, 0.2 * bk, 0.12, 0.19 * bk); glow(0, f); ring(side * 0.04, 0.0, 0.0, 0.2 * bk, 0.19 * bk); }
        if a == 1 { plate(1, f); ellip(side * 0.06, 0.07, 0.0, 0.25 * bk, 0.17, 0.24 * bk); gold(); ring(side * 0.06, 0.0, 0.0, 0.25 * bk, 0.24 * bk); }
        if a == 2 { plate(2, f); ellip(side * 0.1, 0.1, 0.0, 0.34 * bk, 0.24, 0.32 * bk); gold(); ring(side * 0.1, 0.0, 0.0, 0.34 * bk, 0.32 * bk); }
        if a >= 3 { ar_shoulder(a, f, side, bk); }
        if WPN_OF[s] == 8 {
            // Iron Man Suit: twin shoulder laser pods
            mat(0.55, 0.06, 0.06, 0.9, 5, 0.5); blk8(side * 0.06, 0.25, 0.0, 0.13, 0.1, 0.24);
            gold(); blk(side * 0.03, 0.31, 0.2, 0.025, 0.025, 0.2); blk(side * 0.09, 0.31, 0.2, 0.025, 0.025, 0.2);
            mat(0.9, 0.95, 1.0, 1.0, 5, 0.5); emis(0.5, 0.9, 1.0);
            m_push(); m_translate(side * 0.03, 0.31, 0.42); ball(0.03); m_pop(); m_push(); m_translate(side * 0.09, 0.31, 0.42); ball(0.03); m_pop();
        }
        m_rotz(side * roll);
        m_rotx(-pitch);
        // upper arm with a biceps bulge
        m(4);
        limb(0.135 * bk, 0.6);
        if bk > 1.1 { ellip(0.0, -0.22, 0.045, 0.125 * bk, 0.21, 0.115 * bk); }
        if a == 1 { plate(1, f); limb_at(-0.1, 0.18 * bk, 0.3); }
        if a == 2 { plate(2, f); limb_at(-0.05, 0.2 * bk, 0.4); }
        if a >= 3 { ar_limb(a, f, bk, 0); }
        m_translate(0.0, -0.6, 0.0);
        m(4);
        ball(0.12 * bk);
        m_rotx(-elbow);
        // forearm
        m(5);
        limb(0.115 * bk, 0.56);
        if bk > 1.1 { ellip(0.0, -0.12, 0.03, 0.115 * bk, 0.17, 0.105 * bk); }
        if c == 0 || c == 7 || c == 14 || c == 6 { m(8); ring(0.0, -0.42, 0.0, 0.125 * bk, 0.125 * bk); limb_at(-0.3, 0.13 * bk, 0.2); }
        if c == 4 { gold(); limb_at(-0.05, 0.16 * bk, 0.34); }
        if c == 5 { gold(); limb_at(-0.1, 0.135, 0.3); }
        if c == 8 { m(8); limb_at(-0.12, 0.12 * bk, 0.22); spike(0.0, -0.34, 0.05, 0.0, -1.2, 0.015, 0.08); }
        if c == 15 { rgb(0.04, 0.04, 0.06, 0.6); spike(side * 0.1, -0.1, 0.0, side * -1.2, 0.0, 0.03, 0.12); }
        if a == 0 { plate(0, f); limb_at(-0.08, 0.15 * bk, 0.34); glow(0, f); ring(0.0, -0.3, 0.0, 0.15 * bk, 0.15 * bk); }
        if a == 1 { plate(1, f); limb_at(-0.05, 0.17 * bk, 0.42); gold(); ring(0.0, -0.45, 0.0, 0.17 * bk, 0.17 * bk); }
        if a == 2 { plate(2, f); limb_at(-0.02, 0.23 * bk, 0.5); gold(); ring(0.0, -0.4, 0.0, 0.23 * bk, 0.23 * bk); ring(0.0, -0.1, 0.0, 0.2 * bk, 0.2 * bk); }
        if a >= 3 { ar_limb(a, f, bk, 1); }
        m_translate(0.0, -0.58, 0.0);
        // hand
        m(6);
        if a == 2 { plate(2, f); }
        let hr = (if bk > 1.1 { 1.15 } else { 1.0 }) * (if a == 2 { 1.45 } else { 1.0 });
        hand(side, hr);
        if near {
            // remember where the weapon hand is (used for projectiles / muzzle flashes)
            HAND[s][0] = MS[SP][3]; HAND[s][1] = MS[SP][7]; HAND[s][2] = MS[SP][11];
            HAND[s][3] = -MS[SP][1]; HAND[s][4] = -MS[SP][5]; HAND[s][5] = -MS[SP][9];
        }
        if near && !hide {
            let w = WPN_OF[s];
            m_push();
            m_rotx(-PO[s][P_WR]);
            if w == 0 {
                m_translate(side * 0.2, 0.55, 0.0);
                m_rotz(-side * 1.5707963);
                m_scale(0.62, 0.62, 0.62);
                shield_model();
            } else if w == 1 || w == 8 {
                gauntlet_hand(s);
            } else if w == 6 {
                shooter_hand(s);
            } else if w == 3 {
                m_rotx(-0.9);
                claws_model();
            } else {
                m_rotx(-0.9);
                if w == 2 { hammer_model(); } else if w == 4 { axe_model(); } else if w == 5 { staff_model(); } else { spear_model(); }
                let ch = CHARGE[s];
                if ch > 0.01 { rgb(0.7, 0.85, 1.0, 0.5); emis(0.4 * ch, 0.6 * ch, 1.0 * ch); m_push(); m_translate(0.0, if w == 5 { -1.75 } else { -1.0 }, 0.0); ball(0.2 * ch); m_pop(); }
            }
            m_pop();
        }
        if !near && c == 4 {
            // the Infinity Gauntlet on Thanos' free hand
            gold(); ellip(0.0, -0.04, 0.0, 0.2, 0.24, 0.2);
            gem(1.0, 0.1, 0.1); m_push(); m_translate(-0.1, -0.08, 0.14); ball(0.045); m_pop();
            gem(1.0, 0.5, 0.05); m_push(); m_translate(0.0, -0.06, 0.18); ball(0.045); m_pop();
            gem(1.0, 0.95, 0.1); m_push(); m_translate(0.1, -0.08, 0.14); ball(0.045); m_pop();
            gem(0.2, 1.0, 0.3); m_push(); m_translate(-0.06, -0.17, 0.15); ball(0.045); m_pop();
            gem(0.2, 0.5, 1.0); m_push(); m_translate(0.06, -0.17, 0.15); ball(0.045); m_pop();
            gem(0.7, 0.2, 1.0); m_push(); m_translate(0.0, -0.22, 0.12); ball(0.045); m_pop();
        }
        if !near && (c == 6 || c == 10 || c == 11) {
            // glowing palm (repulsor / photon blast / ultron beam)
            if c == 10 { glowc(1.0, 0.75, 0.2); } else if c == 11 { glowc(1.0, 0.15, 0.1); } else { glowc(0.6, 0.9, 1.0); }
            m_push(); m_translate(0.0, -0.12, 0.07); ball(0.06); m_pop();
        }
        m_pop();
    }
}

// ---------- legs ----------
fn leg(s: usize, side: f32, hip: f32, knee: f32) {
    unsafe {
        let c = CHAR_OF[s]; let bk = BULK[c] * (if ARM_OF[s] == 2 { 1.12 } else { 1.0 });
        let a = ARM_OF[s]; let f = ARMF[s];
        m_push();
        m_translate(side * 0.2 * bk, 0.0, 0.0);
        m_rotx(-hip);
        // thigh (quadriceps shape)
        if c == 1 { m(0); } else { m(3); }
        limb(0.18 * bk, 0.8);
        ellip(0.0, -0.3, 0.05, 0.17 * bk, 0.3, 0.16 * bk);
        if c == 1 { m(3); limb_at(0.0, 0.2 * bk, 0.5); }                 // Hulk's torn purple shorts
        if c == 13 || c == 3 { m(3); limb_at(-0.05, 0.19 * bk, 0.4); }
        if c == 7 || c == 14 { m(8); limb_at(-0.12, 0.185 * bk, 0.08); } // belt / strap detail
        if a == 1 { plate(1, f); limb_at(-0.05, 0.21 * bk, 0.5); }
        if a == 2 { plate(2, f); limb_at(-0.03, 0.26 * bk, 0.6); }
        if a >= 3 { ar_leg(a, f, bk, 0); }
        if a == 0 { glow(0, f); m_push(); m_translate(0.0, -0.1, 0.17 * bk); m_scale(0.012, 0.5, 0.012); draw_mesh(M_BOX); m_pop(); }
        m_translate(0.0, -0.8, 0.0);
        if c == 1 { m(0); } else { m(3); }
        ball(0.155 * bk);
        if c == 12 || c == 15 { spike(0.0, 0.02, 0.15, 1.57, 0.0, 0.03, 0.12); }
        if a == 2 { gold(); ball(0.2 * bk); }
        m_rotx(knee);
        // shin + boot
        if c == 1 { m(0); } else { m(3); }
        limb(0.14 * bk, 0.78);
        ellip(0.0, -0.18, -0.045, 0.125 * bk, 0.2, 0.1 * bk);           // calf
        m(7);
        limb_at(-0.4, 0.145 * bk, 0.38);                                  // boot shaft
        if c == 0 || c == 2 || c == 10 || c == 6 { m(8); ring(0.0, -0.4, 0.0, 0.15 * bk, 0.15 * bk); }
        if a == 0 { plate(0, f); limb_at(-0.12, 0.15 * bk, 0.46); glow(0, f); ring(0.0, -0.5, 0.0, 0.15 * bk, 0.15 * bk); }
        if a == 1 { plate(1, f); limb_at(-0.08, 0.18 * bk, 0.55); gold(); ring(0.0, -0.6, 0.0, 0.18 * bk, 0.18 * bk); }
        if a == 2 { plate(2, f); limb_at(-0.05, 0.24 * bk, 0.7); gold(); ring(0.0, -0.3, 0.0, 0.24 * bk, 0.24 * bk); }
        if a >= 3 { ar_leg(a, f, bk, 1); }
        m_translate(0.0, -0.78, 0.0);
        m(7);
        if a == 2 { plate(2, f); }
        ball(0.13 * bk);
        ellip(0.0, -0.075, 0.1 * bk, 0.125 * bk, 0.07, 0.19 * bk);       // foot
        if c != 1 { dark(); blk(0.0, -0.14, 0.1 * bk, 0.125 * bk, 0.02, 0.2 * bk); }  // sole
        m_pop();
    }
}

// ---------- torso details for every character ----------
fn torso_extras(c: usize, bk: f32) {
    if c == 0 {          // Captain America: stripes, star, belt
        let mut k = 0;
        while k < 5 { if k % 2 == 0 { rgb(0.75, 0.07, 0.09, 0.4); } else { rgb(0.93, 0.93, 0.95, 0.4); } taper(0.0, 0.1 + 0.1 * (k as f32), 0.0, (0.294 + 0.008 * (k as f32)) * bk, 0.055, (0.185 + 0.005 * (k as f32)) * bk); k += 1; }
        rgb(0.93, 0.93, 0.96, 0.9); m_push(); m_translate(0.0, 0.9, 0.275 * bk); m_scale(0.19, 0.19, 0.19); draw_mesh(M_STAR); m_pop();
        rgb(0.4, 0.27, 0.1, 0.4); blk(0.0, 0.1, 0.0, 0.32 * bk, 0.05, 0.215 * bk);
        gold(); blk(0.0, 0.1, 0.215 * bk, 0.05, 0.04, 0.012);
    } else if c == 1 {   // Hulk: abs
        m(0);
        let mut k = 0;
        while k < 3 { ellip(-0.1, 0.43 - 0.14 * (k as f32), 0.185 * bk * 0.7, 0.085, 0.06, 0.05); ellip(0.1, 0.43 - 0.14 * (k as f32), 0.185 * bk * 0.7, 0.085, 0.06, 0.05); k += 1; }
        ellip(-0.21, 0.97, 0.16, 0.2, 0.15, 0.13); ellip(0.21, 0.97, 0.16, 0.2, 0.15, 0.13);
        ellip(0.0, 1.14, -0.05, 0.42, 0.14, 0.2);
    } else if c == 2 {   // Spider-Man: web lines, spider
        dark();
        m_push(); m_translate(0.0, 0.0, 0.0);
        blk(0.0, 0.88, 0.267 * bk, 0.01, 0.38, 0.006);
        ring(0.0, 0.7, 0.0, 0.43 * bk, 0.265 * bk); ring(0.0, 0.95, 0.0, 0.452 * bk, 0.275 * bk); ring(0.0, 0.45, 0.0, 0.31 * bk, 0.2 * bk);
        ellip(0.0, 0.92, 0.268 * bk, 0.045, 0.075, 0.025); ellip(0.0, 1.0, 0.268 * bk, 0.025, 0.025, 0.02);
        let mut k = 0;
        while k < 4 {
            let ang = 0.35 + 0.35 * (k as f32);
            m_push(); m_translate(0.0, 0.92, 0.275 * bk); m_rotz(ang); m_translate(0.0, 0.08, 0.0); m_scale(0.01, 0.2, 0.01); draw_mesh(M_CYL); m_pop();
            m_push(); m_translate(0.0, 0.92, 0.275 * bk); m_rotz(-ang); m_translate(0.0, 0.08, 0.0); m_scale(0.01, 0.2, 0.01); draw_mesh(M_CYL); m_pop();
            m_push(); m_translate(0.0, 0.92, 0.275 * bk); m_rotz(ang + 2.9); m_translate(0.0, 0.08, 0.0); m_scale(0.01, 0.17, 0.01); draw_mesh(M_CYL); m_pop();
            m_push(); m_translate(0.0, 0.92, 0.275 * bk); m_rotz(-ang - 2.9); m_translate(0.0, 0.08, 0.0); m_scale(0.01, 0.17, 0.01); draw_mesh(M_CYL); m_pop();
            k += 1;
        }
        m_pop();
        m(3); blk(0.0, 0.1, 0.0, 0.32 * bk, 0.055, 0.215 * bk);
    } else if c == 3 {   // Red Skull: coat, cross belt, medals
        m(1); taper(0.0, -0.9, 0.0, 0.34 * bk, 1.0, 0.25 * bk);
        gold(); blk(0.0, 0.1, 0.0, 0.32 * bk, 0.05, 0.215 * bk); blk(0.0, 0.1, 0.215 * bk, 0.05, 0.045, 0.012);
        m_push(); m_translate(0.0, 0.85, 0.0); m_rotz(0.58); blk(0.0, 0.0, 0.272 * bk, 0.03, 0.5, 0.012); m_pop();
        let mut k = 0;
        while k < 3 { gold(); ellip(-0.14, 1.0 - 0.18 * (k as f32), 0.265 * bk, 0.028, 0.028, 0.018); k += 1; }
        rgb(0.75, 0.08, 0.08, 0.6); blk(0.14, 1.04, 0.268 * bk, 0.05, 0.07, 0.01);
        m(1); ellip(-0.14, 1.2, 0.0, 0.1, 0.1, 0.18); ellip(0.14, 1.2, 0.0, 0.1, 0.1, 0.18);
    } else if c == 4 {   // Thanos: golden armour
        m(1); blk8(0.0, 0.85, 0.0, 0.47 * bk, 0.42, 0.28 * bk);
        gold(); blk8(0.0, 1.0, 0.27 * bk, 0.2, 0.15, 0.02); blk8(0.0, 0.55, 0.2 * bk, 0.26, 0.08, 0.02);
        m(2); blk(0.0, 0.34, 0.0, 0.29, 0.3, 0.19 * bk);
        gem(0.7, 0.2, 1.0); m_push(); m_translate(0.0, 0.8, 0.285 * bk); ball(0.045); m_pop();
        gold(); blk(0.0, 0.1, 0.0, 0.33 * bk, 0.06, 0.215 * bk);
        m(2); taper(0.0, -0.45, 0.14, 0.26, 0.55, 0.05);
    } else if c == 5 {   // Loki
        gold(); m_push(); m_translate(0.0, 0.85, 0.0); m_rotz(0.65); blk(0.0, 0.0, 0.27 * bk, 0.025, 0.48, 0.012); m_pop();
        m_push(); m_translate(0.0, 0.85, 0.0); m_rotz(-0.65); blk(0.0, 0.0, 0.27 * bk, 0.025, 0.48, 0.012); m_pop();
        gold(); blk(0.0, 0.1, 0.0, 0.325 * bk, 0.055, 0.215 * bk); blk(0.0, 0.85, 0.272 * bk, 0.06, 0.06, 0.012);
        m(1); taper(0.0, -0.5, 0.0, 0.33, 0.7, 0.2); blk(0.0, 0.33, 0.0, 0.31, 0.3, 0.2 * bk);
        gold(); ellip(-0.4, 1.1, 0.0, 0.05, 0.1, 0.12); ellip(0.4, 1.1, 0.0, 0.05, 0.1, 0.12);
    } else if c == 6 {   // Iron Man
        m(2); blk8(0.0, 0.62, 0.0, 0.3 * bk, 0.04, 0.2 * bk); blk8(0.0, 0.46, 0.0, 0.29 * bk, 0.04, 0.2 * bk); blk8(0.0, 0.3, 0.0, 0.285 * bk, 0.04, 0.2 * bk);
        m(1); blk8(0.0, 0.88, 0.0, 0.46 * bk, 0.42, 0.275 * bk);
        m(2); blk8(0.0, 0.76, 0.1, 0.4 * bk, 0.012, 0.2 * bk); blk8(-0.24, 1.0, 0.1, 0.012, 0.18, 0.2 * bk); blk8(0.24, 1.0, 0.1, 0.012, 0.18, 0.2 * bk);
        glowc(0.6, 0.95, 1.0); m_push(); m_translate(0.0, 0.9, 0.285 * bk); m_rotx(1.5707963); m_scale(0.13, 0.13, 0.13); draw_mesh(M_TORUS); m_pop();
        glowc(0.85, 0.98, 1.0); ellip(0.0, 0.9, 0.285 * bk, 0.07, 0.07, 0.04);
        m(2); blk(0.0, 0.1, 0.0, 0.31 * bk, 0.05, 0.215 * bk);
    } else if c == 7 {   // Thor
        steel(); m_push(); m_translate(-0.12, 0.92, 0.275 * bk); m_rotx(1.5707963); m_scale(0.1, 0.03, 0.1); draw_mesh(M_CYL); m_pop();
        m_push(); m_translate(0.12, 0.92, 0.275 * bk); m_rotx(1.5707963); m_scale(0.1, 0.03, 0.1); draw_mesh(M_CYL); m_pop();
        m_push(); m_translate(0.0, 0.7, 0.28 * bk); m_rotx(1.5707963); m_scale(0.1, 0.03, 0.1); draw_mesh(M_CYL); m_pop();
        rgb(0.12, 0.08, 0.06, 0.4); blk(0.0, 0.85, 0.0, 0.455 * bk, 0.03, 0.272 * bk); blk(0.0, 0.1, 0.0, 0.32 * bk, 0.06, 0.215 * bk);
        steel(); blk(0.0, 0.1, 0.215 * bk, 0.05, 0.05, 0.012);
        mat(0.12, 0.08, 0.06, 0.4, 3, 0.4); taper(0.0, -0.35, 0.0, 0.32 * bk, 0.45, 0.22 * bk);
    } else if c == 8 {   // Black Panther
        m(8);
        let mut k = 0;
        while k < 7 {
            let a2 = -1.1 + 0.37 * (k as f32);
            spike(fsin(a2) * 0.22, 1.19 - 0.02 * fabs(a2), fcos(a2) * 0.2, 3.1, 0.35, 0.025, 0.1);
            k += 1;
        }
        blk(0.0, 0.88, 0.272 * bk, 0.006, 0.36, 0.006); ring(0.0, 0.7, 0.0, 0.44 * bk, 0.268 * bk);
        m_push(); m_translate(0.0, 0.88, 0.285 * bk); m_rotx(1.5707963); m_scale(0.07, 0.07, 0.07); draw_mesh(M_RING); m_pop();
        blk(0.0, 0.1, 0.0, 0.31 * bk, 0.04, 0.215 * bk);
    } else if c == 9 {   // Doctor Strange: tunic, belts, Eye of Agamotto
        rgb(0.4, 0.27, 0.1, 0.4); blk(0.0, 0.1, 0.0, 0.31 * bk, 0.07, 0.215 * bk);
        gold(); blk(0.0, 0.1, 0.215 * bk, 0.05, 0.05, 0.012);
        rgb(0.15, 0.1, 0.07, 0.4); blk(-0.14, 0.7, 0.27 * bk, 0.03, 0.34, 0.012); blk(0.14, 0.7, 0.27 * bk, 0.03, 0.34, 0.012);
        gold(); ring(0.0, 0.95, 0.28 * bk, 0.07, 0.07); gem(0.3, 1.0, 0.4); m_push(); m_translate(0.0, 0.95, 0.285 * bk); ball(0.04); m_pop();
        m(3); taper(0.0, -0.6, 0.0, 0.33, 0.8, 0.22);
        rgb(0.15, 0.1, 0.07, 0.4); ellip(-0.35, 0.28, 0.1, 0.07, 0.07, 0.07);
    } else if c == 10 {  // Captain Marvel
        m(8); m_push(); m_translate(0.0, 0.1, 0.0); m_rotz(0.0); blk(0.0, 0.0, 0.0, 0.325 * bk, 0.07, 0.218 * bk); m_pop();
        rgb(0.72, 0.08, 0.1, 0.4); m_push(); m_translate(0.0, 0.85, 0.0); m_rotz(0.0); blk(0.0, 0.0, 0.0, 0.452 * bk, 0.16, 0.275 * bk); m_pop();
        gold(); m_push(); m_translate(0.0, 0.9, 0.285 * bk); m_scale(0.2, 0.2, 0.2); draw_mesh(M_STAR); m_pop();
        m(8); m_push(); m_translate(0.0, 0.85, 0.0); m_rotz(0.7); blk(0.0, 0.0, 0.272 * bk, 0.04, 0.5, 0.012); m_pop();
    } else if c == 11 {  // Ultron
        m(2); blk8(0.0, 0.62, 0.0, 0.29, 0.03, 0.2); blk8(0.0, 0.46, 0.0, 0.29, 0.03, 0.2); blk8(0.0, 0.3, 0.0, 0.28, 0.03, 0.2);
        m(1); blk8(0.0, 0.88, 0.0, 0.46 * bk, 0.4, 0.28 * bk);
        dark(); ring(0.0, 0.88, 0.285 * bk, 0.13, 0.13);
        glowc(1.0, 0.12, 0.08); ellip(0.0, 0.9, 0.285 * bk, 0.075, 0.075, 0.04);
        dark(); blk(-0.2, 0.55, 0.19, 0.012, 0.3, 0.012); blk(0.2, 0.55, 0.19, 0.012, 0.3, 0.012);
        m(2); blk(0.0, 0.1, 0.0, 0.3 * bk, 0.05, 0.2 * bk);
    } else if c == 12 {  // Hela
        glowc(0.15, 0.95, 0.5);
        blk(0.0, 0.88, 0.268 * bk, 0.008, 0.36, 0.006); blk(-0.2, 0.55, 0.19, 0.008, 0.3, 0.006); blk(0.2, 0.55, 0.19, 0.008, 0.3, 0.006);
        mat(0.05, 0.22, 0.12, 0.8, 5, 0.6); blk(0.0, 0.1, 0.0, 0.31 * bk, 0.06, 0.2 * bk);
        spike(0.0, 0.1, 0.205 * bk, 3.14159, 0.0, 0.05, 0.25);
    } else if c == 13 {  // Green Goblin
        m(1); taper(0.0, -0.4, 0.0, 0.34 * bk, 0.6, 0.23 * bk);
        rgb(0.15, 0.1, 0.07, 0.4); blk(0.0, 0.1, 0.0, 0.325 * bk, 0.06, 0.215 * bk);
        gold(); blk(0.0, 0.1, 0.215 * bk, 0.045, 0.045, 0.012);
        m(4); blk8(0.0, 0.9, 0.0, 0.46 * bk, 0.33, 0.275 * bk);
        rgb(0.15, 0.1, 0.07, 0.4); ellip(-0.2, 0.08, 0.2, 0.07, 0.09, 0.07);
        mat(0.85, 0.45, 0.1, 0.5, 3, 0.4); blk(0.0, 0.85, 0.28 * bk, 0.1, 0.12, 0.01);
    } else if c == 14 {  // Killmonger
        gold();
        let mut k = 0;
        while k < 9 {
            let a2 = -1.0 + 0.25 * (k as f32);
            ellip(fsin(a2) * 0.2, 1.17 - 0.03 * fabs(a2) * 2.0, fcos(a2) * 0.19, 0.035, 0.035, 0.035);
            k += 1;
        }
        gold(); blk(0.0, 0.88, 0.27 * bk, 0.006, 0.34, 0.006); ring(0.0, 0.7, 0.0, 0.44 * bk, 0.268 * bk); blk(0.0, 0.1, 0.0, 0.31 * bk, 0.04, 0.215 * bk);
        blk(-0.2, 0.55, 0.19, 0.006, 0.3, 0.006); blk(0.2, 0.55, 0.19, 0.006, 0.3, 0.006);
    } else {             // Venom: ribs, spikes, tendrils
        rgb(0.1, 0.1, 0.14, 0.6);
        let mut k = 0;
        while k < 4 { ellip(-0.1, 0.45 + 0.13 * (k as f32), 0.19 * bk * 0.8, 0.09, 0.05, 0.04); ellip(0.1, 0.45 + 0.13 * (k as f32), 0.19 * bk * 0.8, 0.09, 0.05, 0.04); k += 1; }
        ellip(-0.21, 0.97, 0.16, 0.19, 0.15, 0.12); ellip(0.21, 0.97, 0.16, 0.19, 0.15, 0.12);
        ellip(0.0, 1.14, -0.05, 0.42, 0.14, 0.2);
        dark();
        spike(-0.3, 1.2, -0.1, 0.5, -0.4, 0.045, 0.3); spike(0.3, 1.2, -0.1, -0.5, -0.4, 0.045, 0.3);
        spike(0.0, 0.5, -0.2, 0.0, -2.0, 0.05, 0.4); spike(-0.15, 0.7, -0.2, 0.3, -2.2, 0.04, 0.35); spike(0.15, 0.7, -0.2, -0.3, -2.2, 0.04, 0.35);
    }
}

// cape / cloak: (colour r,g,b, length, width), length 0 = none
fn cape(c: usize, bk: f32, sway: f32) {
    let (mut r, mut g, mut b, mut len, mut w) = (0.0, 0.0, 0.0, 0.0, 0.5);
    if c == 5 { r = 0.06; g = 0.42; b = 0.24; len = 0.95; }
    else if c == 7 { r = 0.72; g = 0.07; b = 0.08; len = 1.15; w = 0.55; }
    else if c == 9 { r = 0.75; g = 0.12; b = 0.07; len = 1.2; w = 0.6; }
    else if c == 12 { r = 0.04; g = 0.18; b = 0.1; len = 1.25; w = 0.58; }
    else if c == 3 { r = 0.1; g = 0.1; b = 0.12; len = 0.85; w = 0.42; }
    else if c == 4 { r = 0.2; g = 0.1; b = 0.35; len = 0.7; w = 0.4; }
    if len > 0.0 {
        mat(r, g, b, 0.3, 3, 0.4);
        m_push(); m_translate(0.0, 0.72, -0.3 * bk); m_rotx(0.1 + sway); m_translate(0.0, -len * 0.55, 0.0);
        m_scale(w * bk, len, 0.04); draw_mesh(M_BOX);
        m_pop();
        // collar / shoulder fold
        m_push(); m_translate(0.0, 1.18, -0.2 * bk); m_scale(0.4 * bk, 0.12, 0.14); draw_mesh(M_SPHERE); m_pop();
        if c == 9 { // Strange's tall collar
            mat(0.75, 0.12, 0.07, 0.3, 3, 0.4);
            m_push(); m_translate(-0.2, 1.4, -0.12); m_rotz(0.35); m_scale(0.07, 0.3, 0.17); draw_mesh(M_BOX); m_pop();
            m_push(); m_translate(0.2, 1.4, -0.12); m_rotz(-0.35); m_scale(0.07, 0.3, 0.17); draw_mesh(M_BOX); m_pop();
            gold(); m_push(); m_translate(0.0, 1.17, 0.25); m_scale(0.06, 0.06, 0.02); draw_mesh(M_SPHERE); m_pop();
        }
    }
}

// ---------- the whole fighter ----------
pub fn draw_fighter(s: usize, x: f32, y: f32, z: f32, yaw: f32, near_side: f32) {
    unsafe {
        let c = CHAR_OF[s]; let a = ARM_OF[s]; let f = ARMF[s];
        CC = c;
        let sc = SCALE[c]; let bk = BULK[c] * (if a == 2 { 1.12 } else { 1.0 });
        MFLASH = FLASH_OF[s] * 0.5;
        m_push();
        m_translate(x, y, z);
        m_roty(yaw);
        let fall = PO[s][P_FALL];
        if fall > 0.0 { m_translate(0.0, 0.35 * sc * smooth(fall / 1.5), 0.0); m_rotx(-fall); }
        m_scale(sc, sc, sc);
        m_translate(0.0, 1.62 - PO[s][P_CROUCH], 0.0);
        // legs (not affected by lean)
        leg(s, -1.0, PO[s][P_LA], PO[s][P_KA]);
        leg(s, 1.0, PO[s][P_LB], PO[s][P_KB]);
        // pelvis
        m(3);
        ellip(0.0, -0.02, 0.0, 0.32 * bk, 0.19, 0.22 * bk);
        // upper body
        m_push();
        m_rotx(PO[s][P_LEAN]);
        m_roty(PO[s][P_TWIST]);
        // abdomen: tapers towards the waist
        m(2);
        taper(0.0, 0.1, 0.0, 0.305 * bk, 0.55, 0.19 * bk);
        // chest + pecs + trapezius
        m(1);
        blk(0.0, 0.88, 0.0, 0.45 * bk, 0.4, 0.26 * bk);
        if c != 3 && c != 9 && c != 4 { ellip(-0.2 * bk, 0.93, 0.15 * bk, 0.2 * bk, 0.16, 0.13 * bk); ellip(0.2 * bk, 0.93, 0.15 * bk, 0.2 * bk, 0.16, 0.13 * bk); }
        ellip(-0.2 * bk, 1.12, -0.02, 0.2 * bk, 0.11, 0.17 * bk); ellip(0.2 * bk, 1.12, -0.02, 0.2 * bk, 0.11, 0.17 * bk);
        torso_extras(c, bk);
        // cape / cloak
        cape(c, bk, PO[s][P_SWAY]);
        // armour on torso
        if a == 0 {
            plate(0, f); blk8(0.0, 0.88, 0.075 * bk, 0.37 * bk, 0.3, 0.26 * bk);
            blk8(0.0, 0.4, 0.04, 0.28 * bk, 0.26, 0.2 * bk);
            glow(0, f); m_push(); m_translate(0.0, 0.86, 0.3 * bk); m_rotx(1.5707963); m_scale(0.12, 0.12, 0.12); draw_mesh(M_TORUS); m_pop();
            rgb(0.5, 0.95, 1.0, 0.9); emis(0.4 * (0.25 + 0.75 * f), 0.9 * (0.25 + 0.75 * f), 1.0 * (0.25 + 0.75 * f)); ellip(0.0, 0.86, 0.29 * bk, 0.07, 0.07, 0.04);
            glow(0, f); rgb(0.1, 0.1, 0.12, 0.5); glow(0, f);
            blk(-0.2, 0.55, 0.255 * bk, 0.012, 0.3, 0.012); blk(0.2, 0.55, 0.255 * bk, 0.012, 0.3, 0.012);
            blk(-0.26, 1.0, 0.25 * bk, 0.02, 0.12, 0.012); blk(0.26, 1.0, 0.25 * bk, 0.02, 0.12, 0.012);
        } else if a == 1 {
            plate(1, f); blk8(0.0, 0.88, 0.04 * bk, 0.47 * bk, 0.4, 0.3 * bk);
            blk8(0.0, 0.58, 0.04, 0.4 * bk, 0.1, 0.22 * bk); blk8(0.0, 0.38, 0.04, 0.38 * bk, 0.1, 0.22 * bk); blk8(0.0, 0.2, 0.04, 0.36 * bk, 0.09, 0.22 * bk);
            let mut k = 0;
            while k < 5 {
                let hx = -0.3 + 0.15 * (k as f32);
                gold(); m_push(); m_translate(hx * bk, 0.95 + 0.1 * (if k % 2 == 0 { 0.0 } else { -1.0 }), 0.31 * bk); m_rotx(1.5707963); m_scale(0.075, 0.025, 0.075); draw_mesh(M_HEX); m_pop();
                k += 1;
            }
            glow(1, f); gem(0.65, 0.25, 1.0); m_push(); m_translate(0.0, 0.8, 0.33 * bk); ball(0.055); m_pop();
        } else if a == 2 {
            plate(2, f); blk8(0.0, 0.88, 0.05 * bk, 0.6 * bk, 0.5, 0.39 * bk);
            blk8(0.0, 0.34, 0.04, 0.42 * bk, 0.32, 0.27 * bk);
            gold(); blk8(0.0, 0.88, 0.05 * bk, 0.34 * bk, 0.52, 0.4 * bk);
            plate(2, f); blk8(0.0, 0.88, 0.07 * bk, 0.32 * bk, 0.5, 0.405 * bk);
            gold(); blk(0.0, 0.5, 0.4 * bk, 0.4 * bk, 0.03, 0.02);
            rgb(0.55, 0.9, 1.0, 1.0); glow(2, f); m_push(); m_translate(0.0, 0.92, 0.45 * bk); m_rotx(1.5707963); m_scale(0.13, 0.13, 0.13); draw_mesh(M_TORUS); m_pop();
            rgb(0.8, 0.95, 1.0, 1.0); emis(0.5 * (0.25 + 0.75 * f), 0.85 * (0.25 + 0.75 * f), 1.0 * (0.25 + 0.75 * f)); ellip(0.0, 0.92, 0.44 * bk, 0.09, 0.09, 0.05);
            plate(2, f); blk8(-0.22 * bk, 0.9, -0.42 * bk, 0.17, 0.3, 0.13); blk8(0.22 * bk, 0.9, -0.42 * bk, 0.17, 0.3, 0.13);
            rgb(0.5, 0.85, 1.0, 0.9); emis(0.3, 0.7, 1.0); ellip(-0.22 * bk, 0.62, -0.42 * bk, 0.09, 0.05, 0.09); ellip(0.22 * bk, 0.62, -0.42 * bk, 0.09, 0.05, 0.09);
        }
        if a >= 3 { ar_torso(a, f, bk); }
        if WPN_OF[s] == 8 {
            // Iron Man Suit: arc-reactor repulsor on the chest
            mat(0.9, 0.95, 1.0, 1.0, 5, 0.5); emis(0.4 + CHARGE[s], 0.8 + CHARGE[s] * 0.3, 1.0);
            m_push(); m_translate(0.0, 0.92, 0.3 * bk); ball(0.09 + 0.06 * CHARGE[s]); m_pop();
            gold(); ring(0.0, 0.92, 0.3 * bk, 0.13, 0.13);
        }
        // neck + head
        if c == 2 || c == 8 || c == 15 || c == 13 { m(1); } else if c == 6 || c == 11 { m(2); } else { m(0); }
        cyl(0.0, 1.2, 0.0, 0.125 * bk, 0.16);
        m_push(); m_translate(0.0, 1.55, 0.02); m_rotx(PO[s][P_HEAD]);
        head(c, s);
        HEADP[s][0] = MS[SP][3]; HEADP[s][1] = MS[SP][7] + 0.45 * sc; HEADP[s][2] = MS[SP][11];
        m_pop();
        // arms: near = the one facing the camera
        let (pn, rn, en) = (PO[s][P_NP], PO[s][P_NR], PO[s][P_NE]);
        let (po, ro, eo) = (PO[s][P_OP], PO[s][P_OR], PO[s][P_OE]);
        arm(s, near_side, pn, rn, en, true);
        arm(s, -near_side, po, ro, eo, false);
        m_pop();
        m_pop();
    }
}

// the glowing arena floor
pub fn draw_stage(radius: f32, r: f32, g: f32, b: f32) {
    unsafe {
        mat(0.05, 0.05, 0.07, 0.6, 4, 0.5); emis(r * 0.9, g * 0.9, b * 0.9);
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 0.985, 0.35, radius * 0.985); draw_mesh(M_WIRE); m_pop();
        emis(r * 0.45, g * 0.45, b * 0.45);
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 0.66, 0.35, radius * 0.66); draw_mesh(M_WIRE); m_pop();
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 0.33, 0.35, radius * 0.33); draw_mesh(M_WIRE); m_pop();
        emis(r * 0.5, g * 0.5, b * 0.5);
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 1.0, 0.7, radius * 1.0); draw_mesh(M_WIRE); m_pop();
        mat(0.0, 0.0, 0.0, 0.0, 1, 0.0);
    }
}
