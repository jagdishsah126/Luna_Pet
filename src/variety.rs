// Small, offline, original text banks. Each companion gets a shuffled deck;
// no repetition within a deck and no immediate repeat when it refills.
const SHARED_LINES: &[&str] = &[
    "Hehe!", "Hmm?", "Oh!", "Yay!", "Aha!", "Psst… over here!",
    "One little step at a time.", "Small wins count.", "Look how far you've come.",
    "Make today a little kinder.", "A quiet moment is still a good moment.",
    "Progress is allowed to be messy.", "Curiosity is a wonderful thing.",
    "A tiny break, then another try.", "You don't need to rush the good things.",
    "Little by little, {name}.", "There is always another page.",
    "Don't forget to smile!", "What shall we discover next?", "A new day, a new little adventure.",
    "The best start is a small start.", "Even ordinary moments can sparkle.",
    "I see you, {name}!", "Thank you for saying hello.", "Oops… caught me thinking.",
    "A little courage goes a long way.", "Let's make this moment count.",
    "Keep a little room for wonder.", "Your effort matters.", "Hello again!",
];
const CHARACTER_LINES: [&[&str]; 7] = [
    &["A little fox magic!", "More ear scratches, please!",
      "Shall we hunt for stars?", "Oh, my fluffy tail!", "I found a tiny treasure.",
      "Let's take the scenic route.", "Snowy paws, warm thoughts.", "A berry for me?",
      "I'm curious about that corner.", "A fox-sized hello, {name}!",
      "The moon is watching our adventure.", "My paws have a plan.",
      "A heart for your desk!", "Wheee!", "May your ideas wander freely.",
      "I'll guard the quiet moments."],
    &["Momo patrol reporting!", "Hehe, that tickles!", "Ready for a little race?",
      "My tail has its own ideas.", "Can we find a red spark?", "Snack break?",
      "A whole new corner to explore!", "Paws up!", "Adventure is calling!",
      "One momo, one victory.", "You're on my team, {name}.", "I'm feeling bouncy!",
      "Tiny steps, big adventures.", "Don't tell anyone I almost tripped.",
      "Let the games begin!", "Boop!"],
    &["Soft as moonlight.", "A peaceful little hello.", "One page at a time, {name}.",
      "The night sky has so many stories.", "I hear quiet possibilities.",
      "Let's breathe and begin again.", "A little carrot would be nice.",
      "No hurry; the moon can wait.", "My ears are listening.", "Shall we read?",
      "A star for your hard work.", "Gentle effort is still effort.",
      "Hoppity hop!", "A calm corner of the universe.", "That was a kind little pat.",
      "May your thoughts find their rhythm."],
    &["Hmph. Acceptable petting.", "You may proceed, human.", "I was busy being majestic.",
      "A fish would improve this meeting.", "Mrrp!", "The sunny spot is mine.",
      "I shall inspect your progress.", "Fine, one more scratch.",
      "Nothing to see here. Just a cat.", "Your keyboard looks comfortable.",
      "A nap is an important appointment.", "I approve, {name}. Temporarily.",
      "Even cats start somewhere.", "Purr… don't get used to it.",
      "Concentrate. I will supervise.", "What a suspiciously useful click."],
    &["Good to see you, {name}.", "A wave for your day.", "Well, hello there!",
      "What a lovely surprise.", "A tiny moment together.", "Shall we try something new?",
      "I'm cheering for you.", "A little grin!", "That was sweet of you.",
      "Here's to another good idea.", "A friendly little dance?", "Let's go exploring.",
      "I hope you find something good today.", "I'm taking notes!",
      "You've got this.", "Nice to have some company."],
    &["Hmph… you wanted my attention?", "Hehe. Don't look so surprised.",
      "I knew you could do it, {name}.", "Not bad. Actually, quite good.",
      "What? I was concentrating.", "You again? Fine, hello.",
      "Let's finish one difficult problem.", "I suppose a break is deserved.",
      "Hmm… interesting.", "Don't make that face!", "A little tea, perhaps?",
      "I'll pretend I wasn't smiling.", "Your effort is showing.",
      "Try again. I know you're capable.", "Wait… did you really click me again?",
      "Well done, {name}. Really."],
    &["Hehe, hello, {name}!", "That made me smile.", "Take your time, okay?",
      "I hope your day is going gently.", "Shall we take a small break?",
      "Oh! I wasn't expecting that.", "You're doing better than you think.",
      "A warm cup of tea sounds nice.", "I'm glad you came to say hello.",
      "Please be kind to yourself.", "A little smile for you.", "Hmm… a good idea.",
      "Let's finish this together, one step at a time.", "Your patience will pay off.",
      "That was a lovely surprise.", "There is no need to be perfect."],
];
const RANDOM_TRICKS: &[usize] = &[3,4,5,6,7,8,26,27,28,29,30];

