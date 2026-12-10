/* ============================================================
   actorPage.js
   ------------------------------------------------------------
   Powers actor.html: reads ?id= from the URL, fetches an
   actor's details + filmography + photo gallery together, and
   renders the TMDB-style person-page layout. Depends on globals
   already defined in tmdb.js — load this file AFTER tmdb.js.
   ============================================================ */

// #region Configuration
const BIO_TRUNCATE_LENGTH = 500; // approximate match for TMDB's own bio preview length
// #endregion

// #region Formatting Helpers
/**
 * Formats an ISO date string ("1967-10-26") as "26 Oct, 1967".
 */
function formatLongDate(isoDate) {
  if (!isoDate) return '';
  const date = new Date(isoDate + 'T00:00:00');
  const day = String(date.getDate()).padStart(2, '0');
  const month = date.toLocaleString('en-US', { month: 'short' });
  const year = date.getFullYear();
  return `${day} ${month}, ${year}`;
} // formatLongDate()

function fetchRuntimeForCard(movieId, infoTagEl) {
  fetch(`https://api.themoviedb.org/3/movie/${movieId}?api_key=${api_key}`)
    .then(res => res.json())
    .then((data) => {
      const timeTagEl = infoTagEl.querySelector('.timeTag');
      if (timeTagEl) {
        timeTagEl.textContent = formatRunTime(data.runtime);
      }
    })
    .catch(err => console.error(err));
} // fetchRuntimeForCard()
/**
 * Age in full years between two dates. endDate defaults to
 * today; pass a deathday to get age at death instead.
 */
function calculateAge(birthDate, endDate) {
  const start = new Date(birthDate + 'T00:00:00');
  const end = endDate ? new Date(endDate + 'T00:00:00') : new Date();
  let age = end.getFullYear() - start.getFullYear();
  const monthDiff = end.getMonth() - start.getMonth();
  if (monthDiff < 0 || (monthDiff === 0 && end.getDate() < start.getDate())) {
    age--;
  }
  return age;
} // calculateAge()

/**
 * Maps TMDB's numeric gender code to a readable label.
 */
function formatGender(genderCode) {
  switch (genderCode) {
    case 1: return 'Female';
    case 2: return 'Male';
    default: return 'Not specified';
  }
} // formatGender()
// #endregion

// #region Page Init
function initActorPage() {
  const actorPageEl = document.querySelector('#actorPage');
  if (!actorPageEl) return; // safe to include this script on any page

  const params = new URLSearchParams(window.location.search);
  const personId = params.get('id');

  if (!personId) {
    document.querySelector('#actorName').textContent = 'No actor selected';
    document.querySelector('#actorBio').textContent = 'Return to a movie\u2019s cast list and click a photo to open their page.';
    return;
  }

  loadActor(personId);
} // initActorPage()

document.addEventListener('DOMContentLoaded', initActorPage);
// #endregion

// #region Fetch + Render
/**
 * Fetches the actor's details, full filmography, and photo
 * gallery together, then renders once all three land.
 */
function loadActor(personId) {
  const detailsRequest = fetch(`https://api.themoviedb.org/3/person/${personId}?api_key=${api_key}`)
    .then(res => res.json());

  const creditsRequest = fetch(`https://api.themoviedb.org/3/person/${personId}/movie_credits?api_key=${api_key}`)
    .then(res => res.json());

  const imagesRequest = fetch(`https://api.themoviedb.org/3/person/${personId}/images?api_key=${api_key}`)
    .then(res => res.json());

  Promise.all([detailsRequest, creditsRequest, imagesRequest])
    .then(([detailsData, creditsData, imagesData]) => {
      const actor = new Actor(detailsData);
      const credits = new PersonMovieCredits(creditsData);
      renderActor(actor);
      renderFilmography(credits);
      preparePhotoGallery(imagesData.profiles || []);
    })
    .catch(err => console.error(err));
} // loadActor()

