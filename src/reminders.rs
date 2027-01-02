use std::{
    collections::VecDeque,
    process::Command,
    sync::mpsc,
    time::{SystemTime, UNIX_EPOCH},
};
extern "C" {
    fn gtk_box_new(orientation: i32, spacing: i32) -> P;
    fn gtk_box_pack_start(b: P, k: P, expand: i32, fill: i32, pad: u32);
    fn gtk_image_new() -> P;
    fn gtk_image_set_from_pixbuf(i: P, p: P);
    fn gtk_label_set_markup(l: P, s: *const i8);
    fn gtk_label_set_justify(l: P, j: i32);
    fn gdk_window_raise(w: P);
}
const WATER: u64 = 1800;
const MOVIE: u64 = 7200;
const NPT: u64 = 20700;
fn night(min: u64) -> bool {
    min >= 1350 || min < 360
}
fn nepal() -> u64 {
    // Only the dedicated CI build accepts an injected clock. The installed
    // binary always reads real time and cannot use this test override.
    #[cfg(luna_test_clock)]
    if let Some(path) = std::env::var_os("LUNA_TEST_NPT_FILE") {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(seconds) = raw.trim().parse::<u64>() {
                return seconds;
            }
        }
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        + NPT
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Notice {
    Drink,
    Study,
    Bed,
    Film,
    Angry,
}
impl Notice {
    fn duration(self) -> u64 {
        match self {
            Self::Angry => 15,
            Self::Film => 30,
            Self::Study => 10,
            _ => 8,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Drink => "Water break",
            Self::Study => "Water + study break",
            Self::Bed => "Time to sleep",
            Self::Angry => "{name}! ENOUGH!",
            Self::Film => "Movie break",
        }
    }
    fn pose(self, i: usize) -> usize {
        match self {
            Self::Drink => 48 + i % 6,
            Self::Study => 56 + i % 6,
            Self::Bed => [0, 1, 2, 2, 2, 2, 2, 2, 3, 2, 2, 2][i % 12],
            Self::Angry => 57 + i % 2,
            Self::Film => 64 + i % 6,
        }
    }
}
const QUOTES: [&str; 24] = [
    "One honest attempt is worth a page of copied answers.",
    "Give the hardest line of your notes five quiet minutes.",
    "Your next working program begins with a blank file.",
    "A rough diagram can unlock a difficult proof.",
    "Make one mistake on paper today and learn its shape.",
    "Curiosity starts with a question you can write down.",
    "Practice is a promise you keep in small pieces.",
    "Understanding begins where memorizing runs out.",
    "Big projects are built one small test at a time.",
    "A patient hour now buys a calmer exam morning.",
    "The best hint is often hiding in the question.",
    "Every bug you explain becomes a tool you keep.",
    "Start with what you know. Build one step beyond it.",
    "Even Machhapuchhre comes into view one ridge at a time.",
    "Let a small success make the next step easier.",
    "The first draft only has to give you a place to start.",
    "A question asked today can save a week of guessing.",
    "Every circuit begins with a single connection.",
    "Slow progress still changes what you can do tomorrow.",
    "Your future self will thank you for one clear example.",
    "Take the chapter one idea at a time.",
    "Confidence grows when you solve a problem unaided.",
    "An unfinished exercise is an invitation to try again.",
    "A small habit can carry you through a long semester.",
];
fn motivation(n: u64) -> String {
    let tasks = [
        "Try one past question.",
        "Explain one concept aloud.",
        "Sketch the idea from memory.",
        "Write a tiny example.",
        "Review yesterday’s hardest step.",
        "Close your notes and test yourself.",
        "Find one gap in your understanding.",
        "Work through one problem by hand.",
        "Predict the answer before checking it.",
        "Make a three-line summary.",
    ];
    format!(
        "{}\n{}",
        QUOTES[(n % 24) as usize],
        tasks[((n % 24 + n / 24) % 10) as usize]
    )
}
fn media_class(wm: &str) -> Option<&'static str> {
    let lower = wm.to_ascii_lowercase();
    [
        "brave",
        "vlc",
        "celluloid",
        "mpv",
        "xplayer",
        "totem",
        "parole",
        "smplayer",
        "haruna",
        "kodi",
        "dragonplayer",
        "kaffeine",
        "bomi",
    ]
    .into_iter()
    .find(|k| {
        lower
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|v| v == *k)
    })
}
unsafe fn player(watch: bool) -> (Option<&'static str>, Option<SocialSite>, Option<&'static str>) {
    let mut hint = None;
    let mut social = None;
    let g = gdk_display_get_default();
    let d = gdk_x11_display_get_xdisplay(g);
    gdk_x11_display_error_trap_push(g);
    let a = |s| XInternAtom(d, c(s).as_ptr(), 0);
    let w = property(d, XDefaultRootWindow(d), a("_NET_ACTIVE_WINDOW"))
        .first()
        .copied()
        .unwrap_or(0);
    let (mut t, mut fmt, mut n, mut left, mut buf) = (0, 0, 0, 0, nil());
    let mut result = None;
    if w != 0
        && XGetWindowProperty(
            d,
            w,
            a("WM_CLASS"),
            0,
            128,
            0,
            0,
            &mut t,
            &mut fmt,
            &mut n,
            &mut left,
            &mut buf,
        ) == 0
        && !buf.is_null()
    {
        if fmt == 8 {
            let class =
                String::from_utf8_lossy(std::slice::from_raw_parts(buf as *mut u8, n as usize));
            result = media_class(&class);
            hint = app_hint(&class);
            if watch
                && ["brave", "firefox", "chromium", "google-chrome"]
                    .iter()
                    .any(|k| class.to_ascii_lowercase().contains(k))
            {
                social = social_window(d, w);
            }
        }
        XFree(buf as P);
    }
    gdk_x11_display_error_trap_pop_ignored(g);
    (result, social, hint)
}
fn bus(args: &[&str]) -> Option<String> {
    let out = Command::new("/usr/bin/gdbus")
        .args(["call", "--session", "--timeout", "1"])
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}
fn play_status(app: &str) -> Option<bool> {
    let list = bus(&[
        "--dest",
        "org.freedesktop.DBus",
        "--object-path",
        "/org/freedesktop/DBus",
        "--method",
        "org.freedesktop.DBus.ListNames",
    ])?;
    let mut status = None;
    for name in list
        .split('\'')
        .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
    {
        let l = name.to_ascii_lowercase();
        if !l.contains(app) && !(app == "brave" && l.contains("chromium")) {
            continue;
        }
        if let Some(value) = bus(&[
            "--dest",
            name,
            "--object-path",
            "/org/mpris/MediaPlayer2",
            "--method",
            "org.freedesktop.DBus.Properties.Get",
            "org.mpris.MediaPlayer2.Player",
            "PlaybackStatus",
        ]) {
            if value.contains("'Playing'") {
                return Some(true);
            }
            if value.contains("'Paused'") || value.contains("'Stopped'") {
                status = Some(false)
            }
        }
    }
    status
}
#[derive(Default)]
struct Schedule {
    half: u64,
    slot: Option<u64>,
    movie: u64,
    queue: VecDeque<Notice>,
}
impl Schedule {
    fn check(&mut self, elapsed: u64, npt: u64, view: u64) {
        let half = elapsed / WATER;
        if half > self.half {
            self.half = half;
            self.queue.push_back(if half % 2 == 0 {
                Notice::Study
            } else {
                Notice::Drink
            });
        }
        let slot = npt / 600;
        if self.slot != Some(slot) {
            if night(npt / 60 % 1440) && (self.slot.is_some() || npt % 600 < 2) {
                self.queue.push_back(Notice::Bed)
            }
            self.slot = Some(slot)
        }
        self.movie += view;
        if self.movie >= MOVIE {
            self.movie %= MOVIE;
            self.queue.push_back(Notice::Film)
        }
    }
}
struct Reminders {
    voice: bool,
    watch: bool,
    hint: Option<&'static str>,
    social: u64,
    lecture_until: u64,
    win: P,
    label: P,
    img: P,
    from: Instant,
    last: u64,
    plan: Schedule,
    current: Option<(Notice, Instant, String)>,
    path: PathBuf,
    quote: u64,
    day: u64,
    manual: bool,
    app: Option<&'static str>,
    playing: bool,
    poll: u64,
    rx: mpsc::Receiver<(&'static str, Option<bool>)>,
    tx: mpsc::SyncSender<&'static str>,
    saved: u64,
}
impl Reminders {
    unsafe fn new(path: PathBuf) -> Self {
        let win = gtk_window_new(1);
        gtk_window_set_keep_above(win, 1);
        gtk_window_set_accept_focus(win, 0);
        gtk_window_set_resizable(win, 0);
        let b = gtk_box_new(1, 8);
        gtk_container_set_border_width(win, 22);
        gtk_container_add(win, b);
        let label = gtk_label_new(c("").as_ptr());
        gtk_label_set_justify(label, 2);
        let img = gtk_image_new();
        gtk_box_pack_start(b, img, 0, 0, 0);
        gtk_box_pack_start(b, label, 0, 0, 0);
        let css = gtk_css_provider_new();
        let style=c("window {background:#211d37; border:2px solid #f3afce;} label {color:#fff6fb; font: 15px Sans;}");
        gtk_css_provider_load_from_data(css, style.as_ptr(), -1, nil());
        for w in [win, label] {
            gtk_style_context_add_provider(gtk_widget_get_style_context(w), css, 800)
        }
        g_object_unref(css);
        let vals: Vec<u64> = fs::read_to_string(&path)
            .unwrap_or_default()
            .split_whitespace()
            .filter_map(|v| v.parse().ok())
            .collect();
        let mut plan = Schedule::default();
        let day = nepal().saturating_sub(21600) / 86400;
        if vals.get(1) == Some(&day) {
            plan.movie = vals.get(2).copied().unwrap_or(0) % MOVIE;
        }
        let (tx, work) = mpsc::sync_channel::<&'static str>(1);
        let (reply, rx) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok(app) = work.recv() {
                if reply.send((app, play_status(app))).is_err() {
                    break;
                }
            }
        });
        Self {
            voice: true,
            watch: true,
            hint: None,
            social: 0,
            lecture_until: 0,
            win,
            label,
            img,
            from: Instant::now(),
            last: 0,
            plan,
            current: None,
            path,
            quote: vals.first().copied().unwrap_or(0) % 240,
            day,
            manual: false,
            app: None,
            playing: false,
            poll: 0,
            rx,
            tx,
            saved: 0,
        }
    }
    fn lecture_active(&self) -> bool {
        self.from.elapsed().as_secs() < self.lecture_until
    }
    fn persist(&self) {
        let _ = fs::write(
            &self.path,
            format!("{} {} {}", self.quote, self.day, self.plan.movie),
        );
    }
    unsafe fn update(&mut self, sheet: P, name: &str, who: usize) {
        let now = Instant::now();
        let s = self.from.elapsed().as_secs();
        let npt = nepal();
        if s != self.last || self.plan.slot.is_none() {
            let (app, site, hint) = player(self.watch);
            self.hint=hint;
            let on_feed = social_active(site, self.lecture_until, s);
            let (seconds, fire) = streak(self.social, s.saturating_sub(self.last), on_feed);
            self.social = seconds;
            if fire {
                self.plan.queue.push_front(Notice::Angry);
            }
            if app != self.app {
                self.app = app;
                self.playing = false;
                self.poll = 0;
            }
            if let Some(k) = app {
                if s >= self.poll {
                    let _ = self.tx.try_send(k);
                    self.poll = s + 8;
                }
            }
            while let Ok((k, v)) = self.rx.try_recv() {
                if Some(k) == app {
                    self.playing = v.unwrap_or(k != "brave")
                }
            }
            let day = npt.saturating_sub(21600) / 86400;
            if self.day != day {
                self.day = day;
                self.plan.movie = 0;
                self.persist()
            }
            let delta = s.saturating_sub(self.last);
            self.last = s;
            let count = if (self.manual || self.playing) && delta <= 3 {
                delta
            } else {
                0
            };
            self.plan.check(s, npt, count);
            if self.saved != self.plan.movie / 30 {
                self.saved = self.plan.movie / 30;
                self.persist()
            }
        }
        if let Some((kind, start, _)) = &self.current {
            if start.elapsed().as_secs() >= kind.duration() {
                gtk_widget_hide(self.win);
                self.current = None;
            }
        }
        if self.current.is_none() {
            if let Some(k) = self.plan.queue.pop_front() {
                let msg = match k {
                    Notice::Angry => {
                        if self.voice {
                            scold(name)
                        };
                        "30 minutes on social media. Take a break!".to_string()
                    }
                    Notice::Drink => "{name}, pause for a sip of water.".to_owned(),
                    Notice::Study => {
                        let m = format!(
                            "Drink some water and open your notes.\n{}",
                            motivation(self.quote)
                        );
                        self.quote = (self.quote + 1) % 240;
                        self.persist();
                        m
                    }
                    Notice::Bed => [
                        "My eyes are closing, {name}. Save your work.\nLet’s call it a night.",
                        "The hills of Pokhara can wait for morning.\nPut the screen to sleep, too.",
                        "One last save, then lights out.\nGood night, {name}.",
                    ][(npt / 600 % 3) as usize]
                        .to_string(),
                    Notice::Film => {
                        "Two hours of viewing.\nPause the movie, stretch and look away for a bit."
                            .to_owned()
                    }
                };
                self.current = Some((k, now, msg));
            }
        }
        if let Some((kind, start, msg)) = &self.current {
            let i = (start.elapsed().as_millis() / 250) as usize;
            let id = kind.pose(i);
            let sub = gdk_pixbuf_new_subpixbuf(sheet, id as i32 % 8 * W, id as i32 / 8 * H, W, H);
            if *kind == Notice::Angry {
                let big = gdk_pixbuf_scale_simple(sub, W * 2, H * 2, 2);
                gtk_image_set_from_pixbuf(self.img, big);
                g_object_unref(big);
            } else {
                gtk_image_set_from_pixbuf(self.img, sub);
            }
            g_object_unref(sub);
            let escaped=name.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;");
            let text=format!("<span foreground='#ffbfdb' size='x-large'><b>{}</b></span>\n\n{}\n\n<span foreground='#c4bcff'>{}    ·    {} s</span>",kind.title().replace("{name}", &escaped),msg.replace("{name}", &escaped), CAST[who],kind.duration().saturating_sub(start.elapsed().as_secs()));
            gtk_label_set_markup(self.label, c(&text).as_ptr());
            gtk_widget_show_all(self.win);
            let window = gtk_widget_get_window(self.win);
            gdk_window_set_pass_through(window, 1);
            let (mut w, mut h) = (0, 0);
            gtk_window_get_size(self.win, &mut w, &mut h);
            let (x, y) = pointer();
            let r = area(x, y);
            gtk_window_move(self.win, r.x + (r.w - w) / 2, r.y + (r.h - h) / 2);
            gdk_window_raise(window);
        }
    }
}
extern "C" fn remind(_: P) -> i32 {
    unsafe {
        let p = &mut *pet();
        p.refresh_circle();
        p.reminders.update(p.sheet, &p.life.name, p.circle.profile.who);
        let available = !p.hidden && !p.sleep && p.life.chat && p.life.level>0 &&
            p.life.focus.is_none() && p.life.game.is_none() && p.reminders.current.is_none() &&
            !night(nepal()/60%1440) && p.life.power!=Power::Low;
        if let Some(msg)=p.attention.observe(if available {p.reminders.hint} else {None},Instant::now()) {
            p.life.say(p.win,msg,false);
        }
    }
    1
}
#[test]
fn cadence() {
    let mut a = Schedule::default();
    a.check(1799, 12 * 3600, 7199);
    assert!(a.queue.is_empty());
    a.check(1800, 12 * 3600, 1);
    a.check(3600, 12 * 3600, 0);
    assert_eq!(
        a.queue.into_iter().collect::<Vec<_>>(),
        vec![Notice::Drink, Notice::Film, Notice::Study]
    );
    assert_eq!(Notice::Study.duration(), 10);
    assert_eq!(Notice::Film.duration(), 30);
}
#[test]
fn bedtime() {
    let mut a = Schedule::default();
    for m in [1349, 1350, 1350, 1359, 1360, 1440, 1800] {
        a.check(1, m * 60, 0)
    }
    assert_eq!(a.queue.len(), 3);
    assert!(!night(360));
    assert!(night(359));
}
#[test]
fn variety() {
    assert_eq!(
        (0..240)
            .map(motivation)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        240
    )
}
#[test]
fn players() {
    assert_eq!(media_class("Brave-browser\0Brave-browser"), Some("brave"));
    assert_eq!(
        media_class("io.github.celluloid_player.Celluloid"),
        Some("celluloid")
    );
    assert_eq!(media_class("editor"), None);
}
