/* ============================================================
   AudioManager.js
   ------------------------------------------------------------
   All the sound in the game is made live with the Web Audio API,
   NES-style: pulse (square) channels, a triangle channel and a
   noise channel. Every theme below is an original tune written
   for this game - "Nintendo chiptune" sounds + "Marvel" heroic
   fanfare / villain menace.
   ============================================================ */

// #region Note helpers
const NOTE_INDEX = { c: 0, d: 2, e: 4, f: 5, g: 7, a: 9, b: 11 };

/**
 * "c4" -> midi number, "f#3" -> midi number, "bb4" -> midi number.
 * Returns -1 for a rest (".") and -2 for "hold the last note" ("-").
 */
function noteToMidi(token) {
  if (token === '.') return -1;
  if (token === '-') return -2;
  let n = NOTE_INDEX[token[0]];
  let i = 1;
  if (token[i] === '#') { n += 1; i++; }
  else if (token[i] === 'b') { n -= 1; i++; }
  const octave = parseInt(token.slice(i), 10);
  return 12 * (octave + 1) + n;
}

function midiToHz(m) { return 440 * Math.pow(2, (m - 69) / 12); }
// #endregion

// #region Theme data (one tune per character: 0 Cap, 1 Hulk, 2 Spidey, 3 Skull, 4 Thanos, 5 Loki, 6 Iron Man, 7 Thor, 8 Panther, 9 Strange, 10 Captain Marvel, 11 Ultron, 12 Hela, 13 Goblin, 14 Killmonger, 15 Venom)
/*
   step = one 8th note, 4 bars of 8 steps = 32 steps per loop.
   prog = chord root (midi) + quality for each bar (used for bass + arpeggio).
*/
const THEMES = [
  { name: 'Super Soldier March', bpm: 138, duty: 0.5, arpDuty: 0.125, drum: 'march',
    prog: [[48, 'M'], [53, 'M'], [55, 'M'], [48, 'M']],
    lead: 'g4 c5 e5 g5 - - e5 c5   a4 c5 f5 a5 - - f5 c5   b4 d5 g5 b5 - a5 g5 d5   e5 - c5 - g4 - c5 -' },
  { name: 'Gamma Stomp', bpm: 150, duty: 0.25, arpDuty: 0.25, drum: 'stomp',
    prog: [[40, 'm'], [36, 'M'], [38, 'M'], [40, 'm']],
    lead: 'e4 . e4 g4 - b4 - .   c5 . c5 b4 - g4 - .   d5 . d5 c5 - a4 - .   b4 e5 - . g5 - e5 -' },
  { name: 'Web Swinger', bpm: 164, duty: 0.25, arpDuty: 0.125, drum: 'swing',
    prog: [[45, 'm'], [41, 'M'], [48, 'M'], [43, 'M']],
    lead: 'a4 c5 e5 c5 a4 c5 e5 a5   f4 a4 c5 a4 f5 c5 a4 c5   g4 c5 e5 c5 g5 e5 c5 e5   d5 b4 g4 b4 d5 - g5 -' },
  { name: 'Hydra Marching Song', bpm: 112, duty: 0.5, arpDuty: 0.125, drum: 'march',
    prog: [[38, 'm'], [34, 'M'], [33, 'M'], [38, 'm']],
    lead: 'd4 - f4 - a4 - d5 -   d5 - c5 - bb4 - f4 -   e4 - g4 - a4 - c#5 -   d5 - a4 - f4 - d4 -' },
  { name: 'Inevitable', bpm: 92, duty: 0.125, arpDuty: 0.5, drum: 'slow',
    prog: [[36, 'm'], [32, 'M'], [34, 'M'], [36, 'm']],
    lead: 'c4 - - - eb4 - g4 -   ab4 - - - g4 - eb4 -   bb4 - - - d5 - bb4 -   c5 - g4 - eb4 - c4 -' },
  { name: 'Glorious Purpose', bpm: 140, duty: 0.25, arpDuty: 0.125, drum: 'swing',
    prog: [[40, 'm'], [45, 'm'], [47, 'M'], [40, 'm']],
    lead: 'e5 d#5 e5 g5 - b4 - e5   c5 b4 c5 e5 - a4 - c5   d#5 e5 f#5 d#5 - b4 - d#5   e5 - g5 - e5 d#5 e5 -' },
  { name: 'Arc Reactor Rock', bpm: 146, duty: 0.25, arpDuty: 0.125, drum: 'stomp',
    prog: [[45,'m'],[41,'M'],[43,'M'],[45,'m']],
    lead: 'a4 . a4 c5 - e5 - d5   c5 . c5 d5 - f5 - e5   d5 . d5 e5 - g5 - e5   a4 c5 e5 a5 - e5 c5 a4' },
  { name: 'Thunder God Anthem', bpm: 126, duty: 0.5, arpDuty: 0.125, drum: 'march',
    prog: [[50,'M'],[47,'m'],[43,'M'],[45,'M']],
    lead: 'd5 - a4 - d5 - f#5 -   e5 - b4 - d5 - e5 -   d5 - b4 - g4 - b4 d5   e5 - c#5 - a4 - a4 .' },
  { name: 'Wakanda Drums', bpm: 120, duty: 0.25, arpDuty: 0.125, drum: 'swing',
    prog: [[43,'m'],[39,'M'],[41,'M'],[43,'m']],
    lead: 'g4 . bb4 . d5 - c5 bb4   g4 . bb4 . eb5 - d5 c5   f4 . a4 . c5 - bb4 a4   g4 - d5 - bb4 - g4 .' },
  { name: 'Mystic Arts', bpm: 118, duty: 0.125, arpDuty: 0.5, drum: 'slow',
    prog: [[38,'m'],[46,'M'],[41,'M'],[45,'M']],
    lead: 'd5 e5 f5 a5 g5 f5 e5 d5   bb4 c5 d5 f5 e5 d5 c5 bb4   a4 c5 f5 a5 g5 f5 c5 a4   e5 f5 g5 e5 a5 - . .' },
  { name: 'Higher Further Faster', bpm: 152, duty: 0.5, arpDuty: 0.125, drum: 'march',
    prog: [[52,'M'],[45,'m'],[47,'M'],[52,'M']],
    lead: 'e5 g#5 b5 g#5 e5 g#5 b5 e6   c#5 e5 a5 e5 c#5 e5 a5 c#6   b4 d#5 f#5 b5 f#5 d#5 b4 d#5   e5 - g#5 - b5 - . .' },
  { name: 'Age of Machines', bpm: 130, duty: 0.125, arpDuty: 0.5, drum: 'stomp',
    prog: [[37,'m'],[33,'M'],[35,'M'],[37,'m']],
    lead: 'c#5 . c#5 e5 - c#5 b4 .   a4 . a4 c#5 - a4 g#4 .   b4 . b4 d#5 - b4 a#4 .   c#5 e5 g#5 e5 c#5 - . .' },
  { name: 'Goddess of Death', bpm: 100, duty: 0.5, arpDuty: 0.125, drum: 'slow',
    prog: [[41,'m'],[37,'M'],[44,'M'],[41,'m']],
    lead: 'f4 - c5 - ab4 - f4 -   db5 - c5 - ab4 - db4 .   eb5 - db5 - c5 - eb4 -   f4 - ab4 - c5 - f5 -' },
  { name: 'Goblin Carnival', bpm: 170, duty: 0.25, arpDuty: 0.125, drum: 'swing',
    prog: [[45,'m'],[40,'M'],[45,'m'],[40,'M']],
    lead: 'a4 c5 a4 c5 e5 c5 e5 c5   b4 d5 b4 d5 g#5 d5 g#5 d5   a4 c5 e5 a5 e5 c5 a4 .   e5 d5 c5 b4 a4 - . .' },
  { name: 'Throne of Vengeance', bpm: 96, duty: 0.25, arpDuty: 0.125, drum: 'slow',
    prog: [[35,'m'],[31,'M'],[38,'M'],[35,'m']],
    lead: 'b4 - d5 - f#5 - e5 d5   b4 - d5 - g5 - f#5 e5   d5 - f#5 - a5 - f#5 d5   b4 - . - d5 - b4 .' },
  { name: 'We Are Venom', bpm: 108, duty: 0.125, arpDuty: 0.25, drum: 'stomp',
    prog: [[40,'m'],[36,'M'],[43,'M'],[40,'m']],
    lead: 'e4 . e4 g4 - e4 . b3   c4 . c4 e4 - c4 . g3   g4 . g4 b4 - g4 . d4   e4 g4 b4 e5 - b4 g4 e4' }
];

