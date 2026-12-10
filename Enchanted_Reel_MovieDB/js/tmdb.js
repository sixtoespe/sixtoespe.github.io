// #region Configuration
const api_key = "1f2f29b4e0c3afdf9b48f630d02c9c95";
const MAX_CAST = 7;                 // how many cast members to render
const MAX_DESC_CHARS = 130;         // card overview truncation length
const WATCHLIST_STORAGE_KEY = 'spellboundWatchlist';

// TMDB image size presets used throughout this file.
const posterPrefix = 'https://media.themoviedb.org/t/p/w300_and_h450_face';
const backdropPrefix = 'https://media.themoviedb.org/t/p/w1920_and_h800_multi_faces';
const profilePrefix = 'https://media.themoviedb.org/t/p/w138_and_h175_face';
const PROFILE_IMG_BASE_URL = 'https://media.themoviedb.org/t/p/w276_and_h350_face';
const originalPrefix = 'https://media.themoviedb.org/t/p/original';
const videoPrefix = 'https://www.youtube.com/embed/';

// Themed fallback assets — used whenever TMDB has no image to give us.
const POSTER_PLACEHOLDER = 'assets/images/poster-placeholder.svg';
const CAST_PLACEHOLDER = 'assets/images/cast-placeholder.svg';

// Shown in place of an empty TMDB overview/synopsis.
const OVERVIEW_FALLBACK_TEXT = 'The scrolls hold no record of this tale yet — its story remains a mystery, waiting to be discovered.';

let movies = [];   // current search results (Movie instances)
let cast = [];     // cast of the currently open movie (CastMember instances)
let currentPanelMovie = null;
const resultsDiv = document.querySelector('#results');
// #endregion

// #region Search
/**
 * Reads the search box, queries TMDB for matching movies, and
 * re-renders the results grid once the response arrives.
 */
function movieSearch() {
  const searchTerm = $('#query').val();

  if(resultsDiv ===null) {
    const redirectUrl = 'index.html?q=' + encodeURIComponent(searchTerm);
    window.location.href = redirectUrl;
    return; }

  fetch('https://api.themoviedb.org/3/search/movie?api_key=' + api_key + '&query=' + searchTerm)
    .then(res => res.json())
    .then((data) => {
      movies.length = 0;
      for (let i = 0; i < data.results.length; i++) {
        movies.push(new Movie(data.results[i]));
      }
      displayResults(); // must run inside the .then 
    })
    .catch(err => console.error(err));

  $('#query').val('');
  $('#query').focus();
} // movieSearch()
/**
 * If we just arrived on index.html via the redirect above, the
 * search term is sitting in the `q` URL parameter — pull it out,
 * drop it in the box, and run the search automatically. No-ops
 * on any page without a #results grid, and on index.html when
 * there's no `q` param (a normal visit).
 */
function runSearchFromUrlIfPresent() {
  if (!resultsDiv) return;
  const params = new URLSearchParams(window.location.search);
  const queryFromUrl = params.get('q');
  if(queryFromUrl) {
    $('#query').val(queryFromUrl);
    movieSearch();
  }
}
runSearchFromUrlIfPresent();
// #endregion

// #region Results Grid
/**
 * Renders `movies` into the results grid as hover-to-reveal cards.
 */
function displayResults() {
  resultsDiv.textContent = ""; // clear previous results before rendering new ones

  for (let i = 0; i < movies.length; i++) {
    const movie = movies[i];
    resultsDiv.appendChild(buildMovieCard(movie));
  }
} // displayResults()

/*
 * Builds a single poster card with a hover-revealed title,
 * overview, and "see more" button.
 */
  // create a card
