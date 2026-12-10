// parent of every weapon (like Weapon.java)
class Weapon {
    constructor() {
        this.type = '';
        this.art = '';
        this.tagline = '';
        this.baseDamage = 0;
        this.dexterityCost = 0;
    } // constructor

    getType() { return this.type; }
    getArt() { return this.art; }
    getTagline() { return this.tagline; }
    getBaseDamage() { return this.baseDamage; }
    getDexterityCost() { return this.dexterityCost; }

    setType(type) { this.type = type; }
    setArt(art) { this.art = art; }
    setTagline(tagline) { this.tagline = tagline; }
    setBaseDamage(baseDamage) { this.baseDamage = baseDamage; }
    setDexterityCost(dexterityCost) { this.dexterityCost = dexterityCost; }

    // polymorphic: every Marvel weapon strikes in its own way
    strike(player, armour, attackChoice) {
        throw new Error('strike() must be written in the child class');
    } // strike()
} // class