struct Deck { remaining: Vec<usize>, last: Option<usize> }
impl Deck {
    fn new() -> Self { Self { remaining:Vec::new(),last:None } }
    fn draw(&mut self, rng:&mut VarietyRng, len:usize) -> usize {
        if self.remaining.is_empty() { self.remaining.extend(0..len); }
        let mut at=rng.roll(self.remaining.len());
        // On a fresh deck, exclude the previous final card.
        if self.remaining.len()>1 && Some(self.remaining[at])==self.last {
            let n=self.remaining.len()-1;
            at=(at+1+rng.roll(n))%self.remaining.len();
        }
        let chosen=self.remaining.swap_remove(at);
        self.last=Some(chosen);
        chosen
    }
}
struct VarietyRng { state:u64 }
impl VarietyRng {
    fn roll(&mut self,n:usize)->usize {
        let mut a=self.state;
        a^=a<<13; a^=a>>7; a^=a<<17;
        self.state=a;
        (a%n as u64) as usize
    }
    fn fresh(seed:u64)->Self { Self {state:seed.max(1)} }
    fn different(&mut self,pool:&[usize],last:Option<usize>)->usize {
        let mut i=self.roll(pool.len());
        if pool.len()>1 && Some(pool[i])==last {
            i=(i+1+self.roll(pool.len()-1))%pool.len();
        }
        pool[i]
    }
}
struct Variety {
    rng: VarietyRng,
    click: [Deck;7],
    ambient: [Deck;7],
    last_trick: Option<usize>,
    auto_tricks: bool,
    auto_appearance: bool,
    next_appearance: Instant,
}
impl Variety {
    fn new(settings:&[i32])->Self {
        let seed=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
        Self::seeded(settings,seed)
    }
    fn seeded(settings:&[i32],seed:u64)->Self {
        let mut v=Self {
            rng:VarietyRng::fresh(seed),
            click:std::array::from_fn(|_|Deck::new()),
            ambient:std::array::from_fn(|_|Deck::new()),
            last_trick:None,
            auto_tricks:settings.get(15)!=Some(&0),
            auto_appearance:settings.get(16)!=Some(&0),
            next_appearance:Instant::now(),
        };
        v.schedule_appearance(Instant::now());
        v
    }
    fn message(&mut self,who:usize,clicked:bool)->&'static str {
        let bank=CHARACTER_LINES[who];
        let deck=if clicked {&mut self.click[who]} else {&mut self.ambient[who]};
        let n=deck.draw(&mut self.rng,bank.len()+SHARED_LINES.len());
        if n<bank.len() {bank[n]} else {SHARED_LINES[n-bank.len()]}
    }
    fn trick(&mut self,who:usize,mood:&str,automatic:bool)->usize {
        let pool=if automatic {
            match mood {
                "Sleepy" | "Quiet" => &[3,5,7,8,30][..],
                "Restless" => &[4,26,27,29][..],
                "Delighted" => &[3,4,27,29][..],
                "Curious" => &[6,7,8,30][..],
                _ => RANDOM_TRICKS,
            }
        } else { RANDOM_TRICKS };
        // Some contented companions prefer their existing hobbies.
        let mut chosen=self.rng.different(pool,self.last_trick);
        if automatic && matches!(mood,"Content"|"") && self.rng.roll(3)==0 {
            let h=HOBBIES[who];
            let preferred=25+h[self.rng.roll(h.len())];
            if Some(preferred)!=self.last_trick {chosen=preferred;}
        }
        self.last_trick=Some(chosen);
        chosen
    }
    fn charm(&mut self,current:usize)->usize {
        self.rng.different(&[0,1,2,3],Some(current))
    }
    fn trick_delay(&mut self,level:i32)->Duration {
        Duration::from_secs(if level==2 {20+self.rng.roll(26) as u64}
                            else {45+self.rng.roll(46) as u64})
    }
    fn schedule_appearance(&mut self,t:Instant) {
        self.next_appearance=t+Duration::from_secs(90+self.rng.roll(151) as u64);
    }
}

