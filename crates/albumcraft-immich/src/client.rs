//! The HTTP calls: server information, signing in and out, the sync stream, pictures.

use std::io::{Read, Write};
use std::time::Duration;

use serde::Deserialize;

use crate::{Address, Error};

/// The oldest Immich this version supports. Only the latest Immich is followed: when it changes
/// its API, this client changes with it.
pub const OLDEST_SUPPORTED: Version = Version { major: 3, minor: 4, patch: 0 };

/// Largest JSON answer read whole (lists of albums, tags, people): 64 MB.
const JSON_LIMIT: u64 = 64 << 20;
/// Largest thumbnail or preview: 32 MB (a preview is ~300 KB).
const IMAGE_LIMIT: u64 = 32 << 20;
/// Largest original: 4 GB (some panoramas and raw files are large).
const ORIGINAL_LIMIT: u64 = 4 << 30;
/// Longest line of the sync stream read: 8 MB (a line is one asset, about 700 bytes; a
/// picture's metadata can be larger, and such a line is skipped).
const LINE_LIMIT: usize = 8 << 20;

/// How the client proves who it is.
#[derive(Clone, PartialEq, Eq)]
pub enum Auth {
    /// An API key made in Immich (or by AlbumCraft after a password sign-in): header `x-api-key`.
    ApiKey(String),
    /// The session token of a password sign-in: `Authorization: Bearer`.
    Session(String),
}

impl std::fmt::Debug for Auth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // never print the secret
        match self {
            Auth::ApiKey(_) => write!(f, "ApiKey(…)"),
            Auth::Session(_) => write!(f, "Session(…)"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// What the server can do (`GET /server/features`), the parts AlbumCraft uses.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Features {
    pub password_login: bool,
    pub oauth: bool,
    pub smart_search: bool,
    pub facial_recognition: bool,
    pub trash: bool,
}

/// The server, as checked before signing in.
#[derive(Clone, Debug)]
pub struct ServerInfo {
    pub version: Version,
    pub features: Features,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub email: String,
    pub name: String,
}

/// The answer to a password sign-in.
#[derive(Clone, Debug)]
pub struct SignedIn {
    pub auth: Auth,
    pub user: User,
}

/// The sizes Immich makes of each picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// ~250 px WebP, for the grid.
    Thumbnail,
    /// 1440 px JPEG (the server's setting), unedited: what the editor works on.
    Preview,
}

impl Size {
    fn query(self) -> &'static str {
        match self {
            Size::Thumbnail => "thumbnail",
            Size::Preview => "preview",
        }
    }
}

/// What Immich's smart search looks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmartQuery {
    /// Pictures that match a description.
    Text(String),
    /// Pictures that look like this picture (its asset id).
    Like(String),
}

/// A connection to one server. Cheap to clone; usable from several threads (each clone shares
/// the connection pool).
#[derive(Clone)]
pub struct Client {
    address: Address,
    auth: Option<Auth>,
    /// Short calls: 30 s in all.
    quick: ureq::Agent,
    /// Streams and downloads: no limit in all, but each read must come within 60 s.
    long: ureq::Agent,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client").field("address", &self.address.web).field("auth", &self.auth).finish()
    }
}

fn user_agent() -> String {
    format!("AlbumCraft/{} (+https://github.com/kbarni/AlbumCraft)", env!("CARGO_PKG_VERSION"))
}

impl Client {
    pub fn new(address: Address, auth: Option<Auth>) -> Client {
        let base = || {
            ureq::Agent::config_builder()
                .user_agent(user_agent())
                // statuses are read here, with Immich's message
                .http_status_as_error(false)
                .timeout_connect(Some(Duration::from_secs(10)))
                .max_redirects(3)
        };
        let quick = base().timeout_global(Some(Duration::from_secs(30))).build().into();
        let long = base().timeout_recv_response(Some(Duration::from_secs(60))).timeout_recv_body(None).timeout_global(None).build().into();
        Client { address, auth, quick, long }
    }

    pub fn address(&self) -> &Address {
        &self.address
    }

    pub fn auth(&self) -> Option<&Auth> {
        self.auth.as_ref()
    }

