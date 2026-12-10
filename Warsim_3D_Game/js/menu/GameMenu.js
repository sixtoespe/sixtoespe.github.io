/** The pause menu: Resume, Settings, How to play, Restart, Main menu, Quit (with confirmation).
 *  Opens with the Menu button or Esc. Keyboard friendly: Tab is trapped inside, arrows move,
 *  Esc goes back one step, and the focus returns to where it was when the menu closes. */
class GameMenu {
    // #region Setup
    constructor(settings, handlers) {
        this.s = settings;
        this.h = handlers;      // resume, restart, mainMenu, quit, change(key), preview()
        this.root = document.querySelector('#menu');
        this.isOpen = false;
        this.panel = 'main';
        this.opener = null;
        this.pending = '';      // the action waiting for "Yes" on the confirm panel
        this.build();
        this.bind();
        this.sync();
    } // constructor

    slider(key, label) {
        return `<div class="menuRow"><label for="set_${key}">${label}</label>
            <input type="range" id="set_${key}" data-k="${key}" min="0" max="100" step="5">
            <output id="out_${key}" for="set_${key}"></output></div>`;
    } // slider()

    toggle(key, label) {
        return `<div class="menuRow"><span id="lbl_${key}">${label}</span>
            <button type="button" class="sw" role="switch" data-k="${key}" aria-labelledby="lbl_${key}" aria-checked="false"><i></i></button></div>`;
    } // toggle()

    build() {
        this.root.innerHTML = `
        <div class="menuBox" role="document">
          <section class="menuPanel" data-panel="main" aria-labelledby="menuTitle">
            <h2 id="menuTitle">Paused</h2>
            <p class="menuSub" id="menuState"></p>
            <button type="button" class="menuBtn menuPrimary" data-act="resume">Resume</button>
            <button type="button" class="menuBtn" data-act="restart" data-needs="battle">Restart battle</button>
            <button type="button" class="menuBtn" data-act="mainMenu" data-needs="started">Main menu</button>
            <button type="button" class="menuBtn" data-act="settings">Settings</button>
            <button type="button" class="menuBtn" data-act="help">How to play</button>
            <button type="button" class="menuBtn menuDanger" data-act="quit">Quit game</button>
            <p class="menuHint">Press <kbd>Esc</kbd> to resume</p>
          </section>

          <section class="menuPanel" data-panel="settings" aria-labelledby="setTitle" hidden>
            <h2 id="setTitle">Settings</h2>
            <div class="menuGroup"><h3>Audio</h3>
              ${this.slider('master', 'Master volume')}
              ${this.slider('music', 'Music volume')}
              ${this.slider('sfx', 'Effects volume')}
              ${this.toggle('soundOn', 'Sound (all)')}
              ${this.toggle('musicOn', 'Music')}
              ${this.toggle('sfxOn', 'Sound effects')}
            </div>
            <div class="menuGroup"><h3>Display</h3>
              <div class="menuRow"><span id="lbl_quality">Graphics quality</span>
                <div class="seg" role="radiogroup" aria-labelledby="lbl_quality">
                  <button type="button" role="radio" data-q="auto" aria-checked="false">Auto</button>
                  <button type="button" role="radio" data-q="high" aria-checked="false">High</button>
                  <button type="button" role="radio" data-q="low" aria-checked="false">Low</button>
                </div></div>
              ${this.toggle('shake', 'Screen shake')}
              ${this.toggle('reduceMotion', 'Reduce motion')}
              ${this.toggle('fullscreen', 'Fullscreen')}
            </div>
            <div class="menuRow menuButtons">
              <button type="button" class="menuBtn" data-act="reset">Reset to defaults</button>
              <button type="button" class="menuBtn menuPrimary" data-act="back">Back</button>
            </div>
          </section>

          <section class="menuPanel" data-panel="help" aria-labelledby="helpTitle" hidden>
            <h2 id="helpTitle">How to play</h2>
            <ol class="menuList">
              <li>Pick a hero, a weapon and armour, then press <b>FIGHT!</b></li>
              <li>Each round choose <b>Quick Strike</b>, <b>Power Shot</b> or <b>Ultimate Move</b>.</li>
              <li>Heavy armour protects more but makes you slower to hit.</li>
              <li>Reduce the enemy's health to 0 to win.</li>
            </ol>
            <h3 class="menuH3">Keyboard</h3>
            <table class="menuKeys">
              <tr><td><kbd>Esc</kbd></td><td>Open / close this menu, or go back</td></tr>
              <tr><td><kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd></td><td>Quick Strike, Power Shot, Ultimate Move</td></tr>
              <tr><td><kbd>M</kbd></td><td>Sound on / off</td></tr>
              <tr><td><kbd>Tab</kbd></td><td>Move between buttons</td></tr>
              <tr><td><kbd>Enter</kbd> / <kbd>Space</kbd></td><td>Press the selected button</td></tr>
            </table>
            <button type="button" class="menuBtn menuPrimary" data-act="back">Back</button>
          </section>

          <section class="menuPanel" data-panel="confirm" aria-labelledby="confTitle" hidden>
            <h2 id="confTitle">Are you sure?</h2>
            <p class="menuSub" id="confText"></p>
            <button type="button" class="menuBtn menuDanger" data-act="yes">Yes</button>
            <button type="button" class="menuBtn menuPrimary" data-act="no">No, go back</button>
          </section>
        </div>`;
    } // build()

