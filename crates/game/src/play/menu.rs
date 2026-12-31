//! What the menu does to the game. The simulation stands still while it is open, and never knows
//! about it or about a setting.

use super::*;
use crate::menu::{Entry, LEVELS, Shown, Wish};

/// Seconds from one opening of the menu to the next. More than three flashes in a second could
/// harm somebody.
const OPENINGS_APART: f64 = 0.4;

impl Game {
    /// Lets the menu wait for the player before the first tick.
    pub fn open_menu_at_start(&mut self) {
        self.show_menu(true);
    }

    pub fn has_menu(&self) -> bool {
        self.menu.is_some()
    }

    /// Whether the player has chosen to quit.
    pub fn wants_to_quit(&self) -> bool {
        self.quit
    }

    pub(super) fn open_menu(&mut self) {
        if self.menu_waits <= 0.0 {
            self.message = None;
            self.show_menu(false);
        }
    }

    fn show_menu(&mut self, at_start: bool) {
        self.menu = Some(Menu::new(at_start));
        self.menu_waits = OPENINGS_APART;
        self.drag = false;
        self.help = false;
    }

    /// Goes back to the level. A pause of the player's own stays.
    pub(super) fn close_menu(&mut self) {
        if self.menu.take().is_some() {
            self.enter_waits = true;
        }
    }

    /// Width and height of the whole picture.
    fn picture_size(&self) -> [i32; 2] {
        let [w, h] = self.camera.size;
        [w, h + self.camera.strip.layout(w).height()]
    }

    pub(super) fn point_in_menu(&mut self) {
        let size = self.picture_size();
        if !self.help
            && let (Some(menu), Some(place)) = (&mut self.menu, self.pointer)
        {
            menu.hover(place, size);
        }
    }

    pub(super) fn click_in_menu(&mut self, place: [i32; 2], size: [i32; 2]) {
        let Some(menu) = &mut self.menu else { return };
        let page = menu.page();
        let wish = menu.click(place, size);
        self.fulfil(page, wish);
    }

    /// A key while the menu is open. Whatever could act in the level does nothing.
    pub(super) fn command_in_menu(&mut self, command: Command) {
        let size = self.picture_size();
        let Some(menu) = &mut self.menu else { return };
        let page = menu.page();
        match command {
            Command::Colourway => self.change(Setting::Colours, 1),
            Command::Cycling => self.change(Setting::Cycling, 1),
            Command::Sound => self.change(Setting::Sound, 1),
            Command::Music => self.switch_music(),
            Command::Screen => self.change(Setting::Screen, 1),
            Command::Help => self.help = !self.help,
            Command::Leave if self.help => self.help = false,
            Command::Leave => {
                if menu.back() {
                    self.message = None;
                } else if !menu.is_at_start() {
                    self.close_menu();
                }
            }
            Command::Arrow([_, down]) if down != 0 && !self.help => menu.step(down, size),
            Command::Arrow([right, _]) if !self.help => {
                let wish = menu.change(right);
                self.fulfil(page, wish);
            }
            Command::Use if !self.help => {
                let wish = menu.enter();
                self.fulfil(page, wish);
            }
            Command::Press(_)
            | Command::Use
            | Command::Pause
            | Command::Choose { .. }
            | Command::Save
            | Command::Open
            | Command::Arrow(_) => {}
        }
    }

    /// Does what the player wants. `page` was open before.
    fn fulfil(&mut self, page: crate::menu::Page, wish: Option<Wish>) {
        if wish.is_some() || self.menu.as_ref().is_some_and(|menu| menu.page() != page) {
            self.message = None;
        }
        let entry = match wish {
            None => return,
            Some(Wish::Change(setting, way)) => return self.change(setting, way),
            Some(Wish::Use(entry)) => entry,
        };
        match entry {
            Entry::Play | Entry::Return => self.close_menu(),
            Entry::Restart => {
                self.close_menu();
                self.press(Button::Reset);
            }
            Entry::Level(i) => self.begin(Wanted::Level((LEVELS[i].level)())),
            Entry::Controls => self.help = true,
            Entry::Save => self.save(),
            Entry::Newest => self.open_newest(),
            Entry::Quit => self.quit = true,
            // The menu does these itself.
            Entry::Levels | Entry::Options | Entry::Back | Entry::Set(_) => {}
        }
    }

    pub(super) fn paint_menu(&self, to: &mut Image) {
        let Some(menu) = &self.menu else { return };
        let offer = LEVELS.iter().find(|offer| offer.name == self.level.name);
        let message = self.message.as_ref();
        let shown = Shown {
            level: offer.map_or(self.level.name, |offer| offer.title),
            open: self.level.name,
            settings: &self.settings,
            no_device: self.no_device,
            colours: self.library.colourway_name(self.settings.colourway),
            message: message.map(|message| (message.sign, message.text.as_str())),
        };
        menu.draw(to, &self.library, &shown);
    }

