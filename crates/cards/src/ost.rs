use std::fmt;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::prompts::{fill, Stratum};

const HEADER: [&str; 9] = ["id", "floor", "role", "title", "minutes", "loop", "bpm", "prompt", "exclude"];
const MAX_PROMPT_CHARACTERS: usize = 900;
const BPM: RangeInclusive<u16> = 36..=180;
const FLOORS: u8 = 100;
const GLOBAL_GROUP: &str = "global";

const fn mins(hundredths: u16) -> u16 { hundredths / 25 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role { Town, Day, Night, Labyrinth, FieldBoss, Boss1, Boss2, Quiet }

impl Role {
    const ALL: [Role; 8] = [Role::Town, Role::Day, Role::Night, Role::Labyrinth, Role::FieldBoss, Role::Boss1, Role::Boss2, Role::Quiet];

    const fn name(self) -> &'static str {
        match self {
            Role::Town => "town", Role::Day => "day", Role::Night => "night", Role::Labyrinth => "labyrinth",
            Role::FieldBoss => "field-boss", Role::Boss1 => "boss-1", Role::Boss2 => "boss-2", Role::Quiet => "quiet",
        }
    }

    fn named(name: &str) -> Option<Role> { Role::ALL.into_iter().find(|role| role.name() == name) }

    fn quarters(self) -> RangeInclusive<u16> {
        match self {
            Role::Town => mins(300)..=mins(500),
            Role::Day | Role::Night | Role::Labyrinth => mins(300)..=mins(450),
            Role::FieldBoss => mins(200)..=mins(300),
            Role::Boss1 | Role::Boss2 => mins(250)..=mins(400),
            Role::Quiet => mins(150)..=mins(300),
        }
    }
}

struct Global { id: &'static str, section: &'static str, quarters: RangeInclusive<u16>, loops: bool }

const fn global(id: &'static str, section: &'static str, shortest: u16, longest: u16, loops: bool) -> Global { Global { id, section, quarters: mins(shortest)..=mins(longest), loops } }

