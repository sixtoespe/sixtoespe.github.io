class Mjolnir extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(140);
        this.setDexterityCost(25);
        this.setType("Mjolnir");
        this.setArt("mjol");
        this.setTagline("Heavy: huge damage");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 59; // just to start!
        const roll = randNum.nextInt(94) + 1; // 1 - 94
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 8) + randNum.nextInt(20);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
