//! Application state, shared helpers, dialogs and the frame loop.

use crate::imaging::{self, EditOp};
use crate::backend::{Library, LocalLibrary};
use crate::library::{self, Album, Done, Flag, Folder, IniFolder, Job, Loaded, Meta, Photo, ScannedFolder, Store};
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::RgbaImage;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

pub use crate::theme::t;

/// One group of the library list: what heads it and its pictures.
pub type Group = (Head, Vec<usize>);

/// What a group of the library list is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Head {
    /// The pictures of a folder (by index), under its header.
    Folder(usize),
    /// An album, a person, Picks: no header.
    Plain,
    /// Pictures found by smart search, best first, under a "Looks like" header.
    LooksLike,
    /// The Timeline's pictures of a month (1…12), under its header.
    Month { year: i32, month: u8 },
    /// The Timeline's pictures whose date is known only to the year.
    YearOnly(i32),
    /// The Timeline's pictures without a usable date, last.
    Undated,
}

impl Head {
    pub fn folder(self) -> Option<usize> {
        match self {
            Head::Folder(fi) => Some(fi),
            _ => None,
        }
    }

    /// A group of the Timeline (in date order already).
    pub fn is_date(self) -> bool {
        matches!(self, Head::Month { .. } | Head::YearOnly(_) | Head::Undated)
    }
}

/// See `App::sidebar_counts`.
pub struct SidebarCounts {
    pub picks: usize,
    /// Pictures of each album that are in the library, by album index.
    pub albums: Vec<usize>,
    pub people: Vec<(String, usize)>,
    /// Folder indexes by year, newest first (this computer's folders).
    pub by_year: Vec<(i32, Vec<usize>)>,
    /// The server's folders (months) by year, newest first.
    pub server_by_year: Vec<(i32, Vec<usize>)>,
    /// Pictures on the server.
    pub server_pictures: usize,
    /// The folders as they are on disk, one tree per library folder.
    pub tree: Vec<crate::folder_tree::Node>,
}

/// The name of a server's folder: its pictures are in one folder per month
/// (`immich://<connection>/<YYYY-MM>`), named as the Timeline names months.
pub fn server_folder_name(path: &str) -> String {
    let last = path.rsplit('/').next().unwrap_or(path);
    // a folder of an external library's files (`immich://…/#Photos/2019/Trip`)
    if path.contains(&format!("/{}", crate::immich::FILES_FOLDER)) {
        return last.trim_start_matches(crate::immich::FILES_FOLDER).to_string();
    }
    // the pictures someone shares with the account (`immich://…/@Ann`)
    if let Some(owner) = last.strip_prefix(crate::immich::SHARED_FOLDER) {
        return crate::i18n::tr!("immich-shared-by", name = owner);
    }
    let month = last.split_once('-').and_then(|(y, m)| Some((y.parse::<i32>().ok()?, m.parse::<u32>().ok()?)));
    match month {
        Some((y, m)) if y > 0 && (1..=12).contains(&m) => crate::timeline::month_title(y, m),
        _ => crate::i18n::tr!("timeline-no-date"),
    }
}

/// Every tag with its number of pictures, most used first (tags_view.rs).
pub type TagCounts = Arc<Vec<(String, usize)>>;

/// What the library list depends on (its cache key).
/// What `App::date_counts` depends on: the library, the dates, the source, the search, the filter
/// without its dates.
type DateCountsKey = (u64, u64, Source, String, Vec<SearchTerm>, Filter);
type ListKey = (u64, u64, Source, String, Vec<SearchTerm>, Filter, library::Sort, u64, (u64, usize), bool, u64);

/// A word chosen from the search suggestions: matches exactly (any letter case), where typed text
/// matches anywhere.
#[derive(Clone, PartialEq, Debug)]
pub enum SearchTerm {
    Tag(String),
    /// A place name set by the user, a city, a region or a country.
    Place(String),
    Person(String),
    /// Pictures like this one (its key), ranked by smart search ("More like this").
    Like(String),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Source {
    Library,
    /// The whole library by month (`timeline.rs`).
    Timeline,
    Album(usize),
    /// A person by name: typed on the pictures, or a named group of faces.
    Person(String),
    /// A group of faces nobody has named yet.
    Group(u32),
    /// A person of the Immich server nobody has named yet (Immich's id).
    ServerPerson(String),
    /// The People page: every group of faces, to check and name them.
    People,
    /// The faces of one person (a group), to correct them.
    Faces(u32),
    Picks,
    /// The pictures of the Immich server signed in to, by month (its folders).
    Server,
}

/// Which pictures are shown, on top of the source and the search.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Filter {
    /// Only picks.
    pub picks: bool,
    /// At least this many stars (0 = any).
    pub min_rating: u8,
    /// Leave rejected pictures out.
    pub hide_rejects: bool,
    /// Pictures by the faces found in them.
    pub people: PeopleFilter,
    /// Only pictures taken in these months (`timeline::month_index`, both included); pictures
    /// without a usable date are left out, a year alone counts when the range touches it.
    pub dates: Option<(i32, i32)>,
}

/// Pictures by the faces found in them (only pictures looked at for faces count).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PeopleFilter {
    #[default]
    Any,
    /// One face or more.
    WithPeople,
    /// One face.
    Portrait,
    /// Three faces or more.
    Group,
    /// No face.
    NoPeople,
}

impl PeopleFilter {
    pub fn matches(self, faces: Option<usize>) -> bool {
        match (self, faces) {
            (PeopleFilter::Any, _) => true,
            (_, None) => false,
            (PeopleFilter::WithPeople, Some(n)) => n >= 1,
            (PeopleFilter::Portrait, Some(n)) => n == 1,
            (PeopleFilter::Group, Some(n)) => n >= 3,
            (PeopleFilter::NoPeople, Some(n)) => n == 0,
        }
    }
}

impl Filter {
    pub fn is_active(&self) -> bool {
        *self != Filter::default()
    }
}

/// A selection box being dragged over the grid.
#[derive(Clone, Debug)]
pub struct BoxSelect {
    /// Where the drag started, from the top left of the grid's content (so it scrolls with it).
    pub start: egui::Vec2,
    /// What stays selected besides the box (Ctrl or Shift held: the selection before).
    pub base: BTreeSet<usize>,
    /// The pictures the box touches, as last drawn (those scrolled out of view keep theirs).
    pub inside: HashSet<usize>,
}

/// Pictures being dragged (onto an album in the sidebar).
pub struct DraggedPictures(pub Vec<usize>);

/// A message shown over the bottom of the window.
pub struct Notice {
    pub text: String,
    /// Something went wrong.
    pub error: bool,
    /// When it appeared (window time).
    pub born: f64,
    /// Seconds it stays; None: until the user closes it.
    pub life: Option<f64>,
    pub action: Option<NoticeAction>,
}

/// The button a notice offers.
pub enum NoticeAction {
    /// "Show in folder": a file or folder that was made.
    Show(PathBuf),
    Undo(Undo),
}

/// What an "Undo" button on a notice puts back.
/// The Presets tab's previews: (picture, edits they start from, each look's texture).
pub type LookPreviews = (usize, Vec<EditOp>, Vec<(crate::looks::Look, TextureHandle)>);

pub enum Undo {
    /// A deleted album, at its place in the list.
    Album { at: usize, album: Album },
    /// A folder removed from the library.
    Root { at: usize, path: String },
    /// Edits cleared from pictures (by key).
    Edits(Vec<(String, Vec<EditOp>)>),
    /// A folder left out of the library (`Store.excluded`).
    Excluded(String),
    /// The library folders and left-out folders as they were before the Library folders dialog.
    Folders { roots: Vec<String>, excluded: Vec<String> },
    /// Files or folders moved or renamed on disk: (old path, new path).
    Moved(Vec<(String, String)>),
    /// A batch rename (`rename`), by its transaction in `Store.rename_log`; `accept_sidecars`
    /// puts back XMP sidecars written since.
    Renamed { transaction: String, accept_sidecars: bool },
    /// A change of the tag manager: the tags and "not this tag"s of the pictures it changed
    /// (by key) and the tag hierarchy as they were.
    Tags { meta: Vec<(String, Vec<String>, Vec<String>)>, parents: std::collections::BTreeMap<String, String> },
    /// Dates taken changed (`date_view`): each picture's date set as it was (by key).
    Dates(Vec<(String, Option<crate::taken::DateTime>)>),
    /// Locations set from a GPS track (`geotag_view`): each picture's place as it was (by key).
    Places(Vec<(String, Option<crate::geo::Place>)>),
    /// What was decided about faces of these pictures, as it was (by key; `faces_view`).
    Faces(Vec<(String, Vec<crate::faces::FaceNote>)>),
    /// Names of face groups and merges as they were (`faces_view`).
    People { names: std::collections::BTreeMap<u32, String>, merged: std::collections::BTreeMap<u32, u32>, refused: Vec<(u32, String)> },
    /// A person removed (`faces_view`): group names, captions and hidden groups as they were,
    /// and the names typed on the pictures it changed (by key).
    PersonRemoved {
        names: std::collections::BTreeMap<u32, String>,
        texts: std::collections::BTreeMap<String, (String, String)>,
        hidden: std::collections::BTreeSet<u32>,
        typed: Vec<(String, Vec<String>)>,
    },
    /// The user's stack choices as they were (`Store.unstacked`, `Store.stack_covers`).
    Stacks { unstacked: Vec<String>, covers: Vec<String> },
    /// A preset made from a LUT taken out of My presets, at its place.
    LutPreset { at: usize, preset: crate::library::LutPreset },
}

/// Background work the user watches: see `App::start_task`.
pub struct RunningTask {
    pub id: u64,
    pub label: String,
    pub done: usize,
    pub total: usize,
    pub stop: Arc<std::sync::atomic::AtomicBool>,
}

/// How the message about a failed save starts.
/// How the notice that the library could not be saved begins (it is replaced when saving works again).
fn save_failed_prefix() -> String {
    crate::i18n::tr!("save-failed-prefix")
}


/// A whole set put into the tray by clicking it in the folder list.
#[derive(Clone, PartialEq, Debug)]
pub enum TraySet {
    Folder(usize),
    Album(usize),
    Person(String),
    /// A group of faces nobody has named yet.
    Group(u32),
    /// A person of the Immich server nobody has named yet.
    ServerPerson(String),
    Picks,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Library,
    Edit,
    Slideshow,
    Print,
    /// Collages and contact sheets.
    Collage,
    /// Places: the map of where pictures were taken (also used to set a location).
    Map,
    /// Copying pictures from a card, camera or folder into the library.
    Import,
    /// Making copies of pictures: options, signature, the pictures and their folder.
    Export,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    /// One-click fixes and tools (Basic) or the adjustment sliders (Advanced).
    Edit,
    Presets,
    Effects,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    None,
    Crop,
    Redeye,
    /// Draw a box where a face is, by hand.
    AddFace,
    Straighten,
    /// Click something that should be gray to set the white balance.
    PickNeutral,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CropAspect {
    Manual,
    /// The picture's own shape.
    Original,
    Square,
    FourThree,
    ThreeTwo,
    SixteenNine,
}

impl CropAspect {
    pub const ALL: [CropAspect; 6] =
        [CropAspect::Manual, CropAspect::Original, CropAspect::Square, CropAspect::FourThree, CropAspect::ThreeTwo, CropAspect::SixteenNine];

    /// Width / height of the long side over the short side; `picture` is the picture's own.
    pub fn ratio(&self, picture: f32) -> Option<f32> {
        match self {
            CropAspect::Manual => None,
            CropAspect::Original => Some(if picture >= 1.0 { picture } else { 1.0 / picture.max(0.01) }),
            CropAspect::Square => Some(1.0),
            CropAspect::FourThree => Some(4.0 / 3.0),
            CropAspect::ThreeTwo => Some(1.5),
            CropAspect::SixteenNine => Some(16.0 / 9.0),
        }
    }
    pub fn label(&self) -> String {
        match self {
            CropAspect::Manual => crate::i18n::tr!("crop-free"),
            CropAspect::Original => crate::i18n::tr!("crop-original"),
            CropAspect::Square => crate::i18n::tr!("crop-square"),
            CropAspect::FourThree => crate::i18n::tr!("crop-4-3"),
            CropAspect::ThreeTwo => crate::i18n::tr!("crop-3-2"),
            CropAspect::SixteenNine => crate::i18n::tr!("crop-16-9"),
        }
    }
}

pub enum Dialog {
    Info { title: String, text: String },
    /// `server`: an album of the Immich server (holding only its pictures).
    NewAlbum { name: String, server: bool },
    RenameAlbum { idx: usize, name: String },
    Tag { tags: String, people: String },
    /// Make a web gallery of the tray.
    Gallery { title: String },
    /// A folder's caption (one line) and description.
    FolderNote { path: String, caption: String, text: String },
    /// A person's name, caption and description: `old` the name as it is (typed or a group's),
    /// `group` the group of faces; `error` says why the last try failed.
    /// Ask before deleting everything computed about faces.
    DeleteFaces,
    /// `server`: an unnamed person of the Immich server (Immich's id).
    Person { old: Option<String>, group: Option<u32>, server: Option<String>, name: String, caption: String, text: String, error: String },
    /// Rename a picture file (`folder` false, by key) or a folder (by path) on disk; `error`
    /// says why the last try failed.
    Rename { path: String, folder: bool, name: String, error: String },
    /// Rename many pictures at once (`batch_rename_view`).
    BatchRename(Box<crate::batch_rename_view::BatchRename>),
    /// Move pictures or a folder into another folder of the library.
    MoveTo { what: crate::file_actions::Moving, filter: String, error: String },
    /// Make a movie of the tray (`hd` = 1920×1080, else 1280×720).
    Movie { hd: bool },
    About,
    /// Print review: (picture, name, pixels per inch, grade 0 bad / 1 good / 2 best).
    /// "Move these pictures to the trash?" (by key: a scan may come in between); `rejects`:
    /// they are the library's rejected pictures.
    Trash { keys: Vec<String>, bytes: u64, rejects: bool },
    /// "Move this folder and everything in it to the trash?" (`pictures`: how many it shows).
    TrashFolder { path: String, pictures: usize, bytes: u64 },
    /// The trash refused these (a disk without one): delete them for good?
    DeleteForever { paths: Vec<String> },
    PrintReview { grades: Vec<(usize, String, f32, u8)>, before_print: bool },
    /// Asked once: may maps and place search use the internet?
    OnlineMaps,
    /// The question whether to find faces (asked once, like the online maps).
    Faces,
    /// The chosen folder for the library holds one already (`path`): open it instead?
    LibraryThere { folder: Option<PathBuf>, path: String },
    /// The tag manager (`tags_view`).
    ManageTags(crate::tags_view::ManageTags),
    /// The Settings dialog, showing this section (`settings_view`).
    Settings { section: crate::settings_view::SettingsSection },
    /// Signing in to an Immich server (`immich_view`).
    Immich(Box<crate::immich_view::ImmichForm>),
    /// When pictures were taken (`date_view`).
    DateTaken(crate::date_view::DateDialog),
    /// Locations from a GPS track (`geotag_view`).
    Geotag(Box<crate::geotag_view::GeotagDialog>),
    /// The library folders and what is left out of them (`folders_view`).
    Folders(Box<crate::folders_view::FoldersDialog>),
}

/// Where the editor goes next.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PendingLeave {
    Library,
    Photo(usize),
}

pub struct EditState {
    pub id: usize,
    pub list: Vec<usize>,
    pub tab: Tab,
    /// The Edit tab shows the sliders (Advanced) instead of the one-click fixes (Basic).
    pub advanced: bool,
    /// The effect whose settings the Effects tab shows.
    pub decor: Option<crate::steps::Slot>,
    pub tool: Tool,
    pub aspect: CropAspect,
    pub angle: f32,
    pub drag_start: Option<egui::Pos2>,
    pub sel: Option<[f32; 4]>,
    /// The crop box is upright (taller than wide) for shapes other than square.
    pub crop_portrait: bool,
    /// Draw the largest box of the chosen shape, centred, at the next frame.
    pub crop_autofit: bool,
    /// Show the alignment grid on the picture until this time (geometry sliders in use).
    pub grid_until: f64,
    /// The picture's edit lists as they were before each change made here, oldest first (Undo).
    pub undo: Vec<Vec<EditOp>>,
    /// The lists taken back by Undo, to put back with Redo.
    pub redo: Vec<Vec<EditOp>>,
    /// What the user is in the middle of (dragging a slider…): further changes of the same kind
    /// belong to the same Undo step. Cleared when the mouse button is let go.
    pub gesture: Option<&'static str>,
    /// Show the picture without its edits (the Original button or the O key, while held).
    pub show_original: bool,
    /// The crop box being dragged: what was taken hold of, the box and the pointer then.
    pub crop_grip: Option<(crate::steps::Grip, [f32; 4], egui::Pos2)>,
    /// The text's box being dragged on the picture (moved, scaled or turned).
    pub text_drag: Option<crate::edit_view::TextDrag>,
    pub tag_buf: String,
    pub person_buf: String,
    /// Face boxes with names drawn over the picture.
    pub face_boxes: bool,
    /// "A", "A|B" or "A|A" view: the three buttons at the top of the editor.
    pub compare: CompareMode,
    /// One picture above the other instead of side by side.
    pub vertical: bool,
    /// The focus ("Selected", where edits go) is on the right / bottom side (swap_2up_focus).
    pub focus_second: bool,
    /// The picture the thumbnail strip was last scrolled to.
    pub strip_shown: Option<usize>,
    /// Zoom: None = fit the picture in the window; Some(z) = z × the photo's real pixels (1.0 = 100 %).
    pub zoom: Option<f32>,
    /// How far the zoomed picture is moved from the centre, in screen points.
    pub pan: egui::Vec2,
    /// Sharp render for zooming in: (picture, edits, texture, its size in real-photo pixels per texture pixel).
    pub zoom_tex: Option<(usize, Vec<EditOp>, TextureHandle, f32)>,
    /// The sharp render being prepared in the background.
    pub zoom_req: Option<(usize, Vec<EditOp>)>,
    /// The zoom level that "Fit" gives for the current picture and window (for the slider).
    pub fit_zoom: f32,
    /// A running Fit / 1:1 animation.
    pub zoom_anim: Option<ZoomAnim>,
    /// The second picture in "A|B" view.
    pub other: Option<usize>,
}