const fn company(id: &'static str, voices: u16) -> Global { global(id, "company", 125 + 25 * voices, 125 + 25 * voices, false) }

const GLOBALS: [Global; 48] = [
    global("g-title", "front", 300, 450, true),
    global("g-menu", "front", 300, 450, true),
    global("g-login", "front", 50, 125, false),
    global("g-gate", "front", 50, 125, false),
    global("g-inn", "place", 300, 450, true),
    global("g-tavern", "place", 300, 450, true),
    global("g-raid-gather", "place", 300, 450, true),
    global("g-battle-ordinary", "battle", 200, 300, true),
    global("g-battle-elite", "battle", 200, 300, true),
    global("g-battle-ambush", "battle", 200, 300, true),
    global("g-battle-duel", "battle", 200, 300, true),
    global("g-battle-flight", "battle", 200, 300, true),
    global("g-battle-victory", "battle", 50, 100, false),
    global("g-boss-clear", "turn", 150, 200, false),
    global("g-loss", "turn", 150, 200, false),
    global("g-nerve", "turn", 250, 350, true),
    global("g-feast-midwinter", "year", 300, 450, true),
    global("g-feast-turn-of-the-year", "year", 300, 450, true),
    global("g-feast-first-day-of-spring", "year", 300, 450, true),
    global("g-feast-midsummer", "year", 300, 450, true),
    global("g-feast-harvest-day", "year", 300, 450, true),
    global("g-season-winter", "year", 300, 450, true),
    global("g-season-spring", "year", 300, 450, true),
    global("g-season-summer", "year", 300, 450, true),
    global("g-season-autumn", "year", 300, 450, true),
    global("g-rain", "year", 300, 450, true),
    global("g-snow", "year", 300, 450, true),
    global("g-stratum-1", "overture", 350, 500, false),
    global("g-stratum-2", "overture", 350, 500, false),
    global("g-stratum-3", "overture", 350, 500, false),
    global("g-stratum-4", "overture", 350, 500, false),
    global("g-stratum-5", "overture", 350, 500, false),
    global("g-stratum-6", "overture", 350, 500, false),
    global("g-stratum-7", "overture", 350, 500, false),
    global("g-stratum-8", "overture", 350, 500, false),
    global("g-stratum-9", "overture", 350, 500, false),
    global("g-stratum-10", "overture", 350, 500, false),
    company("g-company-9", 9),
    company("g-company-8", 8),
    company("g-company-7", 7),
    company("g-company-6", 6),
    company("g-company-5", 5),
    company("g-company-4", 4),
    company("g-company-3", 3),
    company("g-company-2", 2),
    company("g-company-1", 1),
    global("g-finale", "close", 500, 600, false),
    global("g-credits", "close", 550, 700, false),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Id { Floor { floor: u8, role: Role }, Global(usize) }

impl Id {
    fn parse(text: &str) -> Option<Id> {
        if let Some(at) = GLOBALS.iter().position(|global| global.id == text) { return Some(Id::Global(at)); }
        let (floor, role) = text.strip_prefix('f')?.split_once('-')?;
        let floor: u8 = match floor.len() {
            2 if floor.bytes().all(|byte| byte.is_ascii_digit()) => floor.parse().ok().filter(|floor| *floor >= 1)?,
            3 if floor == "100" => FLOORS,
            _ => return None,
        };
        Some(Id::Floor { floor, role: Role::named(role)? })
    }

    fn order(self) -> (u8, usize, usize) {
        match self {
            Id::Global(at) => (0, at, 0),
            Id::Floor { floor, role } => (1, usize::from(floor), Role::ALL.iter().position(|known| *known == role).unwrap_or_default()),
        }
    }

    fn quarters(self) -> RangeInclusive<u16> { match self { Id::Global(at) => GLOBALS[at].quarters.clone(), Id::Floor { role, .. } => role.quarters() } }

    fn loops(self) -> bool { match self { Id::Global(at) => GLOBALS[at].loops, Id::Floor { .. } => true } }

    fn floor_column(self) -> u8 { match self { Id::Global(_) => 0, Id::Floor { floor, .. } => floor } }

    fn role_column(self) -> &'static str { match self { Id::Global(at) => GLOBALS[at].section, Id::Floor { role, .. } => role.name() } }

    fn group(self) -> &'static str { match self { Id::Global(_) => GLOBAL_GROUP, Id::Floor { floor, .. } => Stratum::of_floor(floor).slug } }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Length(u16);

impl fmt::Display for Length {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = u32::from(self.0) * 15;
        write!(formatter, "{}:{:02}", seconds / 60, seconds % 60)
    }
}

impl FromStr for Length {
    type Err = String;

    fn from_str(text: &str) -> Result<Length, String> {
        let bad = || format!("minutes `{text}` is not a decimal with a dot");
        let (whole, fraction) = text.split_once('.').unwrap_or((text, "0"));
        let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        if !digits(whole) || !digits(fraction) || fraction.len() > 2 { return Err(bad()); }
        let hundredths = whole.parse::<u32>().map_err(|_| bad())? * 100 + fraction.parse::<u32>().map_err(|_| bad())? * if fraction.len() == 1 { 10 } else { 1 };
        if hundredths % 25 != 0 { return Err(format!("minutes `{text}` is not a multiple of 0.25")); }
        u16::try_from(hundredths / 25).map(Length).map_err(|_| bad())
    }
}

pub struct Track { id: Id, name: String, title: String, length: Length, loops: bool, bpm: u16, prompt: String, exclude: String }

struct Record { file: String, line: usize, fields: Vec<String> }

fn parse_csv(text: &str) -> Result<Vec<(usize, Vec<String>)>, String> {
    let mut records = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut field = String::new();
    let (mut quoted, mut was_quoted, mut line, mut start) = (false, false, 1, 1);
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match (quoted, character) {
            (true, '"') if characters.peek() == Some(&'"') => { field.push('"'); characters.next(); }
            (true, '"') => quoted = false,
            (true, other) => { if other == '\n' { line += 1; } field.push(other); }
            (false, '"') if field.is_empty() && !was_quoted => { quoted = true; was_quoted = true; }
            (false, '"') => return Err(format!("line {line}: a double quote inside a field that is not wrapped in double quotes")),
            (false, ',') => { fields.push(std::mem::take(&mut field)); was_quoted = false; }
            (false, '\r') if characters.peek() == Some(&'\n') => {}
            (false, '\n') => {
                if !(fields.is_empty() && field.is_empty() && !was_quoted) { fields.push(std::mem::take(&mut field)); records.push((start, std::mem::take(&mut fields))); }
                was_quoted = false;
                line += 1;
                start = line;
            }
            (false, other) if was_quoted => return Err(format!("line {line}: `{other}` follows the closing double quote of a field")),
            (false, other) => field.push(other),
        }
    }
    if quoted { return Err(format!("line {start}: a field opened with a double quote is never closed")); }
    if !(fields.is_empty() && field.is_empty() && !was_quoted) { fields.push(field); records.push((start, fields)); }
    Ok(records)
}

fn field_problems(name: &str, value: &str, problems: &mut Vec<String>) {
    if !value.is_ascii() { problems.push(format!("{name} holds a non-ASCII byte")); }
    if value.contains("{{") || value.contains("}}") { problems.push(format!("{name} holds a placeholder")); }
    if value.lines().any(|line| line.starts_with("### ")) { problems.push(format!("{name} holds a line starting with `### `")); }
    else if value.contains(['\n', '\r']) { problems.push(format!("{name} holds a line break")); }
}

fn check_row(record: &Record, denied: &[String]) -> (Option<Id>, Result<Track, Vec<String>>) {
    let [id, floor, role, title, minutes, loops, bpm, prompt, exclude] = &record.fields[..] else {
        return (None, Err(vec![format!("{} fields where the header has {}", record.fields.len(), HEADER.len())]));
    };
    let mut problems = Vec::new();
    for (name, value) in HEADER.iter().zip(&record.fields) { field_problems(name, value, &mut problems); }
    for (name, value) in [("id", id), ("title", title), ("prompt", prompt), ("exclude", exclude)] {
        let lowered = value.to_lowercase();
        for name_denied in denied.iter().filter(|denied| lowered.contains(denied.as_str())) { problems.push(format!("{name} holds the denied name `{name_denied}`")); }
    }
    let parsed = Id::parse(id);
    let (mut length, mut loop_value, mut bpm_value) = (None, None, None);
    match parsed {
        None => problems.push(format!("id `{id}` is neither f<FF>-<role> (FF two digits, f100 for the last floor) nor one of the g- ids")),
        Some(parsed) => {
            if floor != &parsed.floor_column().to_string() { problems.push(format!("floor column `{floor}` does not match the id, which says {}", parsed.floor_column())); }
            if role != parsed.role_column() { problems.push(format!("role column `{role}` does not match the id, which says {}", parsed.role_column())); }
            match minutes.parse::<Length>() {
                Err(error) => problems.push(error),
                Ok(parsed_length) if !parsed.quarters().contains(&parsed_length.0) => {
                    let range = parsed.quarters();
                    problems.push(format!("{minutes} minutes is outside {} to {} for {id}", Length(*range.start()), Length(*range.end())));
                }
                Ok(parsed_length) => length = Some(parsed_length),
            }
            match loops.as_str() {
                "yes" | "no" if (loops == "yes") != parsed.loops() => problems.push(format!("loop is `{loops}` where {id} {} loop", if parsed.loops() { "must" } else { "must not" })),
                "yes" | "no" => loop_value = Some(loops == "yes"),
                other => problems.push(format!("loop `{other}` is neither yes nor no")),
            }
        }
    }
    match bpm.parse::<u16>() {
        Ok(number) if BPM.contains(&number) => {
            if prompt.split(|character: char| !character.is_ascii_digit()).any(|run| run == bpm) { bpm_value = Some(number); }
            else { problems.push(format!("bpm {bpm} does not appear in the prompt")); }
        }
        _ => problems.push(format!("bpm `{bpm}` is not a whole number from {} to {}", BPM.start(), BPM.end())),
    }
    let characters = prompt.chars().count();
    if characters > MAX_PROMPT_CHARACTERS { problems.push(format!("prompt is {characters} characters, over {MAX_PROMPT_CHARACTERS}")); }
    if !problems.is_empty() { return (parsed, Err(problems)); }
    match (parsed, length, loop_value, bpm_value) {
        (Some(id_value), Some(length), Some(loops), Some(bpm)) => (parsed, Ok(Track { id: id_value, name: id.clone(), title: title.clone(), length, loops, bpm, prompt: prompt.clone(), exclude: exclude.clone() })),
        _ => (parsed, Err(vec!["the row could not be read".to_owned()])),
    }
}

pub struct Source<'a> { pub files: &'a [(String, String)], pub deny: &'a str, pub require_all: bool }

fn denied_names(deny: &str) -> Vec<String> {
    deny.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_lowercase).collect()
}

