// Luna for GTK 3 / X11. All GTK objects and callbacks live on the GTK main thread.
use std::{
    env,
    ffi::{c_void, CString},
    fs,
    path::PathBuf,
    ptr::null_mut as nil,
    time::Instant,
};
type P = *mut c_void;
type X = u64;
#[repr(C)]
#[derive(Default, Copy, Clone)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
extern "C" {
    fn gtk_init_check(a: P, b: P) -> i32;
    fn gtk_main();
    fn gtk_main_quit();
    fn gtk_window_new(t: i32) -> P;
    fn gtk_window_set_title(w: P, s: *const i8);
    fn gtk_window_set_keep_above(w: P, v: i32);
    fn gtk_window_set_decorated(w: P, v: i32);
    fn gtk_window_set_accept_focus(w: P, v: i32);
    fn gtk_window_set_skip_taskbar_hint(w: P, v: i32);
    fn gtk_window_set_skip_pager_hint(w: P, v: i32);
    fn gtk_window_set_resizable(w: P, v: i32);
    fn gtk_window_stick(w: P);
    fn gtk_window_move(w: P, x: i32, y: i32);
    fn gtk_window_resize(w: P, x: i32, y: i32);
    fn gtk_window_get_position(w: P, x: *mut i32, y: *mut i32);
    fn gtk_window_begin_move_drag(w: P, b: i32, x: i32, y: i32, time: u32);
    fn gtk_widget_set_app_paintable(w: P, v: i32);
    fn gtk_widget_set_size_request(w: P, x: i32, y: i32);
    fn gtk_widget_set_visual(w: P, v: P);
    fn gtk_widget_get_screen(w: P) -> P;
    fn gtk_widget_add_events(w: P, m: i32);
    fn gtk_widget_show_all(w: P);
    fn gtk_widget_hide(w: P);
    fn gtk_widget_destroy(w: P);
    fn gtk_widget_queue_draw(w: P);
    fn gtk_widget_input_shape_combine_region(w: P, r: P);
    fn gtk_widget_shape_combine_region(w: P, r: P);
    fn gtk_menu_item_set_submenu(w: P, m: P);
    fn gtk_menu_new() -> P;
    fn gtk_menu_item_new_with_label(s: *const i8) -> P;
    fn gtk_check_menu_item_new_with_label(s: *const i8) -> P;
    fn gtk_check_menu_item_set_active(w: P, active: i32);
    fn gtk_menu_shell_append(m: P, i: P);
    fn gtk_menu_popup_at_pointer(m: P, e: P);
    fn g_object_unref(o: P);
    fn g_object_ref_sink(o: P) -> P;
    fn g_timeout_add(ms: u32, f: extern "C" fn(P) -> i32, data: P) -> u32;
    fn g_signal_connect_data(o: P, s: *const i8, f: P, data: P, d: P, flags: i32) -> u64;
    fn gdk_screen_get_rgba_visual(s: P) -> P;
    fn gdk_screen_is_composited(s: P) -> i32;
    fn gdk_display_get_default() -> P;
    fn gdk_display_get_default_seat(d: P) -> P;
    fn gdk_seat_get_pointer(s: P) -> P;
    fn gdk_device_get_position(d: P, s: P, x: *mut i32, y: *mut i32);
    fn gdk_display_get_monitor_at_point(d: P, x: i32, y: i32) -> P;
    fn gdk_monitor_get_workarea(m: P, r: *mut Rect);
    fn gdk_event_get_button(e: P, b: *mut u32) -> i32;
    fn gdk_event_get_root_coords(e: P, x: *mut f64, y: *mut f64) -> i32;
    fn gdk_event_get_time(e: P) -> u32;
    fn gdk_pixbuf_new_from_file_at_scale(s: *const i8, w: i32, h: i32, k: i32, e: P) -> P;
    fn gdk_pixbuf_new_subpixbuf(p: P, x: i32, y: i32, w: i32, h: i32) -> P;
    fn gdk_cairo_surface_create_from_pixbuf(p: P, scale: i32, w: P) -> P;
    fn gdk_cairo_region_create_from_surface(s: P) -> P;
    fn cairo_set_source_surface(c: P, s: P, x: f64, y: f64);
    fn cairo_set_operator(c: P, o: i32);
    fn cairo_paint(c: P);
    fn cairo_surface_destroy(s: P);
    fn cairo_region_destroy(r: P);
    fn gdk_x11_display_get_xdisplay(d: P) -> P;
    fn gdk_x11_display_error_trap_push(d: P);
    fn gdk_x11_display_error_trap_pop_ignored(d: P);
    fn XDefaultRootWindow(d: P) -> X;
    fn XInternAtom(d: P, s: *const i8, only: i32) -> X;
    fn XGetWindowProperty(
        d: P,
        w: X,
        a: X,
        start: i64,
        len: i64,
        del: i32,
        t: X,
        actual: *mut X,
        fmt: *mut i32,
        n: *mut X,
        after: *mut X,
        p: *mut *mut X,
    ) -> i32;
    fn XFree(p: P) -> i32;
    fn flock(fd: i32, op: i32) -> i32;
}
fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}
unsafe fn on(w: P, s: &str, f: P, data: P) {
    g_signal_connect_data(w, c(s).as_ptr(), f, data, nil(), 0);
}
unsafe fn property(d: P, w: X, a: X) -> Vec<X> {
    let (mut t, mut fmt, mut n, mut left, mut buf) = (0, 0, 0, 0, nil());
    let mut v = vec![];
    if XGetWindowProperty(
        d, w, a, 0, 128, 0, 0, &mut t, &mut fmt, &mut n, &mut left, &mut buf,
    ) == 0
        && !buf.is_null()
    {
        if fmt == 32 {
            v.extend_from_slice(std::slice::from_raw_parts(buf, n as usize))
        }
        XFree(buf as P);
    }
    v
}
unsafe fn fullscreen() -> bool {
    let g = gdk_display_get_default();
    let d = gdk_x11_display_get_xdisplay(g);
    let atom = |s| XInternAtom(d, c(s).as_ptr(), 0);
    gdk_x11_display_error_trap_push(g);
    let w = property(d, XDefaultRootWindow(d), atom("_NET_ACTIVE_WINDOW"))
        .first()
        .copied()
        .unwrap_or(0);
    let full =
        w != 0 && property(d, w, atom("_NET_WM_STATE")).contains(&atom("_NET_WM_STATE_FULLSCREEN"));
    gdk_x11_display_error_trap_pop_ignored(g);
    full
}
const W: i32 = 144;
const H: i32 = 156;
// Frame dimensions W/H never change; movement and window geometry use the selected size.
fn clamp_pet(x:i32, y:i32, r:Rect, (w,h):(i32,i32)) -> (i32,i32) {
    (x.clamp(r.x,r.x+(r.w-w).max(0)), y.clamp(r.y,r.y+(r.h-h).max(0)))
}
fn resize_anchor(x:i32,y:i32,(ow,oh):(i32,i32),(nw,nh):(i32,i32),r:Rect) -> (i32,i32) {
    clamp_pet(x+(ow-nw)/2,y+oh-nh,r,(nw,nh))
}
unsafe fn pointer() -> (i32, i32) {
    let (mut x, mut y) = (0, 0);
    gdk_device_get_position(
        gdk_seat_get_pointer(gdk_display_get_default_seat(gdk_display_get_default())),
        nil(),
        &mut x,
        &mut y,
    );
    (x, y)
}
unsafe fn area(x: i32, y: i32) -> Rect {
    let mut r = Rect::default();
    gdk_monitor_get_workarea(
        gdk_display_get_monitor_at_point(gdk_display_get_default(), x, y),
        &mut r,
    );
    r
}
mod autostart;
include!("behavior.rs");
include!("reminders.rs");
include!("play.rs");
include!("explore.rs");
include!("circle.rs");
include!("scenes.rs");
include!("variety.rs");
struct Pet {
    circle: Circle,
    attention: Attention,
    look: Look,
    variety: Variety,
    explorer: Explorer,
    play: Play,
    reminders: Reminders,
    life: Life,
    win: P,
    sheet: P,
    surface: P,
    frame: usize,
    step: usize,
    action: usize,
    roam: bool,
    follow: bool,
    dir: i32,
    last: (i32, i32),
    active: Instant,
    hidden: bool,
    sleep: bool,
    auto: PathBuf,
    config: PathBuf,
    menu: P,
}
thread_local! {static PET:std::cell::Cell<P>=std::cell::Cell::new(nil());}
// Stable allocation owned by main. Callbacks do not keep references across nested loops.
unsafe fn pet() -> *mut Pet {
    PET.with(|p| p.get()) as *mut Pet
}
unsafe fn display(p: &mut Pet, id: usize) {
    if id == p.frame {
        return;
    }
    let sub = gdk_pixbuf_new_subpixbuf(p.sheet, id as i32 % 8 * W, id as i32 / 8 * H, W, H);
    let s = gdk_cairo_surface_create_from_pixbuf(sub, 1, nil());
    g_object_unref(sub);
    let s = p.play.transform(s);
    let s = p.look.render(s,id);
    let r = gdk_cairo_region_create_from_surface(s);
    gtk_widget_input_shape_combine_region(p.win, r);
    if gdk_screen_is_composited(gtk_widget_get_screen(p.win)) == 0 {
        gtk_widget_shape_combine_region(p.win, r)
    }
    cairo_region_destroy(r);
    if !p.surface.is_null() {
        cairo_surface_destroy(p.surface)
    }
    p.surface = s;
    p.frame = id;
    gtk_widget_queue_draw(p.win);
}
extern "C" fn draw(_: P, cr: P, _: P) -> i32 {
    unsafe {
        let s = (*pet()).surface;
        if !s.is_null() {
            cairo_set_operator(cr, 1);
            cairo_set_source_surface(cr, s, 0., 0.);
            cairo_paint(cr);
        }
    }
    1
}
fn gaze(dx: i32, dy: i32) -> usize {
    (((dx as f64).atan2(-(dy as f64)) * 8. / std::f64::consts::PI).round() as i32).rem_euclid(16)
        as usize
}
const COUNTS: [usize; 9] = [6, 8, 8, 4, 5, 8, 6, 6, 6];
extern "C" fn tick(_: P) -> i32 {
    unsafe {
        let p = &mut *pet();
        let next = |ms| {
            g_timeout_add(ms, tick, nil());
            0
        };
        let now = Instant::now();
        if now >= p.life.until {
            gtk_widget_hide(p.life.bubble);
        }
        if now >= p.life.scan || p.hidden {
            p.life.scan = now + Duration::from_secs(1);
            let f = fullscreen();
            if f != p.hidden {
                p.hidden = f;
                if f {
                    gtk_widget_hide(p.life.bubble);
                    gtk_widget_hide(p.win)
                } else {
                    gtk_widget_show_all(p.win)
                }
            }
            if f {
                return next(1000);
            }
        }
        if !p.menu.is_null() && gtk_widget_get_visible(p.menu) != 0 {
            return next(160);
        }
        let (mx, my) = pointer();
        let (mut x, mut y) = (0, 0);
        gtk_window_get_position(p.win, &mut x, &mut y);
        let (w,h) = p.look.dimensions();
        let (dx, dy) = (mx - x - w / 2, my - y - h / 2);
        let old_age = p.active.elapsed().as_secs();
        if let Some(delay) = p.behavior(x, y, mx, my, old_age, nepal()) {
            return next(delay);
        }
        let age = p.active.elapsed().as_secs();
        let mut ms = 80;
        let id = if p.action != 0 {
            let row = p.action;
            let col = p.step;
            ms = if row == 4 { 83 } else { 110 };
            if col + 1 >= COUNTS[row] {
                p.action = 0;
                p.step = usize::MAX
            }
            row * 8 + col
        } else if p.roam && p.life.power != Power::Low && p.life.game.is_none() {
            let (pose, delay) = p.explore(x, y, mx, my);
            ms = delay;
            pose
        } else if p.follow && age < 3 && (dx.abs() > 6 || dy.abs() > 6) {
            72 + gaze(dx, dy)
        } else {
            ms = if p.play.trail { 95 } else { 160 };
            [0, 0, 1, 1, 1, 2, 3, 4, 5, 5, 0, 0][p.step % 12]
        };
        display(p, id);
        p.step = p.step.wrapping_add(1);
        next(if p.life.power == Power::Low && p.life.game.is_none() {
            ms.max(250)
        } else {
            ms
        })
    }
}
fn save(p: &Pet) {
    unsafe {
        let (mut x, mut y) = (0, 0);
        gtk_window_get_position(p.win, &mut x, &mut y);
        let _ = fs::write(
            &p.config,
            format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                x,
                y,
                p.roam as i32,
                p.follow as i32,
                p.life.level,
                p.life.chat as i32,
                p.play.trail as i32,
                p.reminders.voice as i32,
                p.reminders.watch as i32,
                p.explorer.vision as i32,
                (p.explorer.speed_pct > 100) as i32,
                p.look.size, p.look.charm, p.attention.enabled as i32, p.explorer.speed_pct,
                p.variety.auto_tricks as i32,p.variety.auto_appearance as i32
            ),
        );
    }
}
extern "C" fn choose(_: P, data: P) {
    unsafe {
        let p = &mut *pet();
        let n = data as usize;
        if (50..=56).contains(&n) {
            let old = p.look.dimensions();
            let (mut x,mut y) = (0,0);
            gtk_window_get_position(p.win,&mut x,&mut y);
            let r = area(x+old.0/2,y+old.1/2);
            p.look.size=n-50;
            let dims=p.look.dimensions();
            let (nx,ny)=resize_anchor(x,y,old,dims,r);
            gtk_widget_hide(p.life.bubble);
            gtk_widget_set_size_request(p.win,dims.0,dims.1);
            gtk_window_resize(p.win,dims.0,dims.1);
            gtk_window_move(p.win,nx,ny);
            p.explorer.goal=None;
            p.life.save_at=Some(Instant::now()+Duration::from_millis(500));
            let id=p.frame.min(87);
            p.frame=999;
            display(p,id);
            save(p);
            return;
        }
        if (60..60+SPEED_PCTS.len()).contains(&n) {
            p.explorer.speed_pct=SPEED_PCTS[n-60];
            save(p);
            return;
        }
        // These settings never cancel a focus or game session.
        match n {
            70 => {
                if p.random_allowed(nepal()) {
                    p.random_trick(true);
                } else {
                    p.life.say(p.win,"Try after study, chase or rest.",true);
                }
                return;
            }
            71 => {
                p.variety.auto_tricks=!p.variety.auto_tricks;
                p.life.spontaneous=Instant::now()+p.variety.trick_delay(p.life.level);
                save(p);
                return;
            }
            72 => {
                p.random_appearance();
                return;
            }
            73 => {
                p.variety.auto_appearance=!p.variety.auto_appearance;
                p.variety.schedule_appearance(Instant::now());
                save(p);
                return;
            }
            45..=48 => {
                p.look.charm=n-45;
                // Explicit fixed appearance overrides the automatic shuffle.
                p.variety.auto_appearance=false;
                let frame=p.frame.min(87);
                p.frame=999;
                display(p,frame);
                save(p);
                return;
            }
            _ => {}
        }
        p.circle.scene = None;
        if n == 38 {
            if !p.circle.open() { p.life.say(p.win, "Check the lounge window or Python installation.", true); }
            return;
        }
        if (39..=41).contains(&n) {
            if p.life.focus.is_some() || p.life.game.is_some() || p.life.power == Power::Low
                || automatic_bedtime(nepal(), false) {
                p.life.say(p.win, "Try after study, chase or rest.", true);
                return;
            }
            let window = if n==41 { 0 } else if let Some((id,_))=active_rect() { id } else {
                p.life.say(p.win, "Select a normal window first.", true);
                return;
            };
            p.sleep=false;
            p.circle.scene=Some(Scene {kind:n,window,start:Instant::now()});
            return;
        }
        p.active = Instant::now();
        p.step = 0;
        p.action = 0;
        p.life.nap = false;
        if n < 10 || matches!(n, 10 | 12 | 20) {
            if p.life.focus.is_some() {
                p.life.say(p.win, "End study first to play.", true);
                return;
            }
        }
        if n < 10 || matches!(n, 10 | 12 | 15 | 16 | 20) {
            p.life.game = None;
            p.life.focus = None;
        }
        match n {
            49 => {
                p.attention.enabled=!p.attention.enabled;
                p.attention.hint=None;
            }
            34 => {
                p.explorer.vision = !p.explorer.vision;
                if p.explorer.vision {
                    p.roam = true;
                    p.play.trail = false;
                    p.sleep = false;
                }
                p.explorer.goal = None;
                p.explorer.next_scan = Instant::now();
                p.play.hold = Instant::now();
            }
            36 => {
                p.explorer.goal = None;
                p.explorer.pause = Instant::now();
                p.play.hold = Instant::now();
                p.roam = true;
                p.play.trail = false;
                p.sleep = false;
            }
            25 => {
                p.play.trail = !p.play.trail;
                p.roam = false;
                p.play.hold = Instant::now();
            }
            26..=30 => {
                if p.life.focus.is_none() {
                    p.life.game = None;
                    p.sleep = false;
                    p.play.start(n - 25);
                }
            }
            31 => p.reminders.voice = !p.reminders.voice,
            32 => p.reminders.plan.queue.push_front(Notice::Angry),
            33 => {
                p.reminders.watch = !p.reminders.watch;
                p.reminders.social = 0;
                p.reminders.lecture_until = 0;
            }
            37 => {
                if !p.reminders.watch {
                    p.life.say(p.win, "Start the social timer first.", true);
                } else if p.reminders.lecture_active() {
                    p.reminders.lecture_until = 0;
                    p.life.say(p.win, "Lecture pass ended. YouTube timer restored.", true);
                } else {
                    p.reminders.lecture_until = p.reminders.from.elapsed().as_secs() + 3600;
                    p.life.say(p.win, "YouTube lecture pass: 60 min. Other feeds still count.", true);
                }
            }

            22 => {
                p.reminders.manual = !p.reminders.manual;
                p.life.say(
                    p.win,
                    if p.reminders.manual {
                        "Manual viewing timer on"
                    } else {
                        "Automatic detection restored"
                    },
                    true,
                )
            }
            23 => {
                let m = format!(
                    "Viewing: {} min / 120 · {}",
                    p.reminders.plan.movie / 60,
                    if p.reminders.manual {
                        "manual"
                    } else if p.reminders.playing {
                        "counting"
                    } else {
                        "paused"
                    }
                );
                p.life.say(p.win, &m, true)
            }
            24 => {
                p.reminders.plan.queue.push_back(Notice::Study);
            }
            15 => {
                p.sleep = false;
                p.life.held = false;
                p.life.score = 0;
                p.life.game = Some(Instant::now() + Duration::from_secs(30));
                p.life
                    .say(p.win, "Catch me! Move your pointer for 30s.", true)
            }
            16 => {
                p.sleep = false;
                p.circle.start_hour = hour() as usize;
                p.life.focus = Some(Instant::now() + Duration::from_secs(1500));
                p.life.say(p.win, "25 minutes of quiet study.", true)
            }
            17 => {
                p.life.focus = None;
                p.life.game = None;
                p.react(3, "Stopped.", true)
            }
            18 => {
                p.life.level = (p.life.level + 1) % 3;
                p.life.spontaneous = Instant::now()+p.variety.trick_delay(p.life.level);
                p.variety.schedule_appearance(Instant::now());
                p.life.say(
                    p.win,
                    ["Quiet mode", "Balanced mode", "Playful mode"][p.life.level as usize],
                    true,
                )
            }
            19 => {
                p.life.chat = !p.life.chat;
                p.life.say(
                    p.win,
                    if p.life.chat {
                        "Reactions on"
                    } else {
                        "Reactions muted"
                    },
                    true,
                )
            }
            20 => {
                p.sleep = false;
                p.circle.record(Moment::Meal);
                p.life.snacks += 1;
                let (row, msg) = match p.life.snacks {
                    1 => (4, SNACK[p.circle.profile.who]),
                    2 => (6, "One more little bite?"),
                    _ => (7, "Full tummy. Time for a nap!"),
                };
                p.react(row, msg, true);
                if p.life.snacks == 3 {
                    p.life.snacks = 0;
                }
            }
            21 => {
                let msg = if let Some(end) = p.life.focus {
                    format!(
                        "Study time left: {} min",
                        (end.saturating_duration_since(Instant::now()).as_secs() + 59) / 60
                    )
                } else if p.life.game.is_some() {
                    format!("Catches: {}", p.life.score)
                } else if p.sleep {
                    "Manual sleep is on.".to_owned()
                } else if automatic_bedtime(nepal(), false) {
                    "Sleepy time in Nepal. I'll explore again after 06:00.".to_owned()
                } else {
                    format!(
                        "{} • Battery: {:?}",
                        ["Quiet", "Balanced", "Playful"][p.life.level as usize],
                        p.life.power
                    )
                };
                p.life.say(p.win, &msg, true)
            }
            10 => {
                p.roam = !p.roam;
                p.explorer.goal = None;
                p.sleep = false;
                p.play.hold = Instant::now();
                if p.roam {
                    p.play.trail = false;
                }
            }
            11 => p.follow = !p.follow,
            12 => p.sleep = !p.sleep,
            13 => {
                if let Err(e) = autostart::toggle(&p.auto) {
                    eprintln!("Login setting: {}", e);
                    p.life.say(p.win, "Could not change login startup. Check system settings.", true);
                }
            }
            14 => gtk_main_quit(),
            _ => {
                p.sleep = false;
                p.action = n;
            }
        }
        save(p);
    }
}
extern "C" fn press(w: P, e: P, _: P) -> i32 {
    unsafe {
        let p = &mut *pet();
        let mut b = 0;
        gdk_event_get_button(e, &mut b);
        p.circle.scene = None;
        p.play.start(0);
        p.frame = 999;
        display(p, 0);
        p.play.hold = Instant::now() + Duration::from_secs(5);
        p.active = Instant::now();
        if b == 2 && p.life.focus.is_none() {
            p.sleep = false;
            p.life.game = None;
            p.life.focus = None;
            p.react(4, "", true);
        }
        if b == 1 {
            let msg=p.variety.message(p.circle.profile.who,true);
            p.life.save_at = Some(Instant::now() + Duration::from_secs(2));
            if p.life.focus.is_some() {
                let remaining = p
                    .life
                    .focus
                    .unwrap()
                    .saturating_duration_since(Instant::now())
                    .as_secs();
                p.life.say(
                    w,
                    &format!("{}\nStudy: {}:{:02} left",msg, remaining / 60, remaining % 60),
                    true,
                );
                return 1;
            }
            if p.life.game.is_some() {
                p.life.say(w,msg,true);
                return 1;
            }
            let (mut x, mut y) = (0., 0.);
            gdk_event_get_root_coords(e, &mut x, &mut y);
            p.sleep = false;
            p.explorer.goal = None;
            p.circle.record(Moment::Pat);
            p.life.say(w,msg,true);
            p.life.spontaneous=Instant::now()+p.variety.trick_delay(p.life.level);
            // Clicking still responds in quiet mode, but bedtime movement stays off.
            p.action = if automatic_bedtime(nepal(),false) {0} else {3};
            p.step = 0;
            gtk_window_begin_move_drag(w, 1, x as i32, y as i32, gdk_event_get_time(e));
        }
        if b == 3 {
            gtk_widget_hide(p.life.bubble);
            if !p.menu.is_null() {
                gtk_widget_destroy(p.menu);
                g_object_unref(p.menu);
            }
            let m = g_object_ref_sink(gtk_menu_new());
            p.menu = m;
            let submenu = |name: &str| {
                let head = gtk_menu_item_new_with_label(c(name).as_ptr());
                let child = gtk_menu_new();
                gtk_menu_item_set_submenu(head, child);
                gtk_menu_shell_append(m, head);
                child
            };
            let lounge = gtk_menu_item_new_with_label(c("Companions · profile & chat…").as_ptr());
            on(lounge, "activate", choose as P, 38usize as P);
            gtk_menu_shell_append(m, lounge);
            let sizes = submenu(&format!("Size · {}%", p.look.percent()));
            let speeds = submenu(&format!("Movement speed · {}%", p.explorer.speed_pct));
            let preset = |menu:P, id:usize, label:&str, selected:bool| {
                let item=gtk_check_menu_item_new_with_label(c(label).as_ptr());
                gtk_check_menu_item_set_active(item,selected as i32);
                on(item,"activate",choose as P,id as P);
                gtk_menu_shell_append(menu,item);
            };
            for i in [2,1,0,3,4,5,6] {
                preset(sizes,50+i,&format!("{}%",SIZE_PCTS[i]),p.look.size==i);
            }
            for (i,pct) in SPEED_PCTS.iter().enumerate() {
                preset(speeds,60+i,&format!("{}%",pct),p.explorer.speed_pct==*pct);
            }
            let looks = submenu("Appearance");
            let tricks = submenu("Tricks");
            let reminders = submenu("Reminders");
            let options = submenu("Preferences");
            for (n, label) in [
                (
                    34,
                    if p.explorer.vision {
                        "Disable screen sampling"
                    } else {
                        "Explore colours & shapes (sample screen)"
                    },
                ),
                (36, "Pick a new destination"),
                (
                    25,
                    if p.play.trail {
                        "Stay here"
                    } else {
                        "Follow my mouse"
                    },
                ),
                (72, "Random appearance now"),
                (73, if p.variety.auto_appearance {"Automatic appearance shuffle: On"} else {"Automatic appearance shuffle: Off"}),
                (45, "No charm"), (46, "Sun & moon sparkles"),
                (47, "Sakura sparkles"), (48, "Mint sparkles"),
                (49, if p.attention.enabled {"Disable app reactions"} else {"React to work apps locally"}),
                (70, "Random trick now"),
                (71, if p.variety.auto_tricks {"Automatic random tricks: On"} else {"Automatic random tricks: Off"}),
                (39, "Perch on active window"),
                (40, "Peek beside active window"),
                (41, "Climb screen edge"),
                (28, "Eat a word"),
                (27, "Dance"),
                (26, "Spin"),
                (29, "Bounce"),
                (30, "Look around"),
                (32, "Preview scrolling alert"),
                (
                    31,
                    if p.reminders.voice {
                        "Mute scolding"
                    } else {
                        "Enable spoken scolding"
                    },
                ),
                (
                    33,
                    if p.reminders.watch {
                        "Stop social timer"
                    } else {
                        "Start social timer"
                    },
                ),
                (
                    37,
                    if p.reminders.lecture_active() {
                        "End YouTube lecture pass"
                    } else {
                        "YouTube lecture pass · 60 min"
                    },
                ),
                (
                    22,
                    if p.reminders.manual {
                        "Stop manual movie timer"
                    } else {
                        "Start manual movie timer"
                    },
                ),
                (23, "Viewing time"),
                (24, "Preview study reminder"),
                (
                    if p.life.game.is_some() { 17 } else { 15 },
                    if p.life.game.is_some() {
                        "End chase"
                    } else {
                        "Chase pointer · 30 sec"
                    },
                ),
                (
                    if p.life.focus.is_some() { 17 } else { 16 },
                    if p.life.focus.is_some() {
                        "End study session"
                    } else {
                        "Study together · 25 min"
                    },
                ),
                (21, "Check in"),
                (20, "Give a snack"),
                (
                    18,
                    ["Quiet → Balanced", "Balanced → Playful", "Playful → Quiet"]
                        [p.life.level as usize],
                ),
                (
                    19,
                    if p.life.chat {
                        "Mute automatic messages"
                    } else {
                        "Show automatic messages"
                    },
                ),
                (3, "Wave"),
                (4, "Jump"),
                (6, "Ask"),
                (7, "Think"),
                (8, "Inspect"),
                (5, "Droop ears"),
                (
                    10,
                    if p.roam {
                        "Pause exploration"
                    } else {
                        "Explore whole screen"
                    },
                ),
                (
                    11,
                    if p.follow {
                        "Stop watching pointer"
                    } else {
                        "Watch pointer"
                    },
                ),
                (12, if p.sleep { "Wake up" } else { "Sleep" }),
                (
                    13,
                    autostart::label(&p.auto),
                ),
                (14, "Quit Luna"),
            ] {
                let item = gtk_menu_item_new_with_label(c(label).as_ptr());
                on(item, "activate", choose as P, n as P);
                let dest = match n {
                    3..=8 | 26..=30 | 39..=41 | 70..=71 => tricks,
                    22..=24 | 31..=33 | 37 => reminders,
                    45..=48 | 72..=73 => looks,
                    11 | 13 | 18 | 19 | 49 => options,
                    _ => m,
                };
                gtk_menu_shell_append(dest, item);
            }
            gtk_widget_show_all(m);
            gtk_menu_popup_at_pointer(m, e);
        }
    }
    1
}
extern "C" fn close_pet(_: P, _: P, _: P) -> i32 {
    unsafe {
        save(&*pet());
        gtk_main_quit();
    }
    1
}
fn main() {
    unsafe {
        use std::os::unix::io::AsRawFd;
        let home = PathBuf::from(env::var_os("HOME").unwrap());
        let root = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or(home.join(".config"));
        let dir = root.join("luna-fox");
        fs::create_dir_all(&dir).expect("configuration folder");
        let lock = fs::File::create(dir.join("lock")).unwrap();
        if flock(lock.as_raw_fd(), 6) != 0 {
            return;
        }
        env::set_var("GDK_BACKEND", "x11");
        if gtk_init_check(nil(), nil()) == 0 {
            eprintln!("Luna needs an X11 desktop.");
            std::process::exit(1)
        }
        let mut circle = Circle::new(&dir);
        let mut sheet = load_cast(&circle.path(&circle.profile));
        if sheet.is_null() {
            circle.profile.who=0;
            circle.journal=Journal::read(&dir.join("memory-0"));
            sheet=load_cast(&circle.path(&circle.profile));
        }
        if sheet.is_null() { panic!("Cannot load luna.png"); }
        if circle.profile.who >= 5 {
            circle.asset_changed = fs::metadata(circle.path(&circle.profile)).and_then(|m| m.modified()).ok();
        }
        circle.save();
        let w = gtk_window_new(0);
        gtk_window_set_title(w, c("Luna Fox").as_ptr());
        gtk_window_set_decorated(w, 0);
        gtk_window_set_resizable(w, 0);
        gtk_window_set_skip_taskbar_hint(w, 1);
        gtk_window_set_skip_pager_hint(w, 1);
        gtk_window_set_keep_above(w, 1);
        gtk_window_set_accept_focus(w, 0);
        gtk_window_stick(w);
        gtk_widget_set_app_paintable(w, 1);
        let v = gdk_screen_get_rgba_visual(gtk_widget_get_screen(w));
        if !v.is_null() {
            gtk_widget_set_visual(w, v)
        }
        gtk_widget_add_events(w, 1 << 8);
        let config = dir.join("settings");
        let s: Vec<i32> = fs::read_to_string(&config)
            .unwrap_or_default()
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        let look = Look::from_settings(&s);
        let (width,height) = look.dimensions();
        gtk_widget_set_size_request(w,width,height);
        gtk_window_resize(w,width,height);
        let mut pos = pointer();
        if s.len() >= 4 {
            pos = (s[0], s[1])
        }
        let a = area(pos.0, pos.1);
        let (x, y) = if s.len() >= 4 {
            clamp_pet(pos.0,pos.1,a,(width,height))
        } else {
            clamp_pet(a.x+a.w-width-25,a.y+a.h-height-15,a,(width,height))
        };
        gtk_window_move(w, x, y);
        let mut p = Box::new(Pet {
            circle,
            attention: Attention::new(),
            look,
            variety:Variety::new(&s),
            explorer: Explorer::new(&s),
            play: Play::new(&s),
            reminders: Reminders::new(dir.join("reminders")),
            life: Life::new(&s),
            win: w,
            sheet,
            surface: nil(),
            frame: 999,
            step: 0,
            action: 3,
            roam: s.get(2) == Some(&1),
            follow: s.get(3) != Some(&0),
            dir: -1,
            last: pointer(),
            active: Instant::now(),
            hidden: false,
            sleep: false,
            auto: root.join("autostart/luna-fox.desktop"),
            config,
            menu: nil(),
        });
        p.life.spontaneous=Instant::now()+p.variety.trick_delay(p.life.level);
        p.attention.enabled = s.get(13) == Some(&1);
        p.reminders.voice = s.get(7) != Some(&0);
        p.reminders.watch = s.get(8) != Some(&0);
        if s.len() < 7 {
            p.roam = true;
            p.play.trail = false;
        }
        PET.with(|t| t.set(&mut *p as *mut Pet as P));
        on(w, "delete-event", close_pet as P, nil());
        on(w, "draw", draw as P, nil());
        on(w, "button-press-event", press as P, nil());
        display(&mut p, 0);
        gtk_widget_show_all(w);
        p.life.name = p.circle.profile.name.clone();
        p.life.say(w, p.circle.hello(), false);
        tick(nil());
        g_timeout_add(250, remind, nil());
        gtk_main();
        p.reminders.persist();
        if let Some(mut child) = p.circle.lounge.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
#[test]
fn axes() {
    assert_eq!(
        [gaze(0, -1), gaze(1, 0), gaze(0, 1), gaze(-1, 0)],
        [0, 4, 8, 12]
    );
}
