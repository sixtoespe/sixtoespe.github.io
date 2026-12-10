class Stormbreaker extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(150);
        this.setDexterityCost(28);
        this.setType("Stormbreaker");
        this.setArt("storm");
        this.setTagline("Heaviest: crushing axe");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 60; // just to start!
        const roll = randNum.nextInt(93) + 1; // 1 - 93
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 8) + randNum.nextInt(25);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
