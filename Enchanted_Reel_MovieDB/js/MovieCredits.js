/* ============================================================
   MovieCredits.js
   ------------------------------------------------------------
   Wrappers around a TMDB "/movie/{id}/credits" response: one
   class per cast member, one per crew member, and a container
   class that builds both lists.
   ============================================================ */

// #region CastMember
class CastMember {
  /**
   * @param {object} data - a single entry from credits.cast.
   */
  constructor(data) {
    this.adult = data.adult;
    this.gender = data.gender;
    this.id = data.id;
    this.knownForDepartment = data.known_for_department;
    this.name = data.name;
    this.originalName = data.original_name;
    this.popularity = data.popularity;
    this.profilePath = data.profile_path;
    this.castId = data.cast_id;
    this.character = data.character;
    this.creditId = data.credit_id;
    this.order = data.order;
  } // constructor
} // class CastMember
// #endregion

// #region CrewMember
class CrewMember {
  /**
   * @param {object} data - a single entry from credits.crew.
   */
  constructor(data) {
    this.adult = data.adult;
    this.gender = data.gender;
    this.id = data.id;
    this.knownForDepartment = data.known_for_department;
    this.name = data.name;
    this.originalName = data.original_name;
    this.popularity = data.popularity;
    this.profilePath = data.profile_path;
    this.creditId = data.credit_id;
    this.department = data.department;
    this.job = data.job;
  } // constructor
} // class CrewMember
// #endregion

// #region MovieCredits
class MovieCredits {
  /**
   * @param {object} data - the JSON body of a TMDB
   *   GET /movie/{movie_id}/credits response.
   */
  constructor(data) {
    this.id = data.id;
    this.cast = [];
    this.crew = [];

    for (let i = 0; i < data.cast.length; i++) {
      this.cast.push(new CastMember(data.cast[i]));
    }

    for (let i = 0; i < data.crew.length; i++) {
      this.crew.push(new CrewMember(data.crew[i]));
    }
  } // constructor
} // class MovieCredits
// #endregion
