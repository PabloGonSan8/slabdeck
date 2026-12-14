//! League of Legends screen on the tablet: imported build, skill order and live game helpers.
//!
//! - `GET /lol`          `{"game": <Live Client allgamedata> | null, "sets": [<item set>…],
//!                         "build_age": seconds since ItemSets.json changed, "skills": "QWEQ…", "ver": "15.24.1"}`
//! - `GET /lol/ui`       the tablet screen (`web/lol.html`); the deck page opens it by itself when a game starts
//! - `GET /lol/dd/<p>`   a Data Dragon file (icons, item/champion data), downloaded once into `lol-cache/`
//!   (the tablet has no internet, the PC does)
//!
//! Sources, all local or official and free:
//! - Live Client Data API, `https://127.0.0.1:2999`, served by the game itself while a match runs (self-signed cert).
//! - `<League>/Config/ItemSets.json`: where the client keeps item sets, and where build apps import theirs
//!   (iTero writes "iTero: Champion Set" with no champion tag; Blitz, Mobalytics, U.GG… tag the champion).
//! - Skill order: build apps don't leave it in the client, so the deck learns yours per champion from the live ability levels
//!   (`lol-skills.json`, `{"Ahri": "QEWQQRQ…"}`; edit it by hand to set your own).
//!
//! HTTPS goes through Windows' own `curl.exe` instead of a TLS crate. ponytail: one process per request,
//! fine at one poll a second; a client crate if it ever shows up in CPU use.

use serde_json::{json, Value};
use std::fs;
use std::io::Cursor;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime};
use tiny_http::{Header, Request, Response};

const PAGE: &str = include_str!("../web/lol.html");
const LIVE: &str = "https://127.0.0.1:2999/liveclientdata/allgamedata";
const DD: &str = "https://ddragon.leagueoflegends.com/";
const CACHE: &str = "lol-cache";
const SKILLS_FILE: &str = "lol-skills.json";

type Res = Response<Cursor<Vec<u8>>>;

/// What the poller last saw, plus the skill order being learned this game.
struct Live {
    game: Option<Value>,
    champ: String,
    levels: [u64; 4],
    /// Letters in the order they were levelled this game.
    seq: String,
    /// False when the deck joined mid-game: the order so far is unknown, so nothing is learned.
    learn: bool,
    last_time: f64,
}

static LIVE_STATE: Mutex<Live> =
    Mutex::new(Live { game: None, champ: String::new(), levels: [0; 4], seq: String::new(), learn: false, last_time: 0.0 });
static VERSION: Mutex<String> = Mutex::new(String::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner) // plain data, nothing a panic could leave half-done
}