/**
 * Fills in photo, name, the Personal Info sidebar, and the
 * biography (truncated, with Read More/Less for long bios).
 */
function renderActor(actor) {
  const photoEl = document.querySelector('#actorPhoto');
  photoEl.src = actor.profilePath ? PROFILE_IMG_BASE_URL + actor.profilePath : CAST_PLACEHOLDER;
  photoEl.alt = actor.name;

  document.querySelector('#actorName').textContent = actor.name;
  document.querySelector('#actorGender').textContent = formatGender(actor.gender);
  
  const knownAsList = actor.alsoKnownAs || [];
  document.querySelector('#actorKnownAs').textContent = knownAsList.length > 0 ? knownAsList.join(', ') : 'No other names on record to spell';

  const birthdayEl = document.querySelector('#actorBirthday');
  if (actor.deathday) {
    const ageAtDeath = calculateAge(actor.birthday, actor.deathday);
    birthdayEl.textContent = `${formatLongDate(actor.birthday)} \u2014 died ${formatLongDate(actor.deathday)} (age ${ageAtDeath})`;
  } else if (actor.birthday) {
    const age = calculateAge(actor.birthday);
    birthdayEl.textContent = `${formatLongDate(actor.birthday)} (age ${age})`;
  } else {
    birthdayEl.textContent = 'Unknown';
  }

  document.querySelector('#actorPlaceOfBirth').textContent = actor.placeOfBirth || 'Unknown';

  const bioEl = document.querySelector('#actorBio');
  const bioToggleBtn = document.querySelector('#actorBioToggle');
  bioEl.classList.remove('overviewFallback');

  if (!actor.biography) {
    bioEl.textContent = 'No biography spell has been recorded for this cast member yet.';
    bioEl.classList.add('overviewFallback');
    bioToggleBtn.style.display = 'none';
  } else if (actor.biography.length <= BIO_TRUNCATE_LENGTH) {
    bioEl.textContent = actor.biography;
    bioToggleBtn.style.display = 'none';
  } else {
    bioEl.textContent = actor.biography.substring(0, BIO_TRUNCATE_LENGTH) + '...';
    bioToggleBtn.style.display = 'inline-block';
    bioToggleBtn.textContent = 'Read More';
    bioToggleBtn.dataset.expanded = 'false';
    bioToggleBtn.onclick = () => toggleBiography(actor.biography, bioEl, bioToggleBtn);
  }
} // renderActor()

function toggleBiography(fullText, bioEl, toggleBtn) {
  const isExpanded = toggleBtn.dataset.expanded === 'true';
  if (isExpanded) {
    bioEl.textContent = fullText.substring(0, BIO_TRUNCATE_LENGTH) + '...';
    toggleBtn.textContent = 'Read More';
    toggleBtn.dataset.expanded = 'false';
  } else {
    bioEl.textContent = fullText;
    toggleBtn.textContent = 'Read Less';
    toggleBtn.dataset.expanded = 'true';
  }
} // toggleBiography()
// #endregion

// #region Filmography Grid
/**
 * Renders the filmography as the same hover-card style used on
 * results/watchlist, newest release first.
 */
function renderFilmography(credits) {
  const sortedCredits = credits.cast
    .filter(credit => credit.title)
    .sort((a, b) => {
      if (!a.releaseDate) return 1;
      if (!b.releaseDate) return -1;
      return new Date(b.releaseDate) - new Date(a.releaseDate);
    });

  const filmographyEl = document.querySelector('#actorFilmography');
  filmographyEl.innerHTML = '';
  for (let i = 0; i < sortedCredits.length; i++) {
    filmographyEl.appendChild(buildFilmographyCard(sortedCredits[i]));
  }
} // renderFilmography()

/**
 * Same .card/.hideInfo/.showInfo markup as the results grid, so
 * it looks and behaves identically. "see more..." reuses tmdb.js's
 * own getMovie(), opening the exact #moviePanel already on this
 * page. No per-card runtime fetch here (unlike the results grid) —
 * a filmography can run 60+ titles, and that many extra requests
 * per page load isn't worth it just for the runtime tag.
 */
