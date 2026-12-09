class Hulkbuster extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 75;
        this.setProtectionAmount(100); // 10
        this.setDexterityCost(30);
        this.setType("Hulkbuster Armour");
        this.setArt("bust");
        this.setTagline("Heavy protection");
    } // constructor

    setArmourEffectiveness(damage) {
        if (damage >= this.CRIT_DAMAGE) {
            this.setProtectionAmount(this.protectionAmount - (randNum.nextInt(20) + 9)); // 9 - 28
        }
    } // setArmourEffectiveness()
} // class
