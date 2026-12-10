# Marvel Warsim 3D - Formatting & Naming Guide

How the code in this project is written, with snippets to copy. Follow these rules when you add or change anything so every file looks the same.

---

## 1. Quick reference

| Thing | Style | Example |
|---|---|---|
| JS class | `PascalCase` | `CaptainAmerica`, `AudioManager` |
| JS class file | same as the class | `CaptainAmerica.js` |
| Method / variable | `camelCase` | `takeTurn`, `heroMaxHealth` |
| Constant (JS) | `UPPER_SNAKE_CASE` | `CRIT_DAMAGE`, `ENGINE_WASM_B64` |
| Global lookup tables | `UPPER_CASE` | `SCENES`, `THEMES`, `EV` |
| Getter / setter | `getX()` / `setX()` | `getHealth()`, `setHealth(80)` |
| HTML id | `camelCase` | `#sceneBar`, `#roundBanner` |
| CSS class | `camelCase` | `.hudCard`, `.sceneChip`, `.mistBand` |
| CSS colour | 3-letter hex | `#ec6`, `#124` |
| Rust function / variable | `snake_case` | `start_attack`, `draw_fighter` |
| Rust constant / static | `UPPER_SNAKE_CASE` | `HX`, `ATK_T`, `P_LEAN` |
| Rust file | `snake_case.rs` | `game.rs`, `rig.rs` |
| Folder | `lowercase`, one word | `warrior`, `weapon`, `armour` |
| Asset file | `kebab-case` | `logo-mark.svg` |
| Art key (menu picture) | one short `lowercase` word | `"mjol"`, `"storm"`, `"asgard"` |
| Zip | `PascalCase_Name.zip` | `MarvelWarsim_3D.zip` |
| Indentation | 4 spaces in classes/Printer, 2 spaces in engine/audio/scene files and CSS | |

---

## 2. JavaScript

### 2.1 Class layout

Fields, then `constructor`, then methods. Close each constructor and method with a comment that repeats its name, like the Java code does.

```js
class Mjolnir extends Weapon {
    constructor() {
        super();                       // required and must be first
        this.setBaseDamage(140);
        this.setDexterityCost(25);
        this.setType("Mjolnir");
        this.setArt("mjol");
        this.setTagline("Heavy: huge damage");
    } // constructor

    strike(player, armour, attackChoice) {
        let damage = 0;
        // ...
        return damage;
    } // strike()
} // class
```

Rules:
- `super()` is always the first line of a child constructor.
- End every method with `} // methodName()` and every constructor with `} // constructor`.
- End the class with `} // class`.
- One class per file; the file name equals the class name.

### 2.2 Inheritance & composition

Warriors, weapons and armour share a parent class. Children only set their own numbers and override what is different.

```js
class Hulkbuster extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 75;
        this.setProtectionAmount(100);
        this.setDexterityCost(30);
        this.setType("Hulkbuster Armour");
    } // constructor

    setArmourEffectiveness(damage) {
        // each armour wears down in its own way (polymorphism)
    } // setArmourEffectiveness()
} // class
```

A fighter is built from three objects (composition):

```js
this.hero    = new CaptainAmerica();   // warrior
this.hWeapon = new VibraniumShield();  // weapon
this.hArmour = new NanoSuit();         // armour
```

Prefix rule: `h` = hero, `v` = villain (`hWeapon`, `vArmour`).

### 2.3 Getters and setters

Fields are used through `get` / `set` methods, not by touching the field from outside.

```js
setHealth(health) { this.health = health; }   // good
getHealth() { return this.health; }

hero.takeHealth(damage);                      // good
hero.health -= damage;                        // avoid
```

### 2.4 Constants

Fixed numbers get a name in `UPPER_SNAKE_CASE`, and a short comment.

```js
this.CRIT_DAMAGE = 75;                        // extra damage on a critical hit

const EV = { SWING: 1, FIRE: 2, HIT: 3, MISS: 4, DONE: 5 };   // engine event codes
```

