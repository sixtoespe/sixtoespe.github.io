class Thanos extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 80;
        this.bonusHealth = 200;
        this.minStrength = 75;
        this.bonusStrength = 150;
        this.minDexterity = 50;
        this.bonusDexterity = 100;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Thanos");
        this.setCatchphrase("I am inevitable.");
        this.setArt("thanos");
        this.setTagline("Villain");
    } // constructor
} // class
