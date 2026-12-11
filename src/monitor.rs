//! The monitor's colour profile (Settings › Interface › Monitor profile), read from the system:
//! pictures are then shown through it (`cms::set_display`), so their colours are right on a
//! wide-gamut screen instead of over-saturated.
//!
//! - Linux / BSD: colord (system D-Bus; GNOME sets the profiles there, on Wayland too), and the
//!   root window's `_ICC_PROFILE` on X11 (set by colour daemons and calibration tools). KDE
//!   Plasma's own colour management on Wayland publishes neither, and applies the profile to the
//!   whole screen itself: nothing is found, which is right.
//! - Windows: the profile of the main display (`GetICMProfileW`).
//! - macOS: the system already shows every window through the display's profile; reading it
//!   here would apply it twice, so nothing is read.
//!
//! The main display's profile is used for every monitor.

use albumcraft_core::cms::DisplayStatus;
use albumcraft_core::library::MonitorProfile;

/// A profile found on the system: its bytes and where it came from (a file, or "X11").
pub struct Found {
    pub icc: Vec<u8>,
    pub from: String,
}

/// What the window shows in Settings: the chosen setting's outcome.
#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    pub display: DisplayStatus,
    /// The file or place the profile came from, when there is one.
    pub from: Option<String>,
    /// Why no profile could be read, when that is worth saying.
    pub problem: Option<String>,
}

/// Read the profile the setting asks for and give it to `cms::set_display`. Blocks (D-Bus, a
/// file): call off the window's thread. `last` is the profile applied before: the same bytes
/// again change nothing (so the pictures need not be made again).
pub fn apply(setting: &MonitorProfile, last: &mut Option<Option<Vec<u8>>>) -> Status {
    let (icc, from, problem) = match setting {
        MonitorProfile::Off => (None, None, None),
        MonitorProfile::File(path) => match std::fs::read(path) {
            Ok(b) => (Some(b), Some(path.clone()), None),
            Err(e) => (None, Some(path.clone()), Some(e.to_string())),
        },
        MonitorProfile::System => match system_profile() {
            Ok(Some(f)) => (Some(f.icc), Some(f.from), None),
            Ok(None) => (None, None, None),
            Err(e) => (None, None, Some(e)),
        },
    };
    let display = if last.as_ref() == Some(&icc) {
        // unchanged: only the status is worked out again
        albumcraft_core::cms::display_status(icc.as_deref())
    } else {
        let s = albumcraft_core::cms::set_display(icc.as_deref());
        *last = Some(icc);
        s
    };
    Status { display, from, problem }
}

/// Whether "the system's profile" means anything AlbumCraft applies on this system.
pub fn system_applies() -> bool {
    !cfg!(target_os = "macos")
}

/// The monitor's profile as the system gives it; None when it gives none.
pub fn system_profile() -> Result<Option<Found>, String> {
    #[cfg(any(target_os = "linux", target_os = "dragonfly", target_os = "freebsd", target_os = "netbsd", target_os = "openbsd"))]
    return unix::profile();
    #[cfg(windows)]
    return windows::profile();
    #[allow(unreachable_code)]
    Ok(None)
}

#[cfg(any(target_os = "linux", target_os = "dragonfly", target_os = "freebsd", target_os = "netbsd", target_os = "openbsd"))]
mod unix {
    use super::Found;

    pub fn profile() -> Result<Option<Found>, String> {
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland");
        // X11's root property is the screen's own on X11; under Wayland, colord is the one to ask
        if !wayland && let Some(icc) = x11() {
            return Ok(Some(Found { icc, from: "X11".into() }));
        }
        match colord() {
            Ok(Some(f)) => Ok(Some(f)),
            Ok(None) => Ok(if wayland { x11().map(|icc| Found { icc, from: "X11".into() }) } else { None }),
            Err(e) => match x11() {
                Some(icc) => Ok(Some(Found { icc, from: "X11".into() })),
                None => Err(e),
            },
        }
    }

    #[cfg(test)]
    pub fn x11_for_test() -> Option<Vec<u8>> {
        x11()
    }