    pub fn with_auth(mut self, auth: Auth) -> Client {
        self.auth = Some(auth);
        self
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.address.api())
    }

    fn authorize<B>(&self, req: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        match &self.auth {
            Some(Auth::ApiKey(k)) => req.header("x-api-key", k.as_str()),
            Some(Auth::Session(t)) => req.header("Authorization", format!("Bearer {t}")),
            None => req,
        }
    }

    fn get(&self, agent: &ureq::Agent, path: &str) -> Result<ureq::http::Response<ureq::Body>, Error> {
        let req = self.authorize(agent.get(self.url(path)).header("Accept", "application/json"));
        checked(req.call())
    }

    fn post(&self, agent: &ureq::Agent, path: &str, body: &serde_json::Value) -> Result<ureq::http::Response<ureq::Body>, Error> {
        let bytes = serde_json::to_vec(body).map_err(|e| Error::Invalid(e.to_string()))?;
        let req = self.authorize(agent.post(self.url(path)).header("Accept", "application/json").content_type("application/json"));
        checked(req.send(&bytes[..]))
    }

    /// A call with a JSON body and any method (PUT, PATCH, DELETE).
    fn send(&self, method: Method, path: &str, body: &serde_json::Value) -> Result<ureq::http::Response<ureq::Body>, Error> {
        let bytes = serde_json::to_vec(body).map_err(|e| Error::Invalid(e.to_string()))?;
        let url = self.url(path);
        let req = match method {
            Method::Put => self.quick.put(url),
            Method::Patch => self.quick.patch(url),
            Method::Post => self.quick.post(url),
            // Immich's DELETE calls take their ids in a JSON body
            Method::Delete => self.quick.delete(url).force_send_body(),
        };
        let req = self.authorize(req.header("Accept", "application/json").content_type("application/json"));
        checked(req.send(&bytes[..]))
    }

    fn send_json<T: serde::de::DeserializeOwned>(&self, method: Method, path: &str, body: &serde_json::Value) -> Result<T, Error> {
        let mut resp = self.send(method, path, body)?;
        json_of(&mut resp)
    }

    fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, Error> {
        let mut resp = self.get(&self.quick, path)?;
        json_of(&mut resp)
    }

    /// Check the server before asking for a password: is it Immich, a supported version, and
    /// how can one sign in. Needs no sign-in.
    pub fn server_info(&self) -> Result<ServerInfo, Error> {
        let version: Version = self.get_json("/server/version")?;
        if version < OLDEST_SUPPORTED {
            return Err(Error::Unsupported(version));
        }
        let features: Features = self.get_json("/server/features")?;
        Ok(ServerInfo { version, features })
    }

    /// Sign in with email and password. The password is sent once and not kept.
    pub fn login(&self, email: &str, password: &str) -> Result<SignedIn, Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Answer {
            access_token: String,
            #[serde(default)]
            user_id: String,
            #[serde(default)]
            user_email: String,
            #[serde(default)]
            name: String,
        }
        let body = serde_json::json!({ "email": email, "password": password });
        // a wrong email or password is a 401: Error::Unauthorized
        let mut resp = self.post(&self.quick, "/auth/login", &body)?;
        let a: Answer = json_of(&mut resp)?;
        if a.access_token.is_empty() {
            return Err(Error::Invalid("no access token".into()));
        }
        Ok(SignedIn { auth: Auth::Session(a.access_token), user: User { id: a.user_id, email: a.user_email, name: a.name } })
    }

    /// End a password session on the server (the token stops working).
    pub fn logout(&self) -> Result<(), Error> {
        self.post(&self.quick, "/auth/logout", &serde_json::json!({})).map(|_| ())
    }

    /// Who is signed in; also the check that a key or token still works.
    pub fn me(&self) -> Result<User, Error> {
        self.get_json("/users/me")
    }

    /// A thumbnail or the unedited preview, as the encoded file (WebP or JPEG).
    pub fn picture(&self, asset: &str, size: Size) -> Result<Vec<u8>, Error> {
        check_id(asset)?;
        let mut resp = self.get(&self.quick_or_long(size), &format!("/assets/{asset}/thumbnail?size={}", size.query()))?;
        resp.body_mut().with_config().limit(IMAGE_LIMIT).read_to_vec().map_err(network)
    }

    fn quick_or_long(&self, size: Size) -> ureq::Agent {
        match size {
            Size::Thumbnail => self.quick.clone(),
            Size::Preview => self.long.clone(),
        }
    }

    /// Download the original file into `out`, calling `progress(done, total)` (total 0 when
    /// unknown); `progress` answering false stops it. Returns the number of bytes written.
    pub fn original(&self, asset: &str, out: &mut dyn Write, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<u64, Error> {
        check_id(asset)?;
        let mut resp = self.get(&self.long, &format!("/assets/{asset}/original"))?;
        let total = resp.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        let mut reader = resp.body_mut().with_config().limit(ORIGINAL_LIMIT).reader();
        let mut buf = vec![0u8; 256 << 10];
        let mut done = 0u64;
        loop {
            let n = reader.read(&mut buf).map_err(|e| Error::Network(e.to_string()))?;
            if n == 0 {
                break;
            }
            out.write_all(buf.get(..n).unwrap_or(&[])).map_err(|e| Error::Network(format!("writing: {e}")))?;
            done = done.saturating_add(n as u64);
            if !progress(done, total) {
                return Err(Error::Stopped);
            }
        }
        Ok(done)
    }

    /// A part of the original file: `len` bytes from `start` (fewer at its end), and the
    /// file's whole size (`GET /assets/{id}/original` with a `Range`).
    pub fn original_range(&self, asset: &str, start: u64, len: u64) -> Result<(Vec<u8>, u64), Error> {
        check_id(asset)?;
        let last = start.saturating_add(len.max(1)).saturating_sub(1);
        let req = self.authorize(self.long.get(self.url(&format!("/assets/{asset}/original"))).header("Range", format!("bytes={start}-{last}")));
        let mut resp = checked(req.call())?;
        if resp.status().as_u16() != 206 {
            return Err(Error::Invalid("the server does not send parts of files".into()));
        }
        let total = resp
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit('/').next())
            .and_then(|v| v.trim().parse::<u64>().ok())
            .ok_or_else(|| Error::Invalid("no size in the answer".into()))?;
        let mut body = Vec::with_capacity(len.min(16 << 20) as usize);
        resp.body_mut().with_config().limit(len.saturating_add(1)).reader().read_to_end(&mut body).map_err(|e| Error::Network(e.to_string()))?;
        body.truncate(len as usize);
        Ok((body, total))
    }

    /// Read the sync stream for these types, calling `each` with every line in order. `each`
    /// answering false stops reading (the server keeps the position of the last `ack`).
    pub fn sync_stream(&self, types: &[&str], reset: bool, each: &mut dyn FnMut(crate::sync::Line) -> bool) -> Result<(), Error> {
        let body = serde_json::json!({ "types": types, "reset": reset });
        let mut resp = self.post(&self.long, "/sync/stream", &body)?;
        let reader = resp.body_mut().with_config().limit(u64::MAX).reader();
        crate::sync::read_lines(reader, LINE_LIMIT, each)
    }

    /// Tell the server these lines are saved: the next stream starts after them. Send the last
    /// `ack` of each type.
    pub fn sync_ack(&self, acks: &[String]) -> Result<(), Error> {
        if acks.is_empty() {
            return Ok(());
        }
        self.post(&self.quick, "/sync/ack", &serde_json::json!({ "acks": acks })).map(|_| ())
    }

    /// The tags of the account (`GET /tags`).
    pub fn tags(&self) -> Result<Vec<crate::sync::Tag>, Error> {
        self.get_json("/tags")
    }

    /// The ids of the pictures with this tag, a page at a time (`POST /search/metadata`).
    /// Returns the ids and whether there is a next page.
    pub fn tagged(&self, tag: &str, page: u32) -> Result<(Vec<String>, bool), Error> {
        check_id(tag)?;
        #[derive(Deserialize)]
        struct Answer {
            assets: Page,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Page {
            #[serde(default)]
            items: Vec<Id>,
            #[serde(default)]
            next_page: Option<serde_json::Value>,
        }
        #[derive(Deserialize)]
        struct Id {
            id: String,
        }
        let body = serde_json::json!({ "tagIds": [tag], "page": page.max(1), "size": 1000, "withDeleted": false });
        let mut resp = self.post(&self.quick, "/search/metadata", &body)?;
        let a: Answer = json_of(&mut resp)?;
        let more = a.assets.next_page.is_some_and(|v| !v.is_null());
        Ok((a.assets.items.into_iter().map(|i| i.id).collect(), more))
    }

    /// The files of an external library: (picture id, path on the server), a page at a time
    /// (`POST /search/metadata` by `libraryId`), only those added since `created_after` when
    /// given; archived ones with `archived`. Returns them and whether there is a next page.
    pub fn library_files(&self, library: &str, created_after: Option<&str>, archived: bool, page: u32) -> Result<(Vec<(String, String)>, bool), Error> {
        check_id(library)?;
        #[derive(Deserialize)]
        struct Answer {
            assets: Page,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Page {
            #[serde(default)]
            items: Vec<File>,
            #[serde(default)]
            next_page: Option<serde_json::Value>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct File {
            id: String,
            #[serde(default)]
            original_path: String,
        }
        let mut body = serde_json::json!({ "libraryId": library, "page": page.max(1), "size": 1000, "withDeleted": false, "visibility": if archived { "archive" } else { "timeline" } });
        if let Some(t) = created_after {
            body["createdAfter"] = serde_json::Value::String(t.to_string());
        }
        let mut resp = self.post(&self.quick, "/search/metadata", &body)?;
        let a: Answer = json_of(&mut resp)?;
        let more = a.assets.next_page.is_some_and(|v| !v.is_null());
        Ok((a.assets.items.into_iter().filter(|f| !f.original_path.is_empty()).map(|f| (f.id, f.original_path)).collect(), more))
    }

    /// Immich's smart search (`POST /search/smart`, CLIP on the server): the ids of the
    /// pictures that best match a description, or that look like a picture of the account,
    /// best first, at most `size`.
    pub fn smart_search(&self, query: &SmartQuery, size: u32) -> Result<Vec<String>, Error> {
        #[derive(Deserialize)]
        struct Answer {
            assets: Page,
        }
        #[derive(Deserialize)]
        struct Page {
            #[serde(default)]
            items: Vec<Id>,
        }
        #[derive(Deserialize)]
        struct Id {
            id: String,
        }
        let mut body = serde_json::json!({ "page": 1, "size": size.clamp(1, 1000), "withDeleted": false });
        match query {
            SmartQuery::Text(t) => body["query"] = serde_json::Value::from(t.as_str()),
            SmartQuery::Like(asset) => {
                check_id(asset)?;
                body["queryAssetId"] = serde_json::Value::from(asset.as_str());
            }
        }
        let mut resp = self.post(&self.quick, "/search/smart", &body)?;
        let a: Answer = json_of(&mut resp)?;
        Ok(a.assets.items.into_iter().map(|i| i.id).collect())
    }

    /// Make the sync stream send these types again from the start (`DELETE /sync/ack`).
    pub fn reset_sync(&self, types: &[&str]) -> Result<(), Error> {
        self.send(Method::Delete, "/sync/ack", &serde_json::json!({ "types": types })).map(|_| ())
    }

    // -------------------------------------------------------------- writing

    /// Change the same fields of several pictures (`PUT /assets`): `isFavorite`, `rating`
    /// (1–5, or null for none), `latitude` / `longitude`, `visibility`…
    pub fn update_assets(&self, ids: &[String], fields: serde_json::Value) -> Result<(), Error> {
        check_ids(ids)?;
        let mut body = fields;
        if let Some(o) = body.as_object_mut() {
            o.insert("ids".into(), serde_json::json!(ids));
        }
        self.send(Method::Put, "/assets", &body).map(|_| ())
    }

    /// Change fields of one picture (`PUT /assets/{id}`): `description`, `dateTimeOriginal`…
    pub fn update_asset(&self, id: &str, fields: serde_json::Value) -> Result<(), Error> {
        check_id(id)?;
        self.send(Method::Put, &format!("/assets/{id}"), &fields).map(|_| ())
    }

    /// The tags with these full names (`a/b/c`), made when missing (`PUT /tags`).
    pub fn upsert_tags(&self, paths: &[String]) -> Result<Vec<crate::sync::Tag>, Error> {
        self.send_json(Method::Put, "/tags", &serde_json::json!({ "tags": paths }))
    }

    /// Put these tags on these pictures (`PUT /tags/assets`).
    pub fn tag_assets(&self, tags: &[String], ids: &[String]) -> Result<(), Error> {
        check_ids(tags)?;
        check_ids(ids)?;
        self.send(Method::Put, "/tags/assets", &serde_json::json!({ "tagIds": tags, "assetIds": ids })).map(|_| ())
    }

    /// Take a tag off these pictures (`DELETE /tags/{id}/assets`).
    pub fn untag_assets(&self, tag: &str, ids: &[String]) -> Result<(), Error> {
        check_id(tag)?;
        check_ids(ids)?;
        self.send(Method::Delete, &format!("/tags/{tag}/assets"), &serde_json::json!({ "ids": ids })).map(|_| ())
    }

    /// Make an album with these pictures (`POST /albums`); returns its id.
    pub fn create_album(&self, name: &str, ids: &[String]) -> Result<String, Error> {
        check_ids(ids)?;
        #[derive(Deserialize)]
        struct Answer {
            id: String,
        }
        let a: Answer = self.send_json(Method::Post, "/albums", &serde_json::json!({ "albumName": name, "assetIds": ids }))?;
        check_id(&a.id)?;
        Ok(a.id)
    }

    /// Add pictures to an album (pictures already in it are not an error).
    pub fn add_to_album(&self, album: &str, ids: &[String]) -> Result<(), Error> {
        check_id(album)?;
        check_ids(ids)?;
        self.send(Method::Put, &format!("/albums/{album}/assets"), &serde_json::json!({ "ids": ids })).map(|_| ())
    }

    /// Take pictures out of an album (the pictures stay in the library).
    pub fn remove_from_album(&self, album: &str, ids: &[String]) -> Result<(), Error> {
        check_id(album)?;
        check_ids(ids)?;
        self.send(Method::Delete, &format!("/albums/{album}/assets"), &serde_json::json!({ "ids": ids })).map(|_| ())
    }

    pub fn rename_album(&self, album: &str, name: &str) -> Result<(), Error> {
        check_id(album)?;
        self.send(Method::Patch, &format!("/albums/{album}"), &serde_json::json!({ "albumName": name })).map(|_| ())
    }

    /// Remove an album (its pictures stay in the library).
    pub fn delete_album(&self, album: &str) -> Result<(), Error> {
        check_id(album)?;
        self.send(Method::Delete, &format!("/albums/{album}"), &serde_json::json!({})).map(|_| ())
    }

    /// Move pictures to Immich's trash (`DELETE /assets` without `force`): restorable there.
    pub fn trash(&self, ids: &[String]) -> Result<(), Error> {
        check_ids(ids)?;
        self.send(Method::Delete, "/assets", &serde_json::json!({ "ids": ids, "force": false })).map(|_| ())
    }

    /// Take pictures back out of the trash.
    pub fn restore(&self, ids: &[String]) -> Result<(), Error> {
        check_ids(ids)?;
        self.send(Method::Post, "/trash/restore/assets", &serde_json::json!({ "ids": ids })).map(|_| ())
    }

    /// Name a person (`PUT /people/{id}`).
    pub fn rename_person(&self, person: &str, name: &str) -> Result<(), Error> {
        check_id(person)?;
        self.send(Method::Put, &format!("/people/{person}"), &serde_json::json!({ "name": name })).map(|_| ())
    }

    /// Make a person with this name, nobody's face yet (`POST /people`): their id.
    pub fn create_person(&self, name: &str) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Answer {
            id: String,
        }
        let a: Answer = self.send_json(Method::Post, "/people", &serde_json::json!({ "name": name }))?;
        check_id(&a.id)?;
        Ok(a.id)
    }

    /// Give one face to another person (`PUT /faces/{person}` with the face's id).
    pub fn reassign_face(&self, person: &str, face: &str) -> Result<(), Error> {
        check_id(person)?;
        check_id(face)?;
        self.send(Method::Put, &format!("/faces/{person}"), &serde_json::json!({ "id": face })).map(|_| ())
    }

    /// Hide a person, or show them again (`PUT /people/{id}`).
    pub fn hide_person(&self, person: &str, hidden: bool) -> Result<(), Error> {
        check_id(person)?;
        self.send(Method::Put, &format!("/people/{person}"), &serde_json::json!({ "isHidden": hidden })).map(|_| ())
    }

    /// Make `from` one person with `into`: their faces become `into`'s and `from` goes
    /// (`POST /people/{id}/merge`).
    pub fn merge_people(&self, into: &str, from: &[String]) -> Result<(), Error> {
        check_id(into)?;
        for id in from {
            check_id(id)?;
        }
        self.send(Method::Post, &format!("/people/{into}/merge"), &serde_json::json!({ "ids": from })).map(|_| ())
    }

    /// Keep a value (a JSON object) under `key` in a picture's metadata (`PUT
    /// /assets/{id}/metadata`); the sync stream gives it to every client of the account.
    pub fn put_metadata(&self, asset: &str, key: &str, value: &serde_json::Value) -> Result<(), Error> {
        check_id(asset)?;
        self.send(Method::Put, &format!("/assets/{asset}/metadata"), &serde_json::json!({ "items": [{ "key": key, "value": value }] })).map(|_| ())
    }

    /// Replace Immich's own edits of a picture (crop, rotate, mirror; the crop first); returns
    /// them as the server keeps them.
    pub fn set_edits(&self, asset: &str, edits: &[crate::sync::Edit]) -> Result<Vec<crate::sync::Edit>, Error> {
        check_id(asset)?;
        #[derive(Deserialize)]
        struct Answer {
            #[serde(default)]
            edits: Vec<crate::sync::Edit>,
        }
        let list: Vec<serde_json::Value> = edits.iter().map(|e| serde_json::json!({ "action": e.action, "parameters": e.parameters })).collect();
        let a: Answer = self.send_json(Method::Put, &format!("/assets/{asset}/edits"), &serde_json::json!({ "edits": list }))?;
        Ok(a.edits.into_iter().enumerate().map(|(i, mut e)| {
            e.asset_id = asset.to_string();
            e.sequence = i as i64;
            e
        }).collect())
    }

    /// Remove Immich's own edits of a picture.
    pub fn delete_edits(&self, asset: &str) -> Result<(), Error> {
        check_id(asset)?;
        self.send(Method::Delete, &format!("/assets/{asset}/edits"), &serde_json::json!({})).map(|_| ())
    }

    /// Upload a picture or video file (`POST /assets`, multipart, read from disk as it is
    /// sent); returns its id and whether the server had the same file already (then that one's
    /// id). `progress(sent, total)` answering false stops it.
    pub fn upload_file(&self, path: &std::path::Path, up: &Upload, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<(String, bool), Error> {
        #[derive(Deserialize)]
        struct Answer {
            id: String,
            #[serde(default)]
            status: String,
        }
        let file = std::fs::File::open(path).map_err(|e| Error::Invalid(format!("{}: {e}", path.display())))?;
        let len = file.metadata().map_err(|e| Error::Invalid(format!("{}: {e}", path.display())))?.len();
        let name = up.name.clone().or_else(|| path.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_else(|| "picture".into());
        let boundary = format!("albumcraft-{:016x}", fnv(format!("{}{len}{}", path.display(), up.created).as_bytes()));
        let mut head = Vec::new();
        let mut field = |name: &str, value: &str| head.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes());
        field("fileCreatedAt", &up.created);
        field("fileModifiedAt", &up.modified);
        if up.favorite {
            field("isFavorite", "true");
        }
        if !up.metadata.is_empty() {
            let items: Vec<serde_json::Value> = up.metadata.iter().map(|(k, v)| serde_json::json!({ "key": k, "value": v })).collect();
            field("metadata", &serde_json::Value::Array(items).to_string());
        }
        // the file name as a quoted header value: no quotes, backslashes or line breaks in it
        let safe: String = name.chars().map(|c| if c == '"' || c == '\\' || c.is_control() { '_' } else { c }).collect();
        head.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"assetData\"; filename=\"{safe}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
        let tail = format!("\r\n--{boundary}--\r\n").into_bytes();
        let total = head.len() as u64 + len + tail.len() as u64;
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let body = std::io::Cursor::new(head).chain(Counted { inner: file, done: 0, total: len, progress, stop: stop.clone() }).chain(std::io::Cursor::new(tail));
        let req = self.authorize(self.long.post(self.url("/assets")).header("Accept", "application/json").header("Content-Length", total.to_string()).content_type(format!("multipart/form-data; boundary={boundary}")));
        let r = req.send(ureq::SendBody::from_reader(&mut { body }));
        if stop.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Error::Stopped);
        }
        let mut resp = checked(r)?;
        let a: Answer = json_of(&mut resp)?;
        check_id(&a.id)?;
        Ok((a.id, a.status == "duplicate"))
    }

    /// Which files the server has already, by SHA-1 (`POST /assets/bulk-upload-check`): for
    /// each `(id, sha1 hex)` given, the id of the server's picture when it is there (in the
    /// trash too).
    pub fn upload_check(&self, items: &[(String, String)]) -> Result<Vec<(String, Option<String>)>, Error> {
        #[derive(Deserialize)]
        struct Answer {
            results: Vec<Item>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Item {
            id: String,
            #[serde(default)]
            action: String,
            #[serde(default)]
            asset_id: Option<String>,
        }
        let assets: Vec<serde_json::Value> = items.iter().map(|(id, sum)| serde_json::json!({ "id": id, "checksum": sum })).collect();
        let a: Answer = self.send_json(Method::Post, "/assets/bulk-upload-check", &serde_json::json!({ "assets": assets }))?;
        Ok(a.results.into_iter().map(|r| (r.id, if r.action == "reject" { r.asset_id.filter(|i| check_id(i).is_ok()) } else { None })).collect())
    }

    /// Immich has read the uploaded file's own metadata (its EXIF is there): notes written
    /// before that could be replaced by the file's.
    pub fn metadata_read(&self, asset: &str) -> Result<bool, Error> {
        check_id(asset)?;
        let v: serde_json::Value = self.get_json(&format!("/assets/{asset}"))?;
        Ok(v.get("exifInfo").and_then(|e| e.get("fileSizeInByte")).is_some_and(|s| !s.is_null()))
    }

    /// A picture's tags (`GET /assets/{id}`).
    pub fn asset_tags(&self, asset: &str) -> Result<Vec<crate::sync::Tag>, Error> {
        check_id(asset)?;
        #[derive(Deserialize)]
        struct A {
            #[serde(default)]
            tags: Vec<crate::sync::Tag>,
        }
        let a: A = self.get_json(&format!("/assets/{asset}"))?;
        Ok(a.tags.into_iter().filter(|t| check_id(&t.id).is_ok()).collect())
    }

    /// The account's albums, (id, name).
    pub fn albums(&self) -> Result<Vec<(String, String)>, Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct A {
            id: String,
            album_name: String,
        }
        let v: Vec<A> = self.get_json("/albums")?;
        Ok(v.into_iter().map(|a| (a.id, a.album_name)).collect())
    }

    /// Stack pictures; the first one is shown for the stack.
    pub fn create_stack(&self, ids: &[String]) -> Result<(), Error> {
        check_ids(ids)?;
        self.send(Method::Post, "/stacks", &serde_json::json!({ "assetIds": ids })).map(|_| ())
    }
}

