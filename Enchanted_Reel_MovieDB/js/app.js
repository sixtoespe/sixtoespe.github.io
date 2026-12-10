/* ============================================================
   app.js
   ------------------------------------------------------------
   Site-wide chrome: footer year, hamburger <-> nav toggle.
   Movie search / detail-panel behavior lives in tmdb.js.
   ============================================================ */

// #region Footer Year
// Keeps the copyright year in the footer accurate without a
// yearly manual edit.
let year1 = new Date();
document.querySelector('#year').textContent = year1.getFullYear();
// #endregion

// #region Side Navigation Toggle
// The nav and its hamburger button are revealed together with a
// circular "wipe" (see css/app.css region 6) instead of the old
// jQuery slide. Toggling is done purely by adding/removing the
// .isOpen class — CSS owns the animation, JS just owns the state.
let isMenuOpen = false;

const hamburgerButton = document.querySelector('#hamburger');
const siteNav = document.querySelector('nav');

hamburgerButton.addEventListener('click', toggleMenu);

// Close the menu automatically whenever any link inside it is
// clicked (including in-page anchors like the footer "top" link).
const allLinks = document.querySelectorAll('a');
for (let i = 0; i < allLinks.length; i++) {
  allLinks[i].addEventListener('click', closeMenu);
}

/**
 * Flips the nav + hamburger between open and closed.
 */
function toggleMenu() {
  isMenuOpen = !isMenuOpen;
  siteNav.classList.toggle('isOpen', isMenuOpen);
  hamburgerButton.classList.toggle('isOpen', isMenuOpen);
} // toggleMenu()

/**
 * Forces the nav + hamburger closed. Safe to call even if the
 * menu is already closed.
 */
function closeMenu() {
  isMenuOpen = false;
  siteNav.classList.remove('isOpen');
  hamburgerButton.classList.remove('isOpen');
} // closeMenu()
// #endregion
