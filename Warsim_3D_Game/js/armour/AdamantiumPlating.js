class AdamantiumPlating extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 90;
        this.setProtectionAmount(120);
        this.setDexterityCost(35);
        this.setType("Adamantium Plating");
        this.setArt("adam");
        this.setTagline("Maximum protection");
    } // constructor

    setArmourEffectiveness(damage) {
        if (damage >= this.CRIT_DAMAGE) {
            this.setProtectionAmount(this.protectionAmount - (randNum.nextInt(12) + 8)); // 8 - 19
        }
    } // setArmourEffectiveness()
} // class
