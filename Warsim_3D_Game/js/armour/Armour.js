// parent of every armour (like Armour.java)
class Armour {
    constructor() {
        this.protectionAmount = 0;
        this.dexterityCost = 0;
        this.type = '';
        this.art = '';
        this.tagline = '';
    } // constructor

    getProtectionAmount() { return this.protectionAmount; }
    getDexterityCost() { return this.dexterityCost; }
    getType() { return this.type; }
    getArt() { return this.art; }
    getTagline() { return this.tagline; }

    damageReduction(damage) {
        let finalDamage = 0;
        if (damage > 0) {
            finalDamage = damage - Math.floor(this.protectionAmount / 10);
        }
        return finalDamage;
    } // damageReduction()

    setProtectionAmount(protectionAmount) {
        // armour can wear down to 0 but never go negative
        this.protectionAmount = protectionAmount < 0 ? 0 : protectionAmount;
    }
    setDexterityCost(dexterityCost) { this.dexterityCost = dexterityCost; }
    setType(type) { this.type = type; }
    setArt(art) { this.art = art; }
    setTagline(tagline) { this.tagline = tagline; }

    // polymorphic: every armour wears down in its own way
    setArmourEffectiveness(damage) {
        throw new Error('setArmourEffectiveness() must be written in the child class');
    }
} // class
