class AsgardianPlate extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 65;
        this.setProtectionAmount(90);
        this.setDexterityCost(25);
        this.setType("Asgardian Plate");
        this.setArt("asgard");
        this.setTagline("Strong plate");
    } // constructor

    setArmourEffectiveness(damage) {
        if (damage >= this.CRIT_DAMAGE) {
            this.setProtectionAmount(this.protectionAmount - (randNum.nextInt(10) + 6)); // 6 - 15
        }
    } // setArmourEffectiveness()
} // class
