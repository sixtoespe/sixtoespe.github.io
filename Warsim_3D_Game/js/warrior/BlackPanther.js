class BlackPanther extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 80;
        this.bonusHealth = 120;
        this.minStrength = 70;
        this.bonusStrength = 100;
        this.minDexterity = 130;
        this.bonusDexterity = 120;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Black Panther");
        this.setCatchphrase("Wakanda forever!");
        this.setArt("panther");
        this.setTagline("Agile and precise");
    } // constructor
} // class
