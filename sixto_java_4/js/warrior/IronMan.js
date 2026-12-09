class IronMan extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 80;
        this.bonusHealth = 120;
        this.minStrength = 70;
        this.bonusStrength = 80;
        this.minDexterity = 90;
        this.bonusDexterity = 80;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Iron Man");
        this.setCatchphrase("I am Iron Man.");
        this.setArt("iron");
        this.setTagline("Fast tech genius");
    } // constructor
} // class
