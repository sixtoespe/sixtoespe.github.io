// the main game (like Battle.java): setup, the main game loop, and the create helpers
const ink = new Printer();
const vlad = new Validator();

class Battle {
    // hero/villain objects
    static hero; static hWeapon; static hArmour;
    static villain; static vWeapon; static vArmour;

    // vars
    static gameOver = false;
    static isHeroTurn = true;
    static busy = false;
    static epoch = 0;          // goes up when a battle starts over, so old unfinished rounds stop
    static quitting = false;
    static winner = '';
    static round = 0;
    static minChoice = 1;
    static maxChoice = 3;
    static picks = {h: 0, w: 0, a: 0}; // what the player chose in the menus
    static villainPicks = {h: 1, w: 1, a: 1};
    static heroMaxHealth; static heroMaxArmour;
    static villainMaxHealth; static villainMaxArmour;

    // the three choices in every menu
    static HEROES = [CaptainAmerica, Hulk, SpiderMan, IronMan, Thor, BlackPanther, DoctorStrange, CaptainMarvel];
    static VILLAINS = [RedSkull, Thanos, Loki, Ultron, Hela, GreenGoblin, Killmonger, Venom];
    // the 3D engine's character number for every menu choice (0-based position in HEROES / VILLAINS)
    static HERO_IDS = [0, 1, 2, 6, 7, 8, 9, 10];
    static VILLAIN_IDS = [3, 4, 5, 11, 12, 13, 14, 15];
    static WEAPONS = [VibraniumShield, RepulsorGauntlet, Mjolnir, VibraniumClaws, Stormbreaker, MysticStaff, WebShooters, VibraniumSpear, IronManSuit];
    static ARMOURS = [NanoSuit, VibraniumWeave, Hulkbuster, AsgardianPlate, KineticHabit, TacticalKevlar, SorcererMantle, AdamantiumPlating];

    // 3D engine, sound and scenery
    static engine; static audio; static scene;

    static async main() {
        this.audio = new AudioManager();
        this.settings = new Settings();
        this.audio.onChange = (s, m) => { // the top buttons or the M key: keep the saved settings in step
            this.settings.set('soundOn', s); this.settings.set('musicOn', m);
            ink.soundButtons(s, m);
            this.menu.sync();
        };
        this.scene = new SceneBackground(document.querySelector('#sceneBg'));
        this.engine = new Engine3D(document.querySelector('#view'));
        this.engine.onEvent = (code, slot, val) => this.engineSound(code, slot, val);

        this.menu = new GameMenu(this.settings, {
            change: key => this.applySettings(),
            preview: () => { this.audio.unlock(); this.audio.blip(); },
            resume: () => this.closeMenu(),
            restart: () => this.restartBattle(),
            mainMenu: () => this.toMainMenu(),
            quit: () => this.quitFromMenu()
        });
        this.applySettings();

        ink.welcome();
        // menus (the "choose" screens)
        ink.warriorMenu(this.HEROES.map(C => new C()));
        ink.weaponMenu(this.WEAPONS.map(C => new C()));
        ink.armourMenu(this.ARMOURS.map(C => new C()));
        document.querySelector('#year').textContent = new Date().getFullYear();

        // scenery + scenario chips
        const first = Math.floor(Math.random() * SCENES.length);
        ink.sceneBar(SCENES, first);
        this.scene.build(first);
        document.querySelector('#sceneBar').onclick = e => {
            const b = e.target.closest('.sceneChip');
            if (!b) return;
            this.audio.unlock(); this.audio.select();
            this.setScene(parseInt(b.dataset.i, 10));
        };

        // sound buttons (the first click anywhere also unlocks the audio)
        document.querySelector('#soundBtn').onclick = () => this.audio.toggleSound();
        document.querySelector('#musicBtn').onclick = () => this.audio.toggleMusic();
        document.querySelector('#menuBtn').onclick = () => this.openMenu();
        document.addEventListener('keydown', e => this.hotkeys(e));
        document.addEventListener('visibilitychange', () => { // pause the sound when the tab is hidden
            if (document.hidden) this.audio.pause('hidden'); else this.audio.resume('hidden');
        });
        document.addEventListener('pointerdown', () => {
            this.audio.unlock();
            if (!this.gameOver && ink.$('#pick').hidden === false) this.audio.playTheme(this.previewHero());
        }, { once: true });

        // validates the menu choice, then remembers it
        const pick = (box, key) => e => {
            const card = e.target.closest('.card');
            if (!card) return;
            const choice = vlad.val(card.dataset.n, this.minChoice, key === 'h' ? this.HEROES.length : key === 'w' ? this.WEAPONS.length : this.ARMOURS.length);
            if (choice !== 0) {
                this.picks[key] = choice;
                ink.markPick(box, card);
                ink.pickReady(this.picks.h && this.picks.w && this.picks.a);
                this.audio.unlock(); this.audio.select();
                this.preview();
                if (key === 'h') this.audio.playTheme(this.previewHero());
            }
        };
        document.querySelector('#gh').onclick = pick('#gh', 'h');
        document.querySelector('#gw').onclick = pick('#gw', 'w');
        document.querySelector('#ga').onclick = pick('#ga', 'a');
        document.querySelector('#go').onclick = () => this.startBattle();
        document.querySelector('#ctrl').onclick = e => {
            const b = e.target.closest('button');
            if (b) this.playRound(b.dataset.c);
        };
        document.querySelector('#end').onclick = e => {
            if (e.target.id === 'again') this.playAgain();
            if (e.target.id === 'quit') this.quit();
        };

        // start the 3D engine
        try {
            await this.engine.load();
            this.engine.setScene(first);
            this.preview();
            this.engine.start();
            document.querySelector('#loading').hidden = true;
        } catch (err) {
            document.querySelector('#loading').textContent = '3D engine could not start: ' + err.message;
            console.error(err);
        }
    } // main()