/// Zoom moving smoothly to a target ("to: None" = Fit) over 0.3 s.
#[derive(Clone, Copy, Debug)]
pub struct ZoomAnim {
    pub from: f32,
    pub to: Option<f32>,
    pub t0: f64,
    pub pan_from: egui::Vec2,
    /// Zoom around this point (from the view's centre) and keep it in place, instead of ending
    /// centred. Used when a drag on the picture zooms in; the drag's movement is added to `pan_from`.
    pub focus: Option<egui::Vec2>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CompareMode {
    /// One picture.
    Single,
    /// The edited picture next to another picture of the folder.
    TwoPhotos,
}

pub struct Histogram {
    /// Red, green and blue counts per level.
    pub channels: [[u32; 256]; 3],
    /// Counts per luminance level (Rec. 709 weights).
    pub luma: [u32; 256],
    /// Pixels black in all three channels (lost shadows); one channel at 0 alone is
    /// just a saturated colour, like a deep blue sky without red.
    pub black: u32,
    /// Pixels white in all three channels (blown highlights).
    pub white: u32,
}

pub fn histogram(img: &RgbaImage) -> Histogram {
    let mut h = Histogram { channels: [[0u32; 256]; 3], luma: [0u32; 256], black: 0, white: 0 };
    for p in img.pixels() {
        for c in 0..3 {
            h.channels[c][p[c] as usize] += 1;
        }
        // weights out of 256 (0.2126, 0.7152, 0.0722): white stays 255
        let y = (54 * p[0] as u32 + 183 * p[1] as u32 + 19 * p[2] as u32 + 128) >> 8;
        h.luma[y as usize] += 1;
        if p[0] == 0 && p[1] == 0 && p[2] == 0 {
            h.black += 1;
        } else if p[0] == 255 && p[1] == 255 && p[2] == 255 {
            h.white += 1;
        }
    }
    h
}

pub struct Slideshow {
    pub list: Vec<usize>,
    pub pos: usize,
    pub playing: bool,
    /// When the current picture appeared (the clock of its motion and of auto-advance).
    pub started: f64,
    /// The picture before, still fading out: (photo id, position in the list, when it appeared).
    pub prev: Option<(usize, usize, f64)>,
    /// While paused: when the pause began (motion and timers stand still).
    pub paused_at: Option<f64>,
    pub from: View,
    pub last_move: f64,
    pub music: Option<crate::slides::Music>,
    /// The settings this showing uses: `Store.slideshow`, or for the full-screen viewer the same
    /// without fade and motion, with music on.
    pub settings: crate::slides::SlideSettings,
    /// Started as the full-screen viewer (F11): its fade, motion and music switches are not saved.
    pub viewer: bool,
    /// The video being shown, when the current slide is one: it plays its part (in to out
    /// point), then the show moves on.
    pub video: Option<crate::player::Player>,
}

pub struct BigEntry {
    pub base: RgbaImage,
    /// The picture after the first steps of its edit list (those steps, the result): while one
    /// step is being changed, only it and the ones after it are applied again.
    pub stage: Option<(Vec<EditOp>, RgbaImage)>,
    pub tex: Option<(Vec<EditOp>, TextureHandle)>,
    /// The picture without any edits (the "before" side).
    pub alt_tex: Option<(Vec<EditOp>, TextureHandle)>,
    /// Histogram of the edited picture shown in the editor.
    pub hist: Option<Histogram>,
}

pub struct App {
    pub store: Store,
    /// Set by every change to the library's notes or settings; taken at the start of the next
    /// frame, which then rebuilds the cached lists once and marks the library `unsaved`.
    pub dirty: bool,
    /// Changes not written to disk yet.
    pub unsaved: bool,
    pub last_save: f64,
    pub persist: bool,
    /// `import_tx::generation` when the import ledger was last applied to `store`.
    pub import_gen: u64,
    /// The question about faces was shown in this session (closed without an answer, it comes
    /// back at the next start).
    pub faces_asked: bool,
    /// The library's faces and their groups (faces_view.rs).
    pub face_groups: crate::faces_view::FaceGroups,
    /// The Immich server's people (`server_people.rs`).
    pub server_people: crate::server_people::ServerPeople,
    /// The last error saving the library (shown once, not every retry).
    pub save_error: Option<String>,
    /// Places: GPS index, map view and "Set location" state (map_view.rs).
    pub geo: crate::map_view::GeoState,
    /// Stops the background reading of the pictures' XMP (xmp_view.rs).
    pub xmp_index: Option<Arc<std::sync::atomic::AtomicBool>>,
    /// The control connection for the MCP server (see control.rs) and its queue of commands.
    control: Option<(crate::control::Server, Receiver<crate::control::Request>)>,
    icon_tex: Option<TextureHandle>,
    /// Whether FFmpeg (for movies) was found; looked up when the Movie window first opens.
    pub ffmpeg: Option<bool>,
    /// Edits copied from a picture, ready to paste onto others.
    pub copied_edits: Option<Vec<EditOp>>,
    /// Bumped whenever the library or its notes may have changed: invalidates `list_cache`.
    pub list_rev: u64,
    /// The pictures shown together as one tile (`stacks.rs`), made again by `rebuild_stacks`.
    pub stacks: crate::stacks::Stacks,
    /// Stacks shown open, by their cover's key (not saved).
    pub open_stacks: HashSet<String>,
    /// Bumped when `stacks` or `open_stacks` change: the grid's list is made again.
    pub stacks_rev: u64,
    /// `groups()` for (list_rev, source, search, filter).
    list_cache: std::cell::RefCell<Option<(ListKey, Rc<Vec<Group>>)>>,
    /// `date_counts()` for what it was made for.
    date_counts_cache: std::cell::RefCell<Option<(DateCountsKey, Rc<Vec<(i32, usize)>>)>>,
    /// `search_hay()` for (list_rev, place_rev).
    #[allow(clippy::type_complexity)]
    hay_cache: std::cell::RefCell<Option<((u64, u64), Rc<Vec<String>>)>>,
    sidebar_cache: Option<((u64, u64), Rc<SidebarCounts>)>,
    /// `folder_dates()` for (list_rev, taken_rev).
    pub(crate) folder_dates_cache: std::cell::RefCell<Option<((u64, u64), Rc<crate::folder_dates::FolderDates>)>>,
    /// Changes each time the folders' order changes (dates taken arrived).
    pub(crate) folder_order_rev: std::cell::Cell<u64>,
    /// The folder at the top of the grid, how far its top is above the grid's top, and the
    /// `folder_order_rev` it was seen at: kept in place when the order changes.
    pub(crate) grid_anchor: Option<(usize, f32, u64)>,
    /// Where the grid's groups are, for the date scrubber (`timeline.rs`).
    pub(crate) scrub: crate::timeline::Scrub,
    /// Bumped when a picture's shape (width / height) becomes known or changes: the grid's
    /// row layout is made again.
    pub shape_rev: u64,
    /// The grid's rows, kept between frames (shell.rs).
    pub grid_cache: Option<crate::shell::GridCache>,

    pub photos: Vec<Photo>,
    /// Total size of the current pictures, rebuilt with the catalogue.
    pub(crate) library_bytes: u64,
    pub folders: Vec<Folder>,
    pub key_index: HashMap<String, usize>,
    pub using_samples: bool,
    /// "Open with" programs by kind of picture, looked up once (`open_with::programs_for`).
    pub programs: HashMap<&'static str, Vec<crate::open_with::Program>>,
    pub scanning: bool,

    pub thumb_base: HashMap<usize, RgbaImage>,
    pub thumbs: HashMap<usize, TextureHandle>,
    pub thumb_req: HashSet<usize>,
    /// When each thumbnail was last drawn (window time), to forget the oldest (`trim_thumbs`).
    pub thumb_seen: HashMap<usize, f64>,
    /// Width / height of thumbnails that were forgotten (keeps the grid's layout steady).
    pub thumb_aspect: HashMap<usize, f32>,
    /// Every tag with its count, most used first, and the tag tree (tags_view.rs), by `list_rev`.
    pub tag_counts_cache: Option<(u64, TagCounts)>,
    pub tag_tree_cache: Option<(u64, Arc<Vec<crate::tags::Node>>)>,
    /// What is typed in the top bar's Tags popup.
    pub tag_filter: String,
    pub thumb_failed: HashSet<usize>,
    /// Thumbnails to make again because their picture's edits changed (`refresh_thumb`).
    pub stale_thumbs: HashSet<usize>,
    /// How many of them may still be made in this frame.
    thumb_budget: u32,
    pub big: HashMap<usize, BigEntry>,
    pub big_order: VecDeque<usize>,
    pub big_req: HashSet<usize>,
    /// Pictures whose preview could not be read: not asked for again (until the next scan).
    pub big_failed: HashSet<usize>,
    /// Small previews of the preset looks (built-in, then My presets) for (picture, edits they
    /// start from).
    pub look_previews: Option<LookPreviews>,
    /// LUTs being read, the name being typed for a preset (`lut_presets.rs`).
    pub luts: crate::lut_presets::LutUi,

    /// Where the pictures and notes are read and saved (see backend.rs).
    pub lib: Box<dyn Library>,
    pub tx: Sender<Done>,
    pub rx: Receiver<Done>,

    pub view: View,
    pub source: Source,
    pub search: String,
    /// Words chosen from the suggestions, shown as chips in the search box; all must match.
    pub search_terms: Vec<SearchTerm>,
    /// The highlighted suggestion (↑ / ↓), 0 = "search for the typed text".
    pub search_hl: usize,
    /// The suggestion list under the search box is open.
    pub search_popup: bool,
    /// Tags, places and people with counts, for the suggestions (cached until they change).
    pub search_index: Option<((u64, u64, usize), Arc<crate::search_box::SearchIndex>)>,
    pub filter: Filter,
    pub selection: BTreeSet<usize>,
    pub anchor: Option<usize>,
    /// The selection of several pictures a plain click just replaced (the click was on one of
    /// them): a double-click opening that picture brings it back, so the editor steps through it.
    pub before_click: Option<BTreeSet<usize>>,
    /// The picture the arrow keys move from (the last one clicked or reached with the keys).
    pub cursor: Option<usize>,
    /// Scroll the library just enough to show this picture (reached with the keys).
    pub reveal: Option<usize>,
    /// A box being dragged over the grid to select the pictures it touches.
    pub box_select: Option<BoxSelect>,
    /// The task whose end makes the library scan again (pictures moved to the trash).
    pub rescan_after: Option<u64>,
    /// Library folders to take off the list when their task (to the trash, deleted) ends well.
    pub roots_after: Vec<(u64, String)>,
    pub scroll_to_folder: Option<usize>,
    /// Scroll the library to this picture (after coming back from the editor).
    pub scroll_to_photo: Option<usize>,
    /// The grid is being dragged to scroll (middle button or finger), and how fast it goes on
    /// (points per second) once let go.
    pub grid_pan: bool,
    pub grid_vel: f32,
    /// Speed mode of the scroll bar: the speed asked for by the handle (points per second,
    /// positive = towards the top) and how far the handle is from the middle (points).
    pub grid_rate: f32,
    pub grid_handle: f32,
    /// The folder / album / person whose pictures fill the tray (when nothing is picked one by one).
    pub tray_set: Option<TraySet>,
    /// The folder / album / person clicked last in the list (for its highlight).
    pub list_pick: Option<TraySet>,
    /// Real pixel size of each photo (from the file header), for 100 % zoom.
    pub real_dims: HashMap<usize, (u32, u32)>,
    /// A `Job::Dims` is out (one at a time, so it never holds up the thumbnails).
    pub dims_pending: bool,
    /// When each picture was taken (from its header; the file's date when it has no EXIF date).
    pub taken: HashMap<usize, i64>,
    /// Each video's length in seconds (from its header, with the shapes), for the grid's badge.
    pub durations: HashMap<usize, f32>,
    /// The video open in the editor, playing or paused (`video_view`).
    pub player: Option<crate::player::Player>,
    /// Its filmstrip's frames.
    pub strip: Option<crate::player::Filmstrip>,
    /// Changes when dates taken arrived (the order by date changes), at most once a second
    /// (`taken_new`, `taken_at`), so a first look through a large library does not sort it
    /// again for every batch.
    pub taken_rev: u64,
    taken_new: bool,
    taken_at: f64,
    /// Thumbnails made at SHARP_THUMB_DIM (for large tiles), and the ones asked for.
    pub sharp_thumbs: HashSet<usize>,
    pub sharp_req: HashSet<usize>,
    /// A scan's result was shown (the catalogue cache is shown only before the first one).
    pub scanned: bool,
    /// The same for the server's pictures: a sync's list was shown (`Done::ServerFolders`).
    pub server_scanned: bool,
    /// The window knows more about the pictures than the catalogue cache holds, which was last
    /// written at `catalogue_saved` (window time).
    pub catalogue_dirty: bool,
    pub catalogue_saved: f64,
    /// Camera information (EXIF) per photo; None = the file has none.
    pub exif_cache: HashMap<usize, Option<Arc<crate::exifinfo::CameraInfo>>>,
    /// The camera's own embedded thumbnail, as a texture.
    pub exif_thumbs: HashMap<usize, TextureHandle>,
    /// The monitor's colour profile pictures are shown through (monitor.rs).
    pub monitor: crate::monitor::MonitorState,

    pub edit: EditState,
    pub slide: Option<Slideshow>,
    /// Bytes on disk of the thumbnail and map tile caches, for Settings (None until measured).
    pub cache_sizes: Option<(u64, u64)>,
    /// How far the background analysis of the library (AI features) is.
    pub analysis: crate::analysis::Progress,
    /// The pause last told to the library (it follows `Store.analysis_paused`).
    analysis_paused: bool,
    /// The packs of networks and whether each is downloaded, for Settings (looked up again
    /// about once a second while shown, `packs_at`).
    pub packs: Vec<crate::analysis::PackState>,
    /// Smart search: the pack in use, the query asked and its answer (looks_like.rs).
    pub smart: crate::looks_like::SmartSearch,
    /// Tag proposals (proposals.rs).
    pub props: crate::proposals::TagProposals,
    pub packs_at: f64,
    pub print: Option<crate::print_view::PrintState>,
    pub collage: Option<Box<crate::collage_view::CollageState>>,
    pub dialog: Option<Dialog>,
    /// Messages shown over the bottom of the window: short notes, results of background work,
    /// errors that stay until closed, and offers to undo (see dialogs.rs).
    pub notices: Vec<Notice>,
    /// Background work shown in the status bar with its progress and a Cancel button.
    pub tasks: Vec<RunningTask>,
    /// The check for a newer release, its prompt and a self-update (updates.rs).
    pub updates: crate::updates::Updates,
    /// File and folder pickers asked for and not answered yet (file_dialogs.rs).
    pub file_dialogs: craft_dialogs::Dialogs<crate::file_dialogs::FileJob>,
    /// Ordered picture keys for the gallery or movie picker awaiting its answer.
    pub(crate) file_export_keys: Vec<String>,
    next_task: u64,
    /// The import view's state (only while it is open).
    pub import: Option<Box<crate::import_view::ImportState>>,
    pub export: Option<Box<crate::export_view::ExportState>>,
    /// A copy running in the background (shown in the status bar).
    pub importing: Option<crate::import_view::Importing>,
    /// The folder to show once the scan after an import is done.
    pub show_after_scan: Option<PathBuf>,