const DRUMS = {
  //          1 2 3 4 5 6 7 8  (k = kick, s = snare, h = hat, . = none)
  march: 'k.h.s.h.',
  stomp: 'k.ksk.s.',
  swing: 'khshkhsh',
  slow:  'k...s...'
};
// #endregion

class AudioManager {
  // #region Setup
  constructor() {
    this.ctx = null;
    this.master = null;
    this.musicGain = null;
    this.sfxGain = null;
    this.soundOn = true;      // master mute
    this.musicOn = true;
    this.sfxOn = true;
    this.masterVol = 80;      // sliders, 0 - 100
    this.musicVol = 100;
    this.sfxVol = 100;
    this.holds = new Set();   // reasons the audio is paused (menu, hidden tab)
    this.themeId = -1;
    this.timer = null;
    this.step = 0;
    this.nextTime = 0;
    this.waves = {};
    this.noiseBuf = null;
    this.onChange = null; // (soundOn, musicOn) => void, so the buttons can update
  } // constructor()

  /** Browsers only allow audio after a click/tap, so this is called on the first user action. */
  unlock() {
    if (!this.ctx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      this.ctx = new AC();
      this.master = this.ctx.createGain();
      this.musicGain = this.ctx.createGain();
      this.sfxGain = this.ctx.createGain();
      this.musicGain.connect(this.master);
      this.sfxGain.connect(this.master);
      this.master.connect(this.ctx.destination);
      this.applyGains(true);
      this.buildWaves();
      this.buildNoise();
    }
    if (this.ctx.state === 'suspended' && !this.holds.size) this.ctx.resume();
    if (this.themeId >= 0 && !this.timer) this.startSequencer();
  } // unlock()

