class CaptainAmerica extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 80;
        this.bonusHealth = 200;
        this.minStrength = 75;
        this.bonusStrength = 100;
        this.minDexterity = 50;
        this.bonusDexterity = 50;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Captain America");
        this.setCatchphrase("I can do this all day.");
        this.setArt("cap");
        this.setTagline("Balanced super-soldier");
    } // constructor
} // class
