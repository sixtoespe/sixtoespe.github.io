class TacticalKevlar extends Armour {
    constructor() {
        super();
        this.setProtectionAmount(40);
        this.setDexterityCost(5);
        this.setType("Tactical Kevlar");
        this.setArt("kevlar");
        this.setTagline("Very light");
    } // constructor

    setArmourEffectiveness(damage) {
        this.setProtectionAmount(this.protectionAmount - (1 + Math.floor(damage / 12)));
    } // setArmourEffectiveness()
} // class