  /** Pulse waves with 12.5% / 25% / 50% duty, like the NES pulse channels. */
  buildWaves() {
    [0.125, 0.25, 0.5].forEach(d => {
      const real = new Float32Array(40);
      const imag = new Float32Array(40);
      for (let n = 1; n < 40; n++) real[n] = (2 / (n * Math.PI)) * Math.sin(n * Math.PI * d);
      this.waves[d] = this.ctx.createPeriodicWave(real, imag);
    });
  } // buildWaves()

  /** A second of lo-fi noise (every 3rd sample repeated = crunchy NES noise). */
  buildNoise() {
    const len = this.ctx.sampleRate;
    const buf = this.ctx.createBuffer(1, len, this.ctx.sampleRate);
    const data = buf.getChannelData(0);
    let v = 0;
    for (let i = 0; i < len; i++) {
      if (i % 3 === 0) v = Math.random() * 2 - 1;
      data[i] = v;
    }
    this.noiseBuf = buf;
  } // buildNoise()
  // #endregion

  // #region Volume and on/off (the Menu > Settings screen and the top buttons)
  /** Sets the three gains from the slider values and the on/off switches. */
  applyGains(now) {
    if (!this.ctx) return;
    const t = this.ctx.currentTime, k = now ? 0.001 : 0.03;
    this.master.gain.setTargetAtTime(this.soundOn ? this.masterVol / 100 : 0, t, k);
    this.musicGain.gain.setTargetAtTime(this.musicOn ? 0.9 * this.musicVol / 100 : 0, t, k);
    this.sfxGain.gain.setTargetAtTime(this.sfxOn ? 1.7 * this.sfxVol / 100 : 0, t, k);
  } // applyGains()

  /** p = the saved settings object (master, music, sfx, soundOn, musicOn, sfxOn). */
  applyPrefs(p) {
    this.masterVol = p.master; this.musicVol = p.music; this.sfxVol = p.sfx;
    this.soundOn = p.soundOn; this.musicOn = p.musicOn; this.sfxOn = p.sfxOn;
    this.applyGains();
  } // applyPrefs()

  setSound(on) {
    this.soundOn = on;
    this.applyGains();
    if (on) this.unlock();
    if (this.onChange) this.onChange(this.soundOn, this.musicOn);
  } // setSound()

