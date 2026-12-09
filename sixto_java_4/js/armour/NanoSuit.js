class NanoSuit extends Armour {
    constructor() {
        super();
        this.setProtectionAmount(50); // 5
        this.setDexterityCost(10);
        this.setType("Nano Suit");
        this.setArt("nano");
        this.setTagline("Light protection");
    } // constructor

    setArmourEffectiveness(damage) {
        this.setProtectionAmount(this.protectionAmount - (randNum.nextInt(1) + 1 + Math.floor(damage / 10)));
    } // setArmourEffectiveness()
} // class
