class WebShooters extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(40);
        this.setDexterityCost(5);
        this.setType("Web Shooters");
        this.setArt("web");
        this.setTagline("Light: very accurate");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        const hitChance = 44; // just to start!
        const roll = randNum.nextInt(100) + 1; // 1 - 100
        const finalHitChance =
            hitChance + (this.dexterityCost - Math.floor(player.getDexterity() / 10))
            + Math.floor(armour.getDexterityCost() / 10) + (attackChoice * 2);

        if (roll >= finalHitChance) {
            damage = this.baseDamage + Math.floor(player.getStrength() / 14) + randNum.nextInt(5);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()
} // class
