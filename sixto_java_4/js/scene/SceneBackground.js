/* ============================================================
   SceneBackground.js
   ------------------------------------------------------------
   Builds the arena backdrop in the style of the site header:
   night sky + twinkling stars, drifting mist, a silhouette
   skyline, floating lights and rising embers. There are five
   scenarios, and every time one is built the skyline is
   generated again from a new random seed.
   ============================================================ */

// #region Scenarios
const SCENES = [
  // the colours of each scenario live in css/app.css (#sceneBg[data-scene="..."])
  { name: 'Enchanted Castle', icon: '🏰', skyline: 'castle', orbs: 'candle',  stars: 90 },
  { name: 'Ember Citadel',    icon: '🔥', skyline: 'ruins',  orbs: 'ember',   stars: 40 },
  { name: 'Mystic Forest',    icon: '🌲', skyline: 'forest', orbs: 'firefly', stars: 60 },
  { name: 'Cosmic Rift',      icon: '🌌', skyline: 'rocks',  orbs: 'shard',   stars: 150 },
  { name: 'Golden City',      icon: '🌆', skyline: 'city',   orbs: 'lantern', stars: 35 }
];
// #endregion

class SceneBackground {
  // #region Setup
  constructor(root) {
    this.root = root;               // <div id="sceneBg">
    this.index = 0;
    this.onChange = null;           // (index) => void
    this.root.innerHTML =
      '<div class="starLayer"></div>' +
      '<div class="glowOrb"></div>' +
      '<div class="mistLayer"><div class="mistBand"></div><div class="mistBand mistBandAlt"></div></div>' +
      '<svg class="castleSilhouette farLayer" viewBox="0 0 1200 220" preserveAspectRatio="none" xmlns="http://www.w3.org/2000/svg"></svg>' +
      '<svg class="castleSilhouette" viewBox="0 0 1200 220" preserveAspectRatio="none" xmlns="http://www.w3.org/2000/svg"></svg>' +
      '<div class="candleLayer"></div>' +
      '<div class="emberLayer"></div>';
    this.stars = root.querySelector('.starLayer');
    this.candles = root.querySelector('.candleLayer');
    this.embers = root.querySelector('.emberLayer');
    this.far = root.querySelector('.castleSilhouette.farLayer');
    this.near = root.querySelector('.castleSilhouette:not(.farLayer)');
  } // constructor()

  /** small seeded random generator so one seed always gives the same skyline */
  static rng(seed) {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6D2B79F5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  } // rng()
  // #endregion

  // #region Build
  /** Builds scenario i with a fresh random seed. */
  build(i) {
    this.index = i;
    const s = SCENES[i];
    const rand = SceneBackground.rng((Math.random() * 4294967296) | 0);
    this.root.dataset.scene = s.skyline;
    this.far.innerHTML = this.skyline(s.skyline, rand, true);
    this.near.innerHTML = this.skyline(s.skyline, rand, false);
    this.buildStars(s.stars, rand);
    this.buildOrbs(s.orbs, rand);
    this.buildEmbers(rand);
    if (this.onChange) this.onChange(i);
  } // build()

  /** A new random scenario that is different from the current one. */
  buildNew() {
    let n;
    do { n = Math.floor(Math.random() * SCENES.length); } while (n === this.index);
    this.build(n);
  } // buildNew()

  buildStars(count, rand) {
    let h = '';
    for (let k = 0; k < count; k++) {
      h += `<span class="star" style="left:${rand() * 100}%;top:${rand() * 62}%;animation-delay:${rand() * 3.5}s;animation-duration:${2.5 + rand() * 2.5}s"></span>`;
    }
    this.stars.innerHTML = h;
  } // buildStars()

  /** floating candles / lanterns / fireflies / shards / embers, depending on the scenario */
  buildOrbs(kind, rand) {
    let h = '';
    const n = kind === 'firefly' ? 26 : 12;
    for (let k = 0; k < n; k++) {
      const top = kind === 'firefly' ? 25 + rand() * 55 : 8 + rand() * 40;
      h += `<div class="orb ${kind}" style="left:${5 + rand() * 90}%;top:${top}%;animation-delay:${rand() * 3}s;animation-duration:${5 + rand() * 3}s">` +
           (kind === 'candle' ? '<div class="wax"></div><div class="flame"></div>' : '<div class="flame"></div>') + '</div>';
    }
    this.candles.innerHTML = h;
  } // buildOrbs()

  buildEmbers(rand) {
    let h = '';
    for (let k = 0; k < 24; k++) {
      h += `<span class="ember" style="left:${rand() * 100}%;--drift:${-40 + rand() * 80}px;animation-delay:${rand() * 3}s;animation-duration:${6 + rand() * 5}s"></span>`;
    }
    this.embers.innerHTML = h;
  } // buildEmbers()
  // #endregion

