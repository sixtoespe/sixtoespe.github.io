# sixto assignment 4
# Marvel Warsim 3D

A turn-based **hero vs villain** battle game with a real-time **3D arena**. The game rules are plain JavaScript classes; the 3D engine is written in **Rust** and compiled to **WebAssembly**. Music and sound effects are generated live in the browser in an 8-bit (NES-style) chiptune style.

> College project (TriOS College), built on the *Warsim* class-code assignments, re-themed to the Marvel universe.

## Features

- **3D fighters** in a software-rendered arena (Rust → WebAssembly): sixteen characters, nine weapons and eight armours, all drawn from 3D shapes with per-pixel lighting and anti-aliasing.
- **Animated combat**: fighters walk, swing, dodge, get knocked back, fall when defeated and celebrate when they win.
- **Weapon effects**: close-range hits, energy beams (Repulsor Gauntlet, Mystic Staff, Web Shooters, and a four-bolt laser volley from the Iron Man Suit), thrown weapons (Shield, Mjolnir, Stormbreaker, Claws, Spear), lightning strikes and shockwaves. Each of the 8 armours is visible on the head, chest, arms and legs, and visibly wears down as it takes damage.
- **Chiptune audio** (Web Audio API): an original theme for each of the sixteen characters, plus hit, miss, victory, defeat, laser, clang, thunder and armour-break sounds. The hero and the villain have different "hurt" sounds.
- **Pause menu** (the ☰ Menu button or the `Esc` key), like a professional game:
  - *Resume*, *Restart battle*, *Main menu*, *Settings*, *How to play* and *Quit game*; restart, main menu and quit ask for confirmation.
  - *Settings*: master / music / effects volume sliders, switches for sound, music and effects, graphics quality (Auto / High / Low), screen shake, reduce motion and fullscreen.
  - Settings are saved in the browser and come back next time; *Reset to defaults* is there too.
  - The game and the sound pause while the menu is open (and the sound also pauses when the browser tab is hidden).
  - Keyboard friendly: `Tab` stays inside the menu, arrow keys move, `Esc` goes back one step.
- **Hotkeys**: `Esc` menu, `M` mute, `1` `2` `3` attacks.
- **Sound and Music buttons** in the top bar for quick switching.
- **5 background scenarios** (Enchanted Castle, Ember Citadel, Mystic Forest, Cosmic Rift, Golden City) in the style of the site header: stars, mist, skyline silhouette, floating lights and embers. The skyline is generated again every time, and *Play again* picks a new one.
- **Battle journal** on the right with every move, hit, miss and armour change.
- **Play again** and **Quit** after every battle.
- Plain CSS with 3-letter hex colours only (one property per line), no build step, no frameworks.

## Run it

No installation and no server needed:

1. Download or clone this repository.
2. Open `index.html` in a modern browser (Chrome, Edge, Firefox or Safari).

The compiled engine is embedded in `js/engine/wasmData.js`, so it also works from `file://`. Click anywhere once to allow audio (browsers block sound before the first click).

## How to play

1. **Pick** a hero, a weapon and armour. Your choice is shown live in 3D and the hero's theme plays.
2. Press **FIGHT!** The villain is chosen at random.
3. Each round, choose an attack:

| Attack | What happens |
|---|---|
| Quick Strike | close-range hit |
| Power Shot | energy beam (Repulsor Gauntlet, Mystic Staff, Web Shooters, and a four-bolt laser volley from the Iron Man Suit) or a throw (all other weapons) |
| Ultimate Move | heavy close-range hit |

4. Reduce the enemy's health to 0 to win. Armour absorbs part of every hit but wears down.

### Characters

| Heroes | Villains |
|---|---|
| Captain America | Red Skull |
| Hulk | Thanos |
| Spider-Man | Loki |
| Iron Man | Ultron |
| Thor | Hela |
| Black Panther | Green Goblin |
| Doctor Strange | Killmonger |
| Captain Marvel | Venom |

### Weapons and armour

| Weapon | Style | | Armour | Protection |
|---|---|---|---|---|
| Vibranium Shield | light, easy to land | | Nano Suit | light |
| Repulsor Gauntlet | balanced, beam | | Vibranium Weave | medium |
| Mjolnir | heavy, lightning | | Hulkbuster | heavy |
| Vibranium Claws | fast slashes | | Asgardian Plate | strong plate |
| Stormbreaker | heaviest, lightning | | Kinetic Habit | absorbs energy |
| Mystic Staff | magic bolt | | Tactical Kevlar | very light |
| Web Shooters | light, very accurate | | Sorcerer's Mantle | light, magical |
| Vibranium Spear | long reach | | Adamantium Plating | maximum |
| Iron Man Suit | multi-laser volley (shoulder pods + chest repulsor) | | | |

Any hero or villain can use any weapon and armour. The villain's choices are random.

### Game rules (from the class code)

- Hit chance = weapon hit chance + (weapon dexterity cost − dexterity / 10) + armour dexterity cost / 10 + attack choice × 2, so **heavier armour makes you slower and easier to miss with**.
- Damage = base damage + strength / divisor + a random bonus.
- The defender's armour reduces damage by protection / 10 and then wears down depending on its type.

## Project structure

```
index.html
README.md
STYLE_GUIDE.md             formatting, naming and folder rules (with code snippets)
css/app.css                numbered regions, hex colours only, one property per line
js/
  Battle.js                main game loop and setup (like Battle.java)
  utility/                 Printer (all display), Validator (input check), Random, Art (menu SVG art)
  warrior/                 Warrior + the sixteen characters
  weapon/                  Weapon + the 9 weapons
  armour/                  Armour + the 8 armours
  engine/Engine3D.js       loads the WebAssembly engine and draws it on the canvas
  engine/wasmData.js       the compiled engine as base64 (so file:// works)
  audio/AudioManager.js    chiptune music and sound effects
  scene/SceneBackground.js backdrop generator for the five scenarios
  menu/                    Settings (saved options) and GameMenu (the Esc menu)
rust/                      source of the 3D engine
wasm/engine.wasm           the compiled engine
assets/svg/                logo and favicon
```

## The Rust / WebAssembly engine

The engine in `rust/src` is a small software renderer: procedural meshes, a matrix stack, triangle rasterizer with a depth buffer, per-pixel lighting, 2x anti-aliasing, glowing beams and particles, and the character rig and animation state machine (`rig.rs`, `game.rs`). JavaScript calls its exports (`set_fighter`, `start_attack`, `tick`, `render`, ...) and receives events (hit, miss, attack finished, ...) that drive the game and the sounds.

It is rendered at 1024 x 576 and drops to lower anti-aliasing automatically on slow computers.

### Rebuilding

The engine was built **offline** without the Rust standard library, using `rust/build_sandbox.sh` (needs `rustc` with `RUSTC_BOOTSTRAP` support and `wasm-ld`). A normal `cargo` build script is included as `rust/build_cargo.sh`; it has **not been tested**, so expect to adjust it.

After building, re-embed the engine:

```bash
python3 -c "import base64;print('const ENGINE_WASM_B64 = \"'+base64.b64encode(open('wasm/engine.wasm','rb').read()).decode()+'\";')" > js/engine/wasmData.js
```

## Code style

Naming, formatting, folder rules and recipes for adding a character, weapon or armour are in [STYLE_GUIDE.md](STYLE_GUIDE.md).

## Notes

- Music and sounds are original compositions made for this project.
- The Google Fonts link in `index.html` needs internet; without it the game falls back to system serif fonts.
- Marvel characters and names belong to their owners; this is a non-commercial school project.
