// game.rs - the battle: animation state machine, attacks, projectiles, particles, camera, exported API.
use crate::math::*;
use crate::mesh::*;
use crate::raster::*;
use crate::rig::*;

const HX: f32 = 2.9;                // home distance from centre
pub static mut MODE: u32 = 1;       // 0 = preview (select screen), 1 = battle
pub static mut TIME: f32 = 0.0;
static mut POSX: [f32; 2] = [-HX, HX];
static mut VIS: [bool; 2] = [true, true];
static mut ATK_T: [f32; 2] = [-1.0; 2];
static mut ATK_K: [u32; 2] = [0; 2];        // 0 melee, 1 ranged
static mut ATK_HIT: [bool; 2] = [true; 2];
static mut ATK_DMG: [f32; 2] = [0.0; 2];
static mut ATK_FIRED: [bool; 2] = [false; 2];
static mut REACT_T: [f32; 2] = [-1.0; 2];
static mut REACT_K: [u32; 2] = [0; 2];      // 1 hit, 2 dodge
static mut KNOCK: [f32; 2] = [0.0; 2];
static mut DEAD: [bool; 2] = [false; 2];
static mut DEAD_T: [f32; 2] = [0.0; 2];
static mut VICT: [bool; 2] = [false; 2];
static mut VICT_T: [f32; 2] = [0.0; 2];
static mut WALK: [f32; 2] = [0.0; 2];
static mut MOVING: [f32; 2] = [0.0; 2];
// projectile (one at a time)
static mut PJ_ON: bool = false; static mut PJ_S: usize = 0; static mut PJ_T: f32 = 0.0; static mut PJ_RET: f32 = -1.0;
static mut PJ_X0: f32 = 0.0; static mut PJ_Y0: f32 = 0.0; static mut PJ_Z0: f32 = 0.0;
static mut PJ_X1: f32 = 0.0; static mut PJ_Y1: f32 = 0.0; static mut PJ_Z1: f32 = 0.0;
static mut PJ_DUR: f32 = 0.4;
static mut PJ_IMPACT: bool = false;
// lightning
static mut BOLT_T: f32 = -1.0; static mut BOLT_X: f32 = 0.0; static mut BOLT_Z: f32 = 0.0; static mut BOLT_SEED: f32 = 0.0;
// shockwave ring
static mut SW_T: f32 = -1.0; static mut SW_X: f32 = 0.0; static mut SW_Y: f32 = 0.0; static mut SW_Z: f32 = 0.0; static mut SW_C: [f32; 3] = [1.0, 0.8, 0.3];
// camera
static mut CAM: [f32; 6] = [0.0, 3.0, 8.6, 0.0, 1.9, 0.0];
static mut CAM_FOV: f32 = 0.62;
static mut SHAKE: f32 = 0.0;
// scene colours (floor line colour + lights)
static mut FL: [f32; 3] = [0.3, 0.6, 1.0];
// particles
const NP: usize = 140;
static mut PX: [f32; NP] = [0.0; NP]; static mut PY: [f32; NP] = [0.0; NP]; static mut PZ: [f32; NP] = [0.0; NP];
static mut PVX: [f32; NP] = [0.0; NP]; static mut PVY: [f32; NP] = [0.0; NP]; static mut PVZ: [f32; NP] = [0.0; NP];
static mut PL: [f32; NP] = [0.0; NP]; static mut PL0: [f32; NP] = [1.0; NP]; static mut PSZ: [f32; NP] = [0.0; NP];
static mut PR: [f32; NP] = [0.0; NP]; static mut PG: [f32; NP] = [0.0; NP]; static mut PB: [f32; NP] = [0.0; NP];
static mut PGRAV: [f32; NP] = [0.0; NP];
static mut PNEXT: usize = 0;
// events ring buffer
static mut EVQ: [i32; 64] = [0; 64]; static mut EVH: usize = 0; static mut EVT: usize = 0;
// event codes: 1 swing, 2 fire, 3 hit, 4 miss, 5 attack done, 6 dead, 7 thunder, 8 step, 9 victory pose, 10 block/clang, 11 return
fn ev(code: i32, slot: usize, val: i32) { unsafe { EVQ[EVT] = code | ((slot as i32) << 8) | (val << 12); EVT = (EVT + 1) % 64; if EVT == EVH { EVH = (EVH + 1) % 64; } } }

fn dirf(s: usize) -> f32 { if s == 0 { 1.0 } else { -1.0 } }
fn opp(s: usize) -> usize { 1 - s }