/// What goes with an uploaded file.
#[derive(Clone, Debug, Default)]
pub struct Upload {
    /// The file name the server keeps (else the file's own).
    pub name: Option<String>,
    pub created: String,
    pub modified: String,
    pub favorite: bool,
    /// Metadata items (key, JSON object) set with the upload.
    pub metadata: Vec<(String, serde_json::Value)>,
}

/// A file read for an upload, telling how far it got.
struct Counted<'a> {
    inner: std::fs::File,
    done: u64,
    total: u64,
    progress: &'a mut dyn FnMut(u64, u64) -> bool,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Read for Counted<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.done += n as u64;
        if !(self.progress)(self.done, self.total) {
            self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
            return Err(std::io::Error::other("stopped"));
        }
        Ok(n)
    }
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

#[derive(Clone, Copy)]
enum Method {
    Put,
    Patch,
    Post,
    Delete,
}

fn check_ids(ids: &[String]) -> Result<(), Error> {
    ids.iter().try_for_each(|i| check_id(i))
}

/// A UUID as Immich writes them; anything else is refused before it goes into a URL.
pub fn check_id(id: &str) -> Result<(), Error> {
    let ok = id.len() == 36
        && id.char_indices().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { c == '-' } else { c.is_ascii_hexdigit() });
    if ok { Ok(()) } else { Err(Error::Invalid(format!("not an id: {:.40}", id))) }
}

