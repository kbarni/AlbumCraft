//! colord, the colour manager of Linux desktops, over the system D-Bus: the monitors' profiles
//! (monitor.rs) and the printers' (the print screen). CUPS registers each queue's driver profiles
//! there (device `cups-<queue>`, from the PPD's `*cupsICCProfile`), and cups-filters applies the
//! one matching the job from there; GNOME's colour settings add the ones the user assigns.
//! Inside the Flatpak: `--system-talk-name=org.freedesktop.ColorManager`.

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedObjectPath;

const NAME: &str = "org.freedesktop.ColorManager";

fn fail(e: zbus::Error) -> String {
    format!("colord: {e}")
}

fn manager(conn: &Connection) -> Result<Proxy<'_>, String> {
    Proxy::new(conn, NAME, "/org/freedesktop/ColorManager", NAME).map_err(fail)
}

/// colord isn't installed or running (and can't be started): nothing to say, not a problem.
fn absent(e: &zbus::Error) -> bool {
    matches!(e, zbus::Error::MethodError(name, _, _) if matches!(name.as_str(), "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner"))
}

fn profile_proxy<'a>(conn: &'a Connection, path: &'a OwnedObjectPath) -> Result<Proxy<'a>, String> {
    Proxy::new(conn, NAME, path.as_ref(), "org.freedesktop.ColorManager.Profile").map_err(fail)
}

fn device_profiles(conn: &Connection, device: &OwnedObjectPath) -> Result<Vec<OwnedObjectPath>, String> {
    let d = Proxy::new(conn, NAME, device.as_ref(), "org.freedesktop.ColorManager.Device").map_err(fail)?;
    Ok(d.get_property::<Vec<OwnedObjectPath>>("Profiles").unwrap_or_default())
}

/// The default profile of colord's first display that has one: its bytes and file. Ok(None) when
/// colord knows none (or isn't there).
pub fn display_profile() -> Result<Option<(Vec<u8>, String)>, String> {
    let conn = Connection::system().map_err(fail)?;
    let devices: Vec<OwnedObjectPath> = match manager(&conn)?.call("GetDevicesByKind", &("display",)) {
        Ok(d) => d,
        Err(e) if absent(&e) => return Ok(None),
        Err(e) => return Err(fail(e)),
    };
    let mut unreadable = None;
    for d in devices {
        let Some(first) = device_profiles(&conn, &d)?.into_iter().next() else { continue };
        let Ok(file) = profile_proxy(&conn, &first)?.get_property::<String>("Filename") else { continue };
        match read_profile_file(&file) {
            Ok(icc) => return Ok(Some((icc, file))),
            Err(e) => unreadable = Some(format!("{file}: {e}")),
        }
    }
    unreadable.map_or(Ok(None), Err)
}

/// A profile file, also where a Flatpak sees the host's system folders (/run/host, when shared).
fn read_profile_file(file: &str) -> std::io::Result<Vec<u8>> {
    std::fs::read(file).or_else(|e| std::fs::read(format!("/run/host{file}")).map_err(|_| e))
}

/// One of a printer's colour profiles, as colord lists them.
#[derive(Clone, Debug, PartialEq)]
pub struct PrinterProfile {
    /// The name shown ("Glossy Photo Paper"), else the file's name.
    pub title: String,
    /// What it is for: colour model, paper type, resolution ("RGB, Glossy, 300dpi"; a part
    /// left out = any).
    pub qualifier: String,
}

/// The colour profiles of a CUPS queue, the default one first; empty when its driver has none
/// (or colord doesn't know the queue: a printer of another computer's CUPS).
pub fn printer_profiles(queue: &str) -> Result<Vec<PrinterProfile>, String> {
    let conn = Connection::system().map_err(fail)?;
    let device: OwnedObjectPath = match manager(&conn)?.call("FindDeviceById", &(format!("cups-{queue}"),)) {
        Ok(d) => d,
        Err(e) if absent(&e) => return Ok(vec![]),
        Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == "org.freedesktop.ColorManager.NotFound" => return Ok(vec![]),
        Err(e) => return Err(fail(e)),
    };
    let mut out = vec![];
    for p in device_profiles(&conn, &device)? {
        let profile = profile_proxy(&conn, &p)?;
        let file = profile.get_property::<String>("Filename").unwrap_or_default();
        // cupsd makes one without a file per colour model when the PPD names no profile:
        // cups-filters converts nothing with those
        if file.is_empty() {
            continue;
        }
        let title = profile.get_property::<String>("Title").ok().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| file.rsplit('/').next().unwrap_or_default().to_string());
        // `RGB.Glossy.300dpi`, an empty part meaning any: shown as "RGB, Glossy, 300dpi"
        let qualifier = profile.get_property::<String>("Qualifier").unwrap_or_default();
        let qualifier = qualifier.split('.').filter(|q| !q.is_empty() && *q != "*").collect::<Vec<_>>().join(", ");
        out.push(PrinterProfile { title: title.trim().to_string(), qualifier });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    /// `ALBUMCRAFT_PRINTER_QUEUE=<queue> cargo test real_printer_profiles -- --ignored --nocapture`:
    /// the profiles colord gives that CUPS queue.
    #[test]
    #[ignore]
    fn real_printer_profiles() {
        let queue = std::env::var("ALBUMCRAFT_PRINTER_QUEUE").unwrap_or_default();
        println!("{queue}: {:?}", super::printer_profiles(&queue));
    }
}
