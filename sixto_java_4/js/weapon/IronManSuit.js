class IronManSuit extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(110);
        this.setDexterityCost(20);
        this.setType("Iron Man Suit");
        this.setArt("suit");
        this.setTagline("Multi-laser volley");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 54; // just to start!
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