    /// The root window's `_ICC_PROFILE` (the ICC profile's bytes), on the default screen.
    fn x11() -> Option<Vec<u8>> {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
        std::env::var_os("DISPLAY")?;
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        let atom = conn.intern_atom(true, b"_ICC_PROFILE").ok()?.reply().ok()?.atom;
        if atom == x11rb::NONE {
            return None;
        }
        // at most 16 MB (the length is in 32-bit units)
        let reply = conn.get_property(false, root, atom, AtomEnum::ANY, 0, 4 << 20).ok()?.reply().ok()?;
        (reply.format == 8 && reply.value.len() > 128).then_some(reply.value)
    }

    /// The default profile of colord's first display that has one.
    fn colord() -> Result<Option<Found>, String> {
        use zbus::blocking::{Connection, Proxy};
        use zbus::zvariant::OwnedObjectPath;
        const NAME: &str = "org.freedesktop.ColorManager";
        let fail = |e: zbus::Error| format!("colord: {e}");
        let conn = Connection::system().map_err(fail)?;
        let manager = Proxy::new(&conn, NAME, "/org/freedesktop/ColorManager", NAME).map_err(fail)?;
        let devices: Vec<OwnedObjectPath> = match manager.call("GetDevicesByKind", &("display",)) {
            Ok(d) => d,
            // colord not installed: no profile, not a problem
            Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown" => return Ok(None),
            Err(e) => return Err(fail(e)),
        };
        let mut unreadable = None;
        for d in devices {
            let device = Proxy::new(&conn, NAME, d.as_ref(), "org.freedesktop.ColorManager.Device").map_err(fail)?;
            let Ok(profiles) = device.get_property::<Vec<OwnedObjectPath>>("Profiles") else { continue };
            let Some(first) = profiles.first() else { continue };
            let profile = Proxy::new(&conn, NAME, first.as_ref(), "org.freedesktop.ColorManager.Profile").map_err(fail)?;
            let Ok(file) = profile.get_property::<String>("Filename") else { continue };
            // inside a Flatpak the host's system folders are under /run/host when shared
            let host = format!("/run/host{file}");
            match std::fs::read(&file).or_else(|e| std::fs::read(&host).map_err(|_| e)) {
                Ok(icc) => return Ok(Some(Found { icc, from: file })),
                Err(e) => unreadable = Some(format!("{file}: {e}")),
            }
        }
        unreadable.map_or(Ok(None), Err)
    }
}

#[cfg(windows)]
mod windows {
    use super::Found;
    use ::windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC};
    use ::windows::Win32::UI::ColorSystem::GetICMProfileW;
    use ::windows::core::PWSTR;

    /// The main display's profile file, from its device context.
    pub fn profile() -> Result<Option<Found>, String> {
        let mut name = vec![0u16; 1024];
        let mut len = name.len() as u32;
        // SAFETY: the screen's device context is released below; the buffer holds `len`
        // characters, which the call is told.
        let ok = unsafe {
            let hdc = GetDC(None);
            let ok = GetICMProfileW(hdc, &mut len, Some(PWSTR(name.as_mut_ptr()))).as_bool();
            ReleaseDC(None, hdc);
            ok
        };
        if !ok {
            return Ok(None);
        }
        let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        let file = String::from_utf16_lossy(&name[..end]);
        if file.is_empty() {
            return Ok(None);
        }
        let icc = std::fs::read(&file).map_err(|e| format!("{file}: {e}"))?;
        Ok(Some(Found { icc, from: file }))
    }
}

/// The window's side: the last outcome, and the reading under way.
#[derive(Default)]
pub struct MonitorState {
    /// The outcome of the last reading (None until one ends).
    pub status: Option<Status>,
    /// `cms::display_generation` the textures were made with.
    generation: u64,
    /// The reading under way (a thread: D-Bus and files can be slow).
    pending: Option<std::sync::mpsc::Receiver<Status>>,
    /// The profile last applied, shared with the readings (see `apply`).
    last: std::sync::Arc<std::sync::Mutex<Option<Option<Vec<u8>>>>>,
}

impl MonitorState {
    pub fn reading(&self) -> bool {
        self.pending.is_some()
    }
}

