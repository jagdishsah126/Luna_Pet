// Only the geometry of the selected X11 window is used. Stop on focus loss.
#[derive(Clone, Copy)]
struct Scene {
    kind: usize,
    window: X,
    start: Instant,
}
extern "C" {
    fn XGetGeometry(d:P, w:X, root:*mut X, x:*mut i32, y:*mut i32, width:*mut u32,
                    height:*mut u32, border:*mut u32, depth:*mut u32) -> i32;
    fn XTranslateCoordinates(d:P, w:X, root:X, sx:i32, sy:i32, x:*mut i32,
                             y:*mut i32, child:*mut X) -> i32;
}
unsafe fn active_rect() -> Option<(X,Rect)> {
    let g = gdk_display_get_default();
    let d = gdk_x11_display_get_xdisplay(g);
    let root = XDefaultRootWindow(d);
    let atom = |s| XInternAtom(d, c(s).as_ptr(), 0);
    gdk_x11_display_error_trap_push(g);
    let w = property(d, root, atom("_NET_ACTIVE_WINDOW")).first().copied().unwrap_or(0);
    let (mut r,mut child,mut x,mut y,mut a,mut b,mut z,mut depth)=(0,0,0,0,0,0,0,0);
    let ok = w!=0 && XGetGeometry(d,w,&mut r,&mut x,&mut y,&mut a,&mut b,&mut z,&mut depth)!=0
        && XTranslateCoordinates(d,w,root,0,0,&mut x,&mut y,&mut child)!=0;
    let ext = if ok { property(d,w,atom("_NET_FRAME_EXTENTS")) } else { Vec::new() };
    gdk_x11_display_error_trap_pop_ignored(g);
    if !ok { return None; }
    let mut rect = Rect{x,y,w:a as i32,h:b as i32};
    if ext.len()==4 && ext.iter().all(|&v| v<512) {
        rect.x-=ext[0] as i32; rect.y-=ext[2] as i32;
        rect.w+=(ext[0]+ext[1]) as i32; rect.h+=(ext[2]+ext[3]) as i32;
    }
    Some((w,rect))
}
fn scene_target(kind:usize, r:Rect, a:Rect, phase:f64) -> Option<(i32,i32)> {
    if a.w<W || a.h<H { return None; }
    let right=a.x+a.w-W;
    let bottom=a.y+a.h-H;
    let mid=(r.x+r.w/2-W/2).clamp(a.x,right);
    match kind {
        39 if (a.y..=bottom).contains(&(r.y-H)) => Some((mid,r.y-H)),
        40 => {
            let left = r.x-W;
            let right_edge = r.x+r.w;
            let y=(r.y+r.h/3-H/2).clamp(a.y,bottom);
            if (a.x..=right).contains(&left) {Some((left,y))}
            else if (a.x..=right).contains(&right_edge) {Some((right_edge,y))}
            else {None}
        }
        41 => Some((if r.x<a.x+a.w/2 {a.x} else {right},
                     bottom-((bottom-a.y) as f64 * phase.clamp(0.,1.)) as i32)),
        _ => None,
    }
}
impl Pet {
    unsafe fn scene_tick(&mut self,x:i32,y:i32) -> Option<u32> {
        let scene = self.circle.scene?;
        let t = scene.start.elapsed().as_secs_f64();
        let climb = scene.kind==41;
        if t >= (if climb { 6. } else { 16. }) || self.life.power==Power::Low {
            self.circle.scene=None;
            return None;
        }
        let rect = if climb { Some(Rect{x,y,w:W,h:H}) } else {
            active_rect().filter(|(id,_)| *id==scene.window).map(|(_,r)| r)
        };
        let dest = rect.and_then(|r| scene_target(scene.kind,r,area(r.x+r.w/2,r.y+r.h/2),t/5.));
        if let Some((tx,ty)) = dest {
            gtk_window_move(self.win,tx,ty);
            let pose = if climb && t<5. { 8 + self.step%8 }
                else if scene.kind==40 { 72+gaze(if tx<rect.unwrap().x {1} else {-1},(t.sin()*2.) as i32) }
                else { [0,1,2,3,4,5][self.step%6] };
            display(self,pose);
            self.step=self.step.wrapping_add(1);
            return Some(if climb {50} else {160});
        }
        self.circle.scene=None;
        self.life.say(self.win,"Try a smaller window with space above or beside it.",true);
        None
    }
}
#[test]
fn screen_edges() {
    let a=Rect{x:-1280,y:20,w:1280,h:800};
    let r=Rect{x:-900,y:300,w:500,h:400};
    assert_eq!(scene_target(39,r,a,0.),Some((-722,144)));
    assert_eq!(scene_target(40,r,a,0.).unwrap().0,-1044);
    assert!(scene_target(40,a,a,0.).is_none());
    assert!(scene_target(39,a,a,0.).is_none());
    assert_eq!(scene_target(41,r,a,1.),Some((-1280,20)));
}