function buildFilmographyCard(credit) {
  const cardActor = document.createElement('div');
  cardActor.setAttribute('class', 'cardActor');

  const posterUrl = credit.posterPath ? posterPrefix + credit.posterPath : POSTER_PLACEHOLDER;
  cardActor.setAttribute('style',
    `background: url(${posterUrl}); background-size: cover; background-position: center;`);

  function showInfoActor(evt) {
  evt.currentTarget.classList.add('showInfoActor');
} // showInfoActor()

function hideInfoActor(evt) {
  evt.currentTarget.classList.remove('showInfoActor');
} // hideInfoActor()

  const info = document.createElement('div');
  info.setAttribute('class', 'hideInfoActor');
  cardActor.addEventListener('mouseenter', () => info.classList.add('showInfoActor'));
  cardActor.addEventListener('mouseleave', () => info.classList.remove('showInfoActor'));

  const title = document.createElement('h2');
  const year = credit.releaseDate ? credit.releaseDate.substr(0, 4) : '';
  title.textContent = credit.title + (year ? ` (${year})` : '');
  info.appendChild(title);

  const meta = document.createElement('p');
  meta.className = 'cardMeta';
  meta.innerHTML =
    `<span class="voteTag">\u2605 ${credit.voteAverage ? credit.voteAverage.toFixed(1) : '\u2014'}</span>` + `<span class="timeTag">\u2026</span>` +
    `<span class="dateTag">${credit.releaseDate ? credit.releaseDate.substr(0, 4) : 'TBA'}</span>`;
  info.appendChild(meta);

  fetchRuntimeForCard(credit.id, meta);
  info.appendChild(buildOverviewElement(credit.overview, MAX_DESC_CHARS));

  const viewBtn = document.createElement('button');
  viewBtn.setAttribute('value', credit.id);
  viewBtn.textContent = 'see more...';
  viewBtn.addEventListener('click', getMovie);
  info.appendChild(viewBtn);

  cardActor.appendChild(info);
  return cardActor;
} // buildFilmographyCard()
// #endregion

// #region Photo Gallery
let galleryPhotos = []; // full-size URLs for the currently loaded actor

/**
 * Builds the thumbnail grid and wires the main photo to open it.
 */
function preparePhotoGallery(profiles) {
  galleryPhotos = profiles.map(p => originalPrefix + p.file_path);

  const galleryGridEl = document.querySelector('#photoGalleryGrid');
  galleryGridEl.innerHTML = '';
  profiles.forEach((profile, index) => {
    const thumb = document.createElement('img');
    thumb.src = 'https://media.themoviedb.org/t/p/w300' + profile.file_path;
    thumb.alt = 'Photo ' + (index + 1);
    thumb.addEventListener('click', () => showPhotoDetail(index));
    galleryGridEl.appendChild(thumb);
  });

  const photoEl = document.querySelector('#actorPhoto');
  photoEl.style.cursor = galleryPhotos.length > 0 ? 'pointer' : 'default';
  photoEl.onclick = () => {
    if (galleryPhotos.length > 0) openPhotoGallery();
  };
} // preparePhotoGallery()

function openPhotoGallery() {
  document.querySelector('#photoGallery').classList.add('isOpen');
} // openPhotoGallery()

function closePhotoGallery() {
  document.querySelector('#photoGallery').classList.remove('isOpen');
  backToGalleryGrid();
} // closePhotoGallery()

function showPhotoDetail(index) {
  document.querySelector('#photoGalleryDetailImg').src = galleryPhotos[index];
  document.querySelector('#photoGallery').classList.add('showDetail');
} // showPhotoDetail()

function backToGalleryGrid() {
  document.querySelector('#photoGallery').classList.remove('showDetail');
} // backToGalleryGrid()
// #endregion