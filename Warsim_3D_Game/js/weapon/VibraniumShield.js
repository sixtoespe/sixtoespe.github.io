class VibraniumShield extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(50);
        this.setDexterityCost(10);
        this.setType("Vibranium Shield");
        this.setArt("shield");
        this.setTagline("Light: easy to land");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 50; // just to start!
        const roll = randNum.nextInt(100) + 1; // 1 - 100
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 12) + randNum.nextInt(5);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