### 2.5 Comments and regions

Use region markers for big files so the sections fold in the editor, and `//====` banners inside `Battle.js` for the game phases.

```js
// #region Setup
constructor(canvas) { /* ... */ }
// #endregion

//====================>>
//== Main Game Loop ==>>
```

Doc comments (`/** ... */`) go on methods whose job is not obvious from the name:

```js
/** Copies only the pixel rows the engine changed into the canvas. */
blit() { /* ... */ }
```

### 2.6 Separation of jobs

| File | Job |
|---|---|
| `Battle.js` | game rules and flow, never builds HTML |
| `Printer.js` | everything the player sees (HTML, journal, bars) |
| `Validator.js` | checks input |
| `Engine3D.js` | talks to WebAssembly |
| `AudioManager.js` | all sound |
| `SceneBackground.js` | backdrop only |
| `Settings.js` | saved options (localStorage), no HTML |
| `GameMenu.js` | the Esc menu: builds and runs its own panels |

The shared objects at the top of `Battle.js`:

```js
const ink  = new Printer();      // like Printer.java
const vlad = new Validator();    // like the Validator class
```

### 2.7 Input validation

Every menu choice is validated before use. `0` means "not valid".

```js
const attackChoice = vlad.val(choice, this.minChoice, this.maxChoice);
if (attackChoice === 0 || this.busy || this.gameOver) return;
```

### 2.8 Async turns

Register the waiters first, then start the animation, then `await`.

```js
const impact = this.engine.next([EV.HIT, EV.MISS], dSlot);
const done   = this.engine.next([EV.DONE], aSlot);
this.engine.attack(aSlot, attackChoice === 2 ? 1 : 0, hit, damage);
await impact;    // the weapon reaches the target
// ...apply damage, update bars...
await done;      // the attacker is back in place
```

---

## 3. HTML

- `lowercase` tags, double quotes, 2-space indent.
- ids are `camelCase`; use `class` for anything repeated.
- Scripts load in the same order as the Java packages: utility, warrior, weapon, armour, then the engine files, then `Battle.js`.

```html
<header id="topBar">
  <a id="logo" href="index.html" title="home"><img src="assets/svg/logo-mark.svg" alt="Marvel Warsim emblem"></a>
  <div id="toolbar">
    <button id="soundBtn" class="toolBtn" aria-pressed="true">🔊 <span>Sound on</span></button>
  </div>
</header>
```

- Buttons that act on a toggle use `aria-pressed`.
- Pictures always have `alt` text.

---

## 4. CSS

### 4.1 Numbered regions

```css
/* #region 5. Stage & HUD */
#stage { position: relative; width: 100%; aspect-ratio: 16 / 9; }
/* #endregion */
```

| # | Region |
|---|---|
| 1 | Reset (no variables, just plain hex) |
| 2 | Page background (scenario) |
| 3 | Top bar |
| 4 | Layout |
| 5 | Stage & HUD |
| 6 | Pick menus |
| 7 | Controls |
| 8 | Journal |
| 9 | End screen |
| 10 | Footer & responsive |
| 11 | Goodbye screen |
| 12 | Game menu (Esc) |

### 4.2 Colours: hex only, 3 letters

No `:root` colour variables, no `rgba()`, no named colours. Use `#rgb`; add a 4th digit only for see-through colours.

```css
body        { color: #eec; background: #101; }
.hudCard    { background: #1020; border: 2px solid #ca2; }   /* #rgba = with transparency */
.bar i.low  { background: #f55; }
```

Palette used in the project:

| Name | Hex |
|---|---|
| ink (page) | `#101` |
| gold | `#ec6` |
| gold dark | `#ca2` |
| cream | `#eec` |
| red | `#b12` |
| cyan | `#6ef` |
| green | `#4d8` |

### 4.3 Scenario colours

Each background has its own block, selected by `data-scene`, written in plain hex:

