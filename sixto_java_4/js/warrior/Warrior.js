// parent of every hero AND villain (like Warrior.java)
class Warrior {
    constructor() {
        this.type = '';        // the character's name
        this.catchphrase = ''; // their famous line
        this.art = '';         // which drawing to use
        this.tagline = '';     // short description for the menu
        this.health = 0;
        this.strength = 0;
        this.dexterity = 0;
    } // constructor

    //== getters ==>>
    getHealth() { return this.health < 0 ? 0 : this.health; }
    getType() { return this.type; }
    getCatchphrase() { return this.catchphrase; }
    getArt() { return this.art; }
    getTagline() { return this.tagline; }
    getStrength() { return this.strength; }
    getDexterity() { return this.dexterity; }

    //== setters ==>>
    setHealth(health) { this.health = health; }
    setStrength(strength) { this.strength = strength; }
    setDexterity(dexterity) { this.dexterity = dexterity; }
    setType(type) { this.type = type; }
    setCatchphrase(catchphrase) { this.catchphrase = catchphrase; }
    setArt(art) { this.art = art; }
    setTagline(tagline) { this.tagline = tagline; }

    takeHealth(damageAmount) { this.health -= damageAmount; }
} // class
