class VibraniumClaws extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(60);
        this.setDexterityCost(8);
        this.setType("Vibranium Claws");
        this.setArt("claws");
        this.setTagline("Fast: slashes often");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 48; // just to start!
        const roll = randNum.nextInt(100) + 1; // 1 - 100
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 11) + randNum.nextInt(8);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