    //===============>>
    //== menu preview: your choices shown live in 3D
    static previewHero() { return this.HERO_IDS[(this.picks.h || 1) - 1]; }   // engine id (for music + 3D)

    static preview() {
        const h = this.previewHero(), w = (this.picks.w || 1) - 1, a = (this.picks.a || 1) - 1;
        const pos = (this.picks.h || 1) - 1;
        if (!this.engine.x) return;
        this.engine.setMode(0);
        this.engine.setFighter(0, h, w, a);
        this.engine.setVisible(0, true);
        this.engine.setVisible(1, false);
        const hero = new this.HEROES[pos]();
        ink.previewName(`${hero.getType()} · ${new this.WEAPONS[w]().getType()} · ${new this.ARMOURS[a]().getType()}`);
    } // preview()

    static setScene(i) {
        this.scene.build(i);
        ink.markScene(i);
        if (this.engine.x) this.engine.setScene(i);
    } // setScene()

    //===============>>
    //== sounds triggered by what happens in the 3D world
    static engineSound(code, slot, val) {
        const a = this.audio;
        const weaponOf = s => (s === 0 ? this.hWeapon : this.vWeapon);
        switch (code) {
            case EV.SWING: if (this.busy) { a.swing(!!weaponOf(slot) && ['Mjolnir', 'Stormbreaker'].includes(weaponOf(slot).getType())); } break;
            case EV.FIRE: // val = weapon: 1 gauntlet, 5 staff, 6 web shooters, 8 Iron Man Suit (four bolts) -> laser, otherwise a throw
                if ([1, 5, 6, 8].includes(val)) { a.laser(); if (val === 8) { [70, 140, 210].forEach(ms => setTimeout(() => a.laser(), ms)); } } else { a.throwSound(); }
                break;
            case EV.HIT: a.hit(val); if (slot === 0) a.heroHurt(); else a.villainHurt(); break;
            case EV.MISS: a.miss(); break;
            case EV.THUNDER: a.thunder(); break;
            case EV.CLANG: a.clang(); break;
            default: break;
        }
    } // engineSound()

    //===============>>
    //== start of a battle
    static startBattle() {
        this.resetGame();

        //===== Hero Setup =====>>
        this.createWarrior(this.picks.h);
        this.createWeapon(this.picks.w);
        this.createArmour(this.picks.a);
        this.isHeroTurn = !this.isHeroTurn;

        //===== Villain Setup =====>>
        this.villainPicks = {h: randNum.nextInt(this.VILLAINS.length) + 1, w: randNum.nextInt(this.WEAPONS.length) + 1, a: randNum.nextInt(this.ARMOURS.length) + 1};
        this.createWarrior(this.villainPicks.h);
        this.createWeapon(this.villainPicks.w);
        this.createArmour(this.villainPicks.a);
        this.isHeroTurn = !this.isHeroTurn; // flip back to hero turn before game starts

        // remember the starting values for the bars
        this.heroMaxHealth = this.hero.getHealth();
        this.heroMaxArmour = this.hArmour.getProtectionAmount();
        this.villainMaxHealth = this.villain.getHealth();
        this.villainMaxArmour = this.vArmour.getProtectionAmount();

        // 3D: both fighters step into the arena (hero id 0-2, villain id 3-5)
        this.engine.setMode(1);
        this.engine.setFighter(0, this.HERO_IDS[this.picks.h - 1], this.picks.w - 1, this.picks.a - 1);
        this.engine.setFighter(1, this.VILLAIN_IDS[this.villainPicks.h - 1], this.villainPicks.w - 1, this.villainPicks.a - 1);
        this.engine.setVisible(0, true);
        this.engine.setVisible(1, true);

        // each character has his own battle music
        this.audio.unlock();
        this.audio.playTheme(this.HERO_IDS[this.picks.h - 1]);
        this.audio.sting(this.VILLAIN_IDS[this.villainPicks.h - 1]);

        ink.newBattle();
        ink.stats(this.hero, this.hWeapon, this.hArmour, this.villain, this.vWeapon, this.vArmour,
            this.heroMaxArmour, this.villainMaxArmour);
        ink.roundHeader(1);
        ink.attackMenu();
        ink.turnHeader(this.hero.getType(), true);
    } // startBattle()

