class Thor extends Warrior {
    constructor() {
        super(); // required and must be first
        this.minHealth = 100;
        this.bonusHealth = 200;
        this.minStrength = 90;
        this.bonusStrength = 120;
        this.minDexterity = 40;
        this.bonusDexterity = 50;

        this.setHealth(this.minHealth + randNum.nextInt(this.bonusHealth));
        this.setStrength(this.minStrength + randNum.nextInt(this.bonusStrength));
        this.setDexterity(this.minDexterity + randNum.nextInt(this.bonusDexterity));
        this.setType("Thor");
        this.setCatchphrase("I am Thor, son of Odin!");
        this.setArt("thor");
        this.setTagline("God of thunder: strong");
    } // constructor
} // class
