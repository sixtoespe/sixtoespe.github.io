class VibraniumSpear extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(95);
        this.setDexterityCost(18);
        this.setType("Vibranium Spear");
        this.setArt("spear");
        this.setTagline("Reach: strong thrust");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 52; // just to start!
        const roll = randNum.nextInt(98) + 1; // 1 - 98
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 10) + randNum.nextInt(12);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