fn emit(x: f32, y: f32, z: f32, n: i32, sp: f32, r: f32, g: f32, b: f32, grav: f32, life: f32, size: f32) {
    unsafe {
        let mut k = 0;
        while k < n {
            let i = PNEXT; PNEXT = (PNEXT + 1) % NP;
            PX[i] = x; PY[i] = y; PZ[i] = z;
            PVX[i] = rnd2() * sp; PVY[i] = rnd() * sp * 0.9 + sp * 0.2; PVZ[i] = rnd2() * sp;
            PL0[i] = life * (0.6 + 0.6 * rnd()); PL[i] = PL0[i]; PSZ[i] = size * (0.6 + 0.8 * rnd());
            PR[i] = r; PG[i] = g; PB[i] = b; PGRAV[i] = grav;
            k += 1;
        }
    }
}

fn tint(s: usize) -> (f32, f32, f32) {
    // projectile colours: heroes cool (cyan / white), villains hot (red / violet)
    unsafe {
        let c = CHAR_OF[s];
        if c == 3 { (1.0, 0.2, 0.15) } else if c == 4 { (0.8, 0.3, 1.0) } else if c == 5 { (0.3, 1.0, 0.5) }
        else if c == 1 { (0.5, 1.0, 0.3) } else if c == 2 { (1.0, 0.8, 0.9) } else if c == 6 { (0.6, 0.95, 1.0) }
        else if c == 7 { (0.7, 0.85, 1.0) } else if c == 8 { (0.8, 0.5, 1.0) } else if c == 9 { (1.0, 0.65, 0.2) }
        else if c == 10 { (1.0, 0.85, 0.3) } else if c == 11 { (1.0, 0.15, 0.1) } else if c == 12 { (0.2, 1.0, 0.55) }
        else if c == 13 { (1.0, 0.6, 0.1) } else if c == 14 { (1.0, 0.8, 0.3) } else if c == 15 { (0.9, 0.9, 1.0) }
        else { (0.4, 0.8, 1.0) }
    }
}

fn start_proj(s: usize, dur: f32) {
    unsafe {
        PJ_ON = true; PJ_S = s; PJ_T = 0.0; PJ_DUR = dur; PJ_IMPACT = false; PJ_RET = -1.0;
        PJ_X0 = HAND[s][0]; PJ_Y0 = HAND[s][1]; PJ_Z0 = HAND[s][2];
        let o = opp(s);
        PJ_X1 = POSX[o] - dirf(s) * 0.25; PJ_Y1 = 2.2 + (if ATK_HIT[s] { 0.0 } else { 0.9 }); PJ_Z1 = if ATK_HIT[s] { 0.0 } else { 0.6 };
        if !ATK_HIT[s] { PJ_X1 = POSX[o] + dirf(s) * 0.5; }
    }
}

fn impact(s: usize) {
    // the strike lands (hit) or whiffs (miss) on the opponent
    unsafe {
        let o = opp(s);
        let (r, g, b) = tint(s);
        if ATK_HIT[s] {
            REACT_T[o] = 0.0; REACT_K[o] = 1; KNOCK[o] = 0.35 + fmin(ATK_DMG[s], 200.0) * 0.004;
            FLASH_OF[o] = 1.0;
            emit(POSX[o], 2.2, 0.2, 26, 5.5, 1.0, 0.85, 0.4, -9.0, 0.7, 0.12);
            emit(POSX[o], 2.2, 0.2, 14, 4.0, r, g, b, -4.0, 0.6, 0.15);
            SW_T = 0.0; SW_X = POSX[o]; SW_Y = 2.2; SW_Z = 0.3; SW_C[0] = 1.0; SW_C[1] = 0.85; SW_C[2] = 0.5;
            SHAKE = 0.25 + fmin(ATK_DMG[s], 200.0) * 0.0035;
            ev(3, o, ATK_DMG[s] as i32);
        } else {
            REACT_T[o] = 0.0; REACT_K[o] = 2;
            emit(POSX[o] + dirf(s) * 0.6, 1.2, 0.7, 8, 2.5, 0.8, 0.8, 0.9, -3.0, 0.4, 0.08);
            ev(4, o, 0);
        }
    }
}

