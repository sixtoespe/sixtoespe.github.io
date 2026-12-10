class RedSkull extends Warrior {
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
        this.setType("Red Skull");
        this.setCatchphrase("Hail Hydra!");
        this.setArt("skull");
        this.setTagline("Villain");
    } // constructor
} // class