    // ── Settings ────────────────────────────────────────────────────────

    /// Uses the settings of an earlier session, and keeps the changes of this one.
    pub fn keep_settings(&mut self, store: Store, less_motion: bool) {
        let saved = &store.saved;
        let named = |name: &String| {
            let mut all = 0..self.library.colourways();
            all.find(|i| self.library.colourway_name(*i) == name)
        };
        let normal = Settings::default();
        self.settings = Settings {
            sound: saved.sound.unwrap_or(normal.sound),
            music: saved.music.unwrap_or(normal.music),
            effects: saved.effects.unwrap_or(normal.effects),
            full_screen: saved.full_screen.unwrap_or(normal.full_screen),
            // The system's wish wins over an old choice, but it is not the player's.
            cycling: !less_motion && saved.moving_colours.unwrap_or(normal.cycling),
            colourway: saved.colours.as_ref().and_then(named).unwrap_or(0),
            less_motion,
        };
        if self.settings.music > 0 {
            self.last_music = self.settings.music;
        }
        self.store = Some(store);
    }

    /// Adds a text to the message, for what the player has to know at the start.
    pub fn add_message(&mut self, text: &str) {
        let text = match &self.message {
            Some(before) => format!("{} {text}", before.text),
            None => text.into(),
        };
        self.say(Sign::Refused, &text);
    }

    /// The player changes a setting to its next value, or to the one before it with -1.
    pub(super) fn change(&mut self, setting: Setting, way: i32) {
        let mut to = self.settings.clone();
        let volume = |step: u8| (i32::from(step) + way).clamp(0, i32::from(MAX_VOLUME)) as u8;
        match setting {
            Setting::Sound => to.sound = !to.sound,
            Setting::Music => to.music = volume(to.music),
            Setting::Effects => to.effects = volume(to.effects),
            Setting::Screen => to.full_screen = !to.full_screen,
            Setting::Cycling => to.cycling = !to.cycling,
            Setting::Colours => {
                let count = self.library.colourways() as i32;
                to.colourway = (to.colourway as i32 + way).rem_euclid(count) as usize;
            }
        }
        self.apply(setting, to);
    }

    pub(super) fn switch_music(&mut self) {
        let mut to = self.settings.clone();
        to.music = if to.music > 0 { 0 } else { self.last_music };
        self.apply(Setting::Music, to);
    }

    fn apply(&mut self, setting: Setting, to: Settings) {
        if self.settings == to {
            return;
        }
        self.settings = to;
        let now = &self.settings;
        if now.music > 0 {
            self.last_music = now.music;
        }
        // A page shows the value itself.
        let said = match setting {
            _ if self.menu.is_some() => None,
            Setting::Sound if now.sound => Some("Sound: on.".to_owned()),
            Setting::Sound => Some("Sound: off.".into()),
            Setting::Music if now.music == 0 => Some("Music: off.".into()),
            Setting::Music if now.sound => Some(format!("Music: {}.", now.music)),
            Setting::Music => Some(format!("Music: {}, but the sound is off.", now.music)),
            _ => None,
        };
        let now_on = now.sound;
        if setting == Setting::Effects {
            // One sample, so that the new volume can be judged.
            self.effects.add(Effect::Skill);
        }
        let kept = self.keep(setting);
        let said = if setting == Setting::Sound && now_on && self.untold && kept.is_ok() {
            self.untold = false;
            Some(NO_DEVICE.into())
        } else {
            said
        };
        match (said, kept) {
            (said, Err(error)) => {
                let said = said.map_or(String::new(), |said| said + " ");
                let text = format!("{said}Setting not saved: {}", reason(&error));
                self.say(Sign::Refused, &text);
            }
            (Some(said), Ok(())) => self.say(Sign::None, &said),
            (None, Ok(())) => {}
        }
    }

    /// Writes a setting that the player has changed.
    fn keep(&mut self, setting: Setting) -> std::io::Result<()> {
        let Some(store) = &mut self.store else {
            return Ok(());
        };
        let (now, saved) = (&self.settings, &mut store.saved);
        match setting {
            Setting::Sound => saved.sound = Some(now.sound),
            Setting::Music => saved.music = Some(now.music),
            Setting::Effects => saved.effects = Some(now.effects),
            Setting::Screen => saved.full_screen = Some(now.full_screen),
            Setting::Cycling => saved.moving_colours = Some(now.cycling),
            Setting::Colours => {
                let name = self.library.colourway_name(now.colourway);
                saved.colours = Some(name.to_owned());
            }
        }
        store.write()
    }
}
