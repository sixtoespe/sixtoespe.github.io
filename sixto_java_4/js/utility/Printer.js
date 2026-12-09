// everything the player SEES (like Printer.java): menus, HUD, battle journal, scenario chips, end screen
class Printer {
    constructor() {
        this.ATK = ['Quick Strike', 'Power Shot', 'Ultimate Move'];
        this.ATK_INFO = ['close-range hit', 'laser / throw', 'heavy close-range'];
    } // constructor

    $(selector) { return document.querySelector(selector); }

    attackName(attackChoice) { return this.ATK[attackChoice - 1]; }

    //===============>>
    //== menus ==>>
    welcome() {
        this.$('#end').hidden = true;
        this.$('#hud').hidden = true;
        this.$('#ctrl').hidden = true;
        this.$('#pick').hidden = false;
        this.$('#previewName').hidden = false;
        this.$('#log').innerHTML = '';
        this.pickReady(false);
        this.log('Welcome, hero! Pick a hero, a weapon and armour. Watch your choice come alive in 3D.', 'm');
    } // welcome()

    // one menu = a row of clickable cards (the card number is the choice)
    menu(box, items, artFn) {
        this.$(box).innerHTML = items.map((item, i) =>
            `<button class="card" data-n="${i + 1}">${artFn(item)}<b>${item.getType()}</b><small>${item.getTagline()}</small></button>`).join('');
    } // menu()

    warriorMenu(heroes) { this.menu('#gh', heroes, h => fig(h.getArt())); }
    weaponMenu(weapons) { this.menu('#gw', weapons, w => wIcon(w.getArt())); }
    armourMenu(armours) { this.menu('#ga', armours, a => aIcon(a.getArt())); }

    markPick(box, card) { // highlights the picked card
        this.$(box).querySelectorAll('.card').forEach(c => c.classList.toggle('on', c === card));
    } // markPick()

    pickReady(ready) {
        this.$('#go').disabled = !ready;
        this.$('#go').textContent = ready ? 'FIGHT!' : 'Pick all three to fight';
    } // pickReady()

    previewName(text) { this.$('#previewName').textContent = text; }

    attackMenu() {
        this.$('#ctrl').innerHTML = this.ATK.map((n, i) =>
            `<button data-c="${i + 1}">${n}<small>${this.ATK_INFO[i]}</small></button>`).join('');
    } // attackMenu()

    setButtons(disabled) {
        this.$('#ctrl').querySelectorAll('button').forEach(b => b.disabled = disabled);
    } // setButtons()

    //===============>>
    //== scenario + sound buttons ==>>
    sceneBar(scenes, current) {
        this.$('#sceneBar').innerHTML = scenes.map((s, i) =>
            `<button class="sceneChip${i === current ? ' on' : ''}" data-i="${i}" title="${s.name}" aria-label="${s.name}">${s.icon}</button>`).join('');
    } // sceneBar()

    markScene(i) {
        this.$('#sceneBar').querySelectorAll('.sceneChip').forEach((c, k) => c.classList.toggle('on', k === i));
    } // markScene()

    soundButtons(soundOn, musicOn) {
        const s = this.$('#soundBtn'), m = this.$('#musicBtn');
        s.setAttribute('aria-pressed', soundOn); s.innerHTML = `${soundOn ? '🔊' : '🔇'} <span>Sound ${soundOn ? 'on' : 'off'}</span>`;
        m.setAttribute('aria-pressed', musicOn); m.innerHTML = `🎵 <span>Music ${musicOn ? 'on' : 'off'}</span>`;
    } // soundButtons()

    //===============>>
    //== battle screens ==>>
    newBattle() {
        this.$('#pick').hidden = true;
        this.$('#previewName').hidden = true;
        this.$('#hud').hidden = false;
        this.$('#ctrl').hidden = false;
        this.$('#log').innerHTML = '';
        this.$('#floats').innerHTML = '';
        this.$('#stage').scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    } // newBattle()

    stats(hero, hWeapon, hArmour, villain, vWeapon, vArmour, hMaxArmour, vMaxArmour) {
        this.card('h', '#hero', hero, hWeapon, hArmour);
        this.card('v', '#villain', villain, vWeapon, vArmour);
        this.bars('h', hero, hArmour, hero.getHealth(), hMaxArmour);
        this.bars('v', villain, vArmour, villain.getHealth(), vMaxArmour);
        this.log(`${hero.getType()} vs ${villain.getType()}! Choose an attack.`, 'm');
    } // stats()

