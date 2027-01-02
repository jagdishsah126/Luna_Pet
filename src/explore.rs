// Local X11 sampling. Only keep a coarse colour mask while picking a destination.
extern "C" {
    fn gdk_get_default_root_window() -> P;
    fn gdk_pixbuf_get_from_window(w: P, x: i32, y: i32, width: i32, height: i32) -> P;
    fn gdk_pixbuf_get_pixels(p: P) -> *const u8;
    fn gdk_pixbuf_get_width(p: P) -> i32;
    fn gdk_pixbuf_get_height(p: P) -> i32;
    fn gdk_pixbuf_get_n_channels(p: P) -> i32;
    fn gdk_pixbuf_get_rowstride(p: P) -> i32;
}
#[derive(Copy, Clone, PartialEq, Debug)]
enum Find {
    Heart,
    Flower,
    Red,
    Blue,
    Walk,
}
type Goal = (i32, i32, Find);
const SPEED_PCTS: [i32; 6] = [50,75,100,125,150,200];
fn speed_from_settings(s: &[i32]) -> i32 {
    s.get(14).copied().filter(|p| SPEED_PCTS.contains(p)).unwrap_or(
        if s.get(10)==Some(&1) {150} else {100}
    )
}
struct Explorer {
    seed: u64,
    goal: Option<Goal>,
    pause: Instant,
    vision: bool,
    zone: usize,
    previous: Option<(i32, i32)>,
    next_scan: Instant,
    speed_pct: i32,
}
impl Explorer {
    fn new(s: &[i32]) -> Self {
        let now = Instant::now();
        Self {
            seed: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
                | 1,
            goal: None,
            pause: now,
            vision: s.get(9) == Some(&1),
            zone: 9,
            previous: None,
            next_scan: now,
            speed_pct: speed_from_settings(s),
        }
    }
    fn speed_factor(&self) -> f64 { self.speed_pct as f64 / 100. }
    fn roll(&mut self, n: usize) -> usize {
        let mut a = self.seed;
        a ^= a << 13;
        a ^= a >> 7;
        a ^= a << 17;
        self.seed = a;
        a as usize % n
    }
    // Pick a different third of the screen on both axes for each outing.
    fn random(&mut self, r: Rect, (w,h):(i32,i32)) -> Goal {
        let mut z = self.roll(9);
        while self.zone < 9 && (z % 3 == self.zone % 3 || z / 3 == self.zone / 3) {
            z = self.roll(9)
        }
        self.zone = z;
        let x = (r.w - w).max(0);
        let y = (r.h - h).max(0);
        (
            r.x + x * ((z % 3) * 100 + self.roll(100)) as i32 / 299,
            r.y + y * ((z / 3) * 100 + self.roll(100)) as i32 / 299,
            Find::Walk,
        )
    }
}
fn hue(r: u8, g: u8, b: u8) -> u8 {
    let (r, g, b) = (r as i32, g as i32, b as i32);
    if r > 125 && r - g > 48 && r - b > 30 {
        1
    } else if b > 110 && b - r > 50 && b - g > 22 {
        2
    } else if r.max(g).max(b) > 140 && r.max(g).max(b) - r.min(g).min(b) > 55 {
        3
    } else {
        0
    }
}
fn shape(points: &[(usize, usize)], w: usize, h: usize) -> Option<Find> {
    if w < 7 || h < 7 || w * 10 < h * 6 || h * 10 < w * 6 {
        return None;
    }
    let mut rows = vec![0; h];
    let mut top = vec![h; w];
    let mut ring = [0f64; 48];
    for &(x, y) in points {
        rows[y] += 1;
        top[x] = top[x].min(y);
        let (dx, dy) = (
            (x as f64 + 0.5) / w as f64 - 0.5,
            (y as f64 + 0.5) / h as f64 - 0.5,
        );
        let bin = ((dy.atan2(dx) / std::f64::consts::TAU + 0.5) * 48.) as usize % 48;
        ring[bin] = ring[bin].max(dx.hypot(dy));
    }
    let q = (h / 4).max(1);
    let lobe = top[..w / 3]
        .iter()
        .min()
        .unwrap()
        .max(top[2 * w / 3..].iter().min().unwrap());
    if top[w / 2] >= *lobe + (h / 14).max(1)
        && rows[h - q..].iter().sum::<usize>() * 2 < rows[q..2 * q].iter().sum::<usize>()
        && rows[h / 3] * 4 >= w * 3
    {
        return Some(Find::Heart);
    }
    // Count radial lobes separated by valleys, ignoring fine pixel noise.
    let radii: Vec<f64> = (0..48)
        .map(|i| (ring[(i + 47) % 48] + ring[i] + ring[(i + 1) % 48]) / 3.)
        .collect();
    let mean = radii.iter().sum::<f64>() / 48.;
    let peaks = (0..48)
        .filter(|&i| radii[i] > mean && radii[(i + 1) % 48] <= mean)
        .count();
    let valleys = radii.iter().filter(|&&v| v < mean * 0.86).count();
    if (4..=10).contains(&peaks)
        && valleys >= 4
        && points.len() * 10 > w * h * 3
        && points.len() * 10 < w * h * 8
    {
        return Some(Find::Flower);
    }
    None
}
fn objects(mut mask: Vec<u8>, w: usize, h: usize) -> Vec<Goal> {
    let mut hits = vec![];
    for i in 0..w * h {
        if mask[i] == 0 {
            continue;
        }
        let mut stack = vec![i];
        let mut pts = vec![];
        let mut tones = [0usize; 4];
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        while let Some(j) = stack.pop() {
            if mask[j] == 0 {
                continue;
            }
            let (x, y) = (j % w, j / w);
            tones[mask[j] as usize] += 1;
            mask[j] = 0;
            pts.push((x, y));
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
            if x > 0 {
                stack.push(j - 1)
            }
            if x + 1 < w {
                stack.push(j + 1)
            }
            if y > 0 {
                stack.push(j - w)
            }
            if y + 1 < h {
                stack.push(j + w)
            }
        }
        if pts.len() < 18 || pts.len() > w * h / 5 || x1 - x0 < 3 || y1 - y0 < 3 {
            continue;
        }
        for pt in &mut pts {
            pt.0 -= x0;
            pt.1 -= y0
        }
        let kind = shape(&pts, x1 - x0 + 1, y1 - y0 + 1).or_else(|| {
            if tones[1] * 2 > pts.len() {
                Some(Find::Red)
            } else if tones[2] * 2 > pts.len() {
                Some(Find::Blue)
            } else {
                None
            }
        });
        if let Some(k) = kind {
            hits.push((((x0 + x1) / 2) as i32, ((y0 + y1) / 2) as i32, k))
        }
    }
    hits
}
unsafe fn sample(r: Rect, x: i32, y: i32, (width,height):(i32,i32)) -> Vec<Goal> {
    let root = gdk_get_default_root_window();
    if root.is_null() || r.w <= 0 || r.h <= 0 {
        return vec![];
    }
    let pic = gdk_pixbuf_get_from_window(root, r.x, r.y, r.w, r.h);
    if pic.is_null() {
        return vec![];
    }
    let (w, h, stride, n) = (
        gdk_pixbuf_get_width(pic),
        gdk_pixbuf_get_height(pic),
        gdk_pixbuf_get_rowstride(pic),
        gdk_pixbuf_get_n_channels(pic),
    );
    let scale = (w / 380).max(3);
    let pixels = gdk_pixbuf_get_pixels(pic);
    let mut mask = Vec::new();
    for j in 0..h / scale {
        for i in 0..w / scale {
            let (a, b) = (i * scale, j * scale);
            let v = if (x - 6..x + width + 6).contains(&(a + r.x))
                && (y - 6..y + height + 6).contains(&(b + r.y))
            {
                0
            } else {
                let ptr = pixels.add((b * stride + a * n) as usize);
                hue(*ptr, *ptr.add(1), *ptr.add(2))
            };
            mask.push(v)
        }
    }
    g_object_unref(pic);
    objects(mask, (w / scale) as usize, (h / scale) as usize)
        .into_iter()
        .map(|(a, b, k)| (r.x + a * scale, r.y + b * scale, k))
        .collect()
}
impl Pet {
    unsafe fn explore(&mut self, x: i32, y: i32, mx: i32, my: i32) -> (usize, u32) {
        let now = Instant::now();
        let (w,h)=self.look.dimensions();
        let e = &mut self.explorer;
        let r = area(x + w / 2, y + h / 2);
        if now < e.pause || now < self.play.hold {
            return (72 + gaze(mx - x - w / 2, my - y - h / 2), 140);
        }
        if e.goal.is_none() {
            if e.vision && now >= e.next_scan && self.reminders.current.is_none() {
                e.next_scan = now + Duration::from_secs(6);
                let mut hits = sample(r, x, y, (w,h));
                hits.retain(|&(a, b, _)| {
                    e.previous
                        .map_or(true, |(u, v)| (a - u).abs() + (b - v).abs() > 90)
                });
                if hits
                    .iter()
                    .any(|v| matches!(v.2, Find::Heart | Find::Flower))
                {
                    hits.retain(|v| matches!(v.2, Find::Heart | Find::Flower))
                }
                if !hits.is_empty() {
                    let (a, b, k) = hits[e.roll(hits.len())];
                    e.previous = Some((a, b));
                    let tx = if a > r.x + w + 16 { a - w - 14 } else { a + 14 };
                    e.goal = Some((tx, b - h / 2, k));
                }
            }
            if e.goal.is_none() {
                e.goal = Some(e.random(r,(w,h)))
            }
        }
        let (tx, ty, k) = e.goal.unwrap();
        let dx = tx.clamp(r.x, r.x + (r.w - w).max(0)) - x;
        let dy = ty.clamp(r.y, r.y + (r.h - h).max(0)) - y;
        let d = (dx as f64).hypot(dy as f64);
        if d <= 5. {
            e.goal = None;
            e.pause = now + Duration::from_millis(900 + e.roll(1700) as u64);
            if !matches!(k, Find::Walk) { self.circle.record(Moment::Discovery); }
            if self.life.level > 0 {
                let (row, msg) = match k {
                    Find::Flower => (6, "A flower! Can I sniff it?"),
                    Find::Heart => (4, "A heart for you, {name}!"),
                    Find::Red => (8, "A little spark of red!"),
                    Find::Blue => (3, "Blue like Phewa Lake!"),
                    Find::Walk => ([3, 4, 6, 8][e.roll(4)], ""),
                };
                self.react(row, msg, false);
            }
            return (0, 80);
        }
        let (nx, ny) = motion_step(x,y,dx,dy,r,(w,h),13.*e.speed_factor());
        if dx.abs() > 1 {
            self.dir = dx.signum()
        }
        gtk_window_move(self.win, nx, ny);
        ((if self.dir > 0 { 8 } else { 16 }) + self.step % 8, 54)
    }
}
#[test]
fn all_zones() {
    let mut e = Explorer::new(&[]);
    e.seed = 12345;
    let mut seen = [false; 9];
    for _ in 0..150 {
        let (x, y, _) = e.random(Rect {
            x: -600,
            y: 10,
            w: 1200,
            h: 800,
        },(W,H));
        assert!((-600..=456).contains(&x) && (10..=654).contains(&y));
        seen[e.zone] = true
    }
    assert!(seen.iter().all(|v| *v))
}
#[test]
fn visual_choices() {
    for kind in [Find::Heart, Find::Flower, Find::Red, Find::Blue] {
        let mut m = vec![0; 10000];
        for y in 0..100 {
            for x in 0..100 {
                let (a, b) = ((x as f64 - 50.) / 15., (50. - y as f64) / 15.);
                let inside = match kind {
                    Find::Heart => (a * a + b * b - 1.).powi(3) - a * a * b.powi(3) <= 0.,
                    Find::Flower => a.hypot(b) < 0.86 + 0.27 * (5. * b.atan2(a)).cos(),
                    _ => a.abs() < 1. && b.abs() < 1.,
                };
                if inside {
                    m[y * 100 + x] = if kind == Find::Blue {
                        hue(0, 40, 200)
                    } else {
                        hue(220, 30, 30)
                    }
                }
            }
        }
        assert_eq!(objects(m, 100, 100)[0].2, kind)
    }
}


#[test]
fn move_speed_migration_and_limits() {
    assert_eq!(speed_from_settings(&[]),100);
    let mut settings=[0;15];
    settings[10]=1;
    assert_eq!(speed_from_settings(&settings[..14]),150);
    for pct in SPEED_PCTS {
        settings[14]=pct;
        assert_eq!(speed_from_settings(&settings),pct);
    }
    settings[14]=999;
    assert_eq!(speed_from_settings(&settings),150);
    let mut e=Explorer::new(&[]);
    for _ in 0..100 {
        let (x,y,_)=e.random(Rect{x:-600,y:10,w:1200,h:800},(W*2,H*2));
        assert!((-600..=312).contains(&x) && (10..=498).contains(&y));
    }
}
