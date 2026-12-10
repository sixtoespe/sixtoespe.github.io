class Hela extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 90;
        this.bonusHealth = 180;
        this.minStrength = 85;
        this.bonusStrength = 120;
        this.minDexterity = 80;
        this.bonusDexterity = 80;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Hela");
        this.setCatchphrase("Kneel before the Goddess of Death!");
        this.setArt("hela");
        this.setTagline("Goddess of death");
    } // constructor
} // class