  setMusic(on) {
    this.musicOn = on;
    this.applyGains();
    if (this.onChange) this.onChange(this.soundOn, this.musicOn);
  } // setMusic()

  toggleSound() { this.unlock(); this.setSound(!this.soundOn); }
  toggleMusic() { this.unlock(); this.setMusic(!this.musicOn); }

  /** Freezes everything (music and sounds) for a reason; resume() with the same reason unfreezes. */
  pause(reason) {
    this.holds.add(reason);
    if (this.ctx && this.ctx.state === 'running') this.ctx.suspend();
  } // pause()

  resume(reason) {
    this.holds.delete(reason);
    if (this.ctx && !this.holds.size && this.ctx.state === 'suspended') this.ctx.resume();
  } // resume()
  // #endregion

  // #region Low level voices
  /** One tone. f1 (optional) = glide to this pitch, vib = vibrato depth in Hz. */
  tone(kind, f0, f1, start, dur, vol, dest, vib) {
    const c = this.ctx;
    const osc = c.createOscillator();
    const g = c.createGain();
    if (typeof kind === 'number') osc.setPeriodicWave(this.waves[kind]);
    else osc.type = kind;
    osc.frequency.setValueAtTime(f0, start);
    if (f1 && f1 !== f0) osc.frequency.exponentialRampToValueAtTime(Math.max(f1, 20), start + dur);
    if (vib) {
      const lfo = c.createOscillator();
      const lg = c.createGain();
      lfo.frequency.value = 22;
      lg.gain.value = vib;
      lfo.connect(lg); lg.connect(osc.frequency);
      lfo.start(start); lfo.stop(start + dur + 0.05);
    }
    g.gain.setValueAtTime(0.0001, start);
    g.gain.exponentialRampToValueAtTime(vol, start + 0.006);
    g.gain.exponentialRampToValueAtTime(0.0001, start + dur);
    osc.connect(g); g.connect(dest || this.sfxGain);
    osc.start(start); osc.stop(start + dur + 0.02);
  } // tone()

  /** Filtered noise burst (drums, whooshes, thunder). */
  noise(start, dur, vol, type, f0, f1, dest) {
    const c = this.ctx;
    const src = c.createBufferSource();
    src.buffer = this.noiseBuf;
    src.loop = true;
    const f = c.createBiquadFilter();
    f.type = type;
    f.frequency.setValueAtTime(f0, start);
    if (f1) f.frequency.exponentialRampToValueAtTime(Math.max(f1, 20), start + dur);
    f.Q.value = type === 'bandpass' ? 1.2 : 0.7;
    const g = c.createGain();
    g.gain.setValueAtTime(0.0001, start);
    g.gain.exponentialRampToValueAtTime(vol, start + 0.008);
    g.gain.exponentialRampToValueAtTime(0.0001, start + dur);
    src.connect(f); f.connect(g); g.connect(dest || this.sfxGain);
    src.start(start, Math.random() * 0.5); src.stop(start + dur + 0.02);
  } // noise()

  /** Runs fn only when audio is ready (so every sfx method stays one line). */
  ready() { return this.ctx && this.soundOn; }
  now() { return this.ctx.currentTime + 0.005; }
  // #endregion

  // #region Sound effects
  swing(heavy) {
    if (!this.ready()) return; const t = this.now();
    this.noise(t, heavy ? 0.32 : 0.2, 0.32, 'bandpass', 500, 2600);
    this.tone(0.25, heavy ? 180 : 320, heavy ? 520 : 760, t, 0.16, 0.06);
  } // swing()

  hit(power) {
    if (!this.ready()) return; const t = this.now();
    const k = Math.min(1, 0.5 + (power || 60) / 200);
    this.noise(t, 0.16, 0.5 * k, 'lowpass', 5200, 300);
    this.tone(0.5, 240, 55, t, 0.2, 0.34 * k);
    this.tone('triangle', 120, 40, t, 0.28, 0.4 * k);
    this.tone(0.125, 1500, 400, t, 0.07, 0.12);
  } // hit()

  miss() {
    if (!this.ready()) return; const t = this.now();
    this.noise(t, 0.3, 0.24, 'bandpass', 3200, 380);
    this.tone('triangle', 700, 260, t, 0.22, 0.14);
    this.tone(0.25, 520, 760, t + 0.18, 0.1, 0.07);   // little "whoops" blip
  } // miss()