    pub shot: Option<PathBuf>,
    pub frames: u64,
    pub shot_requested: bool,
    pub shot_slot: Arc<Mutex<Option<Arc<ColorImage>>>>,
    pub ctx: egui::Context,
}

/// An image as a texture image, as it is: the interface's own pictures (icons, map tiles).
pub fn to_color_image(img: &RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

/// A picture's pixels (sRGB) as a texture image in the monitor's colours (`cms::display_rgba8`,
/// see monitor.rs). Every texture showing a picture's content goes through it, or is converted
/// before it reaches the window (zoom renders, video frames).
pub fn picture_image(img: &RgbaImage) -> ColorImage {
    if !crate::cms::display_converts() {
        return to_color_image(img);
    }
    let mut px = img.as_raw().clone();
    crate::cms::display_rgba8(&mut px);
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &px)
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>) -> Self {
        let t_new = std::time::Instant::now();
        let ctx = cc.egui_ctx.clone();
        crate::theme::apply(&ctx, crate::theme::Mode::System, crate::theme::Style::Calm, true);
        let (tx, rx) = std::sync::mpsc::channel();
        let wake_ctx = ctx.clone();
        let wake: crate::library::Wake = Arc::new(move || wake_ctx.request_repaint());
        // this computer's folders, which can show an Immich server's pictures instead
        let mut lib: Box<dyn Library> = Box::new(crate::immich_library::ImmichLibrary::new(Box::new(LocalLibrary::new(tx.clone(), wake.clone())), tx.clone(), wake));

        let mut persist = shot.is_none();
        let mut first_run = false;
        let mut load_problem = None;
        let mut store = if persist {
            match lib.load() {
                Loaded::Store(s) => *s,
                Loaded::Fresh => {
                    first_run = true;
                    Store::default()
                }
                Loaded::Unreadable { error, backup } => {
                    let text = match backup {
                        Some(b) => crate::i18n::tr!("lib-unreadable-kept", error = error.to_string(), backup = b.display().to_string()),
                        None => {
                            // it could not be moved aside: never save over it
                            persist = false;
                            crate::i18n::tr!("lib-unreadable-nosave", error = error.to_string())
                        }
                    };
                    load_problem = Some(text);
                    Store::default()
                }
            }
        } else {
            Store::default()
        };
        // batch renames stopped half way (a crash, a power cut) are finished or undone first,
        // before the folders are scanned
        let recovered = match library::store_path() {
            Some(path) if persist => crate::rename_tx::recover_store(&path, &store),
            _ => Default::default(),
        };
        // and named imports: what they committed counts (camera counters, the new folder),
        // what they left half way is taken back
        let import_kept = match library::store_path() {
            Some(path) if persist => {
                let r = crate::import_tx::recover(&path);
                crate::import_tx::reconcile(&mut store, &path);
                r.kept
            }
            _ => vec![],
        };
        if let Ok(v) = std::env::var("ALBUMCRAFT_THEME") {
            store.theme = v;
        }
        if let Ok(v) = std::env::var("ALBUMCRAFT_STYLE") {
            store.style = v;
        }
        crate::i18n::set_language(&store.language);
        // after the language: a script the built-in fonts lack needs a system font
        crate::theme::set_fonts(&ctx);
        if first_run
            && let Some(p) = dirs::picture_dir() {
                store.roots.push(p.to_string_lossy().to_string());
            }

        let mut app = App {
            store,
            dirty: first_run,
            unsaved: false,
            last_save: 0.0,
            persist,
            import_gen: crate::import_tx::generation(),
            faces_asked: false,
            face_groups: Default::default(),
            server_people: Default::default(),
            save_error: None,
            geo: Default::default(),
            xmp_index: None,
            list_rev: 0,
            copied_edits: None,
            ffmpeg: None,
            icon_tex: None,
            control: None,
            stacks: Default::default(),
            open_stacks: HashSet::new(),
            stacks_rev: 0,
            list_cache: Default::default(),
            date_counts_cache: Default::default(),
            hay_cache: Default::default(),
            sidebar_cache: None,
            folder_dates_cache: Default::default(),
            folder_order_rev: Default::default(),
            grid_anchor: None,
            scrub: Default::default(),
            shape_rev: 0,
            grid_cache: None,
            photos: vec![],
            library_bytes: 0,
            folders: vec![],
            key_index: HashMap::new(),
            using_samples: false,
            programs: HashMap::new(),
            scanning: false,
            thumb_base: HashMap::new(),
            thumbs: HashMap::new(),
            thumb_req: HashSet::new(),
            thumb_seen: HashMap::new(),
            thumb_aspect: HashMap::new(),
            tag_counts_cache: None,
            tag_tree_cache: None,
            tag_filter: String::new(),
            thumb_failed: HashSet::new(),
            stale_thumbs: HashSet::new(),
            thumb_budget: 0,
            big: HashMap::new(),
            big_order: VecDeque::new(),
            big_req: HashSet::new(),
            big_failed: HashSet::new(),
            look_previews: None,
            luts: Default::default(),
            lib,
            tx,
            rx,
            view: View::Library,
            source: Source::Library,
            search: String::new(),
            search_terms: vec![],
            search_hl: 0,
            search_popup: false,
            search_index: None,
            filter: Filter::default(),
            selection: BTreeSet::new(),
            anchor: None,
            before_click: None,
            cursor: None,
            reveal: None,
            box_select: None,
            rescan_after: None,
            roots_after: vec![],
            scroll_to_folder: None,
            scroll_to_photo: None,
            grid_pan: false,
            grid_vel: 0.0,
            grid_rate: 0.0,
            grid_handle: 0.0,
            tray_set: None,
            list_pick: None,
            real_dims: HashMap::new(),
            durations: HashMap::new(),
            player: None,
            strip: None,
            dims_pending: false,
            taken: HashMap::new(),
            taken_rev: 0,
            taken_new: false,
            taken_at: 0.0,
            sharp_thumbs: HashSet::new(),
            sharp_req: HashSet::new(),
            scanned: false,
            server_scanned: false,
            catalogue_dirty: false,
            catalogue_saved: 0.0,
            exif_cache: HashMap::new(),
            monitor: Default::default(),
            exif_thumbs: HashMap::new(),
            edit: EditState {
                id: 0,
                list: vec![],
                tab: Tab::Edit,
                advanced: false,
                decor: None,
                tool: Tool::None,
                aspect: CropAspect::Manual,
                text_drag: None,
                crop_portrait: false,
                crop_autofit: false,
                grid_until: 0.0,
                angle: 0.0,
                drag_start: None,
                sel: None,
                undo: vec![],
                redo: vec![],
                gesture: None,
                show_original: false,
                crop_grip: None,
                compare: CompareMode::Single,
                vertical: false,
                focus_second: false,
                strip_shown: None,
                zoom: None,
                pan: egui::Vec2::ZERO,
                zoom_tex: None,
                zoom_req: None,
                fit_zoom: 1.0,
                zoom_anim: None,
                other: None,
                tag_buf: String::new(),
                person_buf: String::new(),
                face_boxes: false,
            },
            slide: None,
            cache_sizes: None,
            analysis: Default::default(),
            analysis_paused: false,
            smart: Default::default(),
            props: Default::default(),
            packs: vec![],
            packs_at: f64::NEG_INFINITY,
            export: None,
            print: None,
            collage: None,
            dialog: None,
            notices: vec![],
            tasks: vec![],
            next_task: 1,
            updates: Default::default(),
            file_dialogs: crate::file_dialogs::new_queue(&ctx),
            file_export_keys: vec![],
            import: None,
            importing: None,
            show_after_scan: None,
            shot,
            frames: 0,
            shot_requested: false,
            shot_slot: Arc::new(Mutex::new(None)),
            ctx,
        };

        if app.shot.is_some() {
            app.demo_setup();
        } else {
            // the Immich server's pictures beside this computer's, when signed in
            app.open_server_at_start();
            // the folders as the last scan found them, at once; the scan then brings what changed
            if !app.store.roots.is_empty() {
                app.lib.cached(app.store.roots.clone(), app.store.excluded.clone());
            }
            app.rescan();
            app.lib.tidy();
            // screenshots stay in sRGB, the same on every computer
            app.apply_monitor_profile();
            if persist {
                app.start_control();
            }
        }
        for text in recovered.kept.into_iter().chain(import_kept) {
            app.error(text);
        }
        if let Some(text) = load_problem {
            app.dialog = Some(Dialog::Info { title: crate::i18n::tr!("dialog-library"), text });
        } else if persist && crate::crash_marker_path().is_some_and(|m| std::fs::remove_file(m).is_ok()) {
            let log = crate::crash_log_path().map(|p| p.display().to_string()).unwrap_or_default();
            app.dialog = Some(Dialog::Info {
                title: crate::i18n::tr!("crash-title"),
                text: crate::i18n::tr!("crash-text", log = log),
            });
        } else if persist && app.store.online_maps.is_none() {
            // asked once (and again at the next start if something more urgent was shown instead)
            app.dialog = Some(Dialog::OnlineMaps);
        }
        // face boxes shown at once in the editor (for screenshots)
        if std::env::var_os("ALBUMCRAFT_FACE_BOXES").is_some() {
            app.edit.face_boxes = true;
        }
        // for looking at the People page of a real library (`--screenshot` shows samples only)
        match std::env::var("ALBUMCRAFT_OPEN").ok().as_deref() {
            Some("people") => app.source = Source::People,
            Some(v) if v.starts_with("faces:") => {
                if let Ok(g) = v["faces:".len()..].parse() {
                    app.source = Source::Faces(g);
                }
            }
            Some(v) if v.starts_with("search:") => app.search = v["search:".len()..].to_string(),
            _ => {}
        }
        library::trace_since("App::new", t_new, 0);
        app
    }

    // ----------------------------------------------------------------- library

    pub fn rescan(&mut self) {
        self.scanning = true;
        self.lib.scan(self.store.roots.clone(), self.store.excluded.clone(), self.store.imported_ini.clone());
        self.watch_hot_folder();
    }

    /// Keep what is known about the pictures for the next start (the catalogue cache): at most
    /// every 30 s while it grows, and when the window closes. Not before the first scan's result
    /// (until then the window shows the cache itself) and never for the sample pictures.
    fn save_catalogue(&mut self, now: f64, closing: bool) {
        if !(self.persist && self.scanned && !self.using_samples && self.catalogue_dirty && (closing || now - self.catalogue_saved > 30.0)) {
            return;
        }
        self.catalogue_dirty = false;
        self.catalogue_saved = now;
        let cat = crate::catalogue::Catalogue::of(&self.folders, &self.photos, |id| crate::catalogue::Details {
            dims: self.real_dims.get(&id).copied(),
            taken: self.taken.get(&id).copied(),
            secs: self.durations.get(&id).copied(),
        });
        self.lib.save_catalogue(cat, closing);
    }

    /// Show these folders as the library. What the window holds for pictures that are still
    /// there (selection, the open picture, thumbnails…) is kept: see `keep_across_scan`.
    /// The folders shown now, as a scan lists them: the server's (`remote`) or this
    /// computer's (sample pictures are none of them).
    pub fn found_of(&self, remote: bool) -> Vec<ScannedFolder> {
        if self.using_samples {
            return vec![];
        }
        self.folders
            .iter()
            .filter(|f| crate::remote::is_remote(&f.path) == remote)
            .map(|f| (f.path.clone(), f.photos.iter().filter_map(|&id| self.photos.get(id)).map(|p| (p.key.clone(), p.modified, p.bytes)).collect()))
            .collect()
    }

    pub fn set_library(&mut self, scanned: Vec<ScannedFolder>, samples: bool) {
        self.set_library_with(scanned, samples, vec![]);
    }

    /// `set_library`, with the `.picasa.ini` notes the scan read in folders not imported yet.
    pub fn set_library_with(&mut self, scanned: Vec<ScannedFolder>, samples: bool, inis: Vec<(String, IniFolder)>) {
        let t0 = std::time::Instant::now();
        self.set_library_inner(scanned, samples, inis);
        library::trace_since("set_library (window thread)", t0, 0);
    }

    fn set_library_inner(&mut self, scanned: Vec<ScannedFolder>, samples: bool, inis: Vec<(String, IniFolder)>) {
        self.list_rev += 1;
        let old_photos = std::mem::take(&mut self.photos);
        self.library_bytes = 0;
        let old_folders = std::mem::take(&mut self.folders);
        self.key_index.clear();
        self.using_samples = samples;

        let mut folders: Vec<ScannedFolder> = scanned;
        folders.sort_by_key(|(_, files)| -files.iter().map(|f| f.1).max().unwrap_or(0));
        for (path, files) in folders {
            let fi = self.folders.len();
            let name = if crate::remote::is_remote(&path) { server_folder_name(&path) } else { crate::files::name_of(&path) };
            let date = files.iter().map(|f| f.1).max().unwrap_or(0);
            let mut ids = vec![];
            for (key, modified, bytes) in files {
                let pname = if key.starts_with(imaging::SAMPLE_PREFIX) {
                    library::sample_file_name(&key)
                } else {
                    crate::files::name_of(&key)
                };
                let id = self.photos.len();
                self.key_index.insert(key.clone(), id);
                self.photos.push(Photo { key, name: pname, folder: fi, modified, bytes });
                self.library_bytes = self.library_bytes.saturating_add(bytes);
                ids.push(id);
            }
            self.folders.push(Folder { path, name, date, photos: ids });
        }
        self.rebuild_stacks();
        self.keep_across_scan(&old_photos, &old_folders);
        if !samples {
            self.import_picasa_ini(inis);
        }
        if let Source::Album(i) = self.source
            && i >= self.store.albums.len() {
                self.source = Source::Library;
            }
        self.geo.start_index(&self.photos, &*self.lib);
        if !samples {
            self.start_xmp_index();
        }
        if !samples {
            self.lib.analyse(self.photos.iter().map(|p| (p.key.clone(), p.modified, p.bytes)).collect());
        }
    }

    /// Picture numbers are positions in `photos` and change with every scan. Everything that
    /// remembers them is moved to the new numbers here, by file path: the selection, the open
    /// picture, the tray, print and collage pictures, the slideshow. Thumbnails, previews and
    /// what was read from a file are kept only when the file is unchanged (same date and size).
    /// What belonged to pictures that are gone is dropped; a view whose pictures are all gone
    /// closes.
    fn keep_across_scan(&mut self, old_photos: &[Photo], old_folders: &[Folder]) {
        let same: Vec<Option<usize>> = old_photos.iter().map(|p| self.key_index.get(&p.key).copied()).collect();
        let fresh: Vec<Option<usize>> = old_photos
            .iter()
            .zip(&same)
            .map(|(p, n)| n.filter(|&n| self.photos.get(n).is_some_and(|q| q.modified == p.modified && q.bytes == p.bytes)))
            .collect();
        // the picture's new number / the same, only when its file is unchanged
        let to = |id: usize| same.get(id).copied().flatten();
        let keep = |id: usize| fresh.get(id).copied().flatten();
        fn map_of<V>(m: &mut HashMap<usize, V>, f: impl Fn(usize) -> Option<usize>) {
            *m = std::mem::take(m).into_iter().filter_map(|(id, v)| Some((f(id)?, v))).collect();
        }
        fn set_of(s: &mut HashSet<usize>, f: impl Fn(usize) -> Option<usize>) {
            *s = s.iter().filter_map(|&id| f(id)).collect();
        }
        fn list_of(v: &mut Vec<usize>, f: impl Fn(usize) -> Option<usize>) {
            *v = v.iter().filter_map(|&id| f(id)).collect();
        }

        // read from the files
        map_of(&mut self.thumb_base, keep);
        map_of(&mut self.thumbs, keep);
        map_of(&mut self.thumb_seen, keep);
        map_of(&mut self.thumb_aspect, keep);
        map_of(&mut self.real_dims, keep);
        map_of(&mut self.exif_cache, keep);
        map_of(&mut self.taken, keep);
        map_of(&mut self.durations, keep);
        map_of(&mut self.exif_thumbs, keep);
        map_of(&mut self.big, keep);
        self.big_order = self.big_order.iter().filter_map(|&id| keep(id)).filter(|id| self.big.contains_key(id)).collect();
        // answers on their way are matched by file path when they arrive (`process_results`)
        set_of(&mut self.thumb_req, keep);
        set_of(&mut self.sharp_thumbs, keep);
        set_of(&mut self.sharp_req, keep);
        set_of(&mut self.stale_thumbs, keep);
        set_of(&mut self.big_req, keep);
        // a file that could not be read may be readable now
        self.thumb_failed.clear();
        self.big_failed.clear();
        self.look_previews = self.look_previews.take().and_then(|(id, ops, texs)| Some((keep(id)?, ops, texs)));
        self.edit.zoom_tex = self.edit.zoom_tex.take().and_then(|(id, ops, tex, r)| Some((keep(id)?, ops, tex, r)));
        self.edit.zoom_req = self.edit.zoom_req.take().and_then(|(id, ops)| Some((to(id)?, ops)));

        // chosen by the user
        self.selection = self.selection.iter().filter_map(|&id| to(id)).collect();
        self.anchor = self.anchor.and_then(to);
        self.cursor = self.cursor.and_then(to);
        self.reveal = None;
        self.box_select = None;
        self.before_click = None;
        self.scroll_to_photo = self.scroll_to_photo.and_then(to);
        let folder_to = |fi: usize| {
            let path = &old_folders.get(fi)?.path;
            self.folders.iter().position(|f| &f.path == path)
        };
        let set_to = |set: Option<TraySet>| match set {
            Some(TraySet::Folder(fi)) => folder_to(fi).map(TraySet::Folder),
            other => other,
        };
        self.tray_set = set_to(self.tray_set.take());
        self.list_pick = set_to(self.list_pick.take());
        self.scroll_to_folder = self.scroll_to_folder.and_then(folder_to);
        // this question lists pictures by number: asked again when it still applies
        if matches!(self.dialog, Some(Dialog::PrintReview { .. })) {
            self.dialog = None;
        }

        // the editor
        list_of(&mut self.edit.list, to);
        self.edit.other = self.edit.other.and_then(to);
        self.edit.strip_shown = None;
        match to(self.edit.id) {
            Some(id) => {
                self.edit.id = id;
            }
            None => {
                // the open picture is gone
                self.edit.id = 0;
                self.edit.undo.clear();
                self.edit.redo.clear();
                self.edit.focus_second = false;
                self.edit.tool = Tool::None;
                self.edit.sel = None;
                if self.view == View::Edit {
                    self.view = View::Library;
                }
            }
        }

        // print, collage, slideshow
        if let Some(ps) = self.print.as_mut() {
            let before = ps.ids.len();
            list_of(&mut ps.ids, to);
            if ps.ids.len() != before {
                ps.page = 0;
            }
            if ps.ids.is_empty() {
                self.print = None;
            }
        }
        if self.collage.as_mut().is_some_and(|c| !c.keep_across_scan(to)) {
            self.collage = None;
        }
        if let Some(e) = self.export.as_mut() {
            let skipped: Vec<usize> = e.skip.iter().filter_map(|&id| to(id)).collect();
            list_of(&mut e.ids, to);
            e.skip = skipped.into_iter().collect();
            if e.ids.is_empty() {
                self.export = None;
            }
        }
        if let Some(s) = self.slide.as_mut() {
            let current = s.list.get(s.pos).copied().and_then(to);
            list_of(&mut s.list, to);
            s.pos = current.and_then(|c| s.list.iter().position(|&id| id == c)).unwrap_or(0);
            s.prev = None;
            if s.list.is_empty() {
                self.slide = None;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            }
        }
        let gone = match self.view {
            View::Print => self.print.is_none(),
            View::Collage => self.collage.is_none(),
            View::Slideshow => self.slide.is_none(),
            View::Export => self.export.is_none(),
            _ => false,
        };
        if gone {
            self.view = View::Library;
        }
    }

