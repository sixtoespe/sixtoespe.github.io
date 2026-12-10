class Killmonger extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 80;
        this.bonusHealth = 140;
        this.minStrength = 80;
        this.bonusStrength = 110;
        this.minDexterity = 100;
        this.bonusDexterity = 90;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Killmonger");
        this.setCatchphrase("I'll take the throne!");
        this.setArt("kill");
        this.setTagline("Ruthless fighter");
    } // constructor
} // class