    //====================>>
    //== Main Game Loop (one round = hero turn + villain turn)
    static async playRound(choice) {
        const attackChoice = vlad.val(choice, this.minChoice, this.maxChoice); // validates the attack type
        if (attackChoice === 0 || this.busy || this.gameOver) return;
        this.busy = true;
        ink.setButtons(true);
        const epoch = this.epoch; // if the battle is restarted meanwhile, this round just stops

        await this.takeTurn(attackChoice); // hero turn
        if (epoch !== this.epoch) return;
        if (!this.gameOver) {
            await sleep(400);
            if (epoch !== this.epoch) return;
            await this.takeTurn(randNum.nextInt(3) + 1); // villain turn: random attack
            if (epoch !== this.epoch) return;
        }

        if (this.gameOver) {
            await sleep(900);
            if (epoch !== this.epoch) return;
            this.busy = false;
            this.audio.stopMusic();
            if (this.winner === 'Hero') this.audio.victory(); else this.audio.defeat();
            ink.thankYou(this.winner, this.hero, this.villain);
        }
        else {
            this.busy = false;
            ink.setButtons(false);
            ink.turnHeader(this.hero.getType(), true);
        }
    } // playRound()

    static async takeTurn(attackChoice) {
        const isH = this.isHeroTurn;
        const attacker = isH ? this.hero : this.villain;
        const aWeapon = isH ? this.hWeapon : this.vWeapon;
        const aArmour = isH ? this.hArmour : this.vArmour;
        const defender = isH ? this.villain : this.hero;
        const dArmour = isH ? this.vArmour : this.hArmour;
        const aSlot = isH ? 0 : 1, dSlot = isH ? 1 : 0;
        const dMaxArmour = isH ? this.villainMaxArmour : this.heroMaxArmour;
        const epoch = this.epoch;

        if (isH) {
            this.round++;
            ink.roundHeader(this.round);
        }
        ink.turnHeader(attacker.getType(), isH);
        ink.attackAnnounce(attacker.getType(), aWeapon.getType(), attackChoice, isH);
        if (!isH) this.audio.sting(this.VILLAIN_IDS[this.villainPicks.h - 1]);

        // the game rules decide what happens...
        const rawDamage = aWeapon.strike(attacker, aArmour, attackChoice);
        const damage = dArmour.damageReduction(rawDamage); // armour takes some off the damage
        const hit = rawDamage > 0;

        // ...and the 3D engine plays it out (choice 2 = ranged shot / throw, 1 and 3 = close combat)
        const impact = this.engine.next([EV.HIT, EV.MISS], dSlot);
        const done = this.engine.next([EV.DONE], aSlot);
        this.engine.attack(aSlot, attackChoice === 2 ? 1 : 0, hit, hit ? damage : 0);
        if (attackChoice === 3) this.engine.shake(0.35);
        await impact; // <- the moment the weapon reaches the target
        if (epoch !== this.epoch) return;

        if (hit) {
            ink.hitResult(dArmour.getType(), rawDamage, damage);
            ink.pop(this.engine.head(dSlot), '-' + damage, false);
            const armourBefore = dArmour.getProtectionAmount();
            dArmour.setArmourEffectiveness(damage); // calls the polymorphic method in the child
            if (armourBefore !== dArmour.getProtectionAmount()) {
                ink.armourDamaged(defender.getType(), dArmour.getType(), armourBefore, dArmour.getProtectionAmount());
                this.audio.armourBreak();
            }
            this.engine.setArmour(dSlot, dArmour.getProtectionAmount() / dMaxArmour);
            defender.takeHealth(damage);
            if (defender.getHealth() <= 0) {
                this.winner = isH ? 'Hero' : 'Villain';
                this.gameOver = true;
                this.engine.setDead(dSlot);
                this.audio.ko();
            }
        }
        else {
            ink.pop(this.engine.head(dSlot), 'MISS!', true);
            ink.missResult(defender.getType());
        }

        // print turn stats
        ink.turnStats(this.hero, this.hArmour, this.heroMaxHealth, this.heroMaxArmour,
            this.villain, this.vArmour, this.villainMaxHealth, this.villainMaxArmour);
        await done; // <- the attacker walks / recovers back to his place
        if (epoch !== this.epoch) return;
        if (this.gameOver) this.engine.setVictory(aSlot);
        this.isHeroTurn = !this.isHeroTurn;
    } // takeTurn()