  laser() {
    if (!this.ready()) return; const t = this.now();
    this.tone(0.25, 2000, 180, t, 0.26, 0.2);
    this.tone(0.125, 1300, 140, t + 0.02, 0.24, 0.12);
    this.noise(t, 0.12, 0.12, 'highpass', 4000, 1500);
  } // laser()

  charge() {
    if (!this.ready()) return; const t = this.now();
    this.tone(0.5, 180, 1200, t, 0.5, 0.1);
    this.tone('triangle', 90, 600, t, 0.5, 0.18);
  } // charge()

  throwSound() {
    if (!this.ready()) return; const t = this.now();
    this.noise(t, 0.45, 0.22, 'bandpass', 700, 2200);
    this.tone(0.25, 260, 900, t, 0.4, 0.06, null, 14);
  } // throwSound()

  clang() {
    if (!this.ready()) return; const t = this.now();
    this.tone(0.5, 1180, 1100, t, 0.55, 0.16);
    this.tone(0.5, 1790, 1700, t, 0.45, 0.1);
    this.tone(0.125, 2640, 2500, t, 0.3, 0.07);
    this.noise(t, 0.08, 0.35, 'highpass', 2500, 5000);
  } // clang()

  thunder() {
    if (!this.ready()) return; const t = this.now();
    this.noise(t, 0.12, 0.6, 'highpass', 3000, 6000);                 // crack
    this.noise(t + 0.03, 1.1, 0.55, 'lowpass', 900, 70);              // rumble
    this.tone('triangle', 70, 28, t + 0.04, 0.9, 0.32);
  } // thunder()

  /** the hero got hurt: the classic NES "ouch" - quick falling pulse notes */
  heroHurt() {
    if (!this.ready()) return; const t = this.now();
    [880, 740, 622, 494, 392].forEach((f, i) => this.tone(0.25, f, f * 0.82, t + i * 0.05, 0.07, 0.17));
    this.tone('triangle', 330, 150, t, 0.3, 0.18, null, 6);
  } // heroHurt()

  /** the villain got hurt: low, angry growl (very different from heroHurt) */
  villainHurt() {
    if (!this.ready()) return; const t = this.now();
    this.tone(0.125, 170, 62, t, 0.5, 0.26, null, 38);
    this.tone('sawtooth', 95, 45, t, 0.5, 0.12, null, 10);
    this.noise(t, 0.4, 0.22, 'lowpass', 1400, 150);
  } // villainHurt()

  armourBreak() {
    if (!this.ready()) return; const t = this.now();
    this.noise(t, 0.35, 0.4, 'highpass', 1500, 6000);
    this.tone(0.125, 900, 120, t, 0.3, 0.14);
    this.tone(0.5, 1400, 300, t + 0.05, 0.2, 0.08);
  } // armourBreak()

  ko() {
    if (!this.ready()) return; const t = this.now();
    this.noise(t, 0.5, 0.55, 'lowpass', 4000, 120);
    this.tone(0.5, 440, 30, t, 0.9, 0.28);
    this.tone('triangle', 110, 25, t, 1.1, 0.35);
  } // ko()

  blip() {
    if (!this.ready()) return; const t = this.now();
    this.tone(0.25, 880, 1320, t, 0.07, 0.12);
  } // blip()

  select() {
    if (!this.ready()) return; const t = this.now();
    this.tone(0.5, 660, 660, t, 0.06, 0.1);
    this.tone(0.5, 990, 990, t + 0.06, 0.1, 0.1);
  } // select()

  /** a short motif for the villain's attack (first notes of his own theme, played menacing) */
  sting(id) {
    if (!this.ready()) return; const t = this.now();
    const th = THEMES[id];
    if (!th) return;
    const notes = th.lead.split(/\s+/).filter(n => n !== '-' && n !== '.').slice(0, 3).map(noteToMidi);
    notes.forEach((m, i) => this.tone(0.125, midiToHz(m - 12), midiToHz(m - 12) * 0.98, t + i * 0.09, 0.2, 0.14));
  } // sting()

