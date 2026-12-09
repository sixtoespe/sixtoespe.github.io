class KineticHabit extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 40;
        this.setProtectionAmount(65);
        this.setDexterityCost(12);
        this.setType("Kinetic Habit");
        this.setArt("kinetic");
        this.setTagline("Absorbs energy");
    } // constructor

    setArmourEffectiveness(damage) {
        if (damage >= this.CRIT_DAMAGE) {
            this.setProtectionAmount(this.protectionAmount - (randNum.nextInt(6) + 3)); // 3 - 8
        }
    } // setArmourEffectiveness()
} // class
