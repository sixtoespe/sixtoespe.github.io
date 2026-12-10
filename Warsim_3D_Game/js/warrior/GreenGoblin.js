class GreenGoblin extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 80;
        this.bonusHealth = 120;
        this.minStrength = 70;
        this.bonusStrength = 90;
        this.minDexterity = 120;
        this.bonusDexterity = 100;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Green Goblin");
        this.setCatchphrase("Let's have some fun!");
        this.setArt("goblin");
        this.setTagline("Fast and unpredictable");
    } // constructor
} // class