    /// Bring in stars, captions, tags, rotations, crops, filters, folder descriptions and albums
    /// saved in each folder's .picasa.ini. Done once per folder and
    /// read-only: the file itself is never changed. `inis` is what the scan read (off the
    /// window's thread), by folder path, for folders not brought in before.
    fn import_picasa_ini(&mut self, inis: Vec<(String, IniFolder)>) {
        let mut imported = 0;
        let done: HashSet<String> = self.store.imported_ini.iter().cloned().collect();
        let shown: HashSet<&str> = self.folders.iter().map(|f| f.path.as_str()).collect();
        let found: Vec<(String, IniFolder)> = inis.into_iter().filter(|(path, _)| !done.contains(path) && shown.contains(path.as_str())).collect();
        for (path, ini) in found {
            self.store.imported_ini.push(path.clone());
            self.dirty = true;
            imported += 1;
            if let Some(d) = ini.description.clone().or(ini.name.clone()) {
                self.store.folder_notes.entry(path.clone()).or_insert(d);
            }
            // every picture of the folder (`ini.files`), not only those the library took in
            for (file, m) in &ini.photos {
                if let Some(key) = ini.files.get(file)
                    && !self.store.meta.contains_key(key)
                    && !m.is_empty()
                {
                    self.store.meta.insert(key.clone(), m.clone());
                }
            }
            // faces marked there: named people with a box on the picture (the boxes are in the
            // picture as shown, `read_picasa_ini`)
            let mut faces_added = 0;
            let known = self.face_groups.index.clone();
            let empty = crate::faces::FaceIndex::default();
            let index = known.as_deref().unwrap_or(&empty);
            for (file, [l, t, r, b], contact) in &ini.upright_faces {
                let (Some(key), Some(name)) = (ini.files.get(file), ini.contacts.get(contact)) else { continue };
                if crate::faces::import_face(&mut self.store, index, key, [*l, *t, r - l, b - t], name) {
                    faces_added += 1;
                }
            }
            if faces_added > 0 {
                self.people_changed();
            }
            for (file, token) in &ini.memberships {
                let Some(key) = ini.files.get(file) else { continue };
                let name = ini.albums.iter().find(|(t, _)| t == token).map(|(_, n)| n.clone()).unwrap_or_else(|| token.clone());
                let idx = match self.store.albums.iter().position(|a| a.name == name && !a.server) {
                    Some(i) => i,
                    None => {
                        self.store.albums.push(Album::new(name, vec![]));
                        self.store.albums.len() - 1
                    }
                };
                if !self.store.albums[idx].keys.contains(key) {
                    self.store.albums[idx].keys.push(key.clone());
                }
            }
        }
        if imported > 0 {
            self.toast(crate::i18n::tr!("picasa-imported", n = imported));
        }
    }

    pub fn meta(&self, id: usize) -> Option<&Meta> {
        self.photos.get(id).and_then(|p| self.store.meta.get(&p.key))
    }

    pub fn meta_mut(&mut self, id: usize) -> &mut Meta {
        self.dirty = true;
        let key = self.photos[id].key.clone();
        self.store.meta.entry(key).or_default()
    }

    pub fn edits(&self, id: usize) -> Vec<EditOp> {
        self.meta(id).map(|m| m.edits.clone()).unwrap_or_default()
    }

    pub fn flag(&self, id: usize) -> Flag {
        self.meta(id).map(|m| m.flag).unwrap_or_default()
    }

    pub fn is_picked(&self, id: usize) -> bool {
        self.flag(id) == Flag::Pick
    }

    pub fn rating(&self, id: usize) -> u8 {
        self.meta(id).map(|m| m.rating).unwrap_or(0)
    }

    /// A search is on (typed text or chosen words).
    pub fn searching(&self) -> bool {
        !self.search.trim().is_empty() || !self.search_terms.is_empty()
    }

    /// Whether a picture passes the filter and the search. `words` is the typed text in lower
    /// case, split; `hay` the text each picture is searched in (`search_hay`).
    fn matches(&self, id: usize, words: &[String], hay: &[String], families: &[HashSet<String>]) -> bool {
        self.matches_with(id, words, hay, families, true)
    }

    /// `matches`, with the date filter or without it (`dates`: false, for the Dates popup's bars).
    fn matches_with(&self, id: usize, words: &[String], hay: &[String], families: &[HashSet<String>], dates: bool) -> bool {
        let (flag, rating) = (self.flag(id), self.rating(id));
        let f = &self.filter;
        if (f.picks && flag != Flag::Pick) || rating < f.min_rating || (f.hide_rejects && flag == Flag::Reject) {
            return false;
        }
        if dates && f.dates.is_some() && !self.in_dates(id) {
            return false;
        }
        if f.people != PeopleFilter::Any {
            let n = self.photos.get(id).and_then(|p| self.face_groups.index.as_ref()?.people_count(&p.key));
            if !f.people.matches(n) {
                return false;
            }
        }
        if !self.search_terms.is_empty() {
            let m = self.meta(id);
            let Some(p) = self.photos.get(id) else { return false };
            let places = self.geo.place_terms.get(&p.key).map(|(_, _, w)| w.as_slice()).unwrap_or(&[]);
            for (i, term) in self.search_terms.iter().enumerate() {
                let ok = match term {
                    // the tag or one under it (`tag_families`)
                    SearchTerm::Tag(t) => m.is_some_and(|m| match families.get(i) {
                        Some(f) => m.tags.iter().any(|x| f.contains(&crate::tags::key(x))),
                        None => m.tags.iter().any(|x| x.eq_ignore_ascii_case(t)),
                    }),
                    SearchTerm::Person(t) => self.people_of(id).iter().any(|x| crate::tags::key(x) == crate::tags::key(t)),
                    SearchTerm::Place(t) => places.iter().any(|x| x.eq_ignore_ascii_case(t)),
                    // the ranking chooses those (looks_like.rs)
                    SearchTerm::Like(_) => true,
                };
                if !ok {
                    return false;
                }
            }
        }
        words.is_empty() || hay.get(id).is_some_and(|h| words.iter().all(|w| h.contains(w.as_str())))
    }

    /// What typed text is looked for in, per picture, in lower case: file and folder name,
    /// caption, tags, people and places. Made once and kept until the notes or places change,
    /// so that typing in the search box costs one text search per picture.
    fn search_hay(&self) -> Rc<Vec<String>> {
        let key = (self.list_rev, self.geo.place_rev);
        let mut cache = self.hay_cache.borrow_mut();
        if let Some((k, hay)) = cache.as_ref()
            && *k == key
        {
            return hay.clone();
        }
        let hay: Vec<String> = self
            .photos
            .iter()
            .map(|p| {
                let folder = self.folders.get(p.folder).map(|f| f.name.as_str()).unwrap_or("");
                let mut text = format!("{} {}", p.name, folder);
                if let Some(m) = self.store.meta.get(&p.key) {
                    for t in std::iter::once(&m.caption).chain(m.tags.iter()).chain(m.people.iter()) {
                        text.push(' ');
                        text.push_str(t);
                    }
                }
                for n in self.face_groups.names.get(&p.key).into_iter().flatten() {
                    text.push(' ');
                    text.push_str(n);
                }
                // the text Immich read in the picture
                if let Some(t) = self.server_people.texts.get(&p.key) {
                    text.push(' ');
                    text.push_str(t);
                }
                if let Some((_, _, words)) = self.geo.place_terms.get(&p.key) {
                    for w in words {
                        text.push(' ');
                        text.push_str(w);
                    }
                }
                text.to_lowercase()
            })
            .collect();
        let hay = Rc::new(hay);
        *cache = Some((key, hay.clone()));
        hay
    }

    /// The visible pictures grouped by folder (or one group for an album, person, Picks):
    /// (folder index if any, photo ids). Cached and shared: building it walks the whole library.
    pub fn groups(&self) -> Rc<Vec<Group>> {
        let mut cache = self.list_cache.borrow_mut();
        let sort = self.store.sort;
        // the folders' order follows the dates taken too
        let taken_rev = if sort == library::Sort::Taken || matches!(self.source, Source::Library | Source::Timeline | Source::Server) { self.taken_rev } else { 0 };
        let key = (self.list_rev, self.geo.place_rev, self.source.clone(), self.search.clone(), self.search_terms.clone(), self.filter.clone(), sort, taken_rev, (self.smart.rev, self.smart.shown), self.store.timeline_oldest_first, self.stacks_rev);
        if let Some((k, groups)) = cache.as_ref()
            && *k == key {
                return groups.clone();
            }
        let mut groups = self.build_groups();
        self.sort_groups(&mut groups);
        // a closed stack is one tile
        if !self.stacks.list.is_empty() {
            let open = |cover: usize| self.photos.get(cover).is_some_and(|p| self.open_stacks.contains(&p.key));
            for (_, ids) in &mut groups {
                *ids = self.stacks.collapse(ids, &open);
            }
        }
        let groups = Rc::new(groups);
        *cache = Some((key, groups.clone()));
        groups
    }

    fn build_groups(&self) -> Vec<Group> {
        let words: Vec<String> = self.search.to_lowercase().split_whitespace().map(str::to_string).collect();
        let hay = if words.is_empty() { Rc::new(vec![]) } else { self.search_hay() };
        let families = self.tag_families();
        let shown = |id: &usize| self.matches(*id, &words, &hay, &families);
        // pictures like a chosen one: only those, best first
        if matches!(self.smart_query(), Some(crate::smart_search::Query::Like(_))) {
            let ids = self.looks_like_ids(|id| self.in_source(id) && shown(&id)).unwrap_or_default();
            return vec![(Head::LooksLike, ids)];
        }
        let mut groups: Vec<Group> = match &self.source {
            Source::Library | Source::Server => self
                .folder_dates()
                .order
                .iter()
                .filter_map(|&fi| Some((fi, self.folders.get(fi)?)))
                .filter(|(_, f)| self.source != Source::Server || crate::remote::is_remote(&f.path))
                .map(|(fi, f)| (Head::Folder(fi), f.photos.iter().copied().filter(shown).collect::<Vec<_>>()))
                .filter(|(_, v)| !v.is_empty())
                .collect(),
            Source::Timeline => self.timeline_groups(shown),
            // as arranged in the album
            Source::Album(i) => {
                vec![(Head::Plain, self.store.albums.get(*i).map(|a| a.keys.iter().filter_map(|k| self.key_index.get(k).copied()).filter(shown).collect()).unwrap_or_default())]
            }
            _ => vec![(Head::Plain, (0..self.photos.len()).filter(|&id| self.in_source(id)).filter(shown).collect())],
        };
        // typed text: below what matches it word for word, what looks like it
        if !words.is_empty() {
            let exact: HashSet<usize> = groups.iter().flat_map(|(_, v)| v.iter().copied()).collect();
            let no_words: Vec<String> = vec![];
            let looks = self.looks_like_ids(|id| !exact.contains(&id) && self.in_source(id) && self.matches(id, &no_words, &hay, &families));
            if let Some(ids) = looks.filter(|v| !v.is_empty()) {
                groups.push((Head::LooksLike, ids));
            }
        }
        groups
    }

    /// Pictures per month (`timeline::month_index`, ascending) of what the list shows with the
    /// date filter set aside: the Dates popup's bars and years. Kept until the list changes.
    pub fn date_counts(&self) -> Rc<Vec<(i32, usize)>> {
        let mut filter = self.filter.clone();
        filter.dates = None;
        let key = (self.list_rev, self.taken_rev, self.source.clone(), self.search.clone(), self.search_terms.clone(), filter);
        let mut cache = self.date_counts_cache.borrow_mut();
        if let Some((k, counts)) = cache.as_ref()
            && *k == key
        {
            return counts.clone();
        }
        let words: Vec<String> = self.search.to_lowercase().split_whitespace().map(str::to_string).collect();
        let hay = if words.is_empty() { Rc::new(vec![]) } else { self.search_hay() };
        let families = self.tag_families();
        let mut by_month: std::collections::BTreeMap<i32, usize> = Default::default();
        for id in 0..self.photos.len() {
            if !self.in_source(id) || !self.matches_with(id, &words, &hay, &families, false) {
                continue;
            }
            if let (Head::Month { year, month }, _) = self.timeline_slot(id) {
                *by_month.entry(crate::timeline::month_index(year, u32::from(month))).or_default() += 1;
            }
        }
        let counts = Rc::new(by_month.into_iter().collect::<Vec<_>>());
        *cache = Some((key, counts.clone()));
        counts
    }

    /// For each search term, the tags it finds (a tag term: it and the tags under it; others: none).
    fn tag_families(&self) -> Vec<HashSet<String>> {
        self.search_terms.iter().map(|t| if let SearchTerm::Tag(tag) = t { crate::tags::family(&self.store, tag) } else { HashSet::new() }).collect()
    }

    /// The picture belongs to what the list shows (the library, the album, the person, Picks).
    fn in_source(&self, id: usize) -> bool {
        match &self.source {
            Source::Library | Source::Timeline => id < self.photos.len(),
            // few pictures are asked about (the ranked ones), an album is short
            Source::Album(i) => self.photos.get(id).is_some_and(|p| self.store.albums.get(*i).is_some_and(|a| a.keys.contains(&p.key))),
            Source::Person(name) => self.people_of(id).iter().any(|p| crate::tags::key(p) == crate::tags::key(name)),
            Source::Group(g) => self.in_group(id, *g),
            Source::ServerPerson(p) => self.in_server_person(id, p),
            Source::People | Source::Faces(_) => false,
            Source::Picks => self.is_picked(id),
            Source::Server => self.photos.get(id).is_some_and(|p| crate::remote::is_remote(&p.key)),
        }
    }

    /// Put the pictures of each group in the chosen order (they come by file name, albums as
    /// arranged).
    fn sort_groups(&self, groups: &mut [Group]) {
        match self.store.sort {
            library::Sort::Name => {}
            library::Sort::Taken => {
                let when = |id: &usize| self.taken_at(*id).or_else(|| Some(self.photos.get(*id)?.modified)).unwrap_or(0);
                // the Timeline's months are in date order already, newest first or not
                for (_, ids) in groups.iter_mut().filter(|(h, _)| !crate::looks_like::ranked(*h) && !h.is_date()) {
                    ids.sort_by_cached_key(when);
                }
            }
            library::Sort::Rating => {
                let rating = |id: &usize| std::cmp::Reverse(self.meta(*id).map(|m| m.rating).unwrap_or(0));
                for (_, ids) in groups.iter_mut().filter(|(h, _)| !crate::looks_like::ranked(*h)) {
                    ids.sort_by_key(rating);
                }
            }
        }
    }

    pub fn visible_flat(&self) -> Vec<usize> {
        self.groups().iter().flat_map(|(_, v)| v.iter().copied()).collect()
    }

    /// How many pictures the list shows.
    pub fn visible_count(&self) -> usize {
        self.groups().iter().map(|(_, v)| v.len()).sum()
    }

    /// What the sidebar counts (picks, pictures per album, people, folders by year), made once
    /// per change of the library or its notes instead of on every frame.
    pub fn sidebar_counts(&mut self) -> Rc<SidebarCounts> {
        if let Some((rev, counts)) = &self.sidebar_cache
            && *rev == (self.list_rev, self.taken_rev)
        {
            return counts.clone();
        }
        let mut by_year: Vec<(i32, Vec<usize>)> = vec![];
        let mut server_by_year: Vec<(i32, Vec<usize>)> = vec![];
        for &fi in &self.folder_dates().order {
            let y = self.folder_year(fi);
            let list = if self.folders.get(fi).is_some_and(|f| crate::remote::is_remote(&f.path)) { &mut server_by_year } else { &mut by_year };
            match list.last_mut() {
                Some((yy, v)) if *yy == y => v.push(fi),
                _ => list.push((y, vec![fi])),
            }
        }
        let local_folders: Vec<(&str, usize)> = self.folders.iter().filter(|f| !crate::remote::is_remote(&f.path)).map(|f| (f.path.as_str(), f.photos.len())).collect();
        let counts = Rc::new(SidebarCounts {
            picks: (0..self.photos.len()).filter(|&i| self.is_picked(i)).count(),
            albums: self.store.albums.iter().map(|a| a.keys.iter().filter(|k| self.key_index.contains_key(*k)).count()).collect(),
            people: self.people(),
            by_year,
            server_by_year,
            server_pictures: self.photos.iter().filter(|p| crate::remote::is_remote(&p.key)).count(),
            tree: crate::folder_tree::build(&self.store.roots.iter().filter(|r| !crate::remote::is_remote(r)).cloned().collect::<Vec<_>>(), &local_folders),
        });
        self.sidebar_cache = Some(((self.list_rev, self.taken_rev), counts.clone()));
        counts
    }

    pub fn people(&self) -> Vec<(String, usize)> {
        // each name once (as first written), with its pictures: typed on them or recognised
        let mut counts: HashMap<String, (String, usize)> = HashMap::new();
        for id in 0..self.photos.len() {
            for n in self.people_of(id) {
                counts.entry(crate::tags::key(&n)).or_insert((n, 0)).1 += 1;
            }
        }
        let mut v: Vec<(String, usize)> = counts.into_values().collect();
        v.sort_by_key(|(n, _)| crate::tags::key(n));
        v
    }