pub fn curl(url: &str, insecure: bool) -> Result<Vec<u8>, String> {
    let mut c = Command::new("curl");
    c.args(["-sSf", "--max-time", "8"]);
    if insecure {
        c.arg("-k"); // only for 127.0.0.1:2999, whose certificate is Riot's self-signed one
    }
    let out = crate::hidden(c.arg(url)).output().map_err(|e| format!("curl: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

/// True while a match (or its loading screen data) is available. Cheap: reads the poller's snapshot.
pub fn in_game() -> bool {
    lock(&LIVE_STATE).game.is_some()
}

/// Polls the Live Client API every second on its own thread. With no game the port is closed and the
/// check costs one refused local connection, no process.
pub fn start() {
    thread::spawn(|| loop {
        let up = "127.0.0.1:2999".parse().is_ok_and(|a| TcpStream::connect_timeout(&a, Duration::from_millis(300)).is_ok());
        let game = if up { curl(LIVE, true).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) } else { None };
        // During loading the API answers with an error object and no activePlayer yet.
        let game = game.filter(|g| g["activePlayer"]["abilities"].is_object());
        observe(game);
        thread::sleep(Duration::from_secs(if up { 1 } else { 3 }));
    });
}

fn champ_id(game: &Value) -> String {
    let me = &game["activePlayer"];
    let mine = game["allPlayers"].as_array().and_then(|ps| {
        ps.iter().find(|p| p["riotId"] == me["riotId"] && !me["riotId"].is_null()).or_else(|| ps.iter().find(|p| p["summonerName"] == me["summonerName"]))
    });
    mine.and_then(|p| p["rawChampionName"].as_str())
        .map_or_else(String::new, |r| r.rsplit('_').next().unwrap_or(r).to_owned())
}

fn ability_levels(game: &Value) -> [u64; 4] {
    let a = &game["activePlayer"]["abilities"];
    ["Q", "W", "E", "R"].map(|k| a[k]["abilityLevel"].as_u64().unwrap_or(0))
}

fn observe(game: Option<Value>) {
    let mut st = lock(&LIVE_STATE);
    let Some(g) = game else {
        st.game = None;
        return;
    };
    let champ = champ_id(&g);
    let levels = ability_levels(&g);
    let time = g["gameData"]["gameTime"].as_f64().unwrap_or(0.0);
    // Not "game was None": one failed poll mid-match must not throw away what was learned.
    let new_game = champ != st.champ || time < st.last_time || levels.iter().zip(st.levels).any(|(n, o)| *n < o);
    if new_game {
        st.champ.clone_from(&champ);
        st.seq.clear();
        st.learn = levels.iter().sum::<u64>() <= 1; // joined at most one point in: still knowable
        st.levels = [0; 4];
    }
    let before = st.seq.len();
    for (i, (n, o)) in levels.iter().zip(st.levels).enumerate() {
        for _ in o..*n {
            st.seq.push(['Q', 'W', 'E', 'R'][i]); // ponytail: two points in one poll keep Q-W-E-R order
        }
    }
    st.levels = levels;
    st.last_time = time;
    st.game = Some(g);
    if st.learn && st.seq.len() > before && !champ.is_empty() {
        let seq = st.seq.clone();
        drop(st);
        save_skills(&champ, &seq);
    }
}

fn read_skills() -> Value {
    fs::read(SKILLS_FILE).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({}))
}

/// This game's order so far, then the rest of the one saved before: the next pick stays a suggestion
/// from last time, and a whole game played differently replaces it.
fn merge(now: &str, saved: &str) -> String {
    let mut out = now.to_owned();
    out.extend(saved.chars().skip(now.chars().count()));
    out
}

fn save_skills(champ: &str, seq: &str) {
    if cfg!(test) {
        return; // tests run in the repo folder: never touch the real file
    }
    let mut all = read_skills();
    let merged = merge(seq, all[champ].as_str().unwrap_or(""));
    all[champ] = Value::String(merged);
    let tmp = format!("{SKILLS_FILE}.tmp");
    if fs::write(&tmp, all.to_string()).and_then(|()| fs::rename(&tmp, SKILLS_FILE)).is_err() {
        eprintln!("{}", crate::tr_with("lol.could_not_save", &[&SKILLS_FILE]));
    }
}

fn league_dir() -> PathBuf {
    std::env::var_os("LOL_DIR").map_or_else(|| PathBuf::from(r"C:\Riot Games\League of Legends"), PathBuf::from)
}

/// Every item set in the client and how old the file is (seconds). Any app that imports builds through the client
/// (iTero, Blitz, Mobalytics, U.GG, OP.GG, Porofessor…) or a set made by hand lands here; the page picks the one for
/// the champion being played, since only Data Dragon knows the numeric champion keys sets are tagged with.
fn builds() -> (Value, Value) {
    let path = league_dir().join("Config").join("ItemSets.json");
    let age = fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok());
    let sets: Value = fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    (json!(sets["itemSets"].as_array().cloned().unwrap_or_default()), age.map_or(Value::Null, |a| json!(a.as_secs())))
}

/// Latest Data Dragon version, asked once per run (retried while the PC is offline).
fn version() -> String {
    let mut v = lock(&VERSION);
    if v.is_empty() {
        if let Some(s) = curl(&format!("{DD}api/versions.json"), false)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .and_then(|l| l[0].as_str().map(str::to_owned))
        {
            *v = s;
        }
    }
    v.clone()
}

fn snapshot() -> Value {
    let st = lock(&LIVE_STATE);
    let game = st.game.clone();
    let champ = st.champ.clone();
    let seq = st.seq.clone();
    drop(st);
    let (sets, build_age) = builds();
    let saved = read_skills();
    let skills = merge(&seq, saved[champ.as_str()].as_str().unwrap_or(""));
    json!({ "game": game, "sets": sets, "build_age": build_age, "skills": skills, "ver": version() })
}

fn with_type(r: Res, ct: &str) -> Res {
    match Header::from_bytes("Content-Type", ct) {
        Ok(h) => r.with_header(h),
        Err(()) => r,
    }
}

/// Routes `/lol` and `/lol/ui`. `/lol/dd/…` goes through [`serve_dd`] on its own thread.
pub fn handle(path: &str) -> Res {
    match path {
        "/lol/ui" => with_type(Response::from_string(PAGE), "text/html; charset=utf-8"),
        "/lol" => with_type(Response::from_string(snapshot().to_string()), "application/json"),
        _ => Response::from_string("not found").with_status_code(404),
    }
}

