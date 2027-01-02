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