pub fn album(source: &Source) -> Result<Vec<Track>, Vec<String>> {
    let denied = denied_names(source.deny);
    let mut problems = Vec::new();
    let mut seen: Vec<(Id, String)> = Vec::new();
    let mut tracks: Vec<Track> = Vec::new();
    for (file, text) in source.files {
        let records = match parse_csv(text) {
            Ok(records) => records,
            Err(error) => { problems.push(format!("{file}: {error}")); continue; }
        };
        let mut records = records.into_iter();
        match records.next() {
            Some((_, header)) if header == HEADER => {}
            Some((line, _)) => { problems.push(format!("{file}:{line}: the header is not `{}`", HEADER.join(","))); continue; }
            None => { problems.push(format!("{file}: no header row")); continue; }
        }
        for (line, fields) in records {
            let record = Record { file: file.clone(), line, fields };
            let (parsed, row) = check_row(&record, &denied);
            let place = format!("{}:{}", record.file, record.line);
            if let Some(id) = parsed {
                if let Some((_, first)) = seen.iter().find(|(known, _)| *known == id) { problems.push(format!("{place}: {}: duplicate id, first at {first}", record.fields[0])); }
                seen.push((id, place.clone()));
            }
            match row {
                Ok(track) => tracks.push(track),
                Err(row_problems) => problems.extend(row_problems.into_iter().map(|problem| format!("{place}: {}: {problem}", record.fields.first().map_or("", String::as_str)))),
            }
        }
    }
    let mut floors: Vec<u8> = seen.iter().filter_map(|(id, _)| match id { Id::Floor { floor, .. } => Some(*floor), Id::Global(_) => None }).collect();
    floors.sort_unstable();
    floors.dedup();
    for floor in floors {
        let roles: Vec<Role> = seen.iter().filter_map(|(id, _)| match id { Id::Floor { floor: at, role } if *at == floor => Some(*role), _ => None }).collect();
        if roles != Role::ALL {
            let told = |roles: &[Role]| roles.iter().map(|role| role.name()).collect::<Vec<_>>().join(", ");
            problems.push(format!("floor {floor}: the rows are {}, and a floor is exactly {}", told(&roles), told(&Role::ALL)));
        }
    }
    if source.require_all {
        for floor in 1..=FLOORS {
            if !seen.iter().any(|(id, _)| matches!(id, Id::Floor { floor: at, .. } if *at == floor)) { problems.push(format!("floor {floor} has no rows")); }
        }
        for (at, global) in GLOBALS.iter().enumerate() {
            if !seen.iter().any(|(id, _)| *id == Id::Global(at)) { problems.push(format!("the global track {} has no row", global.id)); }
        }
    }
    if seen.is_empty() && problems.is_empty() { problems.push("no track rows".to_owned()); }
    if !problems.is_empty() { return Err(problems); }
    tracks.sort_by_key(|track| track.id.order());
    Ok(tracks)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Split { Stratum }

impl FromStr for Split {
    type Err = String;

    fn from_str(text: &str) -> Result<Split, String> { if text == "stratum" { Ok(Split::Stratum) } else { Err(format!("cannot split by `{text}`; the only split is `stratum`")) } }
}

pub struct Document { pub group: Option<&'static str>, pub tracks: usize, pub text: String }

fn render(number: usize, track: &Track) -> String {
    format!(
        "### {number:03}_{name} — {title}\n- file: {number:03}_{name}.mp3\n- length: {length}{loops}\n- bpm: {bpm}\n- style prompt: {prompt}\n- exclude: {exclude}",
        name = track.name, title = track.title, length = track.length, loops = if track.loops { ", loops" } else { "" }, bpm = track.bpm, prompt = track.prompt, exclude = track.exclude,
    )
}

pub fn documents(template: &str, tracks: &[Track], split: Option<Split>) -> Result<Vec<Document>, String> {
    let numbered: Vec<(usize, &Track)> = tracks.iter().enumerate().map(|(at, track)| (at + 1, track)).collect();
    if numbered.len() > 999 { return Err(format!("{} tracks do not fit the three digits of a track number", numbered.len())); }
    let one = |group: Option<&'static str>, part: &[(usize, &Track)]| -> Result<Document, String> {
        let rows: Vec<String> = part.iter().map(|(number, track)| render(*number, track)).collect();
        let text = fill(template, &[("TRACK_COUNT", part.len().to_string()), ("TRACKS", rows.join("\n\n"))])?;
        Ok(Document { group, tracks: part.len(), text })
    };
    match split {
        None => Ok(vec![one(None, &numbered)?]),
        Some(Split::Stratum) => {
            let groups = std::iter::once(GLOBAL_GROUP).chain(crate::prompts::STRATA.iter().map(|stratum| stratum.slug));
            groups.filter_map(|group| {
                let part: Vec<(usize, &Track)> = numbered.iter().filter(|(_, track)| track.id.group() == group).copied().collect();
                (!part.is_empty()).then(|| one(Some(group), &part))
            }).collect()
        }
    }
}

pub struct Request { pub template: PathBuf, pub tracks: PathBuf, pub deny: PathBuf, pub out: PathBuf, pub split: Option<Split>, pub require_all: bool }

fn read(path: &Path) -> Result<String, String> { std::fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display())) }

