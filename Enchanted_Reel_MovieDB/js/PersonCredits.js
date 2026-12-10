/* ============================================================
   PersonCredits.js
   ------------------------------------------------------------
   Wrapper around a TMDB "/person/{id}/movie_credits" response.
   ============================================================ */

// #region PersonMovieCredit
class PersonMovieCredit {
  constructor(data) {
    this.id = data.id;
    this.title = data.title;
    this.character = data.character;
    this.posterPath = data.poster_path;
    this.releaseDate = data.release_date;
    this.voteAverage = data.vote_average;
    this.overview = data.overview;
  } // constructor
} // class PersonMovieCredit
// #endregion

// #region PersonMovieCredits
class PersonMovieCredits {
  constructor(data) {
    this.id = data.id;
    this.cast = data.cast.map(item => new PersonMovieCredit(item));
  } // constructor
} // class PersonMovieCredits
// #endregion