```css
#sceneBg[data-scene="forest"] { background: linear-gradient(to bottom, #010 0%, #021 55%, #143 100%); }
#sceneBg[data-scene="forest"] .ember { background: #7fb; box-shadow: 0 0 6px 2px #7fb; }
```

### 4.4 Property order and style

Position/layout first, then box, then text, then colour, then effects.

```css
.hudCard {
  position: absolute; top: 10px; width: 34%;
  padding: 6px 10px 7px;
  font-family: "Cinzel", serif;
  background: #1020; border: 2px solid #ca2; border-radius: 10px;
}
```

- `kebab-case` is only used for CSS properties; class names stay `camelCase`.
- One rule per line for short rules, one property per line for long ones.
- Animations are named in `camelCase` (`floatUp`, `driftMist`) and placed right after the rule that uses them.
- Always keep the `prefers-reduced-motion` block at the end.

---

## 5. Rust (WebAssembly engine)

### 5.1 Names

```rust
const HX: f32 = 2.9;                       // distance of each fighter from the centre
pub static mut ATK_T: [f32; 2] = [-1.0; 2];  // attack timer per fighter

#[no_mangle]
pub extern "C" fn start_attack(slot: i32, kind: i32, hit: i32, dmg: i32) { /* ... */ }

fn draw_fighter(s: usize, x: f32, y: f32, z: f32, yaw: f32, near_side: f32) { /* ... */ }
```

- Functions and variables: `snake_case`.
- Statics and constants: `UPPER_SNAKE_CASE`.
- Functions called from JavaScript: `#[no_mangle] pub extern "C"`, and the JS wrapper in `Engine3D.js` uses the camelCase version (`start_attack` -> `attack()`).
- Slot `0` = hero, slot `1` = villain, everywhere.

### 5.2 Event codes must match the JavaScript

```rust
// event codes: 1 swing, 2 fire, 3 hit, 4 miss, 5 attack done, 6 dead, 7 thunder,
//              8 step, 9 victory, 10 clang, 11 return
fn ev(code: i32, slot: usize, val: i32) { /* ... */ }
```

```js
const EV = { SWING: 1, FIRE: 2, HIT: 3, MISS: 4, DONE: 5, DEAD: 6, THUNDER: 7,
             STEP: 8, VICTORY: 9, CLANG: 10, RETURN: 11 };
```

Change both together.

### 5.3 Engine limits (no_core build)

The offline build has no standard library, so write simple Rust:

```rust
let mut k = 0;
while k < n {            // use while loops: no for, no iterators
    // ...
    k += 1;
}
```

No `Option`, no derive, free functions and `static mut` arrays instead.

### 5.4 Files

| File | Holds |
|---|---|
| `math.rs` | sin, sqrt, random, matrix stack |
| `mesh.rs` | shapes (sphere, cylinder, ...) |
| `raster.rs` | triangle drawing and lighting |
| `rig.rs` | characters, armour, weapon models (3D shapes) |
| `lib.rs` | lists the other files (`mod ...`) |
| `game.rs` | animation, attacks, effects, exported API |
| `lang.rs` | language shim for the offline build |

---

## 6. Files & folders

### 6.1 Project tree

```text
MarvelWarsim_3D/
├── index.html                 the only page; loads every script
├── README.md                  what the project is + how to run it
├── STYLE_GUIDE.md             this file
├── css/
│   └── app.css                all styles, numbered regions
├── js/
│   ├── Battle.js              game rules + flow (loaded last)
│   ├── utility/               Art.js  Printer.js  Random.js  Validator.js
│   ├── warrior/               Warrior.js (parent) + one file per character
│   ├── weapon/                Weapon.js (parent) + one file per weapon
│   ├── armour/                Armour.js (parent) + one file per armour
│   ├── engine/                Engine3D.js  wasmData.js
│   ├── menu/                  Settings.js  GameMenu.js
│   ├── audio/                 AudioManager.js
│   └── scene/                 SceneBackground.js
├── assets/
│   └── svg/                   logo-mark.svg  favicon.svg
├── wasm/
│   └── engine.wasm            compiled engine
└── rust/
    ├── Cargo.toml
    ├── build_cargo.sh         normal build (has internet)
    ├── build_sandbox.sh       offline build (no std library)
    └── src/                   lib.rs math.rs mesh.rs raster.rs rig.rs game.rs lang.rs
```

