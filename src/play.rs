// Curiosity and motion run on GTK's main thread. No global key or click hooks.
extern "C" {
    fn cairo_image_surface_create(fmt: i32, w: i32, h: i32) -> P;
    fn cairo_create(s: P) -> P;
    fn cairo_destroy(c: P);
    fn cairo_translate(c: P, x: f64, y: f64);
    fn cairo_scale(c: P, x: f64, y: f64);
    fn cairo_rotate(c: P, angle: f64);
    fn gtk_widget_get_visible(w: P) -> i32;
    fn gdk_pixbuf_scale_simple(p: P, w: i32, h: i32, mode: i32) -> P;
}
struct Play {
    trail: bool,
    hold: Instant,
    kind: usize,
    phase: usize,
    word: usize,
}
impl Play {
    fn new(s: &[i32]) -> Self {
        Self {
            trail: s.get(6) != Some(&0),
            hold: Instant::now(),
            kind: 0,
            phase: 0,
            word: 0,
        }
    }
    fn start(&mut self, kind: usize) {
        self.kind = kind;
        self.phase = 0;
    }
    unsafe fn transform(&self, s: P) -> P {
        if self.kind == 0 {
            return s;
        }
        let phase = self.phase as f64 / 24.;
        let beat = (phase * std::f64::consts::PI * 6.).sin();
        let (rot, scale, dy) = match self.kind {
            1 => (phase * std::f64::consts::PI * 2., 0.72, 0.),
            2 => (beat * 0.27, 0.85, -beat.abs() * 8.),
            3 => (beat * 0.08, 0.91, -beat.abs() * 5.),
            _ => return s,
        };
        let out = cairo_image_surface_create(0, W, H);
        let cr = cairo_create(out);
        cairo_translate(cr, 72., 78. + dy);
        cairo_rotate(cr, rot);
        cairo_scale(cr, scale, scale);
        cairo_set_source_surface(cr, s, -72., -78.);
        cairo_paint(cr);
        cairo_destroy(cr);
        cairo_surface_destroy(s);
        out
    }
}
// Stand off from the cursor so the fox doesn't intercept clicks on the target.
fn approach(x: i32, y: i32, mx: i32, my: i32, r: Rect, dims:(i32,i32), scale:f64, speed:f64) -> Option<(i32, i32)> {
    let (w,h)=dims;
    let (dx, dy) = (mx - x - w / 2, my - y - h / 2);
    let d = (dx as f64).hypot(dy as f64);
    if d <= 126.*scale {
        return None;
    }
    // Scale the step but not the safety distance or the animation cadence.
    let limit = (((d - 120.*scale) * 0.19).clamp(2.,38.)*speed).min(d-120.*scale);
    let (nx,ny)=motion_step(x,y,dx,dy,r,dims,limit);
    if (nx,ny)==(x,y) { None } else { Some((nx,ny)) }
}
impl Pet {
    unsafe fn curiosity(&mut self, x: i32, y: i32, mx: i32, my: i32) -> Option<u32> {
        let t = Instant::now();
        if self.play.kind != 0 {
            let k = self.play.kind;
            let i = self.play.phase;
            if i >= 24 {
                self.play.start(0);
                self.frame = 999;
                display(self, 0);
                gtk_widget_hide(self.life.bubble);
                self.life.cool = t + Duration::from_secs(2);
                return Some(90);
            }
            let id = match k {
                1 => 32 + i % 5,
                2 => 24 + i % 4,
                3 => {
                    let words = [
                        "Reels", "scroll", "bugs", "syntax", "pixels", "snacks", "loops", "coffee",
                    ];
                    let word = words[self.play.word % words.len()];
                    let bite = i * (word.len() + 1) / 24;
                    if i == 0 || bite != (i - 1) * (word.len() + 1) / 24 {
                        self.life.say(
                            self.win,
                            if bite == word.len() {
                                "Nom!"
                            } else {
                                &word[..word.len() - bite]
                            },
                            true,
                        );
                    }
                    [0, 2, 3, 4][i % 4]
                }
                4 => 32 + i % 5,
                5 => 72 + i % 16,
                _ => 48 + i % 6,
            };
            self.frame = 999;
            display(self, id);
            self.play.phase += 1;
            if k == 3 && i == 23 {
                self.play.word += 1
            }
            return Some(if k == 3 { 92 } else { 64 });
        }
        if self.play.trail
            && !self.roam
            && self.life.power != Power::Low
            && t >= self.play.hold
            && self.active.elapsed().as_secs() < 7
        {
            let a = area(mx, my);
            let dims=self.look.dimensions();
            if let Some((nx, ny)) = approach(x,y,mx,my,a,dims,self.look.scale(),self.explorer.speed_factor()) {
                gtk_window_move(self.win, nx, ny);
                display(self, (if mx >= x + dims.0 / 2 { 8 } else { 16 }) + self.step % 8);
                self.step = self.step.wrapping_add(1);
                return Some(42);
            }
        }
        None
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SocialSite {
    YouTube,
    Other,
}
fn social_title(title: &str) -> Option<SocialSite> {
    let lower = title.to_lowercase();
    let mut youtube = false;
    for part in lower.split(" - ").flat_map(|part| part.split(" | ")) {
        let s = part
            .trim_start_matches(|c: char| c == '(' || c == ')' || c == ' ' || c.is_ascii_digit())
            .trim();
        if matches!(s, "instagram" | "facebook" | "tiktok" | "reddit" | "x")
            || s.ends_with(" • instagram") || s.ends_with(" / x") {
            // A mixed/ambiguous title is never exempted as a lecture.
            return Some(SocialSite::Other);
        }
        youtube |= s == "youtube";
    }
    if youtube { Some(SocialSite::YouTube) } else { None }
}
fn social_active(site: Option<SocialSite>, lecture_until: u64, seconds: u64) -> bool {
    match site {
        Some(SocialSite::YouTube) => seconds >= lecture_until,
        Some(SocialSite::Other) => true,
        None => false,
    }
}
unsafe fn social_window(d: P, w: X) -> Option<SocialSite> {
    let (mut t, mut fmt, mut n, mut left, mut buf) = (0, 0, 0, 0, nil());
    let mut social = None;
    if XGetWindowProperty(
        d,
        w,
        XInternAtom(d, c("_NET_WM_NAME").as_ptr(), 0),
        0,
        512,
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
            social = social_title(&String::from_utf8_lossy(std::slice::from_raw_parts(
                buf as *mut u8,
                n as usize,
            )))
        }
        XFree(buf as P);
    }
    social
}
fn streak(last: u64, dt: u64, active: bool) -> (u64, bool) {
    let s = if active && dt <= 3 { last + dt } else { 0 };
    (s % 1800, s >= 1800)
}
fn scold(name: &str) {
    let message=format!("Hey, {}! Enough scrolling! Thirty minutes already. Time to stand up and stretch!", name);
    std::thread::spawn(move || {
        for cmd in ["espeak-ng", "espeak", "spd-say"] {
            if let Ok(mut proc)=Command::new(cmd).arg(&message).spawn(){let _=proc.wait();break}
        }
    });
}
#[test]
fn trail_test() {
    let r = Rect {
        x: 0,
        y: 0,
        w: 1200,
        h: 800,
    };
    let (mut x, mut y) = (0, 0);
    for _ in 0..100 {
        if let Some(q) = approach(x,y,900,500,r,(W,H),1.,1.) {
            (x, y) = q
        }
    }
    assert!(x > 600 && y > 200);
    assert!((900. - x as f64 - 72.).hypot(500. - y as f64 - 78.) >= 115.);
    assert!(approach(x,y,900,500,r,(W,H),1.,1.).is_none());
    let slow=approach(0,0,900,500,r,(W*2,H*2),2.,0.5).unwrap();
    let fast=approach(0,0,900,500,r,(W*2,H*2),2.,2.).unwrap();
    assert!(fast.0>slow.0 && fast.1>slow.1);
    assert!(approach(600,344,900,500,r,(W*2,H*2),2.,2.).is_none());
}
#[test]
fn social_test() {
    assert_eq!(social_title("(2) YouTube - Brave"), Some(SocialSite::YouTube));
    assert_eq!(social_title("Clip - YouTube - Brave"), Some(SocialSite::YouTube));
    assert_eq!(social_title("Instagram - Brave"), Some(SocialSite::Other));
    assert_eq!(social_title("Installing YouTube tools - Brave"), None);
    assert_eq!(social_title("YouTube - Instagram - Brave"), Some(SocialSite::Other));
    assert_eq!(social_title("YouTube | Facebook - Brave"), Some(SocialSite::Other));
    assert_eq!(streak(1799, 1, true), (0, true));
    assert_eq!(streak(1799, 1, false), (0, false));
}

#[test]
fn lecture_pass_is_bounded_and_youtube_only() {
    let end = 3600;
    let yt = Some(SocialSite::YouTube);
    let other = Some(SocialSite::Other);
    assert!(!social_active(yt, end, 0));
    assert!(!social_active(yt, end, end - 1));
    assert!(social_active(yt, end, end));
    assert!(social_active(yt, 0, 0)); // cancelled or never started
    assert!(social_active(other, end, 100));
    assert!(!social_active(None, end, 100));
    assert_eq!(streak(1799, 1, social_active(yt, end, end - 1)), (0, false));
    assert_eq!(streak(1799, 1, social_active(other, end, end - 1)), (0, true));
    assert_eq!(streak(0, 1, social_active(yt, end, end)), (1, false));
}