    /// The pictures actions apply to: the selection or, with no picture selected one by one, a
    /// clicked folder / album / person as a whole ("Folder selected - 29 photos").
    pub fn tray(&self) -> Vec<usize> {
        if self.selection.is_empty()
            && let Some(set) = &self.tray_set {
                return self.set_photos(set);
            }
        self.selection.iter().copied().collect()
    }

    pub fn set_photos(&self, set: &TraySet) -> Vec<usize> {
        match set {
            TraySet::Folder(fi) => self.folders.get(*fi).map(|f| f.photos.clone()).unwrap_or_default(),
            TraySet::Album(i) => self
                .store
                .albums
                .get(*i)
                .map(|a| a.keys.iter().filter_map(|k| self.key_index.get(k).copied()).collect())
                .unwrap_or_default(),
            TraySet::Person(name) => (0..self.photos.len()).filter(|&id| self.people_of(id).iter().any(|p| crate::tags::key(p) == crate::tags::key(name))).collect(),
            TraySet::Group(g) => (0..self.photos.len()).filter(|&id| self.in_group(id, *g)).collect(),
            TraySet::ServerPerson(p) => (0..self.photos.len()).filter(|&id| self.in_server_person(id, p)).collect(),
            TraySet::Picks => (0..self.photos.len()).filter(|&id| self.is_picked(id)).collect(),
        }
    }

    /// A folder, album or person was clicked in the list: nothing is selected one by one, and the
    /// whole set is what actions apply to.
    pub fn pick_set(&mut self, set: TraySet) {
        self.selection.clear();
        self.anchor = None;
        self.list_pick = Some(set.clone());
        self.tray_set = Some(set);
    }

    /// The status-bar text for what is in the tray.
    pub fn selection_info(&mut self) -> String {
        let tray = self.tray();
        if tray.len() == 1 {
            let id = tray[0];
            let Some(p) = self.photos.get(id) else { return String::new() };
            // what the picture's header says, read in the background (never here: a slow disk
            // would hold up the window); the file's date until it is known
            let (dims, taken) = (self.real_dims.get(&id).copied(), self.taken.get(&id).copied());
            if (dims.is_none() || taken.is_none()) && !self.dims_pending {
                self.dims_pending = true;
                self.lib.request(Job::Dims(vec![(id, p.key.clone())]), true);
            }
            let date = match self.user_taken(id) {
                Some(d) => crate::date_view::date_text(&d),
                None => {
                    let t = taken.unwrap_or(p.modified);
                    format!("{} {}", library::fmt_date(t), library::fmt_time(t))
                }
            };
            return selection_text(&[(p.name.clone(), p.modified, p.bytes)], Some(&date), dims);
        }
        if tray.is_empty() {
            return crate::i18n::tr!("selection-none");
        }
        // several pictures: only their dates and sizes count (no copies of their names)
        let of = |id: &usize| self.photos.get(*id).map(|p| (p.modified, p.bytes));
        several_text(tray.len(), tray.iter().filter_map(of))
    }

    /// Photos an action applies to: the tray, or the open photo in the editor.
    pub fn targets(&self) -> Vec<usize> {
        if self.view == View::Edit {
            vec![self.edit.id]
        } else {
            self.tray()
        }
    }

    // ----------------------------------------------------------------- edits

    /// Change a picture's edit steps. Every change made in the window goes through here: for
    /// the picture open in the editor the list as it was is kept for Undo, the thumbnail is
    /// made again, and the library is marked as changed.
    ///
    /// `gesture` names what the user is in the middle of ("adjust" while a slider of the
    /// adjustment is dragged…): changes with the same name made until the mouse button is let
    /// go are one Undo step. "" is a change on its own (a button).
    pub fn change_edits(&mut self, id: usize, gesture: &'static str, change: impl FnOnce(&mut Vec<EditOp>)) {
        if id >= self.photos.len() {
            return;
        }
        let before = self.edits(id);
        let mut after = before.clone();
        change(&mut after);
        if after == before {
            return;
        }
        if self.edit.id == id {
            let same = !gesture.is_empty() && self.edit.gesture == Some(gesture);
            if !same {
                self.edit.undo.push(before);
                if self.edit.undo.len() > 200 {
                    self.edit.undo.remove(0);
                }
            }
            self.edit.gesture = (!gesture.is_empty()).then_some(gesture);
            self.edit.redo.clear();
        }
        self.meta_mut(id).edits = after;
        self.refresh_thumb(id);
    }

    /// Add a step at its place in the picture's edits (`steps::put`).
    pub fn push_edit(&mut self, id: usize, op: EditOp) {
        self.change_edits(id, "", |e| crate::steps::put(e, op));
    }

    /// Copy a picture's edits (all but red-eye fixes, which belong to that picture's eyes).
    pub fn copy_edits(&mut self, id: usize) {
        let ops = imaging::copyable_edits(&self.edits(id));
        if ops.is_empty() {
            self.toast(crate::i18n::tr!("copy-no-edits"));
            return;
        }
        let n = ops.len();
        self.copied_edits = Some(ops);
        self.toast(crate::i18n::tr!("copied-edits", n = n));
    }

    /// Put the copied edits into each picture's own (`steps::merge`: a copied adjustment, look,
    /// crop or border takes the place of the picture's).
    pub fn paste_edits(&mut self, ids: &[usize]) {
        let Some(ops) = self.copied_edits.clone() else {
            self.toast(crate::i18n::tr!("paste-first"));
            return;
        };
        let ids: Vec<usize> = ids.iter().copied().filter(|&id| id < self.photos.len()).collect();
        for &id in &ids {
            self.change_edits(id, "", |e| crate::steps::merge(e, &ops));
        }
        let n = ids.len();
        self.toast(crate::i18n::tr!("pasted-edits", n = n));
    }

    pub fn rotate(&mut self, ids: &[usize], dir: i32) {
        for &id in ids {
            self.change_edits(id, "", |e| crate::steps::turn(e, dir));
        }
    }

    /// Set the flag on all of `ids`; when they all have it already, clear it instead.
    pub fn toggle_flag(&mut self, ids: &[usize], flag: Flag) {
        let ids: Vec<usize> = ids.iter().copied().filter(|&id| id < self.photos.len()).collect();
        let all = !ids.is_empty() && ids.iter().all(|&id| self.flag(id) == flag);
        let new = if all { Flag::None } else { flag };
        for id in ids {
            self.meta_mut(id).flag = new;
        }
    }

    pub fn set_flag(&mut self, ids: &[usize], flag: Flag) {
        let n = self.photos.len();
        for &id in ids.iter().filter(|&&id| id < n) {
            self.meta_mut(id).flag = flag;
        }
    }

    /// Give `ids` this many stars (0 clears the rating).
    pub fn set_rating(&mut self, ids: &[usize], stars: u8) {
        let stars = stars.min(library::MAX_RATING);
        let n = self.photos.len();
        for &id in ids.iter().filter(|&&id| id < n) {
            self.meta_mut(id).rating = stars;
        }
    }

    /// Take back the last change made to the open picture's edits in this editing session.
    pub fn undo(&mut self) {
        let id = self.edit.id;
        if id >= self.photos.len() {
            return;
        }
        if let Some(list) = self.edit.undo.pop() {
            let now = std::mem::replace(&mut self.meta_mut(id).edits, list);
            self.edit.redo.push(now);
            self.edit.gesture = None;
            self.refresh_thumb(id);
        }
    }

    pub fn redo(&mut self) {
        let id = self.edit.id;
        if id >= self.photos.len() {
            return;
        }
        if let Some(list) = self.edit.redo.pop() {
            let now = std::mem::replace(&mut self.meta_mut(id).edits, list);
            self.edit.undo.push(now);
            self.edit.gesture = None;
            self.refresh_thumb(id);
        }
    }

    /// The picture's edits changed: its thumbnail has to be made again. Without edits that is
    /// done at once; with edits, when the thumbnail is next drawn (`want_thumb`), a few per
    /// frame, so that pasting edits onto many pictures does not hold up the window.
    pub fn refresh_thumb(&mut self, id: usize) {
        if !self.thumb_base.contains_key(&id) {
            return;
        }
        if self.meta(id).is_none_or(|m| m.edits.is_empty()) {
            self.stale_thumbs.remove(&id);
            self.render_thumb(id);
        } else {
            self.stale_thumbs.insert(id);
            self.ctx.request_repaint();
        }
    }

    fn render_thumb(&mut self, id: usize) {
        if let Some(base) = self.thumb_base.get(&id) {
            let edits = self.edits(id);
            let img = if edits.is_empty() { base.clone() } else { imaging::apply_all(base, &edits) };
            // a new shape (first seen, turned, cropped): the grid's rows change
            let shape = img.width() as f32 / img.height().max(1) as f32;
            if (self.aspect_of(id) / shape - 1.0).abs() > 0.005 {
                self.shape_rev += 1;
            }
            let tex = self.ctx.load_texture(format!("thumb{id}"), picture_image(&img), TextureOptions::LINEAR);
            self.thumbs.insert(id, tex);
        }
    }

    /// A grid tile `long_px` pixels on its longest side: `want_thumb`, and a sharper thumbnail
    /// when the usual one would be enlarged (large tiles, high-density screens). The usual one
    /// stays on screen until it arrives.
    pub fn want_sharp_thumb(&mut self, id: usize, long_px: f32) {
        self.want_thumb(id);
        let small = library::THUMB_DIM as f32 * 1.1;
        if long_px > small
            && self.thumbs.contains_key(&id)
            && !self.sharp_thumbs.contains(&id)
            && !self.sharp_req.contains(&id)
            // a picture smaller than a thumbnail has nothing sharper to give
            && self.thumb_base.get(&id).is_some_and(|b| b.width().max(b.height()) >= library::THUMB_DIM)
            && let Some(p) = self.photos.get(id)
        {
            self.sharp_req.insert(id);
            self.lib.request(Job::Thumb { id, key: p.key.clone(), dim: library::SHARP_THUMB_DIM }, false);
        }
    }

    /// A thumbnail about to be drawn: remember it is in use, and ask for it when it is missing.
    pub fn want_thumb(&mut self, id: usize) {
        self.thumb_seen.insert(id, self.ctx.input(|i| i.time));
        if self.stale_thumbs.contains(&id) {
            // not while a slider of this picture is being dragged: once it is let go
            let dragging = self.view == View::Edit && id == self.edit.id && self.edit.gesture.is_some();
            if !dragging && self.thumb_budget > 0 {
                self.thumb_budget -= 1;
                self.stale_thumbs.remove(&id);
                self.render_thumb(id);
            } else {
                self.ctx.request_repaint();
            }
        }
        if !self.thumbs.contains_key(&id) && !self.stale_thumbs.contains(&id) {
            self.request_thumb(id);
        }
    }

