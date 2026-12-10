class SpiderMan extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 80;
        this.bonusHealth = 100;
        this.minStrength = 75;
        this.bonusStrength = 100;
        this.minDexterity = 200;
        this.bonusDexterity = 100;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Spider-Man");
        this.setCatchphrase("With great power comes great responsibility.");
        this.setArt("spider");
        this.setTagline("Fast and agile");
    } // constructor
} // class
