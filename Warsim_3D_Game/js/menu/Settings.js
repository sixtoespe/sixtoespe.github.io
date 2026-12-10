/** Player settings, saved in the browser (localStorage) so they come back next time. */
class Settings {
    static KEY = 'marvelWarsim3dSettings';
    static DEFAULTS = {
        master: 80,          // 0 - 100 volume sliders
        music: 100,
        sfx: 100,
        soundOn: true,       // master mute
        musicOn: true,
        sfxOn: true,
        shake: true,         // screen shake on big hits
        quality: 'auto',     // auto | high | low
        reduceMotion: false  // turns off the background animations
    };

    constructor() {
        this.data = Object.assign({}, Settings.DEFAULTS);
        this.data.reduceMotion = !!(window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches);
        this.load();
    } // constructor

    /** Reads the saved values. Anything missing or broken falls back to the default. */
    load() {
        try {
            const saved = JSON.parse(localStorage.getItem(Settings.KEY) || '{}');
            Object.keys(Settings.DEFAULTS).forEach(k => {
                if (typeof saved[k] === typeof Settings.DEFAULTS[k]) this.data[k] = saved[k];
            });
            ['master', 'music', 'sfx'].forEach(k => { this.data[k] = Math.max(0, Math.min(100, this.data[k])); });
            if (!['auto', 'high', 'low'].includes(this.data.quality)) this.data.quality = 'auto';
        } catch (e) { /* private mode or blocked storage: just use the defaults */ }
    } // load()

    save() {
        try { localStorage.setItem(Settings.KEY, JSON.stringify(this.data)); } catch (e) { /* ignore */ }
    } // save()

    get(key) { return this.data[key]; } // get()

    set(key, value) {
        this.data[key] = value;
        this.save();
    } // set()

    reset() {
        this.data = Object.assign({}, Settings.DEFAULTS);
        this.save();
    } // reset()
} // class