    /// Keep at most MAX_THUMBS thumbnails (about 200 KB each, in memory and on the graphics
    /// card): forget the ones not drawn for the longest time. Their shape is kept for the layout;
    /// they come back from the disk cache when needed.
    fn trim_thumbs(&mut self) {
        // counted in usual thumbnails: a sharp one has four times the pixels
        const MAX_THUMBS: usize = 1200;
        const KEEP: usize = 1000;
        let weight = |sharp: &HashSet<usize>, id: &usize| if sharp.contains(id) { 4 } else { 1 };
        let mut total: usize = self.thumbs.keys().map(|id| weight(&self.sharp_thumbs, id)).sum();
        if total <= MAX_THUMBS {
            return;
        }
        let mut by_age: Vec<(f64, usize)> = self.thumbs.keys().map(|id| (self.thumb_seen.get(id).copied().unwrap_or(0.0), *id)).collect();
        by_age.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, id) in &by_age {
            if total <= KEEP {
                break;
            }
            total = total.saturating_sub(weight(&self.sharp_thumbs, &id));
            self.sharp_thumbs.remove(&id);
            self.sharp_req.remove(&id);
            if let Some(tex) = self.thumbs.remove(&id) {
                let [w, h] = tex.size();
                self.thumb_aspect.insert(id, w as f32 / h.max(1) as f32);
            }
            self.thumb_base.remove(&id);
            self.stale_thumbs.remove(&id);
            self.thumb_req.remove(&id);
            self.thumb_seen.remove(&id);
        }
    }

    pub fn request_thumb(&mut self, id: usize) {
        if !self.thumb_req.contains(&id) {
            self.thumb_req.insert(id);
            self.lib.request(Job::Thumb { id, key: self.photos[id].key.clone(), dim: library::THUMB_DIM }, false);
        }
    }

    pub fn request_big(&mut self, id: usize, urgent: bool) {
        if id < self.photos.len() && !self.big.contains_key(&id) && !self.big_req.contains(&id) && !self.big_failed.contains(&id) {
            self.big_req.insert(id);
            self.lib.request(Job::Big { id, key: self.photos[id].key.clone() }, urgent);
        }
    }

    /// The large, edited picture for the editor or slideshow (None while it loads).
    pub fn big_texture(&mut self, id: usize, extra: &[EditOp]) -> Option<TextureHandle> {
        let mut ops = self.edits(id);
        ops.extend_from_slice(extra);
        self.big_ops_texture(id, &ops)
    }

    /// The large picture with these edit steps. The picture as it is before the first step that
    /// differs from the last render is kept, so that changing one step (a slider being dragged)
    /// applies only that step and the ones after it, not the whole list.
    pub fn big_ops_texture(&mut self, id: usize, ops: &[EditOp]) -> Option<TextureHandle> {
        self.request_big(id, true);
        let entry = self.big.get_mut(&id)?;
        let mut same = 0;
        if let Some((cached, tex)) = &entry.tex {
            if cached.as_slice() == ops {
                return Some(tex.clone());
            }
            same = cached.iter().zip(ops).take_while(|(a, b)| a == b).count();
        }
        // never the whole list: the last step is always applied to the kept picture
        let same = same.min(ops.len().saturating_sub(1));
        let img = if same == 0 {
            entry.stage = None;
            imaging::apply_all(&entry.base, ops)
        } else {
            if !entry.stage.as_ref().is_some_and(|(steps, _)| steps.as_slice() == &ops[..same]) {
                entry.stage = Some((ops[..same].to_vec(), imaging::apply_all(&entry.base, &ops[..same])));
            }
            match &entry.stage {
                Some((_, stage)) => imaging::apply_all(stage, &ops[same..]),
                None => imaging::apply_all(&entry.base, ops),
            }
        };
        entry.hist = Some(histogram(&img));
        let tex = self.ctx.load_texture(format!("big{id}"), picture_image(&img), TextureOptions::LINEAR);
        entry.tex = Some((ops.to_vec(), tex.clone()));
        Some(tex)
    }

    /// The large picture with a given edit list, next to the edited one (an empty list = the
    /// picture as it is on disk: the original shown while its button is held).
    pub fn big_version_texture(&mut self, id: usize, ops: &[EditOp]) -> Option<TextureHandle> {
        self.request_big(id, true);
        let entry = self.big.get_mut(&id)?;
        if let Some((cached, tex)) = &entry.alt_tex
            && cached == ops {
                return Some(tex.clone());
            }
        let img = imaging::apply_all(&entry.base, ops);
        let tex = self.ctx.load_texture(format!("alt{id}"), picture_image(&img), TextureOptions::LINEAR);
        entry.alt_tex = Some((ops.to_vec(), tex.clone()));
        Some(tex)
    }

    // ------------------------------------------------------- two pictures side by side

    /// One picture, or two side by side.
    pub fn set_compare(&mut self, mode: CompareMode) {
        if self.edit.compare == mode {
            return;
        }
        self.edit.compare = mode;
        self.edit.focus_second = false;
        if mode != CompareMode::Single {
            self.edit.tool = Tool::None;
            self.edit.sel = None;
        }
    }

    /// With two pictures shown: edit the other one.
    pub fn swap_2up_focus(&mut self) {
        if self.edit.compare == CompareMode::TwoPhotos
            && let Some(o) = self.compare_partner()
        {
            let cur = self.edit.id;
            self.set_edit_photo(o);
            self.edit.other = Some(cur);
            self.edit.focus_second = !self.edit.focus_second;
        }
    }

    /// Go to another picture or back to the library.
    pub fn edit_go(&mut self, then: PendingLeave) {
        self.edit.focus_second = false;
        match then {
            PendingLeave::Library => {
                self.view = View::Library;
                self.edit.tool = Tool::None;
                self.scroll_to_photo = Some(self.edit.id);
            }
            PendingLeave::Photo(id) => {
                self.set_edit_photo(id);
                self.edit.other = None;
            }
        }
    }

    /// Real photo pixels per pixel of the preview picture (None until the preview is loaded).
    pub fn real_scale(&mut self, id: usize) -> Option<f32> {
        let base_w = self.big.get(&id)?.base.width().max(1);
        let (w, _) = self.real_dims_of(id).unwrap_or((base_w, 1));
        Some(w.max(1) as f32 / base_w as f32)
    }

    /// The photo's real size in pixels, read once from the file header.
    pub fn real_dims_of(&mut self, id: usize) -> Option<(u32, u32)> {
        if !self.real_dims.contains_key(&id) {
            let d = self.lib.source_dims(&self.photos.get(id)?.key)?;
            self.real_dims.insert(id, d);
        }
        self.real_dims.get(&id).copied()
    }

    /// Camera information (EXIF) of a photo, read once and kept.
    pub fn camera_info(&mut self, id: usize) -> Option<Arc<crate::exifinfo::CameraInfo>> {
        if !self.exif_cache.contains_key(&id) {
            let p = self.photos.get(id)?;
            let info = self.lib.camera_info(&p.key).map(Arc::new);
            if let Some(t) = info.as_ref().and_then(|i| i.thumbnail.as_ref()) {
                let tex = self.ctx.load_texture(format!("exifthumb{id}"), picture_image(t), TextureOptions::LINEAR);
                self.exif_thumbs.insert(id, tex);
            }
            self.exif_cache.insert(id, info);
        }
        self.exif_cache.get(&id).cloned().flatten()
    }

    /// Ask for a sharp render of the picture with these edits (one at a time; a newer request
    /// follows when the edits changed while it was being made).
    pub fn want_zoom_render(&mut self, id: usize, ops: &[EditOp]) {
        if matches!(&self.edit.zoom_tex, Some((zid, zops, _, _)) if *zid == id && zops == ops) {
            return;
        }
        if self.edit.zoom_req.is_some() {
            return;
        }
        self.edit.zoom_req = Some((id, ops.to_vec()));
        self.lib.request(Job::Zoom { id, key: self.photos[id].key.clone(), ops: ops.to_vec() }, true);
    }

    /// The picture shown next to the edited one in "A|B" view.
    pub fn compare_partner(&self) -> Option<usize> {
        let id = self.edit.id;
        if let Some(o) = self.edit.other.filter(|&o| o != id && o < self.photos.len()) {
            return Some(o);
        }
        let list = &self.edit.list;
        let pos = list.iter().position(|&x| x == id)?;
        list.get(pos + 1).or_else(|| pos.checked_sub(1).and_then(|p| list.get(p))).copied()
    }


    // ----------------------------------------------------------------- actions

    /// Open a picture in the editor. With several pictures selected (and this one among them)
    /// the editor steps through those, in the list's order, and the selection is kept; otherwise
    /// through the whole list.
    pub fn open_editor(&mut self, id: usize) {
        let mut list = self.visible_flat();
        if self.selection.len() > 1 && self.selection.contains(&id) {
            list.retain(|x| self.selection.contains(x));
        }
        if !list.contains(&id) {
            list = vec![id];
        }
        self.edit.list = list;
        if self.view != View::Edit {
            self.edit.advanced = self.store.edit_advanced;
        }
        self.set_edit_photo(id);
        self.edit.focus_second = false;
        self.edit.other = None;
        self.view = View::Edit;
    }

    pub fn set_edit_photo(&mut self, id: usize) {
        if self.edit.id != id {
            // Undo is per picture, for as long as it is open
            self.edit.undo.clear();
            self.edit.redo.clear();
        }
        self.edit.gesture = None;
        self.edit.crop_grip = None;
        self.edit.id = id;
        self.edit.tool = Tool::None;
        self.edit.sel = None;
        self.edit.drag_start = None;
        self.edit.angle = 0.0;
        // keep the zoom level when moving between pictures, but start centred
        self.edit.pan = egui::Vec2::ZERO;
        // a selection of several pictures stays (the editor steps through them); a single one
        // follows the picture shown, so the library shows where the editor was
        if !(self.selection.len() > 1 && self.selection.contains(&id)) {
            self.selection.clear();
            self.selection.insert(id);
        }
        self.anchor = Some(id);
        // preload neighbours
        if let Some(pos) = self.edit.list.iter().position(|&x| x == id)
            && let Some(&n) = self.edit.list.get(pos + 1) {
                self.request_big(n, false);
            }
    }

    pub fn start_slideshow(&mut self, list: Vec<usize>, start: usize) {
        let settings = self.store.slideshow.clone();
        self.start_show(list, start, settings, false);
    }

    /// The full-screen viewer: the slideshow from `start`, cutting from one picture to the next
    /// without pan and zoom, advancing by itself, with the music when a music file is chosen.
    pub fn start_viewer(&mut self, list: Vec<usize>, start: usize) {
        let mut settings = self.store.slideshow.clone();
        settings.auto_advance = true;
        settings.fade = false;
        settings.motion = false;
        settings.music_on = settings.music.is_some();
        self.start_show(list, start, settings, true);
    }

    fn start_show(&mut self, list: Vec<usize>, start: usize, settings: crate::slides::SlideSettings, viewer: bool) {
        if list.is_empty() {
            self.toast(crate::i18n::tr!("no-pictures-to-show"));
            return;
        }
        let now = self.ctx.input(|i| i.time);
        let pos = list.iter().position(|&x| x == start).unwrap_or(0);
        let music = self.start_music(&settings);
        self.slide = Some(Slideshow { list, pos, playing: true, started: now, prev: None, paused_at: None, from: self.view, last_move: now, music, settings, viewer, video: None });
        self.view = View::Slideshow;
        if self.shot.is_none() {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
    }

    /// The gecko icon as a texture (for the sidebar), made once.
    pub fn app_icon(&mut self) -> TextureHandle {
        if let Some(t) = &self.icon_tex {
            return t.clone();
        }
        let img = image::load_from_memory(crate::ICON_64).map(|i| i.to_rgba8()).unwrap_or_else(|_| RgbaImage::from_pixel(1, 1, image::Rgba([217, 71, 138, 255])));
        let tex = self.ctx.load_texture("app_icon", to_color_image(&img), TextureOptions::LINEAR);
        self.icon_tex = Some(tex.clone());
        tex
    }

    /// Listen for commands from the MCP server (problems only disable it).
    fn start_control(&mut self) {
        let Some(file) = crate::control::control_path() else { return };
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = self.ctx.clone();
        match crate::control::start(file, tx, move || ctx.request_repaint()) {
            Ok(server) => self.control = Some((server, rx)),
            Err(e) => eprintln!("control connection not available: {e}"),
        }
    }

    /// Run the commands the MCP server sent; slow ones finish on their own thread.
    fn run_control_requests(&mut self) {
        let requests: Vec<crate::control::Request> = match &self.control {
            Some((_, rx)) => rx.try_iter().collect(),
            None => return,
        };
        for r in requests {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::commands::run(self, &r.command, &r.args)))
                .unwrap_or_else(|_| Err("unexpected error".into()));
            match outcome {
                Ok(crate::commands::Outcome::Now(reply)) => {
                    let _ = r.reply.send(Ok(reply));
                }
                Ok(crate::commands::Outcome::Later(work)) => {
                    let reply = r.reply;
                    std::thread::spawn(move || {
                        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| Err("unexpected error".into()));
                        let _ = reply.send(res);
                    });
                }
                Err(e) => {
                    let _ = r.reply.send(Err(e));
                }
            }
        }
    }

    /// The slideshow's music, when it is switched on (problems are reported, not fatal).
    pub fn start_music(&mut self, s: &crate::slides::SlideSettings) -> Option<crate::slides::Music> {
        if !s.music_on || self.shot.is_some() {
            return None;
        }
        let path = s.music.clone()?;
        match crate::slides::Music::start(&path) {
            Ok(m) => Some(m),
            Err(e) => {
                self.toast(crate::i18n::tr!("music-error", error = e.to_string()));
                None
            }
        }
    }

    pub fn stop_slideshow(&mut self) {
        if let Some(s) = self.slide.take() {
            self.view = if s.from == View::Edit { View::Edit } else { View::Library };
            if s.from == View::Edit
                && let Some(&id) = s.list.get(s.pos) {
                    self.set_edit_photo(id);
                }
        } else {
            self.view = View::Library;
        }
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
    }

    /// A short note that goes away by itself.
    pub fn toast(&mut self, text: impl Into<String>) {
        self.notice(text.into(), false, Some(3.5), None);
    }

    /// Something went wrong: the message stays until the user closes it.
    pub fn error(&mut self, text: impl Into<String>) {
        self.notice(text.into(), true, None, None);
    }

    /// What was just done, with a button to take it back for a few seconds.
    pub fn undoable(&mut self, text: impl Into<String>, undo: Undo) {
        self.notice(text.into(), false, Some(8.0), Some(NoticeAction::Undo(undo)));
    }

    fn notice(&mut self, text: String, error: bool, life: Option<f64>, action: Option<NoticeAction>) {
        let born = self.ctx.input(|i| i.time);
        // the same words again replace the earlier ones (a repeated note, a retried save)
        self.notices.retain(|n| n.text != text);
        self.notices.push(Notice { text, error, born, life, action });
        // a handful at most: the oldest short notes make room
        while self.notices.len() > 5 {
            let at = self.notices.iter().position(|n| n.life.is_some()).unwrap_or(0);
            self.notices.remove(at);
        }
        self.ctx.request_repaint();
    }

    /// Put back what a notice's Undo button stands for.
    pub fn undo_action(&mut self, undo: Undo) {
        match undo {
            Undo::Album { at, album } => {
                let at = at.min(self.store.albums.len());
                // albums after it move down again
                if let Source::Album(i) = &mut self.source
                    && *i >= at
                {
                    *i += 1;
                }
                self.store.albums.insert(at, album);
                self.dirty = true;
            }
            Undo::Root { at, path } => {
                if !self.store.roots.contains(&path) {
                    let at = at.min(self.store.roots.len());
                    self.store.roots.insert(at, path);
                    self.dirty = true;
                    self.rescan();
                }
            }
            Undo::LutPreset { at, preset } => self.restore_lut_preset(at, preset),
            Undo::Stacks { unstacked, covers } => {
                self.store.unstacked = unstacked;
                self.store.stack_covers = covers;
                self.stacks_changed();
            }
            Undo::Excluded(path) => {
                let before = self.store.excluded.len();
                self.store.excluded.retain(|e| *e != path);
                if self.store.excluded.len() != before {
                    self.dirty = true;
                    self.rescan();
                }
            }
            Undo::Folders { roots, excluded } => {
                self.store.roots = roots;
                self.store.excluded = excluded;
                self.dirty = true;
                self.rescan();
            }
            Undo::Moved(done) => self.move_back(done),
            Undo::Renamed { transaction, accept_sidecars } => self.undo_batch_rename(transaction, accept_sidecars),
            Undo::Dates(before) => self.undo_dates(before),
            Undo::Places(before) => self.undo_places(before),
            Undo::Faces(before) => {
                // the groups follow in `faces_tick`
                for (key, notes) in before {
                    self.store.meta.entry(key).or_default().faces = notes;
                }
                self.dirty = true;
            }
            Undo::People { names, merged, refused } => {
                // the lists follow in `faces_tick`
                self.store.person_names = names;
                self.store.person_merged = merged;
                self.store.refused_names = refused;
                self.dirty = true;
            }
            Undo::PersonRemoved { names, texts, hidden, typed } => {
                self.store.person_names = names;
                self.store.person_texts = texts;
                self.store.hidden_groups = hidden;
                for (key, people) in typed {
                    self.store.meta.entry(key).or_default().people = people;
                }
                self.dirty = true;
                self.people_changed();
            }
            Undo::Tags { meta, parents } => {
                for (key, tags, not_tags) in meta {
                    let m = self.store.meta.entry(key).or_default();
                    m.tags = tags;
                    m.not_tags = not_tags;
                }
                self.store.tag_parents = parents;
                self.dirty = true;
            }
            Undo::Edits(list) => {
                for (key, edits) in list {
                    if let Some(&id) = self.key_index.get(&key) {
                        self.meta_mut(id).edits = edits;
                        self.refresh_thumb(id);
                    }
                }
            }
        }
    }

    /// Start a piece of background work the user watches in the status bar (progress, Cancel).
    pub fn start_task(&mut self, label: impl Into<String>) -> crate::backend::Task {
        let id = self.next_task;
        self.next_task += 1;
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.tasks.push(RunningTask { id, label: label.into(), done: 0, total: 0, stop: stop.clone() });
        crate::backend::Task { id, stop }
    }

    pub fn add_library_folder(&mut self) {
        self.ask_file(craft_dialogs::FileDialog::folder().title(crate::i18n::tr!("choose-folder-dialog")), crate::file_dialogs::FileJob::LibraryFolder);
    }

    /// Watch the folder picked (`add_library_folder`).
    pub(crate) fn add_library_folder_at(&mut self, dir: &str) {
        match self.store.add_root(dir) {
            Ok(()) => {
                self.dirty = true;
                self.rescan();
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn add_to_album(&mut self, idx: usize, ids: &[usize]) {
        if self.refuse_view_only(idx) {
            return;
        }
        // a stack goes into the album whole
        let mut keys: Vec<String> = self.with_stacks(ids).iter().map(|&id| self.photos[id].key.clone()).collect();
        // a server album holds only the server's pictures
        let server = self.store.albums.get(idx).is_some_and(|a| a.server);
        let before = keys.len();
        if server {
            keys.retain(|k| crate::remote::is_remote(k));
        }
        if keys.len() < before {
            let n = before - keys.len();
            self.toast(crate::i18n::tr!("immich-album-local-left", n = n));
        }
        if keys.is_empty() && before > 0 {
            return;
        }
        if let Some(a) = self.store.albums.get_mut(idx) {
            let mut n = 0;
            for k in keys {
                if !a.keys.contains(&k) {
                    a.keys.push(k);
                    n += 1;
                }
            }
            let name = a.name.clone();
            self.dirty = true;
            self.toast(crate::i18n::tr!("added-to-album", n = n, name = name.as_str()));
        }
    }

    /// Ask whether to move the library's rejected pictures to the trash.
    pub fn ask_trash_rejects(&mut self) {
        // a rejected stack (its cover rejected, as a closed tile is) goes whole
        let ids: Vec<usize> = (0..self.photos.len()).filter(|&id| !self.photos[id].is_sample() && self.flag(id) == Flag::Reject).collect();
        let covers: Vec<usize> = ids.iter().copied().filter(|&id| self.stacks.members(id).is_some_and(|m| m[0] == id)).collect();
        let mut ids = [ids, self.with_stacks(&covers)].concat();
        ids.sort_unstable();
        ids.dedup();
        let rejects: Vec<&Photo> = ids.iter().filter_map(|&id| self.photos.get(id)).collect();
        if rejects.is_empty() {
            self.toast(if self.using_samples { crate::i18n::tr!("trash-samples") } else { crate::i18n::tr!("trash-no-rejects") });
            return;
        }
        let bytes = rejects.iter().map(|p| p.bytes).sum();
        let keys = rejects.iter().map(|p| p.key.clone()).collect();
        self.dialog = Some(Dialog::Trash { keys, bytes, rejects: true });
    }

    /// Move these files to the trash in the background; the library is scanned again after.
    pub fn trash_files(&mut self, keys: Vec<String>) {
        let task = self.start_task(crate::i18n::tr!("task-trash", n = keys.len()));
        self.rescan_after = Some(task.id);
        self.selection.clear();
        self.tray_set = None;
        self.lib.trash(task, keys);
    }

    /// Send these pictures of this computer to the Immich server signed in to, with their
    /// notes, in the background; how many were given to send.
    pub fn send_to_immich(&mut self, ids: &[usize]) -> usize {
        let ids = self.with_stacks(ids);
        self.send_to_immich_into(&ids, None)
    }

    /// `send_to_immich`, the pictures also put in the server's album `album` (by name).
    pub fn send_to_immich_into(&mut self, ids: &[usize], album: Option<String>) -> usize {
        let Some(account) = self.store.immich.clone() else { return 0 };
        let jobs: Vec<crate::immich::send::Job> = ids
            .iter()
            .filter_map(|&id| self.photos.get(id))
            .filter(|p| !p.is_sample() && !crate::remote::is_remote(&p.key))
            .map(|p| {
                let meta = self.store.meta.get(&p.key).cloned().unwrap_or_default();
                crate::immich::send::Job {
                    key: p.key.clone(),
                    tag_paths: meta.tags.iter().map(|t| crate::immich::tag_path(t, &self.store.tag_parents)).collect(),
                    albums: self.store.albums.iter().filter(|a| a.keys.contains(&p.key)).map(|a| a.name.clone()).chain(album.clone()).collect(),
                    meta,
                }
            })
            .collect();
        if jobs.is_empty() {
            return 0;
        }
        let n = jobs.len();
        let task = self.start_task(crate::i18n::tr!("task-send", n = n));
        self.lib.send_to_server(task, account, jobs);
        n
    }

    /// Copy these server pictures into `folder`, a folder of this computer, in the background;
    /// how many. Each new file gets the notes of the picture it came from
    /// (`Done::CopiedFromServer` → `copied_from_server`).
    pub fn copy_from_server(&mut self, ids: &[usize], folder: &str) -> usize {
        let jobs: Vec<crate::immich::copy::Job> = ids
            .iter()
            .filter_map(|&id| self.photos.get(id))
            .filter(|p| crate::remote::is_remote(&p.key))
            .map(|p| crate::immich::copy::Job { key: p.key.clone(), modified: p.modified })
            .collect();
        if jobs.is_empty() || crate::remote::is_remote(folder) {
            return 0;
        }
        let n = jobs.len();
        let task = self.start_task(crate::i18n::tr!("task-copy-from-server", n = n));
        self.lib.copy_from_server(task, jobs, std::path::PathBuf::from(folder));
        n
    }

    /// Server pictures were copied into a folder here: each new file gets the picture's notes
    /// (its edits too: they are for the same original), and the folders are scanned again to
    /// show it.
    pub fn copied_from_server(&mut self, pairs: Vec<(String, std::path::PathBuf)>) {
        if pairs.is_empty() {
            return;
        }
        for (from, to) in pairs {
            let to = to.to_string_lossy().to_string();
            if let Some(m) = self.store.meta.get(&from).cloned().filter(|m| !m.is_empty()) {
                self.store.meta.insert(to.clone(), m);
            }
            // this computer's albums that hold the server picture get its copy too
            for a in self.store.albums.iter_mut().filter(|a| !a.server && a.keys.contains(&from)) {
                if !a.keys.contains(&to) {
                    a.keys.push(to.clone());
                }
            }
        }
        self.dirty = true;
        self.rescan();
    }

    /// Pictures dropped on the server (`album`: on one of its albums): this computer's are sent
    /// to it (and put in that album), the server's own are put in the album.
    pub fn drop_on_server(&mut self, ids: &[usize], album: Option<usize>) {
        if album.is_some_and(|i| self.refuse_view_only(i)) {
            return;
        }
        let ids = self.with_stacks(ids);
        let (server, local): (Vec<usize>, Vec<usize>) = ids.iter().partition(|&&id| self.photos.get(id).is_some_and(|p| crate::remote::is_remote(&p.key)));
        if let Some(i) = album
            && !server.is_empty()
        {
            self.add_to_album(i, &server);
        }
        let name = album.and_then(|i| self.store.albums.get(i)).filter(|a| a.server).map(|a| a.name.clone());
        self.send_to_immich_into(&local, name);
    }

    /// Pictures dropped on a folder of this computer: the server's are copied into it.
    pub fn drop_on_folder(&mut self, fi: usize, ids: &[usize]) {
        let Some(path) = self.folders.get(fi).map(|f| f.path.clone()) else { return };
        if crate::remote::is_remote(&path) {
            return;
        }
        self.copy_from_server(ids, &path);
    }

    /// Publish edited versions of these server pictures to the server (those with edits), in
    /// the background; how many.
    pub fn publish_edited(&mut self, ids: &[usize]) -> usize {
        let ids: Vec<usize> = ids.iter().copied().filter(|&id| self.photos.get(id).is_some_and(|p| crate::remote::is_remote(&p.key)) && !self.edits(id).is_empty()).collect();
        if ids.is_empty() {
            return 0;
        }
        let jobs: Vec<crate::commands::ExportJob> = ids.iter().map(|&id| crate::commands::export_job(self, id)).collect();
        let task = self.start_task(crate::i18n::tr!("task-publish", n = jobs.len()));
        // full size, good quality, with the camera information; never a signature
        let mut opts = self.store.export_options(0, 92);
        opts.signature = None;
        // a version to look at in Immich's apps: sRGB, which every screen shows right
        opts.original_colours = false;
        self.lib.publish_edited(task, jobs, opts, self.store.export_location);
        ids.len()
    }

    /// Email: small copies of these pictures, attached to a new message in the mail program, in
    /// the background.
    pub fn email(&mut self, ids: &[usize]) {
        if ids.is_empty() {
            self.toast(crate::i18n::tr!("export-select-first"));
            return;
        }
        let jobs: Vec<crate::commands::ExportJob> = ids.iter().map(|&id| crate::commands::export_job(self, id)).collect();
        let task = self.start_task(crate::i18n::tr!("task-email", n = jobs.len()));
        let subject = self.tray_title();
        self.lib.email(task, jobs, subject, self.store.export_location, self.store.export_options(0, 0));
    }

    /// A name for what is in the tray: the album, the person, or the folder of its first picture.
    pub fn tray_title(&self) -> String {
        match &self.source {
            Source::Album(i) => self.store.albums.get(*i).map(|a| a.name.clone()),
            Source::Person(n) => Some(n.clone()),
            _ => self.tray().first().and_then(|&id| self.photos.get(id)).and_then(|p| self.folders.get(p.folder)).map(|f| f.name.clone()),
        }
        .unwrap_or_else(|| crate::i18n::tr!("default-title"))
    }

    /// Open the web-gallery dialog for the tray, titled after what is shown.
    pub fn open_gallery_dialog(&mut self) {
        let title = self.tray_title();
        self.dialog = Some(Dialog::Gallery { title });
    }

    pub fn make_gallery(&mut self, ids: Vec<usize>, opts: crate::gallery::Options) {
        let dialog = craft_dialogs::FileDialog::folder().title(crate::i18n::tr!("gallery-folder-dialog"));
        self.ask_file_for_export(dialog, crate::file_dialogs::FileJob::Gallery { opts }, &ids);
    }

    /// Make the web gallery in a new folder inside `parent`, the folder picked (`make_gallery`).
    pub(crate) fn make_gallery_in(&mut self, ids: Vec<usize>, opts: crate::gallery::Options, parent: PathBuf) {
        let items: Vec<crate::gallery::Item> = ids
            .iter()
            .filter_map(|&id| {
                let p = self.photos.get(id)?;
                let caption = self.meta(id).map(|m| m.caption.clone()).unwrap_or_default();
                Some((p.key.clone(), p.name.clone(), self.edits(id), caption))
            })
            .collect();
        let task = self.start_task(crate::i18n::tr!("task-gallery", n = items.len()));
        self.lib.make_gallery(task, items, parent, opts);
    }

    pub fn make_movie(&mut self, ids: Vec<usize>, size: (u32, u32)) {
        let dialog = craft_dialogs::FileDialog::save().title(crate::i18n::tr!("movie-save-dialog")).file_name("Slideshow.mp4").filter(crate::i18n::tr!("filter-mp4"), &["mp4"]);
        self.ask_file_for_export(dialog, crate::file_dialogs::FileJob::Movie { size }, &ids);
    }

    /// Make the movie into `out`, the file picked (`make_movie`).
    pub(crate) fn make_movie_to(&mut self, ids: Vec<usize>, size: (u32, u32), out: PathBuf) {
        let destination = match crate::movie::Destination::from_save_dialog(out) {
            Ok(destination) => destination,
            Err(e) => {
                self.error(crate::i18n::tr!("movie-failed", error = e.to_string()));
                return;
            }
        };
        let pictures: Vec<(String, Vec<EditOp>)> = ids.iter().filter_map(|&id| Some((self.photos.get(id)?.key.clone(), self.edits(id)))).collect();
        let task = self.start_task(crate::i18n::tr!("task-movie"));
        self.lib.make_movie(task, pictures, destination, size, self.store.slideshow.clone());
    }

    // ----------------------------------------------------------------- frame

    pub(crate) fn process_results(&mut self) {
        // a frame's share: when a flood of results arrives, the rest waits for the next frame
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_millis(8) {
            let Ok(done) = self.rx.try_recv() else { return };
            match done {
                Done::Thumb { id, key, dim, img } => {
                    if library::tracing() && self.thumbs.len() % 100 == 99 {
                        eprintln!("[trace] {} thumbnails at {:.1} s", self.thumbs.len() + 1, self.ctx.input(|i| i.time));
                    }
                    // by file path: the picture's number may have changed (a scan) since the request
                    let _ = id;
                    if let Some(&id) = self.key_index.get(&key) {
                        let sharp = dim == library::SHARP_THUMB_DIM;
                        if sharp {
                            self.sharp_req.remove(&id);
                            // not made: the usual one stays, and it is not asked for again
                            self.sharp_thumbs.insert(id);
                        }
                        match img {
                            // a usual one arriving after the sharp one is not needed
                            Some(_) if !sharp && self.sharp_thumbs.contains(&id) && self.thumb_base.contains_key(&id) => {}
                            Some(img) => {
                                self.thumb_base.insert(id, img);
                                self.refresh_thumb(id);
                            }
                            None if sharp => {}
                            None => {
                                self.thumb_failed.insert(id);
                            }
                        }
                    }
                }
                Done::Big { id, key, img } => {
                    let _ = id;
                    if let Some(&id) = self.key_index.get(&key) {
                        self.big_req.remove(&id);
                        if let Some(img) = img {
                            self.big.insert(id, BigEntry { base: img, stage: None, tex: None, alt_tex: None, hist: None });
                            self.big_order.push_back(id);
                            while self.big_order.len() > 8 {
                                if let Some(old) = self.big_order.pop_front() {
                                    if old != self.edit.id {
                                        self.big.remove(&old);
                                    } else {
                                        self.big_order.push_back(old);
                                    }
                                }
                            }
                        } else {
                            // not asked for again: the editor would otherwise decode a damaged
                            // or vanished file over and over
                            self.big_failed.insert(id);
                            self.thumb_failed.insert(id);
                        }
                    }
                }
                Done::Zoom { id, key, ops, img, unedited_width, display } => {
                    self.edit.zoom_req = None;
                    let _ = id;
                    // made for another monitor profile: asked for again when drawn
                    if let Some(&id) = self.key_index.get(&key)
                        && id == self.edit.id
                        && display == crate::cms::display_generation()
                        && let Some(img) = img {
                            let real_w = self.lib.source_dims(&key).map(|d| d.0).unwrap_or(unedited_width);
                            let r = real_w.max(1) as f32 / unedited_width.max(1) as f32;
                            let tex = self.ctx.load_texture(format!("zoom{id}"), to_color_image(&img), TextureOptions::LINEAR);
                            self.edit.zoom_tex = Some((id, ops, tex, r));
                        }
                }
                Done::Cached(found, known) => {
                    // only before the first scan's result, which is what is on the disk now
                    if !self.scanned && !self.store.roots.is_empty() {
                        let mut found = found;
                        found.extend(self.found_of(true));
                        self.set_library(found, false);
                        for (key, d) in known {
                            let Some(&id) = self.key_index.get(&key) else { continue };
                            if let Some(dims) = d.dims {
                                self.real_dims.insert(id, dims);
                            }
                            if let Some(t) = d.taken {
                                self.taken.insert(id, t);
                            }
                            if let Some(s) = d.secs {
                                self.durations.insert(id, s);
                            }
                        }
                        self.shape_rev += 1;
                        self.taken_rev += 1;
                    }
                }
                Done::CopiedFromServer(pairs) => self.copied_from_server(pairs),
                Done::ServerFolders(found, known) => {
                    // the mirror's list only before the first sync's, as the catalogue cache
                    if known.is_some() && self.server_scanned {
                        continue;
                    }
                    if known.is_none() {
                        self.server_scanned = true;
                    }
                    // the server is gone meanwhile (signed out): nothing of it is shown
                    if !self.showing_server() {
                        continue;
                    }
                    let mut all = self.found_of(false);
                    all.extend(found);
                    self.set_library(all, false);
                    for (key, d) in known.unwrap_or_default() {
                        let Some(&id) = self.key_index.get(&key) else { continue };
                        if let Some(dims) = d.dims {
                            self.real_dims.insert(id, dims);
                        }
                        if let Some(t) = d.taken {
                            self.taken.insert(id, t);
                        }
                    }
                    self.shape_rev += 1;
                    self.taken_rev += 1;
                }
                Done::Scan(found, truncated, inis) => {
                    self.scanning = false;
                    self.scanned = true;
                    // sample pictures only for a library without folders or server: folders
                    // that can't be reached (a disk not plugged in) show as an empty library
                    // that says so
                    if found.is_empty() && self.store.roots.is_empty() {
                        self.set_library(library::sample_folders(), true);
                    } else {
                        // the server's pictures stay beside this computer's
                        let mut all = found;
                        all.extend(self.found_of(true));
                        self.set_library_with(all, false, inis);
                        self.catalogue_dirty = true;
                    }
                    self.show_imported_folder();
                    if truncated {
                        self.toast(crate::i18n::tr!("scan-truncated", n = fmt_count(library::SCAN_LIMIT)));
                    }
                }
                Done::Toast(m) => self.toast(m),
                Done::ServerChanged => {
                    if let Some(ch) = self.lib.server_changes() {
                        self.on_server_notes(ch);
                    }
                    // faces and people may have changed without any note
                    self.refresh_server_people();
                }
                // the status bar reads it each frame
                Done::RemoteStatus => {}
                Done::ThumbsForgotten(keys) => self.thumbs_forgotten(keys),
                Done::Moved(done) => self.moved_across(done),
                Done::NotTrashed(paths) => {
                    if self.dialog.is_none() {
                        self.dialog = Some(Dialog::DeleteForever { paths });
                    }
                }
                Done::Dropped(keys) => {
                    // not made: asked for again when the picture is drawn again
                    for key in keys {
                        if let Some(id) = self.key_index.get(&key) {
                            self.thumb_req.remove(id);
                            self.sharp_req.remove(id);
                        }
                    }
                }
                Done::File { key, dim, img } => {
                    if dim == library::BIG_DIM && self.collage.as_ref().is_some_and(|c| c.bg_key.as_deref() == Some(key.as_str())) {
                        self.on_collage_background(key, img);
                    } else if self.on_export_file(&key, img.as_ref()) {
                    } else {
                        self.on_import_file(key, dim, img);
                    }
                }
                Done::Filmstrip { key, index, count, img } => {
                    if let (Some(s), Some(img)) = (self.strip.as_mut(), img)
                        && s.key == key
                        && s.frames.len() == count
                    {
                        s.arrived(&self.ctx, index, &img);
                    }
                }
                Done::Dims(found) => {
                    self.dims_pending = false;
                    self.shape_rev += 1;
                    for (_, key, d) in found {
                        if let Some(&id) = self.key_index.get(&key)
                            && let Some(p) = self.photos.get(id)
                        {
                            // unknown (unreadable header): the usual 3:2 and the file's date,
                            // and don't ask again
                            self.real_dims.insert(id, d.dims.unwrap_or((3, 2)));
                            self.taken.insert(id, d.taken.unwrap_or(p.modified));
                            if let Some(s) = d.secs {
                                self.durations.insert(id, s);
                            }
                            self.taken_new = true;
                            self.catalogue_dirty = true;
                        }
                    }
                }
                Done::ImportList { source, items, truncated } => self.on_import_list(source, items, truncated),
                Done::ImportProgress { done, total } => {
                    if let Some(i) = self.importing.as_mut() {
                        i.done = done;
                        i.total = total;
                    }
                }
                Done::ImportDone { dest, summary, copied, problems } => self.on_import_done(dest, summary, copied, problems),
                Done::ImportPlan { round, plan } => self.on_import_plan(round, plan),
                Done::ImportNamed { dest, result, plan } => self.on_import_named(dest, result, plan),
                Done::CacheSizes { thumbs, tiles } => self.cache_sizes = Some((thumbs, tiles)),
                Done::FolderList(list, truncated) => self.folder_list(list, truncated),
                Done::HotFolder { folder, found, new } => self.hot_pictures(&folder, found, new),
                Done::Xmp(batch) => self.on_xmp(batch),
                Done::XmpWritten(key, seen) => {
                    crate::xmp_sync::record_write(&mut self.store, key, seen);
                    self.dirty = true;
                }
                Done::Analysis(progress) => self.analysis = progress,
                Done::Faces(index) => {
                    self.face_groups.index = Some(index);
                    self.people_changed();
                }
                Done::FaceCrops { key, crops } => self.face_crops_arrived(key, crops),
                Done::LooksLike(query, found) => self.on_looks_like(query, found),
                Done::ServerLooksLike(query, found) => self.on_server_looks_like(query, found),
                Done::TagProposals(n, found) => self.on_tag_proposals(n, found),
                Done::Geotag(n, read) => self.on_geotag(n, read),
                Done::LutImported { apply_to, result } => self.on_lut_imported(apply_to, result),
                // the Presets tab's tiles of My presets can be drawn now
                Done::LutsLoaded => self.look_previews = None,
                Done::Progress { task, done, total } => {
                    if let Some(t) = self.tasks.iter_mut().find(|t| t.id == task) {
                        (t.done, t.total) = (done, total);
                    }
                }
                Done::Report(report) => {
                    if let Some(id) = report.task {
                        self.tasks.retain(|t| t.id != id);
                        // a download may have ended
                        self.packs_at = f64::NEG_INFINITY;
                        if report.ok {
                            for (_, path) in self.roots_after.iter().filter(|(t, _)| *t == id) {
                                crate::commands::forget_root(&mut self.store, path);
                                self.dirty = true;
                            }
                        }
                        self.roots_after.retain(|(t, _)| *t != id);
                        if self.rescan_after == Some(id) {
                            self.rescan_after = None;
                            self.rescan();
                        }
                    }
                    if report.ok {
                        // long enough to read and to click "Show in folder"
                        let action = report.show.map(NoticeAction::Show);
                        self.notice(report.text, false, Some(if action.is_some() { 12.0 } else { 6.0 }), action);
                    } else {
                        let action = report.show.map(NoticeAction::Show);
                        self.notice(report.text, true, None, action);
                    }
                }
            }
        }
        // out of time with results still waiting: come back next frame
        self.ctx.request_repaint();
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.shot.clone() else { return };
        self.frames += 1;
        ctx.request_repaint();
        let taken = self.shot_slot.lock().unwrap().take();
        if let Some(img) = taken {
            let [w, h] = img.size;
            let raw: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = RgbaImage::from_raw(w as u32, h as u32, raw) {
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = buf.save(&path) {
                    eprintln!("could not save screenshot: {e}");
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let loaded = self.thumb_req.iter().all(|id| self.thumbs.contains_key(id) || self.thumb_failed.contains(id))
            && self.edit.zoom_req.is_none()
            && self.big_req.is_empty()
            && !self.geo.tiles_pending();
        if !self.shot_requested && self.frames >= 120 && (loaded || self.frames > 900) {
            self.shot_requested = true;
            let slot = self.shot_slot.clone();
            let c2 = ctx.clone();
            ctx.request_screenshot(move |img| {
                *slot.lock().unwrap() = Some(img);
                c2.request_repaint();
            });
        }
        if self.frames > 3000 {
            eprintln!("screenshot timed out");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    pub fn text_focused(&self) -> bool {
        self.ctx.memory(|m| m.focused().is_some())
    }
}


/// A count with thousands separators from 1000 up.
pub fn fmt_count(n: usize) -> String {
    crate::locale::group(n as u64)
}

/// The selection line of the status bar: "No Selection"; for one picture its name, date, pixel
/// size and file size; for several their number, earliest and latest date (once when they read
/// the same) and total size on disk.
pub fn selection_text(items: &[(String, i64, u64)], one_date: Option<&str>, dims: Option<(u32, u32)>) -> String {
    match items {
        [] => crate::i18n::tr!("selection-none"),
        [(name, modified, bytes)] => {
            let date = one_date.map(str::to_string).unwrap_or_else(|| library::fmt_date(*modified));
            let (w, h) = dims.unwrap_or((0, 0));
            crate::i18n::tr!("selection-one", name = name.as_str(), date = date, w = w, h = h, size = library::fmt_bytes(*bytes))
        }
        _ => several_text(items.len(), items.iter().map(|i| (i.1, i.2))),
    }
}

/// The selection line for `count` pictures, from the (date, bytes) of each.
pub fn several_text(count: usize, items: impl Iterator<Item = (i64, u64)>) -> String {
    let (mut first, mut last, mut total) = (i64::MAX, i64::MIN, 0u64);
    for (date, bytes) in items {
        first = first.min(date);
        last = last.max(date);
        total = total.saturating_add(bytes);
    }
    if first > last {
        (first, last) = (0, 0);
    }
    let (a, b) = (library::fmt_date(first), library::fmt_date(last));
    let pictures = crate::i18n::tr!("selected-count", n = count, count = fmt_count(count));
    if a == b {
        crate::i18n::tr!("selection-several", pictures = pictures, a = a, size = library::fmt_bytes(total))
    } else {
        crate::i18n::tr!("selection-range", pictures = pictures, a = a, b = b, size = library::fmt_bytes(total))
    }
}

impl App {
    pub(crate) fn save_finished(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                if self.save_error.take().is_some() {
                    self.notices.retain(|n| !n.text.starts_with(&save_failed_prefix()));
                    self.toast(crate::i18n::tr!("save-ok-again"));
                }
            }
            Err(e) => {
                // still unsaved: it is tried again in a few seconds
                self.unsaved = true;
                if self.save_error.as_ref() != Some(&e) {
                    // stays until it works again or the user closes it
                    self.notices.retain(|n| !n.text.starts_with(&save_failed_prefix()));
                    self.error(crate::i18n::tr!("save-failed", prefix = save_failed_prefix(), error = e.to_string()));
                    self.save_error = Some(e);
                }
            }
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self) {
        // Closing the window saved everything in its last frame. On macOS the app can also end
        // without a close request (Quit in winit's app menu, ⌘Q, logging out): save what is left.
        self.save_catalogue(0.0, true);
        if let Some(result) = self.lib.take_saved(true) {
            self.save_finished(result);
        }
        if self.persist && (self.unsaved || self.dirty) {
            self.unsaved = false;
            self.dirty = false;
            self.lib.save(&mut self.store, true);
            if let Some(Err(e)) = self.lib.take_saved(true) {
                eprintln!("could not save the library: {e}");
            }
        }
        self.start_pending_update();
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.demo_input(ctx, raw);
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::theme::apply(ctx, crate::theme::Mode::from_name(&self.store.theme), crate::theme::Style::from_name(&self.store.style), false);
        let t0 = std::time::Instant::now();
        self.thumb_budget = 8;
        self.monitor_tick();
        self.process_results();
        library::trace_since("frame: results", t0, 30);
        // what the file pickers answered (file_dialogs.rs)
        self.file_answers();
        self.trim_thumbs();
        let t0 = std::time::Instant::now();
        self.geo_tick();
        library::trace_since("frame: geo", t0, 30);
        self.run_control_requests();
        let _ = self.import_ledger_tick();
        if self.analysis_paused != self.store.analysis_paused {
            self.analysis_paused = self.store.analysis_paused;
            self.lib.pause_analysis(self.analysis_paused);
        }
        self.handle_screenshot(ctx);
        let now = ctx.input(|i| i.time);
        self.smart_search_tick(ctx, now);
        self.ask_about_faces();
        self.faces_tick(now);
        let closing = ctx.input(|i| i.viewport().close_requested());
        // every change to the library's notes sets `dirty`: rebuild the cached lists once after
        // it (not on every frame until the save), and remember that there is something to save
        if std::mem::take(&mut self.dirty) {
            self.list_rev += 1;
            self.unsaved = true;
        }
        if self.taken_new && now - self.taken_at >= 1.0 {
            self.taken_new = false;
            self.taken_at = now;
            self.taken_rev += 1;
        } else if self.taken_new {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        self.save_catalogue(now, closing);
        // collect a finished background save (when closing, wait for it)
        if let Some(result) = self.lib.take_saved(closing) {
            self.save_finished(result);
        }
        // one save at a time: they share the temporary file
        if self.persist && self.unsaved && !self.lib.saving() && (closing || now - self.last_save > 3.0) {
            self.last_save = now;
            // changes made from here on set `dirty` again and are saved next time
            self.unsaved = false;
            // the window closes after this frame: write now
            self.lib.save(&mut self.store, closing);
            if let Some(result) = self.lib.take_saved(closing) {
                self.save_finished(result);
            }
        }
        if self.lib.saving() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        } else if self.unsaved && self.persist {
            ctx.request_repaint_after(std::time::Duration::from_secs(3));
        }
        // last, after everything above has seen the close request (the library is saved by
        // now): on macOS, quit through NSApplication instead of closing the window, which can
        // crash in AppKit (craft-quit); elsewhere the window closes as before
        craft_quit::on_close_request(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t0 = std::time::Instant::now();
        // the editor's video stops (its thread and sound end) once the editor is left
        if self.view != View::Edit && (self.player.is_some() || self.strip.is_some()) {
            self.player = None;
            self.strip = None;
        }
        match self.view {
            View::Library => self.library_ui(ui),
            View::Edit => self.edit_ui(ui),
            View::Slideshow => self.slideshow_ui(ui),
            View::Print => self.print_ui(ui),
            View::Collage => self.collage_ui(ui),
            View::Map => self.map_ui(ui),
            View::Import => self.import_ui(ui),
            View::Export => self.export_ui(ui),
        }
        library::trace_since(&format!("frame: {:?} view", self.view), t0, 30);
        // Ctrl+P opens printing from the library or the editor
        if crate::print::available()
            && matches!(self.view, View::Library | View::Edit)
            && self.dialog.is_none()
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::P))
        {
            self.open_print();
        }
        if matches!(self.view, View::Library | View::Edit)
            && self.dialog.is_none()
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Comma))
        {
            self.open_settings(crate::settings_view::SettingsSection::default());
        }
        self.dialogs(&ctx);
        self.toast_ui(&ctx);
        self.updates_ui(&ctx);
        // the file pickers asked for in this frame, owned by the window, answered on a later one
        self.file_dialogs.show_pending(Some(&*frame));
        // a change made in this frame is taken up (lists rebuilt, save planned) by the next one
        if self.dirty {
            ctx.request_repaint();
        }
    }
}

impl crate::commands::Host for App {
    fn store(&self) -> &Store {
        &self.store
    }
    fn store_mut(&mut self) -> &mut Store {
        self.dirty = true;
        &mut self.store
    }
    fn photos(&self) -> &[Photo] {
        &self.photos
    }
    fn folders(&self) -> &[Folder] {
        &self.folders
    }
    /// Known already (`App.taken`, read in batches by `Job::Dims`): no file is read.
    fn file_taken(&self, id: usize) -> Option<i64> {
        self.taken.get(&id).copied()
    }
    fn find(&self, key: &str) -> Option<usize> {
        self.key_index.get(key).copied()
    }
    fn changed(&mut self, id: usize) {
        self.dirty = true;
        self.refresh_thumb(id);
    }
    fn rescan(&mut self) {
        App::rescan(self);
    }
    fn moved(&mut self, pairs: &[(String, String)]) {
        self.dirty = true;
        self.paths_moved(pairs);
    }
    fn move_path(&mut self, from: &str, to: &str) -> Result<(), String> {
        self.lib.move_path(from, to)
    }
    fn rename_snapshot(&mut self, dirs: &[String]) -> crate::rename::Snapshot {
        self.lib.rename_snapshot(dirs)
    }
    fn rename_files(&mut self, moves: &[crate::rename::Move], tx: &crate::rename_tx::Tx) -> crate::rename::Executed {
        self.lib.rename_files(moves, tx)
    }
    /// None when this run saves nothing (a screenshot, a library of a newer version).
    fn library_file(&self) -> Option<std::path::PathBuf> {
        if self.persist { library::store_path() } else { None }
    }
    /// Save now and wait for it: a batch rename is over only once its record is on the disk.
    fn commit(&mut self) -> Result<(), String> {
        if !self.persist {
            return Err("this library is not saved".into());
        }
        if let Some(result) = self.lib.take_saved(true) {
            self.save_finished(result);
        }
        self.lib.save(&mut self.store, true);
        match self.lib.take_saved(true) {
            Some(Ok(())) => {
                self.save_finished(Ok(()));
                Ok(())
            }
            Some(Err(e)) => {
                self.save_finished(Err(e.clone()));
                Err(e)
            }
            None => Err("the library was not saved".into()),
        }
    }
    fn camera_facts(&mut self, keys: &[String]) -> std::collections::HashMap<String, crate::camera_numbers::Facts> {
        self.lib.camera_facts(keys)
    }
    fn show(&mut self, id: usize) -> Result<(), String> {
        if id >= self.photos.len() {
            return Err("no such picture".into());
        }
        self.open_editor(id);
        Ok(())
    }
    fn show_map(&mut self, ids: &[usize], title: String) -> Result<(), String> {
        if !ids.iter().any(|&id| self.location(id).is_some()) {
            return Err("none of these pictures has a location".into());
        }
        self.show_set_on_map(title, ids);
        Ok(())
    }
    fn file_gps(&mut self) -> &std::collections::HashMap<String, Option<crate::geo::LatLon>> {
        &self.geo.file_gps
    }
    fn faces(&self) -> Option<std::sync::Arc<crate::faces::FaceIndex>> {
        self.face_groups.index.clone()
    }
    fn analysis(&self) -> Option<crate::analysis::Progress> {
        Some(self.analysis)
    }
    fn delete_face_data(&mut self) -> Result<(), String> {
        self.delete_all_face_data()
    }
    fn copy_from_server(&mut self, ids: Vec<usize>, folder: String) -> Result<usize, String> {
        if !self.showing_server() {
            return Err("no Immich server is shown (show_server)".into());
        }
        Ok(App::copy_from_server(self, &ids, &folder))
    }
    fn send_to_server(&mut self, ids: Vec<usize>, album: Option<String>) -> Result<usize, String> {
        if self.store.immich.is_none() {
            return Err("not signed in to an Immich server".into());
        }
        if ids.iter().all(|&id| self.photos.get(id).is_some_and(|p| crate::remote::is_remote(&p.key))) {
            return Err("these pictures are on the server already: send_to_server sends pictures of this computer".into());
        }
        Ok(App::send_to_immich_into(self, &ids, album))
    }
    fn show_server(&mut self, shown: bool) -> Result<bool, String> {
        if self.store.immich.is_none() {
            return Err("not signed in to an Immich server".into());
        }
        self.show_immich(shown);
        Ok(self.showing_server())
    }
    fn publish_edited(&mut self, ids: Vec<usize>) -> Result<usize, String> {
        if !self.showing_server() {
            return Err("no Immich server is signed in to".into());
        }
        Ok(App::publish_edited(self, &ids))
    }
}

#[cfg(test)]
mod library_size_tests {
    use super::*;

    fn app_with_samples() -> App {
        let context = eframe::CreationContext::_new_kittest(egui::Context::default());
        App::new(&context, Some(PathBuf::from("unused.png")))
    }

    #[test]
    fn library_size_follows_catalogue_replacement() {
        let mut app = app_with_samples();
        assert!(app.library_bytes > 0);
        assert_eq!(app.library_bytes, app.photos.iter().map(|p| p.bytes).sum::<u64>());

        let scanned = |first, second| vec![
            ("pictures".into(), vec![("pictures/a.jpg".into(), 1, first)]),
            ("other".into(), vec![("other/b.jpg".into(), 2, second)]),
        ];
        app.set_library(scanned(10, 20), false);
        assert_eq!(app.library_bytes, 30);
        app.set_library_with(scanned(100, 20), false, vec![]);
        assert_eq!(app.photos.len(), 2);
        assert_eq!(app.library_bytes, 120);
        app.paths_moved(&[("pictures".into(), "renamed".into())]);
        let renamed = std::path::Path::new("renamed").join("a.jpg");
        assert!(app.photos.iter().any(|photo| photo.key == renamed.to_str().unwrap()));
        assert_eq!(app.library_bytes, 120);
        app.set_library(scanned(u64::MAX, 1), false);
        assert_eq!(app.library_bytes, u64::MAX);
        app.set_library(vec![], false);
        assert_eq!(app.library_bytes, 0);

        // The server and local scan handlers both rebuild the combined catalogue.
        let local = |bytes| vec![("pictures".into(), vec![("pictures/a.jpg".into(), 1, bytes)])];
        let server = |bytes| vec![("immich://fixture/2026-12".into(), vec![("immich://fixture/1c27e4ea-29d7-451e-b777-3191930cda3b/server.jpg".into(), 2, bytes)])];
        let mut combined = local(12);
        combined.extend(server(30));
        app.set_library(combined, false);
        assert_eq!(app.library_bytes, 42);

        app.store.roots = vec!["pictures".into()];
        app.tx.send(Done::Scan(local(22), false, vec![])).unwrap();
        app.process_results();
        assert_eq!(app.library_bytes, 52);
        assert_eq!(app.photos.len(), 2);

        let mut refreshed = app.found_of(false);
        refreshed.extend(server(50));
        app.set_library(refreshed, false);
        assert_eq!(app.library_bytes, 72);
        app.set_library(app.found_of(false), false);
        assert_eq!(app.library_bytes, 22);
    }

    /// cargo test --release --bin albumcraft perf_status_bar_bytes -- --ignored --nocapture
    #[test]
    #[ignore]
    fn perf_status_bar_bytes() {
        use std::{hint::black_box, time::Instant};

        let mut app = app_with_samples();
        for count in [10_000, 50_000, 200_000] {
            let files = (0..count).map(|i| (format!("pictures/{i}.jpg"), 1, i + 1000)).collect();
            app.set_library(vec![("pictures".into(), files)], true);
            let start = Instant::now();
            for _ in 0..2000 {
                black_box(black_box(&app.photos).iter().map(|p| p.bytes).sum::<u64>());
            }
            let summed = start.elapsed().as_nanos() as f64 / 2000.0;
            let start = Instant::now();
            for _ in 0..2000 {
                black_box(black_box(&app).library_bytes);
            }
            let cached = start.elapsed().as_nanos() as f64 / 2000.0;
            println!("{count} pictures: {summed:.0} ns summed, {cached:.1} ns cached");
        }
    }
}

#[cfg(test)]
mod tray_tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn native_display_names_survive_rescans_and_moves() {
        let context = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&context, Some(PathBuf::from("unused.png")));
        let folder = r"/photos/album\holiday";
        let file = r"/photos/album\holiday/a\b.jpg";
        app.set_library(vec![(folder.into(), vec![(file.into(), 0, 0)])], false);
        assert_eq!(app.folders[0].name, r"album\holiday");
        assert_eq!(app.photos[0].name, r"a\b.jpg");
        assert_eq!(app.photos[0].key, file);

        let moved = "/photos/renamed";
        let new_key = r"/photos/renamed/a\b.jpg";
        app.paths_moved(&[(folder.into(), moved.into())]);
        assert_eq!(app.photos[0].name, r"a\b.jpg");
        assert_eq!(app.photos[0].key, new_key);
        app.set_library(vec![(moved.into(), vec![(new_key.into(), 0, 0)])], false);
        assert_eq!(app.folders[0].name, "renamed");
        assert_eq!(app.photos[0].name, r"a\b.jpg");
        assert_eq!(app.photos[0].key, new_key);
    }

    #[test]
    fn selection_line() {
        assert_eq!(selection_text(&[], None, None), "No Selection");
        let day = 1_242_122_400; // 12 May 2009
        let one = [("a.jpg".to_string(), day, 2 << 20)];
        assert_eq!(selection_text(&one, Some("2009/05/12 10:00:00"), Some((3000, 2000))), "a.jpg     2009/05/12 10:00:00     3000x2000 pixels     2.0 MB");
        let two = [("a.jpg".to_string(), day, 1 << 20), ("b.jpg".to_string(), day + 60, 1 << 20)];
        assert_eq!(selection_text(&two, None, None), "2 pictures     May 12, 2009      2.0 MB on disk");
        let apart = [("a.jpg".to_string(), day, 1 << 20), ("b.jpg".to_string(), day + 86_400 * 2, 1 << 20)];
        assert_eq!(selection_text(&apart, None, None), "2 pictures     May 12, 2009 to May 14, 2009     2.0 MB on disk");
        // the same line from dates and sizes alone, and no pictures at all is not a crash
        assert_eq!(several_text(2, [(day, 1 << 20), (day + 60, 1 << 20)].into_iter()), selection_text(&two, None, None));
        assert!(several_text(0, std::iter::empty()).starts_with("0 pictures"));
        assert_eq!(fmt_count(999), "999");
        assert_eq!(fmt_count(1234), "1,234");
        assert_eq!(fmt_count(1234567), "1,234,567");
    }
}

#[cfg(test)]
mod server_folder_tests {
    #[test]
    fn server_folders_are_named() {
        assert_eq!(super::server_folder_name("immich://h/#Photos/2019/Trip"), "Trip");
        assert_eq!(super::server_folder_name("immich://h/#Photos"), "Photos");
        assert_eq!(super::server_folder_name("immich://h/#Photos/2019-07"), "2019-07", "a folder's own name, not a month");
    }
}