function buildMovieCard(movie) {
  const card = document.createElement('div');
  card.setAttribute('class', 'card');

  const posterUrl = movie.posterPath ? posterPrefix + movie.posterPath : POSTER_PLACEHOLDER;
  card.setAttribute('style',
    `background: url(${posterUrl}); background-size: cover; background-position: center;`);
    
    // create an info div
  const info = document.createElement('div');
  info.setAttribute('class', 'hideInfo');
  card.addEventListener('mouseenter', () => info.classList.add('showInfo'));
  card.addEventListener('mouseleave', () => info.classList.remove('showInfo'));
  
  
  // create title h2 + date for the info
  const title = document.createElement('h2');
  let datesubstr = `(${movie.releaseDate.substr(0, 4)})`;
  if (movie.releaseDate !== "" && movie.title !== "") {
    title.textContent = movie.title + ' ' + datesubstr;
  } else if (movie.releaseDate === "" && movie.title !== "") {
    title.textContent = movie.title;
  } else if (movie.releaseDate !== "" && movie.title === "") {
    title.textContent = 'This Title spell failed' + ' ' + datesubstr;
  } else {
    title.textContent = 'This Title spell failed';
  }
  info.appendChild(title);
/**
 * TMDB's search endpoint /movie/{id} endpoint does — so each card's runtime is fetched
 * separately here and patched into its own .timeTag once it
 * arrives, instead of delaying the whole results grid on it.
 */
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
  const infoTag = document.createElement('p');
infoTag.className = 'cardMeta';
infoTag.innerHTML =
  `<span class="voteTag">\u2605 ${movie.voteAverage ? movie.voteAverage.toFixed(1) : '—'}</span>` + `<span class="timeTag">…</span>` + `<span class="dateTag">${movie.releaseDate ? movie.releaseDate.substr(0, 4) : 'TBA'}</span>`;
info.appendChild(infoTag);

fetchRuntimeForCard(movie.id, infoTag); // fills in the "…" once TMDB responds

// setting the desc to 130 chars
  info.appendChild(buildOverviewElement(movie.overview, MAX_DESC_CHARS));
  const viewBtn = document.createElement('button');
  viewBtn.setAttribute('value', movie.id);
  viewBtn.textContent = 'see more...';
  viewBtn.addEventListener('click', getMovie);
  info.appendChild(viewBtn);
  card.appendChild(info);
  return card;
} // buildMovieCard()

/**
 * Builds the <p> used for a card/panel synopsis. Falls back to
 * OVERVIEW_FALLBACK_TEXT (styled via .overviewFallback) whenever
 * TMDB provides an empty overview, and truncates long overviews
 * to `maxChars` for card display.
 */
function buildOverviewElement(overviewText, maxChars) {
  const desc = document.createElement('p');
  if (!overviewText) {
    desc.innerText = OVERVIEW_FALLBACK_TEXT;
    desc.classList.add('overviewFallback');
    return desc;
  }
  if (maxChars && overviewText.length >= maxChars) {
    desc.textContent = overviewText.substr(0, maxChars) + '...';
  } else {
    desc.innerText = overviewText;
  }
  return desc;
} // buildOverviewElement()

function showInfo(evt) {
  evt.currentTarget.classList.add('showInfo');
} // showInfo()

function hideInfo(evt) {
  evt.currentTarget.classList.remove('showInfo');
} // hideInfo()
// #endregion

// #region Movie Detail Panel
/**
 * Fetches full details for the clicked movie, then opens the panel.
 */
function getMovie(evt) {
  const selectedMovieId = evt.currentTarget.value;
  fetch(`https://api.themoviedb.org/3/movie/${selectedMovieId}?api_key=` + api_key + '&language=en-US')
    .then(res => res.json())
    .then((data) => showMovie(new MovieDetails(data)))
    .catch(err => console.error(err));

  // fetch the movie videos
    // https://api.themoviedb.org/3/movie/766507/videos?api_key=d194eb72915bc79fac2eb1a70a71ddd3
      fetch(`https://api.themoviedb.org/3/movie/${selectedMovieId}/videos?api_key=${api_key}`)
    .then(response => response.json())
    .then(data => {
      const movieVideos = new MovieVideos(data);
      console.log(movieVideos);
      console.log(movieVideos.results);
      document.querySelector('#youtubeVid').removeAttribute('src');
      if(movieVideos.results.length > 0) {
        document.querySelector('#youtubeVid').setAttribute('src', `${videoPrefix}${movieVideos.results[0].key}`);
      }
      else {
        // do nothing background image placeholder already locked and loaded!
      }
  });    
} // getMovie()