### 6.2 Where does a new file go?

| I am adding... | Folder | File name |
|---|---|---|
| a hero or villain | `js/warrior/` | `PascalCase.js` (`BlackPanther.js`) |
| a weapon | `js/weapon/` | `PascalCase.js` (`Stormbreaker.js`) |
| an armour | `js/armour/` | `PascalCase.js` (`KineticHabit.js`) |
| a helper (printing, input, random, art) | `js/utility/` | `PascalCase.js` |
| menu or settings code | `js/menu/` | `PascalCase.js` |
| music or sound code | `js/audio/` | `PascalCase.js` |
| a picture | `assets/svg/` | `kebab-case.svg` |
| a Rust source file | `rust/src/` | `snake_case.rs` + add `mod name;` in `lib.rs` |

### 6.3 File rules

- One class per file, and the file name is the class name (`class IronMan` -> `IronMan.js`).
- Parent classes (`Warrior`, `Weapon`, `Armour`) load before their children in `index.html`.
- Folder names are lowercase and singular-ish (`weapon`, not `Weapons`), like Java package names.
- Assets: `kebab-case` (`logo-mark.svg`); no spaces.
- `wasmData.js` is generated (the wasm as base64). Never edit it by hand; rebuild it after every Rust change.
- After changing anything in `rust/src/`, also copy the new `engine.wasm` to `wasm/`.
- Deliverable zips: `PascalCase_Name.zip` (`MarvelWarsim_3D.zip`).
- Delivered file names use only letters, digits, spaces and `. _ -`; no `&`, `#` or apostrophes. A single last word may stay in parentheses (`Report (final).xlsx`).
- Never put generated files (`target/`, `node_modules/`, screenshots) in the zip.

Script order in `index.html` (parents first):

```html
<script src="js/utility/Random.js"></script>
<script src="js/warrior/Warrior.js"></script>
<script src="js/warrior/CaptainAmerica.js"></script>
<!-- ...other warriors... -->
<script src="js/weapon/Weapon.js"></script>
<script src="js/weapon/VibraniumShield.js"></script>
<script src="js/armour/Armour.js"></script>
<script src="js/armour/NanoSuit.js"></script>
<script src="js/engine/wasmData.js"></script>
<script src="js/engine/Engine3D.js"></script>
<script src="js/menu/Settings.js"></script>
<script src="js/menu/GameMenu.js"></script>
<script src="js/Battle.js"></script>   <!-- always last -->
```

---

## 7. Adding content (recipes)

The game has **16 characters (8 heroes + 8 villains), 9 weapons and 8 armours**. The goal is about half as many weapons and armours as characters; the Iron Man Suit is a bonus weapon.

### 7.1 Id tables (JavaScript and Rust must agree)

| Kind | Ids (engine) |
|---|---|
| Heroes | `0` Captain America, `1` Hulk, `2` Spider-Man, `6` Iron Man, `7` Thor, `8` Black Panther, `9` Doctor Strange, `10` Captain Marvel |
| Villains | `3` Red Skull, `4` Thanos, `5` Loki, `11` Ultron, `12` Hela, `13` Green Goblin, `14` Killmonger, `15` Venom |
| Weapons | `0` shield, `1` gauntlet, `2` Mjolnir, `3` claws, `4` Stormbreaker, `5` staff, `6` web shooters, `7` spear, `8` Iron Man Suit (four-bolt laser volley) |
| Armours | `0` Nano Suit, `1` Vibranium Weave, `2` Hulkbuster, `3` Asgardian Plate, `4` Kinetic Habit, `5` Tactical Kevlar, `6` Sorcerer's Mantle, `7` Adamantium Plating |

The menu position is **not** the engine id for characters. `Battle.js` keeps the lists side by side:

