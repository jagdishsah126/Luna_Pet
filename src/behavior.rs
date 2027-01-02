use std::time::Duration;
extern "C" {
    fn gtk_widget_get_style_context(w: P) -> P;
    fn gtk_css_provider_new() -> P;
    fn gtk_css_provider_load_from_data(p: P, data: *const i8, length: isize, e: P) -> i32;
    fn gtk_style_context_add_provider(context: P, provider: P, priority: u32);
    fn gtk_widget_get_window(w: P) -> P;
    fn gdk_window_set_pass_through(w: P, v: i32);
    fn gtk_label_new(s: *const i8) -> P;
    fn gtk_label_set_text(w: P, s: *const i8);
    fn gtk_container_add(w: P, k: P);
    fn gtk_container_set_border_width(w: P, n: u32);
    fn gtk_window_get_size(w: P, x: *mut i32, y: *mut i32);
    fn g_date_time_new_now_local() -> P;
    fn g_date_time_get_hour(dt: P) -> i32;
    fn g_date_time_unref(dt: P);
}
unsafe fn hour() -> i32 {
    let t = g_date_time_new_now_local();
    if t.is_null() {
        return 12;
    }
    let h = g_date_time_get_hour(t);
    g_date_time_unref(t);
    h
}
fn greeting(h: i32) -> &'static str {
    match h {
        5..=11 => "Good morning, {name}!",
        12..=16 => "Ready for a little adventure?",
        17..=21 => "Good evening, {name}!",
        _ => "A quiet night together.",
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Power {
    Unknown,
    Normal,
    Low,
    Charging,
    Full,
}
fn power(dir: &std::path::Path) -> Power {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let read = |s: &str| {
                fs::read_to_string(e.path().join(s))
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            };
            if read("type") != "Battery" || read("scope") == "Device" {
                continue;
            }
            return match read("status").as_str() {
                "Charging" => Power::Charging,
                "Full" => Power::Full,
                "Discharging" if read("capacity").parse::<u8>().unwrap_or(100) <= 20 => Power::Low,
                "Discharging" => Power::Normal,
                _ => Power::Unknown,
            };
        }
    }
    Power::Unknown
}
fn motion_step(x:i32,y:i32,dx:i32,dy:i32,r:Rect,dims:(i32,i32),limit:f64) -> (i32,i32) {
    let factor=limit/(dx as f64).hypot(dy as f64).max(limit);
    clamp_pet(x+(dx as f64*factor).round() as i32,y+(dy as f64*factor).round() as i32,r,dims)
}
struct Life {
    name: String,
    bubble: P,
    label: P,
    until: Instant,
    check: Instant,
    power: Power,
    level: i32,
    chat: bool,
    focus: Option<Instant>,
    game: Option<Instant>,
    score: u32,
    snacks: u32,
    cool: Instant,
    spontaneous: Instant,
    strokes: i32,
    visits: usize,
    nap: bool,
    scan: Instant,
    save_at: Option<Instant>,
    held: bool,
}
impl Life {
    unsafe fn new(s: &[i32]) -> Self {
        let t = Instant::now();
        let bubble = gtk_window_new(1);
        let label = gtk_label_new(c("").as_ptr());
        gtk_window_set_accept_focus(bubble, 0);
        gtk_window_set_resizable(bubble, 0);
        gtk_container_set_border_width(bubble, 9);
        gtk_container_add(bubble, label);
        let css = gtk_css_provider_new();
        let style=c("window {background:#302744; border:1px solid #e99abc;} label {color:#fff5fd; font-weight:bold;}");
        gtk_css_provider_load_from_data(css, style.as_ptr(), -1, nil());
        for w in [bubble, label] {
            gtk_style_context_add_provider(gtk_widget_get_style_context(w), css, 800);
        }
        g_object_unref(css);
        Self {
            name: String::new(),
            bubble,
            label,
            until: t,
            check: t,
            power: Power::Unknown,
            level: s.get(4).copied().unwrap_or(2).clamp(0, 2),
            chat: s.get(5) != Some(&0),
            focus: None,
            game: None,
            score: 0,
            snacks: 0,
            cool: t + Duration::from_secs(5),
            spontaneous: t + Duration::from_secs(9),
            strokes: 0,
            visits: 0,
            nap: false,
            scan: t,
            save_at: None,
            held: false,
        }
    }
    unsafe fn say(&mut self, w: P, msg: &str, force: bool) {
        if !force && (!self.chat || self.level == 0) {
            return;
        }
        gtk_label_set_text(self.label, c(&msg.replace("{name}", &self.name)).as_ptr());
        gtk_widget_show_all(self.bubble);
        gdk_window_set_pass_through(gtk_widget_get_window(self.bubble), 1);
        let (mut x, mut y, mut a, mut b) = (0, 0, 0, 0);
        gtk_window_get_position(w, &mut x, &mut y);
        gtk_window_get_size(self.bubble, &mut a, &mut b);
        let (mut width,mut height)=(W,H);
        gtk_window_get_size(w,&mut width,&mut height);
        let r = area(x + width / 2, y + height / 2);
        gtk_window_move(
            self.bubble,
            (x + (width - a) / 2).clamp(r.x, r.x + (r.w - a).max(0)),
            (if y - b >= r.y { y - b } else { y + height }).clamp(r.y,r.y+(r.h-b).max(0)),
        );
        self.until = Instant::now() + Duration::from_secs(3);
    }
}
impl Pet {
    unsafe fn react(&mut self, row: usize, msg: &str, force: bool) {
        self.action = row;
        self.step = 0;
        self.life.cool = Instant::now() + Duration::from_secs(7);
        self.life.strokes = 0;
        if !msg.is_empty() {
            self.life.say(self.win, msg, force)
        }
    }
    unsafe fn behavior(&mut self, x: i32, y: i32, mx: i32, my: i32, age: u64, npt: u64) -> Option<u32> {
        let t = Instant::now();
        let (w,h)=self.look.dimensions();
        let scale=self.look.scale();
        let (dx, dy) = (mx - x - w / 2, my - y - h / 2);
        let speed = (mx - self.last.0).abs() + (my - self.last.1).abs();
        self.last = (mx, my);
        if speed > 0 {
            self.active = t;
        }
        if self.life.save_at.map_or(false, |end| t >= end) {
            save(self);
            self.life.save_at = None;
        }
        if let Some(end) = self.life.focus {
            if t >= end {
                self.life.focus = None;
                self.active = t;
                self.circle.record(Moment::Study);
                let total=self.circle.journal.data[3];
                self.react(4, &format!("Session {} together! Stretch a little.",total), true);
            } else {
                display(self, if (end - t).as_secs() % 10 == 0 { 2 } else { 0 });
                return Some(500);
            }
        }
        if self.sleep {
            display(self, 2);
            return Some(800);
        }
        if t >= self.life.check && self.action == 0 {
            self.life.check = t + Duration::from_secs(30);
            let b = power(std::path::Path::new("/sys/class/power_supply"));
            let old = self.life.power;
            self.life.power = b;
            if b != old && self.life.level > 0 && self.life.game.is_none() {
                match b {
                    Power::Low => self.react(5, "Battery low. I'll save energy.", false),
                    Power::Charging if old != Power::Unknown => self.react(4, "Plugged in!", false),
                    Power::Full if old == Power::Charging => self.react(3, "Battery full!", false),
                    _ => (),
                }
            }
        }
        if let Some(end) = self.life.game {
            if t >= end {
                self.circle.record(Moment::Chase);
                self.life.game = None;
                self.active = t;
                self.react(
                    3,
                    &format!("Time! {} catches in 30 seconds.", self.life.score),
                    true,
                );
            } else if self.action == 0 {
                if (dx.abs() as f64) < 48.*scale && (dy.abs() as f64) < 50.*scale {
                    if !self.life.held {
                        self.life.held = true;
                        self.life.score += 1;
                        self.react(4, &format!("Caught you!  × {}", self.life.score), true)
                    }
                } else {
                    self.life.held = false;
                    let a = area(x + w / 2, y + h / 2);
                    let (nx, ny) = motion_step(x,y,dx,dy,a,(w,h),12.*self.explorer.speed_factor());
                    gtk_window_move(self.win, nx, ny);
                    display(
                        self,
                        if nx == x && ny == y {
                            72 + gaze(dx, dy)
                        } else {
                            (if dx >= 0 { 8 } else { 16 }) + self.step % 8
                        },
                    );
                    self.step = self.step.wrapping_add(1);
                    return Some(80);
                }
            }
        }
        if self.life.game.is_some() || self.action != 0 {
            return None;
        }
        // Finish an already-started trick, but don't follow, roam, sample the
        // screen, or start a spontaneous reaction during automatic bedtime.
        // This does not change the persisted mode, manual sleep, or reminders.
        if automatic_bedtime(npt, self.play.kind != 0) {
            self.circle.scene=None;
            self.explorer.goal = None;
            self.life.nap = false;
            display(self, Notice::Bed.pose(self.step));
            self.step = self.step.wrapping_add(1);
            return Some(370);
        }
        if let Some(delay) = self.scene_tick(x,y) { return Some(delay); }
        if let Some(delay) = self.curiosity(x, y, mx, my) {
            return Some(delay);
        }
        if !self.roam && self.active.elapsed().as_secs() >= 120 {
            self.life.nap = true;
            display(self, 2);
            return Some(800);
        }
        if self.life.nap {
            self.life.nap = false;
            if self.life.level > 0 {
                self.react(3, "Welcome back!", false)
            }
            return None;
        }
        if self.life.level == 0
            || t < self.play.hold
            || t < self.life.cool
            || self.life.power == Power::Low
        {
            return None;
        }
        let near = (dx.abs() as f64) < 58.*scale && (dy.abs() as f64) < 65.*scale;
        if near && (2..=65).contains(&speed) {
            self.life.strokes += speed
        } else if !near {
            self.life.strokes = 0
        }
        if self.life.strokes >= 105 {
            self.circle.record(Moment::Pat);
            self.react(6, PETTED[self.circle.profile.who], false)
        } else if speed > 220 && (dx.abs() as f64) < 130.*scale && (dy.abs() as f64) < 140.*scale {
            self.react(4, "Whoa!", false)
        } else if speed > 0 && age >= 35 {
            self.react(3, "There you are!", false)
        } else if t >= self.life.spontaneous {
            let visit = self.life.visits;
            self.life.visits += 1;
            self.life.spontaneous = t + Duration::from_secs(if self.life.level == 2 {
                10 + (visit as u64 * 7) % 8
            } else {
                25
            });
            if visit % 4 != 3 {
                let list = HOBBIES[self.circle.profile.who];
                match self.circle.journal.mood() {
                    "Sleepy" => self.react(5, "A little rest, {name}?", false),
                    "Restless" => self.play.start(4),
                    "Delighted" => self.play.start(2),
                    "Curious" if visit%2==0 => self.play.start(5),
                    "Quiet" => self.react(7, "A quiet moment together.", false),
                    _ => self.play.start(list[(visit+visit/4)%list.len()]),
                }
                return Some(35);
            }
            let choices = [
                (8, "What are we exploring?"),
                (6, "A little break?"),
                (7, "Thinking little thoughts…"),
                (4, "A tiny stretch!"),
                (3, "Hi, {name}!"),
            ];
            let (row, msg) = choices[self.life.visits % choices.len()];

            self.life.spontaneous =
                t + Duration::from_secs(if self.life.level == 2 { 12 } else { 25 });
            self.react(row, msg, false)
        }
        None
    }
}
#[test]
fn corners() {
    let r = Rect {
        x: -100,
        y: 0,
        w: 500,
        h: 300,
    };
    assert_eq!(motion_step(-100,0,-99,-10,r,(W,H),12.), (-100, 0));
    assert_eq!(motion_step(256,144,100,10,r,(W,H),12.), (256, 144));
    assert_eq!(motion_step(0,0,30,40,r,(W,H),12.), (7, 10));
    let wide=Rect{x:-100,y:0,w:1000,h:1000};
    assert_eq!(motion_step(0,0,100,0,wide,(W*2,H*2),6.),(6,0));
    assert_eq!(motion_step(0,0,100,0,wide,(W*2,H*2),24.),(24,0));
    assert_eq!(motion_step(0,0,3,0,wide,(W*2,H*2),24.),(3,0));
    assert_eq!(motion_step(612,688,100,100,wide,(W*2,H*2),24.),(612,688));
}
#[test]
fn hours() {
    assert_ne!(greeting(3), greeting(12));
    assert_eq!(greeting(5), greeting(11));
}
#[test]
fn battery() {
    let dir = std::env::temp_dir().join(format!("luna-power-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let b = dir.join("BAT0");
    fs::create_dir(&b).unwrap();
    assert_eq!(power(&dir), Power::Unknown);
    for (k, v) in [
        ("type", "Battery"),
        ("capacity", "20"),
        ("status", "Discharging"),
    ] {
        fs::write(b.join(k), v).unwrap()
    }
    assert_eq!(power(&dir), Power::Low);
    fs::write(b.join("capacity"), "21").unwrap();
    assert_eq!(power(&dir), Power::Normal);
    fs::write(b.join("status"), "Charging").unwrap();
    assert_eq!(power(&dir), Power::Charging);
    fs::remove_dir_all(&dir).unwrap()
}

// The input is seconds on the Nepal-time clock, not the host's timezone.
fn automatic_bedtime(npt: u64, trick_in_progress: bool) -> bool {
    night(npt / 60 % 1440) && !trick_in_progress
}

#[test]
fn automatic_bedtime_boundaries() {
    for day in [0, 86400, 86400 * 21] {
        assert!(!automatic_bedtime(day + 22 * 3600 + 29 * 60 + 59, false));
        assert!(automatic_bedtime(day + 22 * 3600 + 30 * 60, false));
        assert!(automatic_bedtime(day + 23 * 3600 + 59 * 60, false));
        assert!(automatic_bedtime(day + 5 * 3600 + 59 * 60 + 59, false));
        assert!(!automatic_bedtime(day + 6 * 3600, false));
        assert!(!automatic_bedtime(day + 22 * 3600 + 30 * 60, true));
    }
}