/**
 * Populates the detail panel for `movie` and reveals it with the
 * circular wipe defined in css/app.css (region 3).
 */
function showMovie(movie) {
  currentPanelMovie = movie; // toggleWatchlist() needs to know what's currently open
  $('#backdrop').attr('style', `background: linear-gradient(rgba(0, 0, 0, .5), rgba(0, 0, 0, 1)), url(${backdropPrefix + movie.backdropPath}); background-size: cover; background-position: center;`);
  $('#poster').attr('src', movie.posterPath ? posterPrefix + movie.posterPath : POSTER_PLACEHOLDER);
  $('#poster').attr('alt', movie.title);

  document.querySelector('#title').textContent = movie.title;
  document.querySelector('#releaseDateRuntime').innerHTML = '<span class="yellow">released:</span> ' + movie.releaseDate + '<span class="yellow"> runtime:</span> ' + movie.runtime + ' mins';
  const overviewEl = document.querySelector('#overview');
  overviewEl.innerHTML = '';
  overviewEl.appendChild(buildOverviewElement(movie.overview, null));
  getCast(movie.id);
  updateWatchlistBtn();
  document.querySelector('#moviePanel').classList.add('isOpen');
} // showMovie()

/**
 * Closes the detail panel (reverses the circular reveal).
 */
function hideMovie() {
  document.querySelector('#moviePanel').classList.remove('isOpen');
} // hideMovie()
// #endregion
 
// #region Cast Row
/**
 * Fetches the cast for `movieId` and renders up to MAX_CAST
 * cast members, substituting CAST_PLACEHOLDER for anyone missing
 * a profile photo so every card is framed identically (see the
 * .castCard img rules in css/app.css region 10).
 */
function getCast(movieId) {
  fetch('https://api.themoviedb.org/3/movie/' + movieId + '/credits?api_key=' + api_key)
    .then(res => res.json())
    .then((data) => {
      const credits = new MovieCredits(data);
      cast.length = 0;
      for (let i = 0; i < credits.cast.length; i++) {
        cast.push(credits.cast[i]);
      }
      renderCastRow(cast);
    })
    .catch(err => console.error(err));
} // getCast()

function renderCastRow(castList) {
  const castContainer = document.querySelector('#castContainer');
  castContainer.innerHTML = ''; // only clear old cast, nothing else

  const numToShow = Math.min(MAX_CAST, castList.length);
  for (let i = 0; i < numToShow; i++) {
    castContainer.appendChild(buildCastCard(castList[i]));
  }
} // renderCastRow()

function buildCastCard(castMember) {
  const castCard = document.createElement('div');
  castCard.setAttribute('class', 'castCard');
  const castImage = document.createElement('img');
  castImage.setAttribute('src', castMember.profilePath ? profilePrefix + castMember.profilePath : CAST_PLACEHOLDER);
  castImage.setAttribute('alt', castMember.name);
  castImage.addEventListener('click', () => {
    window.location.href = 'actor.html?id=' + castMember.id;
  });

  const castName = document.createElement('p');
  castName.innerText = castMember.name;

  castCard.appendChild(castImage);
  castCard.appendChild(castName);
  return castCard;
} // buildCastCard()
// #endregion


// #region Watchlist
// A lightweight "save for later" list, persisted in the browser's
// localStorage. LocalStorage is what lets a movie saved from index.html
// still show up later on watchlist.html.
// Reads the saved list back out of localStorage.
function getWatchlist() {
  const raw = localStorage.getItem(WATCHLIST_STORAGE_KEY);
  return raw ? JSON.parse(raw) : [];
} // getWatchlist()
function formatRunTime(minutes) {
  if (!minutes) return '0h 0m';
  const hours = Math.floor(minutes / 60);
  const mins = minutes % 60;
  return `${hours}h ${mins}m`;
  } //formatRuntime()

