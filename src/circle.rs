// Linux v2. The pet owns the journals. The on-demand lounge owns the profile.
use std::os::unix::fs::OpenOptionsExt;
use std::io::Write;

const CAST: [&str; 7] = ["Luna", "Pipal", "Tara", "Kalo", "Guest", "Alya", "Mahiru"];
const HELLO: [&str; 7] = [
    "A walk by the lake, {name}?", "Momo patrol reporting for duty!",
    "One page at a time, {name}.", "I saved the sunny spot for you.", "Hello, {name}!",
    "You are here, {name}. Ready to get something done?", "Welcome back, {name}. Take your time.",
];
const PETTED: [&str; 7] = [
    "More ear scratches, please!", "That tickles my whiskers!",
    "Soft as moonlight.", "Fine. One more scratch.", "Thank you, {name}!",
    "Hmph... That was nice, actually.", "Thank you. You are very kind, {name}.",
];
const SNACK: [&str; 7] = [
    "A berry from the hills!", "A momo! My favourite.", "A little carrot, please.",
    "I shall inspect this offering.", "Snack time! Thank you.",
    "A little tea would be lovely.", "Let us have a proper little break.",
];
const HOBBIES: [&[usize]; 7] = [&[3,2,1,4], &[4,3,4,2], &[5,2,5,4], &[5,1,3,5], &[2,1,4,5], &[5,2,4,5], &[5,2,5,3]];

#[derive(PartialEq, Clone, Debug)]
struct Profile {
    name: String,
    birthday: String,
    who: usize,
    guest: String,
}
impl Profile {
    fn parse(raw: &str) -> Self {
        let mut lines = raw.lines();
        let mut name: String = lines.next().unwrap_or("Jagdish").trim().chars()
            .filter(|c| !c.is_control()).take(32).collect();
        if name.is_empty() { name = "friend".to_owned(); }
        let birthday = lines.next().unwrap_or("").to_owned();
        let who = lines.next().and_then(|s| s.parse().ok()).filter(|&i| i < CAST.len()).unwrap_or(0);
        let guest = lines.next().filter(|s| s.len()==16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .unwrap_or("").to_owned();
        Self { name, birthday, who, guest }
    }
}

#[derive(Clone, Copy)]
enum Moment { Pat, Meal, Chase, Study, Discovery, Chat, Rest, Play, Idle }

struct Journal {
    // contact, food, games, completed study, finds, chats, energy, joy,
    // curiosity, boredom, last interaction (Unix seconds), then 24 study hours
    data: [u64; 35],
}
impl Journal {
    fn read(path: &std::path::Path) -> Self {
        let mut data = [0; 35];
        data[6..10].copy_from_slice(&[78, 68, 60, 10]);
        if let Ok(s) = fs::read_to_string(path) {
            let v: Vec<u64> = s.split_whitespace().take(35).filter_map(|x| x.parse().ok()).collect();
            if v.len()==35 && v[6..10].iter().all(|&x| x<=100) { data.copy_from_slice(&v); }
        }
        Self { data }
    }
    fn update(&mut self, event: Moment, h: usize, now: u64) {
        use Moment::*;
        let (index, delta) = match event {
            Pat => (0, [0, 4, 1, -6]),
            Meal => (1, [9, 4, 0, -4]),
            Chase => (2, [-8, 12, 7, -20]),
            Study => (3, [-5, 12, 9, -14]),
            Discovery => (4, [-1, 3, 8, -8]),
            Chat => (5, [0, 4, 3, -8]),
            Rest => (6, [4, 1, 1, -1]),
            Play => (6, [-1, 0, 1, -2]),
            Idle => (6, [1, -1, -1, 2]),
        };
        if index < 6 {
            self.data[index] = self.data[index].saturating_add(1);
            if index != 4 { self.data[10] = now; }
        }
        if index == 3 {
            let v = &mut self.data[11 + h%24];
            *v = v.saturating_add(1);
        }
        for (n, d) in delta.iter().enumerate() {
            self.data[6+n] = (self.data[6+n] as i32 + d).clamp(0,100) as u64;
        }
    }
    fn bond(&self) -> u64 {
        let [p, f, g, s, _, c, ..] = self.data;
        (p.min(12) + f.min(8) + g.min(10)*2 + s.min(20)*4 + c.min(10)).min(100)
    }
    fn mood(&self) -> &'static str {
        let [_,_,_,_,_,_, e,j,c,b, ..] = self.data;
        if e<22 { "Sleepy" } else if b>68 { "Restless" } else if j>85 { "Delighted" }
        else if c>65 { "Curious" } else if j<35 { "Quiet" } else { "Content" }
    }
    fn write(&self, path: &std::path::Path) {
        let mut s = self.data.iter().map(u64::to_string).collect::<Vec<_>>().join(" ");
        s.push_str(&format!(" {} {}\n", self.bond(), self.mood()));
        let tmp = path.with_extension("tmp");
        if let Ok(mut file) = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp) {
            if file.write_all(s.as_bytes()).is_ok() { let _ = fs::rename(tmp, path); }
        }
    }
}