// ---------------------------------------------------------------------------------------------
#[no_mangle] pub extern "C" fn init() { unsafe { build_meshes(); set_ss(2); } }
#[no_mangle] pub extern "C" fn fb_ptr() -> usize { unsafe { &raw const OUT as usize } }
#[no_mangle] pub extern "C" fn dirty0() -> usize { unsafe { DIRTY0 } }
#[no_mangle] pub extern "C" fn dirty1() -> usize { unsafe { DIRTY1 } }
#[no_mangle] pub extern "C" fn width() -> i32 { W as i32 }
#[no_mangle] pub extern "C" fn height() -> i32 { H as i32 }
#[no_mangle] pub extern "C" fn set_dbg(v: u32) { unsafe { DBGF = v; DBG = (v >> 1) & 1; } }
pub static mut DBGF: u32 = 0;
#[no_mangle] pub extern "C" fn set_quality(n: i32) { set_ss(if n >= 2 { 2 } else { 1 }); }
#[no_mangle] pub extern "C" fn set_fighter(slot: i32, ch: i32, weapon: i32, armour: i32) {
    unsafe {
        let s = (slot & 1) as usize;
        CHAR_OF[s] = ch as usize; WPN_OF[s] = weapon as usize; ARM_OF[s] = armour as usize;
        ARMF[s] = 1.0; DEAD[s] = false; VICT[s] = false; ATK_T[s] = -1.0; REACT_T[s] = -1.0; FLASH_OF[s] = 0.0;
        HIDE_W[s] = false; CHARGE[s] = 0.0; POSX[s] = if s == 0 { -HX } else { HX }; KNOCK[s] = 0.0;
        PJ_ON = false; BOLT_T = -1.0; SW_T = -1.0;
    }
}
#[no_mangle] pub extern "C" fn set_armour_health(slot: i32, f: f32) { unsafe { ARMF[(slot & 1) as usize] = clampf(f, 0.0, 1.0); } }
#[no_mangle] pub extern "C" fn set_visible(slot: i32, v: i32) { unsafe { VIS[(slot & 1) as usize] = v != 0; } }
#[no_mangle] pub extern "C" fn set_mode(m: i32) { unsafe { MODE = m as u32; } }
#[no_mangle] pub extern "C" fn set_scene(theme: i32) {
    unsafe {
        // floor line colour + light colours per background theme
        let t = theme % 5;
        if t == 0 { FL = [0.35, 0.65, 1.0]; AMB = [0.28, 0.30, 0.42]; KEYC = [1.05, 0.97, 0.86]; FILLC = [0.20, 0.30, 0.60]; RIMC = [0.45, 0.60, 1.0]; }       // castle night
        else if t == 1 { FL = [1.0, 0.45, 0.15]; AMB = [0.36, 0.26, 0.24]; KEYC = [1.10, 0.85, 0.65]; FILLC = [0.55, 0.22, 0.10]; RIMC = [1.0, 0.55, 0.25]; }    // ember
        else if t == 2 { FL = [0.2, 1.0, 0.55]; AMB = [0.22, 0.34, 0.30]; KEYC = [0.95, 1.05, 0.95]; FILLC = [0.10, 0.45, 0.35]; RIMC = [0.35, 1.0, 0.7]; }      // forest mist
        else if t == 3 { FL = [0.75, 0.35, 1.0]; AMB = [0.30, 0.24, 0.42]; KEYC = [1.0, 0.9, 1.05]; FILLC = [0.40, 0.18, 0.60]; RIMC = [0.8, 0.5, 1.0]; }       // cosmic
        else { FL = [1.0, 0.8, 0.3]; AMB = [0.36, 0.32, 0.26]; KEYC = [1.1, 1.0, 0.8]; FILLC = [0.45, 0.35, 0.15]; RIMC = [1.0, 0.85, 0.4]; }                    // golden city
    }
}
#[no_mangle] pub extern "C" fn set_seed(a: i32) { unsafe { crate::math::seed(a as u32); } }
#[no_mangle] pub extern "C" fn shake(a: f32) { unsafe { SHAKE = a; } }
#[no_mangle] pub extern "C" fn set_dead(slot: i32) { unsafe { let s = (slot & 1) as usize; DEAD[s] = true; DEAD_T[s] = 0.0; } }
#[no_mangle] pub extern "C" fn set_victory(slot: i32) { unsafe { let s = (slot & 1) as usize; VICT[s] = true; VICT_T[s] = 0.0; } }
#[no_mangle] pub extern "C" fn busy() -> i32 { unsafe { if ATK_T[0] >= 0.0 || ATK_T[1] >= 0.0 || PJ_ON { 1 } else { 0 } } }
#[no_mangle] pub extern "C" fn start_attack(slot: i32, kind: i32, hit: i32, dmg: i32) {
    unsafe {
        let s = (slot & 1) as usize;
        ATK_T[s] = 0.0; ATK_K[s] = kind as u32; ATK_HIT[s] = hit != 0; ATK_DMG[s] = dmg as f32; ATK_FIRED[s] = false;
        ev(1, s, kind);
    }
}
#[no_mangle] pub extern "C" fn poll_event() -> i32 {
    unsafe { if EVH == EVT { return -1; } let v = EVQ[EVH]; EVH = (EVH + 1) % 64; v }
}
// head position on screen in CSS pixels of a 1024x576 canvas (for health bars / floating numbers)
#[no_mangle] pub extern "C" fn head_x(slot: i32) -> f32 { unsafe { let h = HEADP[(slot & 1) as usize]; if project(h[0], h[1], h[2]) { PSX / (SSN as f32) } else { -1000.0 } } }
#[no_mangle] pub extern "C" fn head_y(slot: i32) -> f32 { unsafe { let h = HEADP[(slot & 1) as usize]; if project(h[0], h[1], h[2]) { PSY / (SSN as f32) } else { -1000.0 } } }