// Overwrites the saved list in localStorage with a new array.
function saveWatchlist(list) {
  localStorage.setItem(WATCHLIST_STORAGE_KEY, JSON.stringify(list));
} // saveWatchlist()

// True if a movie with this id is already saved.
function isInWatchlist(id) {
  return getWatchlist().some(m => m.id === id);
} // isInWatchlist()

// Sets #watchlistBtn's color/label to match whether the movie
// currently open in the panel (currentPanelMovie) is saved or not.
// Called both when the panel first opens, and after every toggle.
function updateWatchlistBtn() {
  const btn = document.querySelector('#watchlistBtn');
  if (!btn || !currentPanelMovie) return; // panel not present/open on this page

  if (isInWatchlist(currentPanelMovie.id)) {
    btn.classList.add('saved');
    btn.innerText = '\u2713 In Watchlist'; // checkmark
  }
  else {
    btn.classList.remove('saved');
    btn.innerText = '+ Add to Watchlist';
  }
} // updateWatchlistBtn()

// Wired to #watchlistBtn's onclick. Adds the currently open movie
// to the watchlist if it isn't saved yet, or removes it if it is -
// same button doubles as both "save" and "un-save".
function toggleWatchlist() {
  if (!currentPanelMovie) return;
  let list = getWatchlist();
  const idx = list.findIndex(m => m.id === currentPanelMovie.id);
  if (idx === -1) {
    // not saved yet -> add a lightweight copy of the movie
    list.push({
      id: currentPanelMovie.id,
      title: currentPanelMovie.title,
      posterPath: currentPanelMovie.posterPath,
      releaseDate: currentPanelMovie.releaseDate,
      voteAverage: currentPanelMovie.voteAverage,
      runtime: currentPanelMovie.runtime,
      overview: currentPanelMovie.overview
    });
  }
  else {
    // already saved -> remove it (this is what makes the green
    // button act as an "un-save" toggle too)
    list.splice(idx, 1);
  }
  saveWatchlist(list);
  updateWatchlistBtn();
  updateWatchlistCount();  

  // if we're currently ON watchlist.html, refresh its grid right
  // away so a removal (or addition) shows up without a page reload
  if (document.querySelector('#watchlist')) {
    renderWatchlistPage();
  }
} // toggleWatchlist()

