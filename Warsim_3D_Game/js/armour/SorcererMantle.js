class SorcererMantle extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 55;
        this.setProtectionAmount(60);
        this.setDexterityCost(8);
        this.setType("Sorcerer's Mantle");
        this.setArt("mantle");
        this.setTagline("Light, magical");
    } // constructor

    setArmourEffectiveness(damage) {
        if (damage >= this.CRIT_DAMAGE) {
            this.setProtectionAmount(this.protectionAmount - (randNum.nextInt(8) + 4)); // 4 - 11
        }
    } // setArmourEffectiveness()
} // class
