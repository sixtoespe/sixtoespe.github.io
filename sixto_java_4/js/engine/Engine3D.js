/* ============================================================
   Engine3D.js
   ------------------------------------------------------------
   JavaScript side of the Rust / WebAssembly 3D engine.
   The Rust code (rust/src) draws the 3D fighters into a pixel
   buffer; this class runs the loop, copies that buffer to the
   <canvas>, and hands the engine's events (hit, miss, ...) to
   the game.
   ============================================================ */

// #region Event codes (must match rust/src/game.rs)
const EV = { SWING: 1, FIRE: 2, HIT: 3, MISS: 4, DONE: 5, DEAD: 6, THUNDER: 7, STEP: 8, VICTORY: 9, CLANG: 10, RETURN: 11 };
// #endregion

class Engine3D {
  // #region Setup
  constructor(canvas) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.x = null;            // the wasm exports
    this.W = 0;
    this.H = 0;
    this.img = null;
    this.waiters = [];        // promises waiting for an engine event
    this.onEvent = null;      // (code, slot, value) => void
    this.last = 0;
    this.frames = 0;
    this.accum = 0;
    this.quality = 2;
    this.running = false;
    this.paused = false;
    this.shakeOn = true;      // Menu > Settings > Screen shake
    this.qualityMode = 'auto'; // auto | high | low
  } // constructor()

  /** Decodes the embedded wasm and starts it. */
  async load() {
    const bin = atob(ENGINE_WASM_B64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    const result = await WebAssembly.instantiate(bytes, {});
    this.x = result.instance.exports;
    this.x.init();
    this.W = this.x.width();
    this.H = this.x.height();
    this.canvas.width = this.W;
    this.canvas.height = this.H;
    this.img = this.ctx.createImageData(this.W, this.H);
    this.x.set_seed((Math.random() * 1e9) | 0);
    this.setQualityMode(this.qualityMode);
  } // load()

  start() {
    if (this.running) return;
    this.running = true;
    this.last = performance.now();
    requestAnimationFrame(t => this.frame(t));
  } // start()
  // #endregion

  // #region Frame loop
  frame(now) {
    if (!this.running) return;
    const dt = Math.min(0.05, (now - this.last) / 1000);
    this.last = now;
    if (!this.paused) {
      const t0 = performance.now();
      this.x.tick(dt);
      this.x.render();
      this.blit();
      this.autoQuality(performance.now() - t0);
      this.drain();
    }
    requestAnimationFrame(t => this.frame(t));
  } // frame()

  /** Copies only the pixel rows the engine changed into the canvas. */
  blit() {
    const d0 = this.x.dirty0();
    const d1 = this.x.dirty1();
    if (d1 < d0) return;
    const rowBytes = this.W * 4;
    const mem = new Uint8ClampedArray(this.x.memory.buffer, this.x.fb_ptr(), this.W * this.H * 4);
    this.img.data.set(mem.subarray(d0 * rowBytes, (d1 + 1) * rowBytes), d0 * rowBytes);
    this.ctx.putImageData(this.img, 0, 0, 0, d0, this.W, d1 - d0 + 1);
  } // blit()

  /** Slow computer? Drop from 2x anti-aliasing to 1x (once). */
  autoQuality(ms) {
    if (this.qualityMode !== 'auto' || this.quality < 2) return;
    this.frames++;
    this.accum += ms;
    if (this.frames === 45) {
      if (this.accum / 45 > 22) this.setQuality(1);
      this.frames = 0;
      this.accum = 0;
    }
  } // autoQuality()

  /** auto = 2x anti-aliasing, drops to 1x on a slow computer; high = always 2x; low = always 1x. */
  setQualityMode(mode) {
    this.qualityMode = mode;
    this.frames = 0;
    this.accum = 0;
    if (this.x) this.setQuality(mode === 'low' ? 1 : 2);
  } // setQualityMode()

  setQuality(q) {
    this.quality = q;
    this.x.set_quality(q);
  } // setQuality()
  // #endregion

  // #region Events from the engine
  drain() {
    let v;
    while ((v = this.x.poll_event()) >= 0) {
      const code = v & 255;
      const slot = (v >> 8) & 15;
      const val = v >> 12;
      if (this.onEvent) this.onEvent(code, slot, val);
      this.waiters = this.waiters.filter(w => {
        if (w.codes.indexOf(code) >= 0 && (w.slot < 0 || w.slot === slot)) { w.resolve({ code, slot, val }); return false; }
        return true;
      });
    }
  } // drain()

  /** await engine.next([EV.HIT, EV.MISS]) - resolves when one of those events happens. */
  next(codes, slot = -1) {
    return new Promise(resolve => this.waiters.push({ codes, slot, resolve }));
  } // next()
  /** Forget every unfinished await (used when a battle is restarted or abandoned). */
  clearWaiters() { this.waiters = []; } // clearWaiters()
  // #endregion

  // #region Commands
  setFighter(slot, ch, weapon, armour) { this.x.set_fighter(slot, ch, weapon, armour); }
  setVisible(slot, v) { this.x.set_visible(slot, v ? 1 : 0); }
  setMode(m) { this.x.set_mode(m); }            // 0 = preview (menu), 1 = battle
  setScene(i) { this.x.set_scene(i); }
  attack(slot, kind, hit, dmg) { this.x.start_attack(slot, kind, hit ? 1 : 0, dmg | 0); }
  setDead(slot) { this.x.set_dead(slot); }
  setVictory(slot) { this.x.set_victory(slot); }
  setArmour(slot, f) { this.x.set_armour_health(slot, f); }
  shake(a) { if (this.shakeOn) this.x.shake(a); }

  /** where the fighter's head is, as 0..1 of the canvas (for floating numbers) */
  head(slot) {
    return { x: this.x.head_x(slot) / this.W, y: this.x.head_y(slot) / this.H };
  } // head()
  // #endregion
} // class