// ---------------------------------------------------------------------------------------------
fn update(dt: f32) {
    unsafe {
        TIME += dt;
        if SHAKE > 0.0 { SHAKE -= dt * 1.6; if SHAKE < 0.0 { SHAKE = 0.0; } }
        let mut s = 0;
        while s < 2 {
            let o = opp(s); let d = dirf(s);
            let home = if s == 0 { -HX } else { HX };
            let stand = POSX[o] - d * 2.05;          // where a melee attacker stops in front of the target
            let mut tx = home;
            let mut walking = false;
            if FLASH_OF[s] > 0.0 { FLASH_OF[s] -= dt * 4.0; if FLASH_OF[s] < 0.0 { FLASH_OF[s] = 0.0; } }
            // ---- attack timeline ----
            if ATK_T[s] >= 0.0 {
                ATK_T[s] += dt;
                let t = ATK_T[s];
                if ATK_K[s] == 0 {
                    // melee: advance 0..0.5, strike at 0.62, retreat 0.9..1.5
                    let a = seg(t, 0.0, 0.5); let r = seg(t, 0.95, 1.55);
                    tx = lerp(home, stand, a * (1.0 - r));
                    walking = t < 0.5 || (t > 0.95 && t < 1.55);
                    if !ATK_FIRED[s] && t >= 0.62 {
                        ATK_FIRED[s] = true;
                        if ATK_HIT[s] && REACT_T[o] < 0.0 && !DEAD[o] { }
                        impact(s);
                        if ATK_HIT[s] { let w = WPN_OF[s]; if w == 2 || w == 4 { BOLT_T = 0.0; BOLT_X = POSX[o]; BOLT_Z = 0.0; BOLT_SEED = rnd() * 100.0; ev(7, s, 0); } else if w == 0 || w == 3 || w == 7 { ev(10, s, 0); } }
                    }
                    if t >= 1.6 { ATK_T[s] = -1.0; ev(5, s, 0); }
                } else {
                    // ranged: aim + charge 0..0.55, fire at 0.55, recover to 1.3
                    CHARGE[s] = seg(t, 0.1, 0.55) * (1.0 - seg(t, 0.6, 0.8));
                    tx = home;
                    if !ATK_FIRED[s] && t >= 0.55 {
                        ATK_FIRED[s] = true;
                        let w = WPN_OF[s];
                        start_proj(s, if is_beam(w) { 0.16 } else { 0.5 });
                        if !is_beam(w) { HIDE_W[s] = true; }
                        ev(2, s, w as i32);
                        let (r, g, b) = tint(s);
                        emit(HAND[s][0], HAND[s][1], HAND[s][2], 10, 3.0, r, g, b, 0.0, 0.3, 0.14);
                    }
                    if t >= 1.35 && !PJ_ON { ATK_T[s] = -1.0; CHARGE[s] = 0.0; ev(5, s, 0); }
                }
            }
            // ---- reaction ----
            let mut rk = 0.0; // hit knock-back offset
            let mut dodge = 0.0;
            if REACT_T[s] >= 0.0 {
                REACT_T[s] += dt;
                let t = REACT_T[s];
                if REACT_K[s] == 1 { rk = KNOCK[s] * fsin(clampf(t / 0.6, 0.0, 1.0) * PI) * 1.0; if t > 0.7 { REACT_T[s] = -1.0; } }
                else { dodge = fsin(clampf(t / 0.7, 0.0, 1.0) * PI); if t > 0.8 { REACT_T[s] = -1.0; } }
            }
            // ---- movement ----
            let want = tx;
            let mut x = POSX[s];
            let dx = want - x;
            let step = 9.0 * dt;
            let before = x;
            if ATK_T[s] >= 0.0 && ATK_K[s] == 0 { x = want; } else if fabs(dx) < step { x = want; } else { x += if dx > 0.0 { step } else { -step }; }
            POSX[s] = x;
            let _ = before;
            MOVING[s] = lerp(MOVING[s], if walking { 1.0 } else { 0.0 }, clampf(dt * 12.0, 0.0, 1.0));
            WALK[s] += dt * 9.0 * MOVING[s];
            // ---- pose ----
            let breathe = fsin(TIME * 2.0 + (s as f32) * 1.7);
            let w = WPN_OF[s];
            let mut p = [0.0f32; 20];
            p[P_LEAN] = 0.04 + 0.015 * breathe;
            p[P_NP] = 0.25 + 0.05 * breathe; p[P_NR] = 0.18; p[P_NE] = 1.0;
            p[P_OP] = 0.35 - 0.05 * breathe; p[P_OR] = 0.16; p[P_OE] = 1.1;
            p[P_CROUCH] = 0.04 + 0.025 * breathe;
            p[P_LA] = 0.12; p[P_LB] = -0.1; p[P_KA] = 0.2; p[P_KB] = 0.2;
            p[P_SWAY] = 0.05 * breathe;
            // walking cycle
            let wl = fsin(WALK[s]);
            p[P_LA] = lerp(p[P_LA], wl * 0.7, MOVING[s]); p[P_LB] = lerp(p[P_LB], -wl * 0.7, MOVING[s]);
            p[P_KA] = lerp(p[P_KA], fmax(0.0, -wl) * 0.9 + 0.1, MOVING[s]); p[P_KB] = lerp(p[P_KB], fmax(0.0, wl) * 0.9 + 0.1, MOVING[s]);
            p[P_OP] = lerp(p[P_OP], -wl * 0.6 + 0.2, MOVING[s] * 0.7);
            p[P_LEAN] = lerp(p[P_LEAN], 0.2, MOVING[s]);
            p[P_CROUCH] += fabs(wl) * 0.06 * MOVING[s];
            if ATK_T[s] >= 0.0 {
                let t = ATK_T[s];
                if ATK_K[s] == 0 {
                    let wind = seg(t, 0.3, 0.58); let strike = seg(t, 0.58, 0.68); let back = seg(t, 1.0, 1.4);
                    let amt = (wind * (1.0 - strike) * 0.0 + strike * (1.0 - back));
                    let raise = wind * (1.0 - back);
                    if w == 2 {      // hammer: overhead smash
                        p[P_NP] = lerp(p[P_NP], 2.7, raise) - 2.0 * strike * (1.0 - back); p[P_NE] = lerp(p[P_NE], 0.5, raise);
                        p[P_OP] = lerp(p[P_OP], 1.3, raise); p[P_WR] = 0.5 * strike;
                        p[P_LEAN] += -0.25 * raise + 0.65 * strike * (1.0 - back);
                    } else if w == 0 { // shield: bash forward
                        p[P_NP] = lerp(p[P_NP], 0.9, raise) + 0.7 * strike * (1.0 - back); p[P_NE] = lerp(p[P_NE], 1.5, raise) - 1.3 * strike * (1.0 - back);
                        p[P_NR] = lerp(p[P_NR], 0.5, raise);
                        p[P_LEAN] += -0.15 * raise + 0.5 * strike * (1.0 - back); p[P_TWIST] = -0.4 * d * raise * (if s == 0 { 1.0 } else { 1.0 });
                    } else {       // gauntlet: punch
                        p[P_NP] = lerp(p[P_NP], 0.7, raise) + 0.9 * strike * (1.0 - back); p[P_NE] = lerp(p[P_NE], 2.0, raise) - 1.9 * strike * (1.0 - back);
                        p[P_LEAN] += -0.1 * raise + 0.45 * strike * (1.0 - back);
                    }
                    let _ = amt;
                } else {
                    let aim = seg(t, 0.05, 0.4); let rec = seg(t, 0.8, 1.3);
                    let a = aim * (1.0 - rec);
                    if w == 0 || w == 2 {  // throw: wind back, whip forward
                        let wind = seg(t, 0.05, 0.4); let thr = seg(t, 0.45, 0.58);
                        p[P_NP] = lerp(p[P_NP], -0.9, wind * (1.0 - thr)) + 2.9 * thr * (1.0 - rec); p[P_NE] = lerp(p[P_NE], 1.4, wind) - 1.3 * thr;
                        p[P_LEAN] += -0.3 * wind * (1.0 - thr) + 0.55 * thr * (1.0 - rec); p[P_TWIST] = 0.5 * d * wind * (1.0 - thr);
                    } else {                // laser: arm straight at the target
                        p[P_NP] = lerp(p[P_NP], 1.55, a); p[P_NE] = lerp(p[P_NE], 0.05, a); p[P_NR] = lerp(p[P_NR], 0.0, a);
                        p[P_OP] = lerp(p[P_OP], 0.6, a);
                        p[P_LEAN] += 0.15 * a; p[P_KA] += 0.2 * a; p[P_KB] += 0.2 * a;
                    }
                }
            }
            if rk > 0.0 { p[P_LEAN] = -0.45 * (rk / 0.5); p[P_NP] = 0.8; p[P_OP] = 0.9; p[P_HEAD] = -0.3; p[P_NE] = 0.6; }
            if dodge > 0.0 { p[P_LEAN] += -0.3 * dodge; p[P_KA] += 0.5 * dodge; p[P_KB] += 0.5 * dodge; p[P_CROUCH] += 0.25 * dodge; p[P_NP] += 0.6 * dodge; }
            if VICT[s] {
                VICT_T[s] += dt;
                let v = seg(VICT_T[s], 0.0, 0.5);
                let b = fsin(VICT_T[s] * 6.0);
                p[P_NP] = lerp(p[P_NP], 2.9, v); p[P_NE] = lerp(p[P_NE], 0.2, v); p[P_NR] = lerp(p[P_NR], 0.5, v);
                p[P_OP] = lerp(p[P_OP], 2.8, v); p[P_OR] = lerp(p[P_OR], 0.5, v); p[P_OE] = lerp(p[P_OE], 0.2, v);
                p[P_CROUCH] = 0.1 + 0.12 * fabs(b) * v; p[P_LEAN] = -0.1 * v;
            }
            if DEAD[s] {
                DEAD_T[s] += dt;
                let f = seg(DEAD_T[s], 0.0, 1.0) * 1.5;
                p[P_FALL] = f; p[P_NP] = 1.0; p[P_OP] = 1.2; p[P_NR] = 0.9; p[P_OR] = 0.9; p[P_NE] = 0.4; p[P_OE] = 0.4; p[P_LEAN] = 0.0; p[P_HEAD] = -0.2;
                p[P_LA] = 0.3; p[P_LB] = -0.2; p[P_KA] = 0.5; p[P_KB] = 0.2;
            }
            PO[s] = p;
            s += 1;
        }
        // projectile
        if PJ_ON {
            PJ_T += dt;
            let sidx = PJ_S; let o = opp(sidx);
            if PJ_RET < 0.0 {
                if PJ_T >= PJ_DUR {
                    if !PJ_IMPACT { PJ_IMPACT = true; impact(sidx); if ATK_HIT[sidx] && (WPN_OF[sidx] == 2 || WPN_OF[sidx] == 4) { BOLT_T = 0.0; BOLT_X = POSX[o]; BOLT_Z = 0.0; BOLT_SEED = rnd() * 100.0; ev(7, sidx, 0); } if WPN_OF[sidx] == 0 || WPN_OF[sidx] == 3 || WPN_OF[sidx] == 7 { ev(10, sidx, 0); } }
                    if is_beam(WPN_OF[sidx]) { PJ_ON = false; }
                    else { PJ_RET = 0.0; }
                }
            } else {
                PJ_RET += dt;
                if PJ_RET >= 0.45 { PJ_ON = false; HIDE_W[sidx] = false; ev(11, sidx, 0); }
            }
        }
        // particles
        let mut i = 0;
        while i < NP {
            if PL[i] > 0.0 {
                PL[i] -= dt;
                PX[i] += PVX[i] * dt; PY[i] += PVY[i] * dt; PZ[i] += PVZ[i] * dt;
                PVY[i] += PGRAV[i] * dt;
                if PY[i] < 0.0 { PY[i] = 0.0; PVY[i] = -PVY[i] * 0.4; }
            }
            i += 1;
        }
        if BOLT_T >= 0.0 { BOLT_T += dt; if BOLT_T > 0.45 { BOLT_T = -1.0; } }
        if SW_T >= 0.0 { SW_T += dt; if SW_T > 0.5 { SW_T = -1.0; } }
        // armour wear animation is driven by JS (set_armour_health)
    }
}

