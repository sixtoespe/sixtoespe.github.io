class MysticStaff extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(85);
        this.setDexterityCost(18);
        this.setType("Mystic Staff");
        this.setArt("staff");
        this.setTagline("Magic: strong energy bolt");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 55; // just to start!
        const roll = randNum.nextInt(96) + 1; // 1 - 96
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 9) + randNum.nextInt(15);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
