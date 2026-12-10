class Loki extends Warrior {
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
        this.setType("Loki");
        this.setCatchphrase("I am burdened with glorious purpose.");
        this.setArt("loki");
        this.setTagline("Villain");
    } // constructor
} // class
