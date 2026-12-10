class RepulsorGauntlet extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(75);
        this.setDexterityCost(15);
        this.setType("Repulsor Gauntlet");
        this.setArt("gaunt");
        this.setTagline("Balanced");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 54; // just to start!
        const roll = randNum.nextInt(97) + 1; // 1 - 97
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 10) + randNum.nextInt(15);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