  // #region Skylines (each returns SVG shapes in a 1200 x 220 box)
  skyline(kind, rand, far) {
    const base = far ? 150 : 175;
    let h = `<rect x="0" y="${base}" width="1200" height="${220 - base}"/>`;
    let x = -20 + rand() * 30;
    const win = [];
    const addWin = (wx, wy) => { if (!far && rand() < 0.55) win.push(`<rect class="window" x="${wx.toFixed(0)}" y="${wy.toFixed(0)}" width="8" height="12" style="animation-delay:${(rand() * 3).toFixed(1)}s"/>`); };
    while (x < 1220) {
      if (kind === 'castle') {
        const w = 40 + rand() * 70, top = base - (far ? 30 : 40) - rand() * (far ? 80 : 110);
        h += `<rect x="${x.toFixed(0)}" y="${top.toFixed(0)}" width="${w.toFixed(0)}" height="${(220 - top).toFixed(0)}"/>`;
        if (rand() < 0.65) h += `<polygon points="${x.toFixed(0)},${top.toFixed(0)} ${(x + w / 2).toFixed(0)},${(top - 30 - rand() * 28).toFixed(0)} ${(x + w).toFixed(0)},${top.toFixed(0)}"/>`;
        else for (let b = 0; b < w - 6; b += 14) h += `<rect x="${(x + b).toFixed(0)}" y="${(top - 8).toFixed(0)}" width="8" height="9"/>`;
        addWin(x + w * 0.3, top + 20 + rand() * 30); addWin(x + w * 0.6, top + 55 + rand() * 30);
        x += w + 10 + rand() * 45;
      } else if (kind === 'ruins') {
        const w = 22 + rand() * 50, top = base - 20 - rand() * (far ? 60 : 105);
        const slant = rand() * 24;
        h += `<polygon points="${x.toFixed(0)},220 ${x.toFixed(0)},${(top + slant).toFixed(0)} ${(x + w * 0.5).toFixed(0)},${top.toFixed(0)} ${(x + w).toFixed(0)},${(top + slant * 0.4).toFixed(0)} ${(x + w).toFixed(0)},220"/>`;
        if (rand() < 0.3) h += `<rect x="${(x - 6).toFixed(0)}" y="${(top + slant).toFixed(0)}" width="${(w + 12).toFixed(0)}" height="7"/>`;
        addWin(x + w * 0.4, top + 40 + rand() * 25);
        x += w + 8 + rand() * 60;
      } else if (kind === 'forest') {
        const w = 36 + rand() * 40, top = base - 25 - rand() * (far ? 70 : 105);
        const tiers = 3 + Math.floor(rand() * 2);
        for (let t = 0; t < tiers; t++) {
          const ty = top + t * ((220 - top) / (tiers + 0.6));
          const tw = w * (0.45 + 0.28 * t);
          h += `<polygon points="${(x + w / 2).toFixed(0)},${ty.toFixed(0)} ${(x + w / 2 - tw / 2).toFixed(0)},${(ty + (220 - top) / (tiers + 0.2)).toFixed(0)} ${(x + w / 2 + tw / 2).toFixed(0)},${(ty + (220 - top) / (tiers + 0.2)).toFixed(0)}"/>`;
        }
        x += w * 0.7 + rand() * 24;
      } else if (kind === 'rocks') {
        const w = 50 + rand() * 90, top = 40 + rand() * (far ? 70 : 90);
        if (rand() < 0.45) {   // floating island
          h += `<polygon points="${x.toFixed(0)},${top.toFixed(0)} ${(x + w).toFixed(0)},${top.toFixed(0)} ${(x + w * 0.7).toFixed(0)},${(top + 26 + rand() * 20).toFixed(0)} ${(x + w * 0.5).toFixed(0)},${(top + 48 + rand() * 25).toFixed(0)} ${(x + w * 0.3).toFixed(0)},${(top + 22).toFixed(0)}"/>`;
        } else {               // spire rising from the ground
          h += `<polygon points="${x.toFixed(0)},220 ${(x + w * 0.35).toFixed(0)},${(base - 45 - rand() * 80).toFixed(0)} ${(x + w * 0.6).toFixed(0)},${(base - 20 - rand() * 40).toFixed(0)} ${(x + w).toFixed(0)},220"/>`;
        }
        x += w * 0.8 + rand() * 60;
      } else { // city
        const w = 30 + rand() * 55, top = base - 30 - rand() * (far ? 70 : 115);
        h += `<rect x="${x.toFixed(0)}" y="${top.toFixed(0)}" width="${w.toFixed(0)}" height="${(220 - top).toFixed(0)}"/>`;
        if (rand() < 0.3) h += `<rect x="${(x + w / 2 - 1.5).toFixed(0)}" y="${(top - 26).toFixed(0)}" width="3" height="27"/>`;
        for (let wy = top + 14; wy < 190; wy += 24) for (let wx = x + 8; wx < x + w - 10; wx += 18) addWin(wx, wy);
        x += w + 4 + rand() * 18;
      }
    }
    return h + win.join('');
  } // skyline()
  // #endregion
} // class
