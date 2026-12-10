class VibraniumWeave extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 50;
        this.setProtectionAmount(75); // 7
        this.setDexterityCost(20);
        this.setType("Vibranium Weave");
        this.setArt("weave");
        this.setTagline("Medium protection");
    } // constructor

    setArmourEffectiveness(damage) {
        if (damage >= this.CRIT_DAMAGE) {
            this.setProtectionAmount(this.protectionAmount - (randNum.nextInt(10) + 5)); // 5 - 14
        }
    } // setArmourEffectiveness()
} // class
