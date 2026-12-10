class Venom extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 100;
        this.bonusHealth = 200;
        this.minStrength = 90;
        this.bonusStrength = 140;
        this.minDexterity = 70;
        this.bonusDexterity = 80;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Venom");
        this.setCatchphrase("We are Venom.");
        this.setArt("venom");
        this.setTagline("Brutal and strong");
    } // constructor
} // class