// React to broad application types only. Class strings never enter chat.
fn app_hint(class: &str) -> Option<&'static str> {
    let lower = class.to_ascii_lowercase();
    let is = |options: &[&str]| lower.split(|c:char| !c.is_ascii_alphanumeric()).any(|x| options.contains(&x));
    if is(&["code","codium","pycharm","geany","kate","sublime"]) {
        Some("Tiny test first, {name}? I'll watch the bugs.")
    } else if is(&["terminal","xterm","konsole","alacritty","kitty"]) {
        Some("A blinking cursor. My favourite toy.")
    } else if is(&["libreoffice","evince","atril","okular","xreader"]) {
        Some("I'll keep the page warm while you read.")
    } else if is(&["rhythmbox","spotify","audacious","clementine"]) {
        Some("Room for a little dance?")
    } else { None }
}
struct Attention {
    enabled: bool,
    hint: Option<&'static str>,
    since: Instant,
    next: Instant,
    shown: bool,
}
impl Attention {
    fn new() -> Self {
        Self { enabled:false,hint:None,since:Instant::now(),next:Instant::now(),shown:false }
    }
    fn observe(&mut self, hint:Option<&'static str>, now:Instant) -> Option<&'static str> {
        if !self.enabled || self.hint!=hint {
            self.hint=if self.enabled {hint} else {None};
            self.shown=false;
            self.since=now;
        }
        if self.enabled && !self.shown && self.hint.is_some() && now>=self.next &&
            now.duration_since(self.since).as_secs()>=15 {
            self.shown=true;
            self.next=now+Duration::from_secs(300);
            return self.hint;
        }
        None
    }
}
#[test]
fn app_limits() {
    let mut a = Attention::new();
    let t=Instant::now();
    let h=app_hint("Code\0code");
    assert!(h.is_some());
    assert_eq!(app_hint("decoder"),None);
    assert_eq!(a.observe(h,t),None);
    a.enabled=true;
    assert_eq!(a.observe(h,t),None);
    assert_eq!(a.observe(h,t+Duration::from_secs(14)),None);
    assert_eq!(a.observe(h,t+Duration::from_secs(15)),h);
    assert_eq!(a.observe(h,t+Duration::from_secs(350)),None);
}

extern "C" {
    fn cairo_set_source_rgba(cr:P,r:f64,g:f64,b:f64,a:f64);
    fn cairo_move_to(cr:P,x:f64,y:f64);
    fn cairo_line_to(cr:P,x:f64,y:f64);
    fn cairo_close_path(cr:P);
    fn cairo_fill(cr:P);
}
struct Look { size: usize, charm: usize }
impl Look {
    unsafe fn render(&self, s:P, frame:usize) -> P {
        if self.size==0 && self.charm==0 { return s; }
        let scale = [1.,0.8,0.6][self.size];
        let out=cairo_image_surface_create(0,W,H);
        let cr=cairo_create(out);
        cairo_translate(cr,W as f64*(1.-scale)/2.,H as f64*(1.-scale));
        cairo_scale(cr,scale,scale);
        cairo_set_source_surface(cr,s,0.,0.);
        cairo_paint(cr);
        if self.charm!=0 {
            let tint=match self.charm {
                1 if (7..19).contains(&hour()) => (1.,0.79,0.26),
                1 => (0.62,0.71,1.),
                2 => (1.,0.54,0.67),
                _ => (0.44,0.95,0.77),
            };
            for (x,y,r) in [(120.,25.,10.),(132.,43.,5.),(104.,16.,4.)] {
                for pad in [1.8,0.] {
                    for i in 0..8 {
                        let a=i as f64*std::f64::consts::FRAC_PI_4;
                        let d=r*(if i%2==0 {1.} else {0.38})+pad;
                        let py=y+2.*(frame as f64).sin()+d*a.cos();
                        if i==0 { cairo_move_to(cr,x,py); } else { cairo_line_to(cr,x+d*a.sin(),py); }
                    }
                    cairo_close_path(cr);
                    if pad>0. { cairo_set_source_rgba(cr,0.21,0.14,0.28,0.92); }
                    else { cairo_set_source_rgba(cr,tint.0,tint.1,tint.2,1.); }
                    cairo_fill(cr);
                }
            }
        }
        cairo_destroy(cr);
        cairo_surface_destroy(s);
        out
    }
}