fn network(e: ureq::Error) -> Error {
    Error::Network(e.to_string())
}

/// Turn a status that isn't 2xx into an `Error`, with Immich's `message` when it gave one.
fn checked(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<ureq::http::Response<ureq::Body>, Error> {
    let mut resp = r.map_err(network)?;
    let status = resp.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(resp);
    }
    let text = resp.body_mut().with_config().limit(64 << 10).read_to_string().unwrap_or_default();
    let message = immich_message(&text);
    Err(match status {
        401 => Error::Unauthorized,
        403 => Error::Forbidden(message),
        _ => Error::Http { status, message },
    })
}

/// Immich's error answers are `{"message": "…" | ["…", …], …}`.
pub(crate) fn immich_message(text: &str) -> String {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else { return String::new() };
    let m = match v.get("message") {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Array(a)) => a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("; "),
        _ => String::new(),
    };
    let mut m: String = m.chars().filter(|c| !c.is_control()).collect();
    if let Some((i, _)) = m.char_indices().nth(300) {
        m.truncate(i);
    }
    m
}

fn json_of<T: serde::de::DeserializeOwned>(resp: &mut ureq::http::Response<ureq::Body>) -> Result<T, Error> {
    let bytes = resp.body_mut().with_config().limit(JSON_LIMIT).read_to_vec().map_err(network)?;
    serde_json::from_slice(&bytes).map_err(|e| Error::Invalid(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert!(check_id("1c27e4ea-29d7-451e-b777-3191930cda3b").is_ok());
        assert!(check_id("1c27e4ea-29d7-451e-b777-3191930cda3").is_err());
        assert!(check_id("../../server/config-aaaaaaaaaaaaaaaaa").is_err());
        assert!(check_id("1c27e4ea-29d7-451e-b777-3191930cda3g").is_err());
        assert!(check_id("").is_err());
    }

    #[test]
    fn messages() {
        assert_eq!(immich_message(r#"{"message":"Incorrect email or password","statusCode":401}"#), "Incorrect email or password");
        assert_eq!(immich_message(r#"{"message":["a","b"]}"#), "a; b");
        assert_eq!(immich_message("<html>"), "");
        assert_eq!(immich_message(&format!(r#"{{"message":"{}"}}"#, "é".repeat(500))).chars().count(), 300);
    }

    #[test]
    fn secrets_are_not_printed() {
        let c = Client::new(Address::parse("nas").unwrap_or(Address { web: "http://nas".into() }), Some(Auth::ApiKey("SECRET".into())));
        assert!(!format!("{c:?}").contains("SECRET"));
        assert!(!format!("{:?}", Auth::Session("SECRET".into())).contains("SECRET"));
    }

    #[test]
    fn versions_compare() {
        assert!(Version { major: 3, minor: 3, patch: 9 } < OLDEST_SUPPORTED);
        assert!(Version { major: 3, minor: 4, patch: 2 } >= OLDEST_SUPPORTED);
        assert!(Version { major: 4, minor: 0, patch: 0 } >= OLDEST_SUPPORTED);
    }

    /// Talks to the public demo server (read only). `cargo test -p albumcraft-immich immich_demo -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn immich_demo() {
        let Ok(address) = Address::parse("https://demo.immich.app") else { panic!("address") };
        let c = Client::new(address, None);
        let info = c.server_info().unwrap_or_else(|e| panic!("server info: {e}"));
        println!("Immich {} {:?}", info.version, info.features);
        assert!(info.features.password_login);
        let signed = c.login("demo@immich.app", "demo").unwrap_or_else(|e| panic!("login: {e}"));
        let c = c.with_auth(signed.auth.clone());
        let me = c.me().unwrap_or_else(|e| panic!("me: {e}"));
        println!("signed in as {}", me.name);
        let mut lib = crate::sync::Mirror::default();
        let mut n = 0usize;
        c.sync_stream(crate::sync::TYPES, false, &mut |line| {
            n += 1;
            lib.apply(line);
            true
        })
        .unwrap_or_else(|e| panic!("sync: {e}"));
        println!("{n} lines: {} pictures, {} albums, {} people", lib.assets.len(), lib.albums.len(), lib.people.len());
        assert!(lib.assets.len() > 100);
        let id = lib.assets.keys().next().cloned().unwrap_or_default();
        let thumb = c.picture(&id, Size::Thumbnail).unwrap_or_else(|e| panic!("thumbnail: {e}"));
        assert!(thumb.len() > 100);
        let preview = c.picture(&id, Size::Preview).unwrap_or_else(|e| panic!("preview: {e}"));
        assert!(preview.starts_with(&[0xff, 0xd8]));
        let tags = c.tags().unwrap_or_else(|e| panic!("tags: {e}"));
        println!("{} tags", tags.len());
        if let Some(t) = tags.first() {
            let (ids, _) = c.tagged(&t.id, 1).unwrap_or_else(|e| panic!("tagged: {e}"));
            println!("tag {}: {} pictures on the first page", t.value, ids.len());
        }
        let _ = c.logout();
    }
}