fn lerp_pos(t: f32) -> (f32, f32, f32) {
    unsafe {
        let u = clampf(t, 0.0, 1.0);
        let arc = if is_beam(WPN_OF[PJ_S]) { 0.0 } else { 0.7 * fsin(u * PI) };
        (lerp(PJ_X0, PJ_X1, u), lerp(PJ_Y0, PJ_Y1, u) + arc, lerp(PJ_Z0, PJ_Z1, u))
    }
}

// one bolt of a multi-laser volley: starts at a gun (offset from the hand) and fans out around the target
fn beam_pt(u: f32, k: i32) -> (f32, f32, f32) {
    let uc = clampf(u, 0.0, 1.0);
    let (x, y, z) = lerp_pos(u);
    let oy = if k == 1 || k == 2 { 0.85 } else if k == 3 { 0.45 } else { 0.0 };
    let oz = if k == 1 { 0.5 } else if k == 2 { -0.5 } else { 0.0 };
    let tz = (k as f32 - 1.5) * 0.3;
    (x, y + oy * (1.0 - uc), z + oz * (1.0 - uc) + tz * uc)
}

fn draw_effects() {
    unsafe {
        // projectile
        if PJ_ON {
            let s = PJ_S; let w = WPN_OF[s];
            let (mut r, mut g, mut b) = tint(s);
            if w == 8 { r = 0.6; g = 0.9; b = 1.0; } else if w == 5 { r = 1.0; g = 0.6; b = 0.12; } else if w == 6 { r = 0.95; g = 0.95; b = 1.0; }
            if PJ_RET < 0.0 {
                let (x, y, z) = lerp_pos(PJ_T / PJ_DUR);
                if is_beam(w) {
                    // laser: a long bolt + glow (the Iron Man Suit fires four bolts)
                    let nb = if w == 8 { 4 } else { 1 };
                    let mut k = 0;
                    while k < nb {
                        let u = PJ_T / PJ_DUR - 0.06 * (k as f32);
                        if u > 0.0 {
                            let (bx, by, bz) = beam_pt(u, k);
                            let (x0, y0, z0) = beam_pt(u - 0.35, k);
                            if project(bx, by, bz) { let ax = PSX; let ay = PSY; let az = PIZ;
                                if project(x0, y0, z0) { capsule_add(PSX, PSY, ax, ay, 4.0 + az * 0.0, 22.0, r, g, b, 1.2); }
                                splat_add(ax, ay, 40.0, r, g, b, 1.3);
                            }
                        }
                        k += 1;
                    }
                } else {
                    draw_thrown(s, x, y, z, PJ_T * 22.0);
                }
            } else {
                let u = seg(PJ_RET, 0.0, 0.45);
                let hx = HAND[s][0]; let hy = HAND[s][1]; let hz = HAND[s][2];
                let (x, y, z) = (lerp(PJ_X1, hx, u), lerp(PJ_Y1, hy, u) + 0.5 * fsin(u * PI), lerp(PJ_Z1, hz, u));
                draw_thrown(s, x, y, z, (PJ_T + PJ_RET) * 22.0);
            }
        }
        // lightning from the sky
        if BOLT_T >= 0.0 {
            let k = 1.0 - BOLT_T / 0.45;
            let mut px = BOLT_X; let mut py = 11.0; let mut pz = BOLT_Z;
            let mut j = 0;
            while j < 9 {
                let ny = py - 1.35 * (if j == 8 { 1.0 } else { 1.0 });
                let ny = if j == 8 { 0.0 } else { ny };
                let nx = BOLT_X + fsin(BOLT_SEED + (j as f32) * 7.3 + BOLT_T * 90.0) * 0.45 * (if j == 8 { 0.0 } else { 1.0 });
                let nz = BOLT_Z;
                if project(px, py, pz) { let ax = PSX; let ay = PSY; if project(nx, ny, nz) { capsule_add(ax, ay, PSX, PSY, 2.5, 18.0, 0.6, 0.75, 1.0, 1.4 * k); } }
                px = nx; py = ny; pz = nz;
                j += 1;
            }
            if project(BOLT_X, 1.0, BOLT_Z) { splat_add(PSX, PSY, 160.0 * k, 0.5, 0.65, 1.0, 1.0 * k); }
        }
        // shockwave
        if SW_T >= 0.0 {
            let k = SW_T / 0.5;
            if project(SW_X, SW_Y, SW_Z) { splat_add(PSX, PSY, (30.0 + 190.0 * k) * 1.0, SW_C[0], SW_C[1], SW_C[2], 0.9 * (1.0 - k)); }
        }
        // particles
        let mut i = 0;
        while i < NP {
            if PL[i] > 0.0 {
                if project(PX[i], PY[i], PZ[i]) {
                    let k = PL[i] / PL0[i];
                    splat_add(PSX, PSY, PSZ[i] * FOC * PIZ * (0.5 + 0.5 * k), PR[i], PG[i], PB[i], 1.4 * k);
                }
            }
            i += 1;
        }
        // charge glow at the weapon hand
        let mut s = 0;
        while s < 2 {
            if CHARGE[s] > 0.02 {
                let (r, g, b) = tint(s);
                if project(HAND[s][0] + HAND[s][3] * 0.5, HAND[s][1] + HAND[s][4] * 0.5, HAND[s][2] + HAND[s][5] * 0.5) { splat_add(PSX, PSY, (30.0 + 60.0 * CHARGE[s]) * (PIZ * 8.0), r, g, b, 1.1 * CHARGE[s]); }
            }
            s += 1;
        }
    }
}