impl crate::app::App {
    /// Read the monitor profile the setting asks for again, and use it (off the window's thread).
    pub fn apply_monitor_profile(&mut self) {
        let setting = self.store.monitor_profile.clone();
        let last = self.monitor.last.clone();
        let ctx = self.ctx.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.monitor.pending = Some(rx);
        std::thread::spawn(move || {
            let mut last = last.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let _ = tx.send(apply(&setting, &mut last));
            ctx.request_repaint();
        });
    }

    /// Each frame: take a reading that ended, and make the pictures' textures again when the
    /// profile in use changed.
    pub fn monitor_tick(&mut self) {
        if let Some(rx) = &self.monitor.pending {
            match rx.try_recv() {
                Ok(status) => {
                    self.monitor.status = Some(status);
                    self.monitor.pending = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.monitor.pending = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let now = albumcraft_core::cms::display_generation();
        if now != self.monitor.generation {
            self.monitor.generation = now;
            self.picture_textures_again();
        }
    }

    /// The textures of pictures, made again in the monitor's new colours: thumbnails a few per
    /// frame from the pixels kept (the old ones shown meanwhile), the rest when next drawn.
    /// Import, collage background, signature logo and filmstrip follow when next made.
    fn picture_textures_again(&mut self) {
        let ids: Vec<usize> = self.thumbs.keys().copied().collect();
        self.stale_thumbs.extend(ids);
        for entry in self.big.values_mut() {
            entry.tex = None;
            entry.alt_tex = None;
        }
        self.edit.zoom_tex = None;
        self.edit.zoom_req = None;
        self.look_previews = None;
        self.exif_thumbs.clear();
        self.exif_cache.clear();
        self.face_groups.forget_crops();
        self.ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_gives_a_status() {
        // only settings that convert nothing: other tests of this process draw pictures
        let mut last = None;
        let off = apply(&MonitorProfile::Off, &mut last);
        assert_eq!(off, Status { display: DisplayStatus::Srgb, from: None, problem: None });

        let missing = apply(&MonitorProfile::File("/no/such/profile.icc".into()), &mut last);
        assert_eq!(missing.display, DisplayStatus::Srgb);
        assert!(missing.problem.is_some() && missing.from.as_deref() == Some("/no/such/profile.icc"));

        let path = std::env::temp_dir().join(format!("albumcraft-srgb-{}.icc", std::process::id()));
        std::fs::write(&path, albumcraft_core::cms::srgb_icc()).unwrap();
        let srgb = apply(&MonitorProfile::File(path.to_string_lossy().into()), &mut last);
        let again = apply(&MonitorProfile::File(path.to_string_lossy().into()), &mut last);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(srgb.display, DisplayStatus::SameAsSrgb(_)), "{srgb:?}");
        assert_eq!(again, srgb, "the same profile again gives the same answer");
        assert!(!albumcraft_core::cms::display_converts());
        apply(&MonitorProfile::Off, &mut last);
    }

    /// `cargo test real_x11_profile -- --ignored --nocapture`: a Display P3 profile put on the
    /// X server's root window (this session's, `DISPLAY`) is found, then removed again.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn real_x11_profile() {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, PropMode};
        use x11rb::wrapper::ConnectionExt as _;
        let (conn, screen) = x11rb::connect(None).expect("an X server");
        let root = conn.setup().roots[screen].root;
        let atom = conn.intern_atom(false, b"_ICC_PROFILE").unwrap().reply().unwrap().atom;
        let p3 = craft_cms::Builtin::DisplayP3.profile().to_bytes().to_vec();
        conn.change_property8(PropMode::REPLACE, root, atom, AtomEnum::CARDINAL, &p3).unwrap();
        conn.sync().unwrap();
        let found = unix::x11_for_test();
        conn.delete_property(root, atom).unwrap();
        conn.sync().unwrap();
        assert_eq!(found.as_deref(), Some(p3.as_slice()));
        println!("read {} bytes back", p3.len());
    }

    /// `cargo test real_monitor_profile -- --ignored --nocapture`: what this computer's system
    /// gives (needs a desktop session).
    #[test]
    #[ignore]
    fn real_monitor_profile() {
        match system_profile() {
            Ok(Some(f)) => println!("{} bytes from {}: {:?}", f.icc.len(), f.from, albumcraft_core::cms::display_status(Some(&f.icc))),
            Ok(None) => println!("no profile"),
            Err(e) => println!("error: {e}"),
        }
    }
}
