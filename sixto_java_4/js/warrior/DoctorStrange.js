class DoctorStrange extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 70;
        this.bonusHealth = 120;
        this.minStrength = 60;
        this.bonusStrength = 80;
        this.minDexterity = 100;
        this.bonusDexterity = 100;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Doctor Strange");
        this.setCatchphrase("I've come to bargain.");
        this.setArt("strange");
        this.setTagline("Master of the mystic arts");
    } // constructor
} // class
