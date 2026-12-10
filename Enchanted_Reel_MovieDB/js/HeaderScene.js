/* ============================================================
   HeaderScene.js
   ------------------------------------------------------------
   Brings the header's night-sky backdrop to life.
   ============================================================ */

// #region Configuration
const STAR_COUNT = 90;
const EMBER_COUNT = 25;
const CANDLE_COUNT = 13;
// #endregion

// #region Small helpers
/**
 * Returns a random float between min (inclusive) and max (exclusive).
 */
function randomBetween(min, max) {
  return Math.random() * (max - min) + min;
}
// #endregion

// #region Star field
/**
 * Scatters STAR_COUNT twinkling star elements across the header's
 * upper sky. Each star gets its own random position, animation
 * delay, and duration so the twinkling never looks mechanical.
 */
function buildStarField(starLayer) {
  const fragment = document.createDocumentFragment();

  for (let i = 0; i < STAR_COUNT; i++) {
    const star = document.createElement('span');
    star.className = 'star';
    star.style.left = randomBetween(0, 100) + '%';
    star.style.top = randomBetween(0, 62) + '%'; // keep stars above the mist/castle
    star.style.animationDelay = randomBetween(0, 3.5) + 's';
    star.style.animationDuration = randomBetween(2.5, 5) + 's';
    fragment.appendChild(star);
  }

  starLayer.appendChild(fragment);
} // buildStarField()
// #endregion

// #region Floating candles
/**
 * Places a handful of gently bobbing candles across the header,
 * each with its own float speed/delay so they drift out of sync
 * (like the classic "floating candlelight" look).
 */
function buildCandles(candleLayer) {
  const fragment = document.createDocumentFragment();

  for (let i = 0; i < CANDLE_COUNT; i++) {
    const candle = document.createElement('div');
    candle.className = 'candle';
    candle.style.left = randomBetween(5, 95) + '%';
    candle.style.top = randomBetween(10, 45) + '%';
    candle.style.animationDelay = randomBetween(0, 3) +'s';
    candle.style.animationDuration = randomBetween(5, 8) + 's';

    const wax = document.createElement('div');
    wax.className = 'wax';

    const flame = document.createElement('div');
    flame.className = 'flame';
    flame.style.animationDelay = randomBetween(0, 3) + 's';

    candle.appendChild(wax);
    candle.appendChild(flame);
    fragment.appendChild(candle);
  }

  candleLayer.appendChild(fragment);
} // buildCandles()
// #endregion

// #region Rising embers
/**
 * Sends a steady stream of small gold embers/sparkles drifting
 * upward from the bottom of the header, each with a random
 * horizontal drift, delay, and rise duration.
 */
function buildEmbers(emberLayer) {
  const fragment = document.createDocumentFragment();

  for (let i = 0; i < EMBER_COUNT; i++) {
    const ember = document.createElement('span');
    ember.className = 'ember';
    ember.style.left = randomBetween(0, 100) + '%';
    ember.style.setProperty('--drift', randomBetween(-40, 40) + 'px');
    ember.style.animationDelay = randomBetween(0, 3) + 's';
    ember.style.animationDuration = randomBetween(6, 11) + 's';
    fragment.appendChild(ember);
  }

  emberLayer.appendChild(fragment);
} // buildEmbers()
// #endregion

// #region Init
/**
 * Wires up the whole header scene once the DOM is ready. Bails
 * out quietly if a page doesn't include the hero layers (e.g. a
 * future page with a simpler header), so this file is safe to
 * include everywhere.
 */
function initHeaderScene() {
  const starLayer = document.querySelector('.starLayer');
  const candleLayer = document.querySelector('.candleLayer');
  const emberLayer = document.querySelector('.emberLayer');

  if (candleLayer) buildCandles(candleLayer);
  if (starLayer) buildStarField(starLayer);
  if (emberLayer) buildEmbers(emberLayer);
} // initHeaderScene()

document.addEventListener('DOMContentLoaded', initHeaderScene);
// #endregion