fn csv_files(dir: &Path) -> Result<Vec<(String, String)>, String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir).map_err(|error| format!("reading {}: {error}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|extension| extension == "csv")).collect();
    paths.sort();
    if paths.is_empty() { return Err(format!("{}: no .csv files", dir.display())); }
    paths.iter().map(|path| Ok((path.display().to_string(), String::from_utf8_lossy(&std::fs::read(path).map_err(|error| format!("reading {}: {error}", path.display()))?).into_owned()))).collect()
}

fn path_of(out: &Path, group: Option<&str>) -> PathBuf {
    let Some(group) = group else { return out.to_owned(); };
    let mut name = out.with_extension("").into_os_string();
    name.push(format!("-{group}.md"));
    name.into()
}

pub fn run(request: &Request) -> crate::Result<String> {
    let template = read(&request.template)?;
    let deny = read(&request.deny)?;
    let files = csv_files(&request.tracks)?;
    let tracks = match album(&Source { files: &files, deny: &deny, require_all: request.require_all }) {
        Ok(tracks) => tracks,
        Err(problems) => {
            for problem in &problems { eprintln!("{problem}"); }
            return Err(format!("the track rows have {} problems", problems.len()).into());
        }
    };
    let mut report = Vec::new();
    for document in documents(&template, &tracks, request.split)? {
        let path = path_of(&request.out, document.group);
        if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) { std::fs::create_dir_all(parent).map_err(|error| format!("creating {}: {error}", parent.display()))?; }
        std::fs::write(&path, &document.text).map_err(|error| format!("writing {}: {error}", path.display()))?;
        report.push(format!("{}: {} tracks, {} characters", path.display(), document.tracks, document.text.chars().count()));
    }
    Ok(report.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../../../docs/content/ost-prompt.template.md");
    const STYLE: &str = include_str!("../../../docs/content/ost/STYLE.md");
    const MARCHES: &str = include_str!("../../../docs/content/ost/marches.csv");
    const CROWN: &str = include_str!("../../../docs/content/ost/crown.csv");
    const DENY: &str = "# names\nKirito\n\nsword art online\n";
    const ID: usize = 0;
    const FLOOR: usize = 1;
    const ROLE: usize = 2;
    const TITLE: usize = 3;
    const MINUTES: usize = 4;
    const LOOP: usize = 5;
    const BPM: usize = 6;
    const PROMPT: usize = 7;
    const EXCLUDE: usize = 8;

    type Fields = Vec<String>;

    fn fields(values: [&str; 9]) -> Fields { values.iter().map(|value| (*value).to_owned()).collect() }

    fn row(id: &str, floor: &str, role: &str, minutes: &str, loops: &str, bpm: &str) -> Fields {
        fields([id, floor, role, &format!("Title of {id}"), minutes, loops, bpm, &format!("Instrumental. {bpm} BPM, A dorian, {id}."), "vocals, lyrics"])
    }

    fn floor_rows(floor: u8) -> Vec<Fields> {
        [("town", "3.5"), ("day", "3.5"), ("night", "3.5"), ("labyrinth", "3.5"), ("field-boss", "2.5"), ("boss-1", "3"), ("boss-2", "3"), ("quiet", "2")]
            .iter().map(|(role, minutes)| row(&format!("f{floor:02}-{role}"), &floor.to_string(), role, minutes, "yes", "90")).collect()
    }

    fn fixture() -> Vec<Fields> {
        let mut rows = vec![row("g-company-9", "0", "company", "3.5", "no", "68"), row("g-title", "0", "front", "3.5", "yes", "66"), row("g-menu", "0", "front", "3", "yes", "66")];
        rows.extend(floor_rows(10));
        rows.extend(floor_rows(11));
        rows
    }

    fn csv(rows: &[Fields]) -> String {
        let quoted = |value: &String| format!("\"{}\"", value.replace('"', "\"\""));
        let mut text = format!("{}\n", HEADER.join(","));
        for row in rows { text.push_str(&row.iter().map(quoted).collect::<Vec<_>>().join(",")); text.push('\n'); }
        text
    }

    fn read(rows: &[Fields], require_all: bool) -> Result<Vec<Track>, Vec<String>> { album(&Source { files: &[("t.csv".to_owned(), csv(rows))], deny: DENY, require_all }) }

    fn refused(change: impl FnOnce(&mut Vec<Fields>), require_all: bool) -> Vec<String> {
        let mut rows = fixture();
        change(&mut rows);
        match read(&rows, require_all) { Err(problems) => problems, Ok(_) => panic!("the changed fixture was accepted") }
    }

    fn says(problems: &[String], wanted: &str) { assert!(problems.iter().any(|problem| problem.contains(wanted)), "no problem says {wanted:?}: {problems:#?}"); }

    #[test]
    fn two_floors_and_three_global_rows_make_one_numbered_album_in_album_order() {
        let mut rows = fixture();
        rows[3..].rotate_left(8);
        let tracks = read(&rows, false).unwrap();
        let documents = documents(TEMPLATE, &tracks, None).unwrap();
        assert_eq!(documents.len(), 1);
        let text = &documents[0].text;
        assert!(text.starts_with("# Album production request: 19 instrumental tracks"));
        assert!(!text.contains("{{"));
        assert_eq!(text.lines().filter(|line| line.starts_with("### ")).count(), 19);
        assert!(text.contains("### 001_g-title — Title of g-title\n- file: 001_g-title.mp3\n- length: 3:30, loops\n- bpm: 66\n- style prompt: Instrumental. 66 BPM, A dorian, g-title.\n- exclude: vocals, lyrics\n\n### 002_g-menu"));
        assert!(text.contains("### 003_g-company-9 — Title of g-company-9\n- file: 003_g-company-9.mp3\n- length: 3:30\n- bpm: 68"));
        assert!(text.contains("### 004_f10-town") && text.contains("### 011_f10-quiet") && text.contains("### 012_f11-town"));
        assert!(text.trim_end().ends_with("- exclude: vocals, lyrics"));
        assert!(text.contains("### 019_f11-quiet — Title of f11-quiet\n- file: 019_f11-quiet.mp3\n- length: 2:00, loops\n"));
    }

    #[test]
    fn splitting_by_stratum_keeps_the_album_numbers_and_the_preamble() {
        let tracks = read(&fixture(), false).unwrap();
        let documents = documents(TEMPLATE, &tracks, Some(Split::Stratum)).unwrap();
        let groups: Vec<_> = documents.iter().map(|document| (document.group, document.tracks)).collect();
        assert_eq!(groups, [(Some("global"), 3), (Some("lowlands"), 8), (Some("marches"), 8)]);
        let marches = &documents[2].text;
        assert!(marches.starts_with("# Album production request: 8 instrumental tracks"));
        assert!(marches.contains("### 012_f11-town") && !marches.contains("### 004_f10-town") && !marches.contains("_g-title"));
        let preamble = |count: usize| TEMPLATE[..TEMPLATE.find("{{TRACKS}}").unwrap()].replace("{{TRACK_COUNT}}", &count.to_string());
        assert!(documents[0].text.starts_with(&preamble(3)) && documents[1].text.starts_with(&preamble(8)) && marches.starts_with(&preamble(8)));
        assert_eq!(path_of(Path::new("out/OST-MEGA-PROMPT.md"), Some("marches")), Path::new("out/OST-MEGA-PROMPT-marches.md"));
        assert_eq!(path_of(Path::new("out/OST-MEGA-PROMPT.md"), None), Path::new("out/OST-MEGA-PROMPT.md"));
        assert!("floor".parse::<Split>().is_err());
    }

    #[test]
    fn reviewed_strata_do_not_reintroduce_known_repeated_prompt_boilerplate() {
        let files = [("marches.csv".to_owned(), MARCHES.to_owned()), ("crown.csv".to_owned(), CROWN.to_owned())];
        let tracks = album(&Source { files: &files, deny: "", require_all: false }).unwrap();
        let marches_quiet: Vec<_> = tracks.iter().filter(|track| matches!(track.id, Id::Floor { floor: 11..=20, role: Role::Quiet })).collect();
        assert_eq!(marches_quiet.len(), 10);
        assert!(marches_quiet.iter().all(|track| !track.exclude.contains("section section")));
        let crown_tracks: Vec<_> = tracks.iter().filter(|track| matches!(track.id, Id::Floor { floor: 91..=100, .. })).collect();
        assert_eq!(crown_tracks.len(), 80);
        for track in crown_tracks {
            assert!(!track.prompt.contains("a color voice answers"), "{}", track.name);
            assert!(!track.prompt.contains("the colors join one by one"), "{}", track.name);
            assert!(!track.prompt.contains("The accent presses harder without rubato."), "{}", track.name);
        }
    }

    #[test]
    fn a_duplicate_id_is_named_with_its_first_place() {
        says(&refused(|rows| rows[4][ID] = rows[3][ID].clone(), false), "t.csv:6: f10-town: duplicate id, first at t.csv:5");
    }

    #[test]
    fn a_prompt_may_have_nine_hundred_characters_and_no_more() {
        let long = |length: usize| move |rows: &mut Vec<Fields>| rows[0][PROMPT] = format!("Instrumental. 68 BPM {}", "x".repeat(length - "Instrumental. 68 BPM ".len()));
        assert!(refused(long(901), false).iter().any(|problem| problem.contains("prompt is 901 characters, over 900")));
        let mut rows = fixture();
        long(900)(&mut rows);
        read(&rows, false).unwrap();
    }

    #[test]
    fn an_id_outside_the_contract_forms_is_refused() {
        for bad in ["f7-town", "f007-town", "f00-town", "f101-town", "f99-nope", "F10-town", "g-unknown", "f10-town ", "town"] {
            says(&refused(|rows| rows[3][ID] = bad.to_owned(), false), &format!("id `{bad}` is neither"));
        }
        let accepted = |id: &str, floor: &str| { let mut rows = fixture(); rows[3] = row(id, floor, "town", "3.5", "yes", "90"); read(&rows, false).map(|_| ()).err() };
        assert!(accepted("f99-town", "99").is_some_and(|problems| problems.iter().all(|problem| !problem.contains("neither"))), "f99-town is an id");
        assert!(accepted("f100-town", "100").is_some_and(|problems| problems.iter().all(|problem| !problem.contains("neither"))), "f100-town is an id");
    }

    #[test]
    fn a_floor_is_exactly_the_eight_roles_in_order() {
        says(&refused(|rows| { rows.remove(5); }, false), "floor 10: the rows are town, day, labyrinth, field-boss, boss-1, boss-2, quiet, and a floor is exactly town, day, night, labyrinth");
        says(&refused(|rows| rows.swap(3, 4), false), "floor 10: the rows are day, town, night");
        says(&refused(|rows| { let extra = rows[10].clone(); rows.insert(11, extra); }, false), "floor 10: the rows are");
    }

    #[test]
    fn every_floor_and_global_track_is_asked_for_only_on_request() {
        read(&fixture(), false).unwrap();
        let problems = refused(|_| {}, true);
        says(&problems, "floor 1 has no rows");
        says(&problems, "floor 100 has no rows");
        says(&problems, "the global track g-credits has no row");
        assert_eq!(problems.len(), 98 + 45);
        assert!(problems.iter().all(|problem| !problem.contains("floor 10 ") && !problem.contains("g-title")));
    }

    #[test]
    fn a_bpm_is_a_whole_number_of_36_to_180_that_the_prompt_states() {
        for bad in ["35", "181", "ninety", "90.5", ""] { says(&refused(|rows| rows[0][BPM] = bad.to_owned(), false), "is not a whole number from 36 to 180"); }
        says(&refused(|rows| rows[0][BPM] = "100".to_owned(), false), "bpm 100 does not appear in the prompt");
        says(&refused(|rows| { rows[0][BPM] = "68".to_owned(); rows[0][PROMPT] = "Instrumental. 168 BPM.".to_owned(); }, false), "bpm 68 does not appear in the prompt");
        let mut rows = fixture();
        rows[0][BPM] = "180".to_owned();
        rows[0][PROMPT] = "Instrumental, 180 BPM.".to_owned();
        read(&rows, false).unwrap();
    }

    #[test]
    fn minutes_are_quarters_inside_the_range_of_the_role() {
        says(&refused(|rows| rows[3][MINUTES] = "3.1".to_owned(), false), "minutes `3.1` is not a multiple of 0.25");
        says(&refused(|rows| rows[3][MINUTES] = "three".to_owned(), false), "minutes `three` is not a decimal");
        says(&refused(|rows| rows[3][MINUTES] = "2.75".to_owned(), false), "2.75 minutes is outside 3:00 to 5:00 for f10-town");
        says(&refused(|rows| rows[4][MINUTES] = "4.75".to_owned(), false), "4.75 minutes is outside 3:00 to 4:30 for f10-day");
        says(&refused(|rows| rows[7][MINUTES] = "3.25".to_owned(), false), "outside 2:00 to 3:00 for f10-field-boss");
        says(&refused(|rows| rows[8][MINUTES] = "2.25".to_owned(), false), "outside 2:30 to 4:00 for f10-boss-1");
        says(&refused(|rows| rows[10][MINUTES] = "3.25".to_owned(), false), "outside 1:30 to 3:00 for f10-quiet");
        says(&refused(|rows| rows[1][MINUTES] = "5".to_owned(), false), "outside 3:00 to 4:30 for g-title");
        says(&refused(|rows| rows[0][MINUTES] = "3.25".to_owned(), false), "outside 3:30 to 3:30 for g-company-9");
        let mut rows = fixture();
        rows[3][MINUTES] = "5".to_owned();
        rows[10][MINUTES] = "1.5".to_owned();
        read(&rows, false).unwrap();
    }

    #[test]
    fn a_loop_is_yes_or_no_as_the_track_requires() {
        says(&refused(|rows| rows[3][LOOP] = "maybe".to_owned(), false), "loop `maybe` is neither yes nor no");
        says(&refused(|rows| rows[3][LOOP] = "no".to_owned(), false), "loop is `no` where f10-town must loop");
        says(&refused(|rows| rows[0][LOOP] = "yes".to_owned(), false), "loop is `yes` where g-company-9 must not loop");
    }

    #[test]
    fn the_floor_and_role_columns_agree_with_the_id() {
        says(&refused(|rows| rows[3][FLOOR] = "11".to_owned(), false), "floor column `11` does not match the id, which says 10");
        says(&refused(|rows| rows[3][ROLE] = "day".to_owned(), false), "role column `day` does not match the id, which says town");
        says(&refused(|rows| rows[0][ROLE] = "front".to_owned(), false), "role column `front` does not match the id, which says company");
    }

    #[test]
    fn a_field_may_not_hold_a_placeholder_non_ascii_text_or_a_heading_line() {
        says(&refused(|rows| rows[3][TITLE] = "Evening {{TRACKS}}".to_owned(), false), "title holds a placeholder");
        says(&refused(|rows| rows[3][EXCLUDE] = "drums }}".to_owned(), false), "exclude holds a placeholder");
        says(&refused(|rows| rows[3][TITLE] = "Caf\u{e9} Evening".to_owned(), false), "title holds a non-ASCII byte");
        says(&refused(|rows| rows[3][PROMPT] = "Instrumental. 90 BPM.\n### 999_x — y".to_owned(), false), "prompt holds a line starting with `### `");
        says(&refused(|rows| rows[3][PROMPT] = "### Instrumental. 90 BPM.".to_owned(), false), "prompt holds a line starting with `### `");
        says(&refused(|rows| rows[3][PROMPT] = "Instrumental. 90 BPM.\nSecond line.".to_owned(), false), "prompt holds a line break");
    }

    #[test]
    fn a_denied_name_is_found_in_the_id_title_prompt_and_exclude_whatever_its_case() {
        says(&refused(|rows| rows[3][TITLE] = "A KIRITO Evening".to_owned(), false), "title holds the denied name `kirito`");
        says(&refused(|rows| rows[3][PROMPT] = "Instrumental. 90 BPM, like Sword Art Online.".to_owned(), false), "prompt holds the denied name `sword art online`");
        says(&refused(|rows| rows[3][EXCLUDE] = "vocals, kiritos".to_owned(), false), "exclude holds the denied name `kirito`");
        let mut rows = fixture();
        rows[3][TITLE] = "A names comment".to_owned();
        read(&rows, false).unwrap();
        assert_eq!(denied_names(DENY), ["kirito", "sword art online"]);
    }

    #[test]
    fn a_file_with_a_wrong_header_or_broken_quoting_is_refused_with_its_place() {
        let wrong = "id,floor\nf10-town,10\n".to_owned();
        let problems = album(&Source { files: &[("h.csv".to_owned(), wrong)], deny: DENY, require_all: false }).err().unwrap();
        says(&problems, "h.csv:1: the header is not `id,floor,role,title,minutes,loop,bpm,prompt,exclude`");
        let broken = format!("{}\"never closed,1\n", csv(&[]));
        says(&album(&Source { files: &[("q.csv".to_owned(), broken)], deny: DENY, require_all: false }).err().unwrap(), "q.csv: line 2: a field opened with a double quote is never closed");
        let short = format!("{}f10-town,10,town\n", csv(&[]));
        says(&album(&Source { files: &[("s.csv".to_owned(), short)], deny: DENY, require_all: false }).err().unwrap(), "s.csv:2: f10-town: 3 fields where the header has 9");
        says(&album(&Source { files: &[("e.csv".to_owned(), csv(&[]))], deny: DENY, require_all: false }).err().unwrap(), "no track rows");
    }

    #[test]
    fn a_template_that_asks_for_something_else_is_refused() {
        let tracks = read(&fixture(), false).unwrap();
        let error = documents(&TEMPLATE.replace("{{TRACKS}}", "{{ROWS}}"), &tracks, None).err().unwrap();
        assert!(error.contains("{{ROWS}}"), "{error}");
    }

    #[test]
    fn rfc_4180_fields_may_hold_commas_doubled_quotes_and_line_breaks() {
        let records = parse_csv("a,\"b,c\",\"say \"\"hi\"\"\"\r\n\r\n\"two\nlines\",,x").unwrap();
        assert_eq!(records, [(1, vec!["a".to_owned(), "b,c".to_owned(), "say \"hi\"".to_owned()]), (3, vec!["two\nlines".to_owned(), String::new(), "x".to_owned()])]);
        assert!(parse_csv("a\"b").unwrap_err().contains("line 1"));
        assert!(parse_csv("\"a\"b").unwrap_err().contains("follows the closing double quote"));
    }

    #[test]
    fn minutes_print_as_m_ss() {
        for (minutes, printed) in [("0.5", "0:30"), ("0.75", "0:45"), ("1.25", "1:15"), ("2.75", "2:45"), ("3.5", "3:30"), ("3.50", "3:30"), ("7", "7:00")] {
            assert_eq!(minutes.parse::<Length>().unwrap().to_string(), printed, "{minutes}");
        }
        assert!("3.05".parse::<Length>().is_err() && "3.".parse::<Length>().is_err() && ".5".parse::<Length>().is_err());
    }

    #[test]
    fn the_global_ids_ranges_and_loops_are_the_table_of_the_style_guide() {
        let table: Vec<Vec<&str>> = STYLE.lines().filter(|line| line.starts_with("| `g-")).map(|line| line.split('|').map(str::trim).collect::<Vec<_>>()).filter(|cells| cells.len() == 9).collect();
        assert_eq!(table.len(), GLOBALS.len());
        for (cells, global) in table.iter().zip(&GLOBALS) {
            assert_eq!(cells[1], format!("`{}`", global.id));
            assert_eq!(cells[2], format!("`{}`", global.section), "{}", global.id);
            let length: Length = cells[5].parse().unwrap();
            assert!(global.quarters.contains(&length.0), "{} is {} minutes", global.id, cells[5]);
            assert_eq!(cells[6] == "yes", global.loops, "{}", global.id);
        }
    }
}