```js
static HEROES     = [CaptainAmerica, Hulk, SpiderMan, IronMan, Thor, BlackPanther, DoctorStrange, CaptainMarvel];
static HERO_IDS   = [0, 1, 2, 6, 7, 8, 9, 10];     // same order as HEROES
static WEAPONS    = [VibraniumShield, RepulsorGauntlet, Mjolnir, /* ... */];   // index = engine id
static ARMOURS    = [NanoSuit, VibraniumWeave, Hulkbuster, /* ... */];         // index = engine id
```

### 7.2 New weapon

1. `js/weapon/Stormbreaker.js` (class name = file name):

```js
class Stormbreaker extends Weapon {
    constructor() {
        super();
        this.setBaseDamage(150);
        this.setDexterityCost(28);
        this.setType("Stormbreaker");          // shown to the player
        this.setArt("storm");                  // key in WSVG (Art.js)
        this.setTagline("Heaviest: crushing axe");
    } // constructor

    strike(player, armour, attackChoice) { /* hit roll + damage, same shape as Mjolnir */ } // strike()
} // class
```

2. `Art.js`: add `storm:'<svg shapes>'` to `WSVG`.
3. `index.html`: one `<script>` line after `Weapon.js`.
4. `Battle.js`: add the class to the end of `WEAPONS`.
5. Rust: add the 3D model in `rig.rs` (`axe_model()`) and use the id in the held-weapon `if w == ...` chain.

### 7.3 New armour

```js
class KineticHabit extends Armour {
    constructor() {
        super();
        this.CRIT_DAMAGE = 40;
        this.setProtectionAmount(65);
        this.setDexterityCost(12);
        this.setType("Kinetic Habit");
        this.setArt("kinetic");                // key in ASVG (Art.js)
        this.setTagline("Absorbs energy");
    } // constructor

    setArmourEffectiveness(damage) { /* wears down its own way */ } // setArmourEffectiveness()
} // class
```

Same steps as a weapon, but the Rust part is in `plate_n()` / `ar_*()` helpers in `rig.rs`. Add the class to the end of `ARMOURS`.

### 7.4 New character

1. `js/warrior/Ultron.js` extends `Warrior` (min + bonus health / strength / dexterity, type, catchphrase, art key, tagline).
2. `Art.js`: add an entry to `D` (skin, suit, legs, boots, head).
3. `AudioManager.js`: add a theme to `THEMES` (the array index is the engine id).
4. `Battle.js`: add the class to `HEROES` or `VILLAINS` and its engine id to `HERO_IDS` or `VILLAIN_IDS`.
5. Rust `rig.rs`: one more row in `PALT`, and one value in `SCALE`, `BULK`, `METAL`, plus the `head()` branch.
6. `index.html`: script line.

### 7.5 After any Rust change

```text
sh rust/build_sandbox.sh        # offline build -> wasm/engine.wasm
```

then re-embed the wasm into `js/engine/wasmData.js` and test in the browser (pick every card, finish a battle, press Play again and Quit).

---

## 8. Git

```text
feat: add 8 weapons and 8 armours
fix: floor flashed white after a hit
style: colours are 3-letter hex
docs: add README
```

One short line, lowercase type, then what changed. Do not commit `target/`, screenshots or zips.

---

## 9. Menus & settings (best practice)

- Every menu is a real dialog: `role="dialog"`, `aria-modal="true"`, a heading with an id, and `aria-labelledby`.
- Esc goes back one step; Tab stays inside the menu; the focus returns to the button that opened it.
- Switches use `role="switch"` + `aria-checked`; groups of choices use `role="radiogroup"` / `role="radio"`.
- Risky actions (restart, main menu, quit) ask first, and the safe answer ("No, go back") has the focus.
- Settings are saved in `localStorage` inside `try/catch`, with a default for every value.

```js
this.menu = new GameMenu(this.settings, {
    change: key => this.applySettings(),   // one place applies every setting
    resume: () => this.closeMenu()
});
```
