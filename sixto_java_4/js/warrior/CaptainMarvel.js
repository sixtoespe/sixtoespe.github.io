class CaptainMarvel extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 90;
        this.bonusHealth = 180;
        this.minStrength = 85;
        this.bonusStrength = 110;
        this.minDexterity = 70;
        this.bonusDexterity = 70;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Captain Marvel");
        this.setCatchphrase("Higher, further, faster.");
        this.setArt("marvel");
        this.setTagline("Cosmic power");
    } // constructor
} // class