    bind() {
        this.root.addEventListener('click', e => this.onClick(e));
        this.root.addEventListener('input', e => this.onInput(e));
        this.root.addEventListener('change', e => { if (e.target.type === 'range') this.h.preview(); });
        this.root.addEventListener('keydown', e => this.onKey(e));
        document.addEventListener('fullscreenchange', () => this.sync());
    } // bind()
    // #endregion

    // #region Open / close
    /** state = { inBattle, started }  (which buttons make sense right now) */
    open(state) {
        this.opener = document.activeElement;
        this.root.querySelectorAll('[data-needs]').forEach(b => {
            b.hidden = !(b.dataset.needs === 'battle' ? state.inBattle : state.started);
        });
        this.$('#menuState').textContent = state.inBattle ? 'Battle in progress' : state.started ? 'Battle finished' : 'Choose your fighter';
        this.root.hidden = false;
        this.isOpen = true;
        this.show('main');
        this.sync();
    } // open()

    close() {
        this.root.hidden = true;
        this.isOpen = false;
        if (this.opener && this.opener.focus) this.opener.focus();
    } // close()

    /** Shows one panel and moves the focus into it (screen readers read the heading). */
    show(name, focusSel) {
        this.panel = name;
        this.root.querySelectorAll('.menuPanel').forEach(p => { p.hidden = p.dataset.panel !== name; });
        const p = this.root.querySelector(`.menuPanel[data-panel="${name}"]`);
        const target = (focusSel && p.querySelector(focusSel)) || this.focusables(p)[0];
        if (target) target.focus();
    } // show()

    focusables(scope) {
        return [...(scope || this.current()).querySelectorAll('button, input')].filter(el => !el.hidden && !el.closest('[hidden]'));
    } // focusables()

    current() { return this.root.querySelector(`.menuPanel[data-panel="${this.panel}"]`); }

    $(sel) { return this.root.querySelector(sel); }
    // #endregion

    // #region Events
    onClick(e) {
        if (e.target === this.root && this.panel === 'main') { this.h.resume(); return; } // click outside = resume
        const sw = e.target.closest('.sw');
        if (sw) { this.flip(sw.dataset.k); return; }
        const q = e.target.closest('[data-q]');
        if (q) { this.s.set('quality', q.dataset.q); this.sync(); this.h.change('quality'); this.h.preview(); return; }
        const b = e.target.closest('[data-act]');
        if (!b) return;
        const act = b.dataset.act;
        if (act === 'resume') this.h.resume();
        else if (act === 'settings') this.show('settings');
        else if (act === 'help') this.show('help');
        else if (act === 'back') this.back();
        else if (act === 'reset') { this.s.reset(); this.sync(); this.h.change('all'); this.h.preview(); }
        else if (act === 'yes') { const a = this.pending; this.pending = ''; this.h[a](); }
        else if (act === 'no') this.show('main', `[data-act="${this.pending}"]`);
        else this.ask(act); // restart, mainMenu, quit need a confirmation
    } // onClick()

    onInput(e) {
        const el = e.target;
        if (el.type !== 'range') return;
        this.s.set(el.dataset.k, parseInt(el.value, 10));
        this.$(`#out_${el.dataset.k}`).textContent = el.value + '%';
        this.h.change(el.dataset.k);
    } // onInput()

    flip(key) {
        if (key === 'fullscreen') {
            try {
                if (document.fullscreenElement) document.exitFullscreen();
                else document.documentElement.requestFullscreen();
            } catch (e) { /* not allowed here */ }
            return;
        }
        this.s.set(key, !this.s.get(key));
        this.sync();
        this.h.change(key);
        this.h.preview();
    } // flip()

    /** Esc: one step back (confirm -> main, settings -> main, main -> resume). */
    back() {
        if (this.panel === 'main') { this.h.resume(); return; }
        const from = this.panel;
        this.pending = '';
        this.show('main', from === 'settings' ? '[data-act="settings"]' : from === 'help' ? '[data-act="help"]' : '');
    } // back()

    ask(act) {
        const text = {
            restart: 'Restart this battle? The current fight will be lost.',
            mainMenu: 'Go back to the hero menu? The current fight will be lost.',
            quit: 'Quit the game?'
        };
        this.pending = act;
        this.$('#confText').textContent = text[act];
        this.show('confirm', '[data-act="no"]'); // safest choice has the focus
    } // ask()

    onKey(e) {
        if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); this.back(); return; }
        const list = this.focusables();
        const i = list.indexOf(document.activeElement);
        if (e.key === 'Tab' && list.length) { // keep the focus inside the menu
            e.preventDefault();
            list[(i + (e.shiftKey ? -1 : 1) + list.length) % list.length].focus();
        }
        else if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && this.panel !== 'settings' && list.length) {
            e.preventDefault();
            list[(i + (e.key === 'ArrowDown' ? 1 : -1) + list.length) % list.length].focus();
        }
        e.stopPropagation(); // the game's own hotkeys must not react while the menu is open
    } // onKey()
    // #endregion

    // #region Show the current values
    /** Copies the saved settings into every control. */
    sync() {
        ['master', 'music', 'sfx'].forEach(k => {
            const el = this.$(`#set_${k}`);
            el.value = this.s.get(k);
            this.$(`#out_${k}`).textContent = el.value + '%';
        });
        this.root.querySelectorAll('.sw').forEach(sw => {
            const k = sw.dataset.k;
            sw.setAttribute('aria-checked', k === 'fullscreen' ? !!document.fullscreenElement : this.s.get(k));
        });
        this.root.querySelectorAll('[data-q]').forEach(b => b.setAttribute('aria-checked', b.dataset.q === this.s.get('quality')));
    } // sync()
    // #endregion
} // class