// Removes a specific movie (by id) from the watchlist and
// refreshes the grid. Wired to each card's own "Delete from
// Watchlist" button, so a movie can be removed directly from
// watchlist.html without ever opening its detail panel.
function removeMovieFromWatchlist(movieId) {
  let list = getWatchlist();
  const idx = list.findIndex(m => m.id === movieId);
  if (idx !== -1) {
    list.splice(idx, 1);
    saveWatchlist(list);
  }
  updateWatchlistCount();
  renderWatchlistPage(); // redraw the grid so the deleted card disappears
} // removeMovieFromWatchlist()
function updateWatchlistCount() {
  const countEl = document.querySelector('#watchlistCount');
  if (!countEl) return;
  countEl.innerText = getWatchlist().length;
} // updateWatchlistCount()
// Builds the saved-movies grid on watchlist.html. Reuses the same
// .card markup/hover behavior as the search results (showInfo/
// hideInfo/getMovie), so clicking "see more..." opens the full
// movie panel exactly like it does from a search result.
// Safe to call on any page - does nothing if #watchlist isn't there.
function renderWatchlistPage() {
  const watchlistDiv = document.querySelector('#watchlist');
  if (!watchlistDiv) return;

  const list = getWatchlist();
  watchlistDiv.innerHTML = '';
  if (list.length === 0) {
    let empty = document.createElement('p');
    empty.setAttribute('class', 'emptyMessage');
    empty.innerText = 'Your watchlist spell is empty. Open any magic film\u2019s details and click "Add to Watchlist" to save it here.';
    watchlistDiv.appendChild(empty);
    return;
  }
  for (let i = 0; i < list.length; i++) {
     const item = list[i];
     // wraps a card together with ITS OWN delete button, so the two
    // move as a single unit inside #watchlist's grid (each becomes
    // one grid cell, with the button sitting below its own cardWatchList -
    // without this wrapper, .cardWatchList and the button would each land
    // in separate, unrelated grid cells)
    let wrapper = document.createElement('div');
    wrapper.setAttribute('class', 'watchlistItem');
    
    let cardWatchList = document.createElement('div');
    cardWatchList.setAttribute('class', 'cardWatchList');
    
    const posterUrl = list[i].posterPath ? posterPrefix + list[i].posterPath : POSTER_PLACEHOLDER;
    cardWatchList.setAttribute('style', `background: url(${posterUrl}); background-size: cover; background-position: center;`);
    
    function showInfoWatchList(evt) {
      evt.currentTarget.classList.add('showInfoWatchList');
    } // showInfoWatchList()

    function hideInfoWatchList(evt) {
      evt.currentTarget.classList.remove('showInfoWatchList');
    } // hideInfoWatchList()

    let info = document.createElement('div');
    info.setAttribute('class', 'hideInfoWatchList');
    cardWatchList.addEventListener('mouseenter', () => info.classList.add('showInfoWatchList'));
    cardWatchList.addEventListener('mouseleave', () => info.classList.remove('showInfoWatchList'));
     
    const title = document.createElement('h2');
   let datesubstr = `(${list[i].releaseDate.substr(0, 4)})`;
    if (list[i].releaseDate !== "" && list[i].title !== "") {
      title.textContent = list[i].title + ' ' + datesubstr;
    } else if (list[i].releaseDate === "" && list[i].title !== "") {
      title.textContent = list[i].title;
    } else if (list[i].releaseDate !== "" && list[i].title === "") {
      title.textContent = 'This Title spell failed' + ' ' + datesubstr;
    } else {
      title.textContent = 'This Title spell failed';
    }
   info.appendChild(title);

   const meta = document.createElement('p');
   meta.className = 'cardMeta';
   meta.innerHTML =
    `<span class="voteTag">\u2605 ${item.voteAverage ? item.voteAverage.toFixed(1) : '—'}</span>` + `<span class="timeTag">${formatRunTime(item.runtime)}</span>` +  `<span class="dateTag">${item.releaseDate ? item.releaseDate.substr(0, 4) : 'TBA'}</span>`;
   info.appendChild(meta);
   info.appendChild(buildOverviewElement(item.overview, MAX_DESC_CHARS));
    
    let viewBtn = document.createElement('button');
    viewBtn.setAttribute('value', item.id);
    viewBtn.innerText = 'see more...';
    viewBtn.addEventListener('click', getMovie);
    info.appendChild(viewBtn);
    cardWatchList.appendChild(info);
    wrapper.appendChild(cardWatchList);
    // the delete button - belongs to THIS card specifically, via
    // the closure over `item` (each loop iteration's `item` is a
    // separate binding, since it's declared with const inside the loop)
    let deleteBtn = document.createElement('button');
    deleteBtn.setAttribute('class', 'watchlistDeleteBtn');
    deleteBtn.innerText = 'Delete the magic from Watchlist';
    deleteBtn.addEventListener('click', function () {
      removeMovieFromWatchlist(item.id);
    });
    wrapper.appendChild(deleteBtn);

    watchlistDiv.appendChild(wrapper);

  } // for
} // renderWatchlistPage()

// Runs on every page load. Harmless on pages without a #watchlist
// element (index/about/contact) - renderWatchlistPage() just
// returns immediately in that case.
renderWatchlistPage();
updateWatchlistCount();
// #endregion Watchlist



