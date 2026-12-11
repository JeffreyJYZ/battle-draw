//! The one setting the reference persists: the mute flag.
//!
//! What the bundle does, exactly. It keeps the flag in `localStorage` under the key
//! `battle-draw:muted` as the string `"1"` (muted) or `"0"` (unmuted) — the key
//! `C` at `c3e6031.pretty.js:7780`. It reads once, in the audio constructor before
//! the master gain is set: `this.muted = "1" === localStorage.getItem(C)`
//! (`:7880`, then `:7913` sets gain `0` or `0.8` from it). It writes on each toggle,
//! `localStorage.setItem(C, this.muted ? "1" : "0")` inside `try {} catch {}`
//! (`:7983-7986`). The comparison is `=== "1"`, so absent, `"0"`, or any other value
//! is unmuted; a storage that throws is unmuted too, never an error.
//!
//! What the framework offers. Rune ships `rune::prefs::Prefs` (re-exported from
//! `rune-core`), a settings store that is JSON in the platform config directory:
//! `~/Library/Application Support/<id>/prefs.json` on macOS, `%APPDATA%\<id>` on
//! Windows, `$XDG_CONFIG_HOME/<id>` elsewhere. It matches every requirement here:
//! a whole-file atomic rewrite through a temp file and a rename on each `set`, so a
//! crash leaves the old or the new file; a file that does not parse is moved to
//! `prefs.json.bad` and the store starts empty; `get::<T>` returns `None` when the
//! value is another type, so a corrupt or foreign value reads as unset; `open` finds
//! a missing file and merely reports no values; `RUNE_PREFS_DIR` and `RUNE_DIRS_ROOT`
//! isolate a run, and `Prefs::memory()` keeps settings off disk for a headless app or
//! a test. Those are requirements 1 and 3 exactly, so the framework store is used
//! rather than a hand-rolled file.
//!
//! Reads happen once at startup and writes only on a toggle, which is what keeps the
//! "no file I/O in the frame loop" rule.

use rune::prefs::Prefs;
use std::cell::Cell;

use crate::app::AppState;
use crate::audio::Engine;

/// The app's config directory name, and the key the reference stores the flag under.
pub const APP_ID: &str = "battle-draw";
pub const KEY: &str = "battle-draw:muted";

#[cfg(test)]
std::thread_local! {
    /// Whether this thread has opened the real settings file, so a test can prove it did not.
    static OPENED_DEFAULT: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread opened the user's real settings file. Tests only.
#[cfg(test)]
pub fn opened_default_path() -> bool {
    OPENED_DEFAULT.with(Cell::get)
}

/// Forgets an earlier open on this thread, so one test's witness is its own.
#[cfg(test)]
pub fn reset_opened_default_path() {
    OPENED_DEFAULT.with(|opened| opened.set(false));
}

/// The mute flag and the store behind it. `writes` counts store attempts, which is how
/// a test proves the frame loop never persists anything.
#[derive(Debug)]
pub struct MutePref {
    prefs: Prefs,
    writes: Cell<u64>,
}

impl MutePref {
    /// The real settings file for this app.
    pub fn open() -> Self {
        #[cfg(test)]
        OPENED_DEFAULT.with(|opened| opened.set(true));
        Self::wrap(Prefs::open(APP_ID))
    }

    /// Settings kept in this file, which need not exist yet. Used by the tests, which drive
    /// the real launch path against a temp file instead of the user's own settings.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn at(path: impl Into<std::path::PathBuf>) -> Self {
        Self::wrap(Prefs::at(path))
    }

    /// Settings that never touch a file: the headless app and tests.
    pub fn memory() -> Self {
        Self::wrap(Prefs::memory())
    }

    fn wrap(prefs: Prefs) -> Self {
        Self {
            prefs,
            writes: Cell::new(0),
        }
    }

    /// The stored flag. `"1"` is muted; absent, `"0"`, another type or a file that
    /// would not parse are all unmuted — the reference's `=== "1"` (`:7880`).
    pub fn muted(&self) -> bool {
        self.prefs.get::<String>(KEY).as_deref() == Some("1")
    }

    /// Persist the flag once, in the reference's on-disk shape (`:7985`). A write error
    /// leaves the in-memory run correct, as the bundle's `catch {}` does.
    pub fn store(&mut self, muted: bool) {
        self.writes.set(self.writes.get() + 1);
        let _ = self.prefs.set(KEY, if muted { "1" } else { "0" });
    }

    /// Store attempts since this value was opened.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn writes(&self) -> u64 {
        self.writes.get()
    }

    /// Whether changes reach a file at all.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_persistent(&self) -> bool {
        self.prefs.is_persistent()
    }
}

impl AppState {
    /// Launch with the real settings file and an output device driven by argv.
    pub fn new() -> Self {
        Self::launch(MutePref::open(), false)
    }

    /// The demo and any headless path build with the device off: `--no-audio` behaviour
    /// without reading argv, so a test binary or CI never opens an output device. A
    /// headless app keeps its mute flag in memory, so it never reads or writes a file.
    pub fn headless() -> Self {
        Self::launch(MutePref::memory(), true)
    }

    /// A start-up value for a test: the real launch path with a pref it can inspect.
    #[cfg(test)]
    pub fn for_test(mute_pref: MutePref) -> Self {
        Self::launch(mute_pref, true)
    }

    /// The mute flag is read here, before the engine is built, so a muted session opens
    /// muted and the engine's first render is silent — the reference's constructor read
    /// (`c3e6031.pretty.js:7880`) that feeds `master.gain.value` at `:7913`.
    /// `headless` is set for a demo or test build, which takes no output device.
    fn launch(mute_pref: MutePref, headless: bool) -> Self {
        let muted = mute_pref.muted();
        let audio = if headless {
            Engine::new_muted(false, muted)
        } else {
            Engine::from_args_muted(muted)
        };
        Self {
            screen: crate::types::Screen::Editor,
            editor: crate::editor::EditorFields::new(),
            battle: None,
            outcome: None,
            report: None,
            clock: crate::sim::clock::Clock::new(),
            last_time: None,
            paused: false,
            muted,
            seed: 1,
            ticks: 0,
            audio_error: audio.audio_error().map(str::to_string),
            audio,
            mute_pref,
            team_applied: false,
        }
    }
}

#[cfg(test)]
#[path = "prefs_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "prefs_store_tests.rs"]
mod store_tests;