struct Circle {
    folder: PathBuf,
    profile: Profile,
    journal: Journal,
    next: Instant,
    drift: Instant,
    last_pat: Option<Instant>,
    lounge: Option<std::process::Child>,
    start_hour: usize,
    seen_hour: i32,
    scene: Option<Scene>,
    asset_changed: Option<SystemTime>,
}
impl Circle {
    fn new(dir: &std::path::Path) -> Self {
        let now = Instant::now();
        let profile = Profile::parse(&fs::read_to_string(dir.join("profile-v2")).unwrap_or_default());
        let journal = Journal::read(&dir.join(format!("memory-{}", profile.who)));
        Self { folder: dir.to_owned(), profile, journal, next: now, drift: now + Duration::from_secs(120),
            last_pat: None, lounge: None, start_hour: 0, seen_hour: -1, scene: None, asset_changed: None }
    }
    fn save(&self) {
        self.journal.write(&self.folder.join(format!("memory-{}", self.profile.who)));
    }
    fn record(&mut self, m: Moment) {
        if matches!(m, Moment::Pat) {
            if self.last_pat.map_or(false, |t| t.elapsed().as_secs()<4) { return; }
            self.last_pat = Some(Instant::now());
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        self.journal.update(m, self.start_hour, now);
        self.save();
    }
    fn open(&mut self) -> bool {
        if let Some(child) = &mut self.lounge {
            if let Ok(None) = child.try_wait() { return false; }
        }
        let script = env::current_exe().unwrap().with_file_name("lounge.py");
        self.lounge = Command::new("/usr/bin/python3").arg("-I").arg(script)
            .arg(&self.folder).spawn().ok();
        self.lounge.is_some()
    }
    fn path(&self, profile: &Profile) -> PathBuf {
        if profile.who == 4 { return self.folder.join(format!("guest-{}.png",profile.guest)); }
        if profile.who >= 5 {
            return self.folder.join(if profile.who == 5 {"private-alya.png"} else {"private-mahiru.png"});
        }
        let stem = if profile.who == 0 { "luna" } else { CAST[profile.who] };
        env::current_exe().unwrap().with_file_name(format!("{}.png", stem))
    }
    unsafe fn hello(&self) -> &'static str {
        let now = g_date_time_new_now_local();
        if !now.is_null() {
            let birthday = format!("{:02}-{:02}", g_date_time_get_month(now), g_date_time_get_day_of_month(now));
            g_date_time_unref(now);
            if birthday == self.profile.birthday { return "Happy birthday, {name}! A wish under the moon?"; }
        }
        if self.journal.data[11+hour() as usize] >= 2 { return "Our usual study hour, {name}?"; }
        if self.journal.bond() >= 30 { return "My favourite study partner is back, {name}!"; }
        if self.profile.who == 0 { greeting(hour()) } else { HELLO[self.profile.who] }
    }
}
extern "C" {
    fn g_date_time_get_month(t: P) -> i32;
    fn g_date_time_get_day_of_month(t: P) -> i32;
}
unsafe fn load_cast(path: &std::path::Path) -> P {
    use std::os::unix::ffi::OsStrExt;
    let filename = CString::new(path.as_os_str().as_bytes()).unwrap();
    gdk_pixbuf_new_from_file_at_scale(filename.as_ptr(), 8*W, 11*H, 0, nil())
}
impl Pet {
    unsafe fn refresh_circle(&mut self) {
        let t = Instant::now();
        if t < self.circle.next { return; }
        self.circle.next = t + Duration::from_secs(1);
        if let Some(child) = &mut self.circle.lounge {
            if let Ok(Some(_)) = child.try_wait() { self.circle.lounge = None; }
        }
        let dir = self.circle.folder.clone();
        if let Ok(raw) = fs::read_to_string(dir.join("profile-v2")) {
            let profile = Profile::parse(&raw);
            let asset_changed = if profile.who >= 5 {
                fs::metadata(self.circle.path(&profile)).and_then(|m| m.modified()).ok()
            } else { None };
            let replacement = profile.who >= 5 && asset_changed.is_some() && asset_changed != self.circle.asset_changed;
            if profile != self.circle.profile || self.life.name != profile.name || replacement {
                let changed = replacement || profile.who != self.circle.profile.who ||
                    (profile.who==4 && profile.guest != self.circle.profile.guest);
                if changed && (self.life.focus.is_some() || self.life.game.is_some()) {
                    self.life.name = profile.name;
                } else {
                    if changed {
                        let sheet = load_cast(&self.circle.path(&profile));
                        if sheet.is_null() {
                            // Keep the previous sprite and continue updating moods.
                            self.circle.next=t+Duration::from_secs(5);
                            self.life.say(self.win,"Can't open this companion. Choose another in the lounge.",false);
                            return;
                        }
                        g_object_unref(self.sheet);
                        self.sheet = sheet;
                        self.frame = 999;
                        display(self, 0);
                        if profile.who != self.circle.profile.who {
                            self.circle.journal = Journal::read(&dir.join(format!("memory-{}",profile.who)));
                            self.circle.last_pat = None;
                            self.life.snacks = 0;
                            self.life.visits = 0;
                        }
                        self.circle.asset_changed = asset_changed;
                    }
                    self.life.name = profile.name.clone();
                    self.circle.profile = profile;
                    self.circle.save();
                    if !self.hidden { self.life.say(self.win, self.circle.hello(), true); }
                }
            }
        }
        let who = self.circle.profile.who;
        let note = dir.join(format!("chat-{}", who));
        if fs::remove_file(note).is_ok() {
            self.circle.record(Moment::Chat);
            if !self.hidden && !self.sleep && self.life.focus.is_none() && self.life.game.is_none() {
                self.react(3, PETTED[who], false);
            }
        }
        let h = hour();
        if h != self.circle.seen_hour {
            if self.circle.seen_hour >= 0 && self.circle.journal.data[11+h as usize]>=2 &&
                !self.hidden && !self.sleep && !night(nepal()/60%1440) &&
                self.life.focus.is_none() && self.life.game.is_none() {
                self.life.say(self.win, "Our usual study hour, {name}?", false);
            }
            self.circle.seen_hour = h;
        }
        if t >= self.circle.drift {
            self.circle.drift = t + Duration::from_secs(120);
            let rest = self.sleep || self.life.nap || self.hidden || night(nepal()/60%1440)
                || self.life.focus.is_some() || self.circle.journal.mood()=="Sleepy";
            self.circle.record(if rest { Moment::Rest } else if self.roam || self.play.trail {
                Moment::Play
            } else { Moment::Idle });
        }
    }
}
#[test]
fn personality_persists_and_caps() {
    let path = env::temp_dir().join(format!("luna-circle-test-{}",std::process::id()));
    let mut j = Journal::read(&path);
    for _ in 0..500 { j.update(Moment::Pat, 1, 100); }
    assert_eq!(j.bond(), 12);
    assert_eq!(j.mood(), "Delighted");
    for _ in 0..30 { j.update(Moment::Study, 8, 200); }
    assert_eq!(j.mood(), "Sleepy");
    assert_eq!(j.bond(),92);
    for _ in 0..8 { j.update(Moment::Chase, 8, 200); }
    j.write(&path);
    let other = Journal::read(&path);
    assert_eq!(other.bond(), 100);
    assert_eq!(other.data[19],30);
    assert_eq!(other.data[10],200);
    fs::remove_file(path).unwrap();
    let profile = Profile::parse("  सागर & A  \n01-02\n2\n../");
    assert_eq!(profile.name,"सागर & A");
    assert_eq!(profile.who,2);
    assert_eq!(profile.guest,"");
    assert_eq!(Profile::parse(" \n\n88").who,0);
    assert_eq!(Profile::parse("Jagdish\n\n5\n").who,5);
    assert_eq!(Profile::parse("Jagdish\n\n6\n").who,6);
}