    // quit: stop the music, pause the 3D engine and say goodbye
    static quit() {
        this.quitting = true;
        this.audio.stopMusic();
        this.engine.paused = true;
        ink.goodbye(this.winner, this.hero, this.villain);
        // after the goodbye message, leave the game: close the tab if the browser allows it,
        // otherwise go to a blank page (browsers only let a page close itself in some cases)
        setTimeout(() => {
            window.close();
            setTimeout(() => location.replace('about:blank'), 200);
        }, 1500);
    } // quit()

    static playAgain() {
        this.picks = {h: 0, w: 0, a: 0};
        this.scene.buildNew();                 // a brand new background every time
        ink.markScene(this.scene.index);
        this.engine.setScene(this.scene.index);
        ink.welcome();
        ink.warriorMenu(this.HEROES.map(C => new C()));
        ink.weaponMenu(this.WEAPONS.map(C => new C()));
        ink.armourMenu(this.ARMOURS.map(C => new C()));
        this.preview();
        this.audio.playTheme(this.previewHero());
        this.audio.blip();
    } // playAgain()

    //===============>>
    //== pause menu, settings and hotkeys
    static inBattle() { return !ink.$('#hud').hidden && !this.gameOver; }
    static started() { return !ink.$('#hud').hidden; }

    static openMenu() {
        if (this.menu.isOpen || this.quitting) return;
        this.engine.paused = true;
        this.audio.pause('menu');
        this.menu.open({inBattle: this.inBattle(), started: this.started()});
    } // openMenu()

    static closeMenu() {
        this.menu.close();
        if (!this.quitting) this.engine.paused = false;
        this.audio.resume('menu');
    } // closeMenu()

    /** Copies every saved setting to the game (sound, shake, quality, motion). */
    static applySettings() {
        const p = this.settings.data;
        this.audio.applyPrefs(p);
        ink.soundButtons(p.soundOn, p.musicOn);
        this.engine.shakeOn = p.shake;
        this.engine.setQualityMode(p.quality);
        document.body.classList.toggle('noShake', !p.shake);
        document.body.classList.toggle('reduceMotion', p.reduceMotion);
    } // applySettings()

    static restartBattle() {
        this.closeMenu();
        this.engine.clearWaiters();
        this.startBattle(); // same hero, weapon and armour; a new random villain
    } // restartBattle()

    static toMainMenu() {
        this.closeMenu();
        this.engine.clearWaiters();
        this.epoch++;
        this.busy = false;
        this.gameOver = true;
        this.playAgain();
    } // toMainMenu()

    static quitFromMenu() {
        this.menu.close();
        this.audio.resume('menu');
        this.quit();
    } // quitFromMenu()

    /** Keys when the menu is closed: Esc = menu, M = mute, 1 2 3 = attacks. */
    static hotkeys(e) {
        if (this.menu.isOpen || this.quitting || e.ctrlKey || e.altKey || e.metaKey) return;
        if (e.key === 'Escape') { e.preventDefault(); this.openMenu(); }
        else if (e.key === 'm' || e.key === 'M') this.audio.toggleSound();
        else if ((e.key === '1' || e.key === '2' || e.key === '3') && !ink.$('#ctrl').hidden && !this.busy) this.playRound(e.key);
    } // hotkeys()

    // helper methods

    // puts every game variable back to its starting value for a new battle
    static resetGame() {
        this.epoch = (this.epoch || 0) + 1;   // old unfinished rounds notice this and stop
        this.gameOver = false;
        this.isHeroTurn = true;
        this.busy = false;
        this.winner = '';
        this.round = 1;
    } // resetGame()

    static createWarrior(choice) {
        // hero menu: 1-8, villain menu: 1-8 (the list order matches the menu cards)
        if (choice < 1 || choice > this.HEROES.length) return; // oops
        if (this.isHeroTurn) this.hero = new this.HEROES[choice - 1]();
        else this.villain = new this.VILLAINS[choice - 1]();
    } // createWarrior()

    static createWeapon(choice) {
        if (choice < 1 || choice > this.WEAPONS.length) return; // oops
        if (this.isHeroTurn) this.hWeapon = new this.WEAPONS[choice - 1]();
        else this.vWeapon = new this.WEAPONS[choice - 1]();
    } // createWeapon()

    static createArmour(choice) {
        if (choice < 1 || choice > this.ARMOURS.length) return; // oops
        if (this.isHeroTurn) this.hArmour = new this.ARMOURS[choice - 1]();
        else this.vArmour = new this.ARMOURS[choice - 1]();
    } // createArmour()
} // class

Battle.main();