/// Only plain Data Dragon paths, so the cache can't be walked out of.
fn safe(p: &str) -> bool {
    !p.is_empty() && !p.contains("..") && p.chars().all(|c| c.is_ascii_alphanumeric() || "._/-".contains(c))
}

fn dd_file(p: &str) -> Result<Vec<u8>, String> {
    if !safe(p) {
        return Err(crate::tr("lol.invalid_path"));
    }
    let file = Path::new(CACHE).join(p);
    if let Ok(b) = fs::read(&file) {
        return Ok(b);
    }
    let b = curl(&format!("{DD}{p}"), false)?;
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    // Icons load in parallel: write aside and rename, so no request ever reads half a file.
    let tmp = file.with_extension(format!("{:?}.tmp", thread::current().id()).replace(['(', ')'], ""));
    if fs::write(&tmp, &b).and_then(|()| fs::rename(&tmp, &file)).is_err() {
        let _ = fs::remove_file(&tmp);
    }
    Ok(b)
}

/// Answers `/lol/dd/<path>`. Run on its own thread: a first download takes a moment and must not hold up `/state`.
pub fn serve_dd(req: Request, path: &str) {
    let p = path.trim_start_matches("/lol/dd/");
    let res = match dd_file(p) {
        Ok(b) => {
            let png = Path::new(p).extension().is_some_and(|e| e.eq_ignore_ascii_case("png"));
            let ct = if png { "image/png" } else { "application/json; charset=utf-8" };
            let r = with_type(Response::from_data(b), ct);
            // versioned paths never change: let the WebView keep them
            match Header::from_bytes("Cache-Control", "max-age=31536000, immutable") {
                Ok(h) => r.with_header(h),
                Err(()) => r,
            }
        }
        Err(e) => Response::from_string(e).with_status_code(404),
    };
    if let Err(e) = req.respond(res) {
        eprintln!("respond failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_should_keep_the_saved_tail_after_this_games_picks() {
        assert_eq!(merge("QE", "QWEQQRQ"), "QEEQQRQ");
        assert_eq!(merge("", "QWE"), "QWE");
        assert_eq!(merge("QWEQ", "QW"), "QWEQ");
    }

    #[test]
    fn safe_should_refuse_paths_out_of_the_cache() {
        assert!(safe("cdn/15.24.1/img/item/1054.png"));
        assert!(!safe("../deck.json"));
        assert!(!safe("cdn\\x"));
        assert!(!safe(""));
    }

    fn game(levels: [u64; 4], time: f64) -> Value {
        json!({ "activePlayer": { "riotId": "Yo#EUW", "abilities": {
                    "Q": {"abilityLevel": levels[0]}, "W": {"abilityLevel": levels[1]},
                    "E": {"abilityLevel": levels[2]}, "R": {"abilityLevel": levels[3]} } },
                "allPlayers": [ { "riotId": "Otro#EUW", "rawChampionName": "game_character_displayname_Zed" },
                                { "riotId": "Yo#EUW", "rawChampionName": "game_character_displayname_Ahri" } ],
                "gameData": { "gameTime": time } })
    }

    /// Real network and this PC's League folder: `cargo test lol -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs internet and a League install"]
    fn snapshot_should_find_version_build_and_icons() {
        let s = snapshot();
        println!("ver {} · sets {} · age {}", s["ver"], s["sets"].as_array().map_or(0, Vec::len), s["build_age"]);
        let icon = dd_file(&format!("cdn/{}/img/item/1054.png", s["ver"].as_str().unwrap_or(""))).unwrap_or_default();
        assert!(icon.starts_with(b"\x89PNG"));
    }

    #[test]
    fn champ_id_should_pick_the_active_player() {
        assert_eq!(champ_id(&game([0; 4], 0.0)), "Ahri");
    }

    #[test]
    fn observe_should_record_the_order_points_were_spent() {
        observe(None);
        observe(Some(game([0, 0, 0, 0], 5.0)));
        observe(Some(game([1, 0, 0, 0], 60.0)));
        observe(Some(game([1, 0, 1, 0], 120.0)));
        observe(Some(game([2, 0, 1, 0], 180.0)));
        let st = lock(&LIVE_STATE);
        assert_eq!(st.seq, "QEQ");
        assert!(st.learn);
    }
}
