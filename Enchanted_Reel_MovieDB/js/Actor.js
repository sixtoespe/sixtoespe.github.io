/* ============================================================
   Actor.js
   ------------------------------------------------------------
   Lightweight wrapper around a TMDB "/person/{id}" response.
   Not yet wired into the UI, but kept ready for a future
   "actor bio" panel (e.g. clicking a cast member's photo).
   ============================================================ */

// #region Actor
class Actor {
  /**
   * @param {object} data - the JSON body of a TMDB
   *   GET /person/{person_id} response.
   */
  constructor(data) {
    this.adult = data.adult;
    this.alsoKnownAs = data.also_known_as;
    this.biography = data.biography;
    this.birthday = data.birthday;
    this.deathday = data.deathday;
    this.gender = data.gender;
    this.homepage = data.homepage;
    this.id = data.id;
    this.imdbId = data.imdb_id;
    this.knownForDepartment = data.known_for_department;
    this.name = data.name;
    this.placeOfBirth = data.place_of_birth;
    this.popularity = data.popularity;
    this.profilePath = data.profile_path;
  } // constructor
} // class Actor
// #endregion