    card(role, box, w, wp, a) { // fighter HUD card: name, bars, stats
        this.$(box).innerHTML = `<div class="nm">${w.getType()}</div>
          <div class="bar"><i id="${role}hp"></i></div><div class="nums" id="${role}hn"></div>
          <div class="bar ar"><i id="${role}ar"></i></div><div class="nums" id="${role}an"></div>
          <div class="chips">${wp.getType()} · ${a.getType()} · STR ${w.getStrength()} · DEX ${w.getDexterity()}</div>`;
    } // card()

    bars(role, w, a, maxHealth, maxArmour) { // health + armour bars
        const pct = w.getHealth() / maxHealth;
        const hp = this.$(`#${role}hp`);
        hp.style.width = (pct * 100) + '%';
        hp.className = pct > 0.5 ? '' : pct > 0.25 ? 'mid' : 'low';
        this.$(`#${role}hn`).textContent = `Health ${w.getHealth()} / ${maxHealth}`;
        this.$(`#${role}ar`).style.width = (a.getProtectionAmount() / maxArmour * 100) + '%';
        this.$(`#${role}an`).textContent = `Armour ${a.getProtectionAmount()} / ${maxArmour}`;
    } // bars()

    turnStats(hero, hArmour, hMaxHealth, hMaxArmour, villain, vArmour, vMaxHealth, vMaxArmour) {
        this.bars('h', hero, hArmour, hMaxHealth, hMaxArmour);
        this.bars('v', villain, vArmour, vMaxHealth, vMaxArmour);
    } // turnStats()

    roundHeader(round) { this.$('#rd').textContent = round; }

    turnHeader(name, isHero) {
        this.$('#turn').textContent = isHero ? `${name}: your move` : `${name} is attacking...`;
    } // turnHeader()

    log(text, cls) {
        const l = this.$('#log');
        l.insertAdjacentHTML('beforeend', `<p class="${cls}">${text}</p>`);
        l.scrollTop = l.scrollHeight;
    } // log()

    attackAnnounce(attacker, weapon, attackChoice, isHero) {
        this.log(`${attacker} attacks with ${weapon}: ${this.attackName(attackChoice)}!`, isHero ? 'h' : 'v');
    } // attackAnnounce()

    // floating number above the DEFENDER's head (pos = 0..1 of the stage)
    pop(pos, text, miss) {
        const el = document.createElement('div');
        el.className = 'float' + (miss ? ' miss' : '');
        el.textContent = text;
        el.style.left = (pos.x * 100) + '%';
        el.style.top = (pos.y * 100) + '%';
        this.$('#floats').appendChild(el);
        setTimeout(() => el.remove(), 1400);
    } // pop()

    hitResult(armourType, rawDamage, dealt) {
        this.log(`HIT! ${armourType} absorbed ${rawDamage - dealt}. Damage dealt: ${dealt}`, 'm');
        this.flash();
        if (dealt >= 100) { // big hit shakes the arena
            this.$('#stage').classList.add('shake');
            setTimeout(() => this.$('#stage').classList.remove('shake'), 450);
        }
    } // hitResult()

    missResult(defender) {
        this.log(`MISS! ${defender} dodges the attack. No damage!`, 'm');
    } // missResult()

    armourDamaged(defender, armourType, before, after) {
        this.log(`${defender}'s ${armourType} was damaged! (${before} → ${after})`, 'a');
    } // armourDamaged()

    flash() {
        const f = this.$('#flash');
        f.classList.remove('on'); void f.offsetWidth; f.classList.add('on');
    } // flash()

    //===============>>
    //== end of game ==>>
    thankYou(winner, hero, villain) {
        const won = winner === 'Hero';
        const w = won ? hero : villain;
        this.log(won ? 'VICTORY!' : 'DEFEAT...', 'r');
        this.$('#end').innerHTML = `<h2 class="${won ? 'win' : 'lose'}">${won ? 'VICTORY!' : 'DEFEAT'}</h2>
          <p>${w.getType()} defeated ${won ? villain.getType() : hero.getType()}!<br><i>"${w.getCatchphrase()}"</i></p>
          <div><button id="again">Play again</button><button id="quit" class="quit">Quit</button><small>You will get a brand new background. You can also pick a scenario at the top.</small></div>`;
        this.$('#end').hidden = false;
    } // thankYou()

    // the quit screen: a thank-you message with a way back in
    goodbye(winner, hero, villain) {
        this.$('#end').hidden = true;
        this.$('#bye').innerHTML = `<h2>Thanks for playing!</h2>
          <p>${winner === 'Hero' ? hero.getType() + ' saved the day.' : 'Next time the heroes will win.'}</p>
          <p>Marvel Warsim 3D</p>`;
        this.$('#bye').hidden = false;
    } // goodbye()
} // class