  victory() {
    if (!this.ready()) return; const t = this.now();
    const seq = [[523, 0], [659, 0.1], [784, 0.2], [1047, 0.3], [784, 0.5], [1047, 0.6], [1319, 0.75], [1568, 0.95]];
    seq.forEach(([f, d]) => { this.tone(0.5, f, f, t + d, 0.22, 0.14); this.tone(0.125, f / 2, f / 2, t + d, 0.22, 0.08); });
    [523, 659, 784, 1047].forEach(f => this.tone(0.5, f, f, t + 1.25, 0.9, 0.09));
    this.tone('triangle', 131, 131, t + 1.25, 0.9, 0.3);
    this.noise(t + 1.25, 0.2, 0.2, 'highpass', 5000, 8000);
  } // victory()

  defeat() {
    if (!this.ready()) return; const t = this.now();
    const seq = [[392, 0], [370, 0.35], [349, 0.7], [330, 1.05]];
    seq.forEach(([f, d]) => { this.tone(0.25, f, f * 0.96, t + d, 0.5, 0.13, null, f * 0.012); this.tone('triangle', f / 2, f / 2, t + d, 0.5, 0.22); });
    this.tone(0.25, 247, 110, t + 1.45, 1.1, 0.14, null, 4);
    this.tone('triangle', 123, 55, t + 1.45, 1.2, 0.26);
  } // defeat()
  // #endregion

  // #region Music sequencer
  /** Starts (or switches to) the theme of one character. -1 stops the music. */
  playTheme(id) {
    if (id === this.themeId && this.timer) return;
    this.themeId = id;
    this.stopSequencer();
    if (id < 0 || !this.ctx) return;
    this.startSequencer();
  } // playTheme()

  stopMusic() { this.themeId = -1; this.stopSequencer(); }

  startSequencer() {
    if (!this.ctx || this.themeId < 0) return;
    this.step = 0;
    this.nextTime = this.ctx.currentTime + 0.08;
    this.timer = setInterval(() => this.schedule(), 40);
    this.schedule();
  } // startSequencer()

  stopSequencer() {
    if (this.timer) { clearInterval(this.timer); this.timer = null; }
  } // stopSequencer()

  /** Looks ahead and queues every note that falls in the next 0.25 s. */
  schedule() {
    const th = THEMES[this.themeId];
    if (!th || !this.ctx) return;
    const stepDur = 60 / th.bpm / 2;               // 8th note
    if (!th.leadNotes) th.leadNotes = th.lead.split(/\s+/).map(noteToMidi);
    while (this.nextTime < this.ctx.currentTime + 0.25) {
      this.playStep(th, this.step % 32, this.nextTime, stepDur);
      this.nextTime += stepDur;
      this.step++;
    }
  } // schedule()

  playStep(th, s, t, d) {
    const dest = this.musicGain;
    const bar = Math.floor(s / 8);
    const inBar = s % 8;
    const [root, quality] = th.prog[bar];
    // lead: a note lasts until the next non-hold token
    const m = th.leadNotes[s];
    if (m >= 0) {
      let len = 1;
      while (th.leadNotes[(s + len) % 32] === -2 && len < 8) len++;
      this.tone(th.duty, midiToHz(m), null, t, d * len * 0.95, 0.085, dest, 0);
    }
    // arpeggio (the NES "fake chord": the chord notes played fast, low volume)
    const third = quality === 'm' ? 3 : 4;
    const arp = [0, third, 7, 12, 7, third, 0, third][inBar];
    this.tone(th.arpDuty, midiToHz(root + 24 + arp), null, t, d * 0.8, 0.032, dest, 0);
    // bass on the triangle channel
    const bassPat = [0, null, 0, null, 7, null, 0, 12];
    const bn = bassPat[inBar];
    if (bn !== null) this.tone('triangle', midiToHz(root + bn), null, t, d * 1.6, 0.2, dest, 0);
    // drums
    const dc = DRUMS[th.drum][inBar];
    if (dc === 'k') { this.tone('triangle', 150, 45, t, 0.1, 0.34, dest, 0); }
    else if (dc === 's') { this.noise(t, 0.11, 0.2, 'bandpass', 2400, 1800, dest); }
    else if (dc === 'h') { this.noise(t, 0.04, 0.08, 'highpass', 7000, 7000, dest); }
  } // playStep()
  // #endregion
} // class