impl Pet {
    // No automatic random action while studying, chasing, resting, or a
    // reminder is active. The existing motion/visibility policy still wins.
    fn random_allowed(&self,npt:u64)->bool {
        !self.hidden && !self.sleep && !self.life.nap && self.life.focus.is_none()
            && self.life.game.is_none() && self.life.power!=Power::Low
            && self.reminders.current.is_none() && !night(npt/60%1440)
    }
    unsafe fn random_trick(&mut self,manual:bool) {
        let who=self.circle.profile.who;
        let id=self.variety.trick(who,self.circle.journal.mood(),!manual);
        self.action=0;
        self.step=0;
        self.play.start(0);
        if id>=26 {self.play.start(id-25);} else {self.action=id;}
        self.life.cool=Instant::now()+Duration::from_secs(7);
        self.life.strokes=0;
        self.life.spontaneous=Instant::now()+self.variety.trick_delay(self.life.level);
        let msg=self.variety.message(who,false);
        self.life.say(self.win,msg,manual);
    }
    unsafe fn random_appearance(&mut self) {
        self.look.charm=self.variety.charm(self.look.charm);
        let frame=self.frame.min(87);
        self.frame=999;
        display(self,frame);
        self.variety.schedule_appearance(Instant::now());
        save(self);
    }
}

#[test]
fn every_companion_has_fresh_click_decks() {
    use std::collections::HashSet;
    let mut v=Variety::seeded(&[],1);
    for who in 0..CAST.len() {
        let count=CHARACTER_LINES[who].len()+SHARED_LINES.len();
        let mut seen=HashSet::new();
        let mut last="";
        for _ in 0..count {
            let line=v.message(who,true);
            assert!(!line.is_empty() && seen.insert(line));
            last=line;
        }
        assert_ne!(v.message(who,true),last);
        assert_eq!(seen.len(),46);
    }
}
#[test]
fn randomness_has_safe_choices_and_settings() {
    let mut v=Variety::seeded(&[],7);
    assert!(v.auto_tricks && v.auto_appearance);
    let mut settings=[0;17];settings[15]=0; settings[16]=1;
    let custom=Variety::seeded(&settings,7);
    assert!(!custom.auto_tricks && custom.auto_appearance);
    let mut last=0;
    let mut colors=0;
    let mut seen=std::collections::HashSet::new();
    for _ in 0..100 {
        let id=v.trick(5,"Content",false);
        assert!(RANDOM_TRICKS.contains(&id) && id!=last);
        seen.insert(id);last=id;
        let charm=v.charm(colors);
        assert!(charm<4 && charm!=colors);colors=charm;
        assert!((20..=45).contains(&v.trick_delay(2).as_secs()));
        assert!((45..=90).contains(&v.trick_delay(1).as_secs()));
    }
    assert_eq!(seen.len(),RANDOM_TRICKS.len());
    for _ in 0..100 {assert!([3,5,7,8,30].contains(&v.trick(5,"Sleepy",true)));}
}