fn draw_thrown(s: usize, x: f32, y: f32, z: f32, spin: f32) {
    unsafe {
        m_push(); m_translate(x, y, z);
        let w = WPN_OF[s];
        if w == 0 { m_rotz(0.25); m_roty(spin); m_rotx(1.2); m_scale(0.8, 0.8, 0.8); shield_model(); }
        else if w == 4 { m_rotz(spin); m_translate(0.0, 0.9, 0.0); axe_model(); }
        else if w == 3 { m_rotz(spin); m_translate(0.0, 0.3, 0.0); claws_model(); }
        else if w == 7 { m_rotz(spin); m_translate(0.0, 1.0, 0.0); spear_model(); }
        else { m_rotz(spin); m_translate(0.0, 0.9, 0.0); hammer_model(); }
        m_pop();
    }
}

#[no_mangle] pub extern "C" fn tick(dt: f32) { update(clampf(dt, 0.0, 0.1)); }

#[no_mangle] pub extern "C" fn render() {
    unsafe {
        frame_begin();
        MFLASH = 0.0;
        // camera
        let mut ex = CAM[0]; let mut ey = CAM[1]; let mut ez = CAM[2]; let mut tx = CAM[3]; let mut ty = CAM[4]; let tz = CAM[5];
        if MODE == 0 {
            let big = char_scale(CHAR_OF[0]) * (if ARM_OF[0] == 2 { 1.12 } else { 1.0 });
            ex = 0.0; ey = 2.6 + 0.8 * (big - 1.0); ez = 6.6 + 1.8 * big; tx = 0.0; ty = 2.0 + 0.8 * (big - 1.0);
        }
        else {
            // big fighters (Hulk, Thanos, Hulkbuster) need the camera further back
            let mut big = 1.0;
            let mut q = 0;
            while q < 2 {
                let c = CHAR_OF[q];
                let mut sc = char_scale(c);
                if ARM_OF[q] == 2 { sc *= 1.12; }
                if sc > big { big = sc; }
                q += 1;
            }
            ez = 7.8 + 2.4 * big; ty = 1.9 + 0.9 * (big - 1.0); ey = 2.7 + 1.0 * (big - 1.0);
            // follow the action a little
            let mx = (POSX[0] + POSX[1]) * 0.5;
            tx = mx * 0.6; ex = mx * 0.5;
        }
        if SHAKE > 0.0 { ex += rnd2() * SHAKE * 0.3; ey += rnd2() * SHAKE * 0.3; ty += rnd2() * SHAKE * 0.15; }
        set_view(ex, ey, ez, tx, ty, tz, CAM_FOV);
        m_reset();
        if DBGF & 1 != 0 { } else if MODE == 1 { draw_stage(5.6, FL[0], FL[1], FL[2]); } else { draw_stage(3.8, FL[0], FL[1], FL[2]); }
        // shadows + fighters
        let mut s = 0;
        while s < 2 {
            if VIS[s] {
                let px = if MODE == 0 { if s == 0 { -1.7 } else { 1.7 } } else { POSX[s] };
                let ry = if MODE == 0 { (if s == 0 { 0.45 } else { -0.45 }) + fsin(TIME * 0.8) * 0.35 } else { if s == 0 { 1.5707963 } else { -1.5707963 } };
                if project(px, 0.0, 0.0) {
                    let sc = FOC * PIZ;
                    let lift = if DEAD[s] { 1.0 } else { 0.0 };
                    splat_shade(PSX, PSY, 1.15 * sc * (1.0 + 0.4 * lift), 0.3 * sc * (1.0 + 0.4 * lift), 0.0, 0.0, 0.0, 0.55);
                }
                let ns = if s == 0 { -1.0 } else { 1.0 };
                let kb = if REACT_K[s] == 1 && REACT_T[s] >= 0.0 { fsin(clampf(REACT_T[s] / 0.6, 0.0, 1.0) * PI) * KNOCK[s] * dirf(s) * -1.0 } else { 0.0 };
                let dodge = if REACT_K[s] == 2 && REACT_T[s] >= 0.0 { fsin(clampf(REACT_T[s] / 0.7, 0.0, 1.0) * PI) } else { 0.0 };
                let bob = 0.0;
                let ry2 = if MODE == 1 && VICT[s] { ry + fsin(VICT_T[s] * 2.0) * 0.3 } else { ry };
                // body is placed at px; the knock-back pushes along the X axis, the dodge steps back + sideways
                let fx = px + kb * 1.0 - dirf(s) * dodge * 0.0;
                let fz = dodge * 1.1;
                draw_fighter(s, fx, bob, fz, ry2, ns);
                MFLASH = 0.0;
            }
            s += 1;
        }
        draw_effects();
        frame_end();
    }
}
