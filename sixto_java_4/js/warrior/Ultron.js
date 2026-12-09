class Ultron extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 100;
        this.bonusHealth = 200;
        this.minStrength = 80;
        this.bonusStrength = 120;
        this.minDexterity = 50;
        this.bonusDexterity = 60;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Ultron");
        this.setCatchphrase("There are no strings on me.");
        this.setArt("ultron");
        this.setTagline("Relentless machine");
    } // constructor
} // class
