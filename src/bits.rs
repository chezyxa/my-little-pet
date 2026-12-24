//! Fifty little scenes the pet plays by itself, and what each one is tied to:
//! time of day, season, the app underfoot, the state of the Mac, costume or just the mood.
//! Only the table and the particles are here; the art is in `art/bits.rs`.

use crate::home::{Season, festive};
use crate::pet::{Costume, Kind, Pet, Rng};
use crate::places::Place;
use crate::world::{Support, World};

macro_rules! bits {
    ($($v:ident $label:literal $secs:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Bit { $($v),* }
        impl Bit {
            pub const ALL: &'static [Bit] = &[$(Bit::$v),*];
            pub fn label(self) -> &'static str { match self { $(Bit::$v => $label),* } }
            pub fn secs(self) -> f64 { match self { $(Bit::$v => $secs),* } }
        }
    };
}

bits! {
    Toothbrush "Brush teeth" 6.0,
    Pancake "Flip pancakes" 8.0,
    Newspaper "Read the paper" 8.0,
    Noodles "Eat noodles" 8.0,
    Cookies "Milk and cookies" 7.0,
    Popcorn "Movie night" 9.0,
    Candle "Carry a candle" 7.0,
    Telescope "Stargaze" 9.0,
    Sheep "Count sheep" 9.6,
    Teddy "Hug a teddy" 7.0,
    Snowball "Throw snowballs" 7.0,
    Sled "Go sledding" 5.0,
    Cocoa "Hot cocoa" 8.0,
    Sparkler "Light a sparkler" 7.0,
    Tree "Decorate a tree" 10.0,
    Knit "Knit a scarf" 9.0,
    Butterfly "Watch a butterfly" 8.0,
    Kite "Fly a kite" 9.0,
    RainCloud "Private rain cloud" 7.0,
    IceCream "Ice cream" 8.0,
    Watermelon "Watermelon" 7.0,
    Fan "Cool off at a fan" 7.0,
    Pool "Paddling pool" 9.0,
    SandCastle "Build a sandcastle" 10.0,
    LeafPile "Jump in leaves" 6.0,
    Mushroom "Find a mushroom" 7.0,
    Carve "Carve a pumpkin" 9.0,
    Ghost "Play a ghost" 7.0,
    LowBattery "Run out of charge" 6.0,
    Extinguisher "Put out a fire" 6.0,
    Typewriter "Type a novel" 8.0,
    Radio "Play the boombox" 8.0,
    Drums "Play the drums" 8.0,
    Sax "Play the saxophone" 8.0,
    Vacuum "Vacuum" 8.0,
    Binoculars "Look far away" 6.0,
    PaperPlane "Fly a paper plane" 7.0,
    YoYo "Yo-yo" 7.0,
    Rabbit "Rabbit from a hat" 7.0,
    HulaHoop "Hula hoop" 7.0,
    JumpRope "Jump rope" 7.0,
    Pogo "Pogo stick" 6.0,
    Meditate "Meditate" 10.0,
    Handstand "Handstand" 5.0,
    Dominoes "Topple dominoes" 8.0,
    Cube "Solve a cube" 8.0,
    Robot "Robot dance" 7.0,
    Moonwalk "Moonwalk" 4.0,
    Selfie "Take a selfie" 6.0,
    Sneeze "Sneeze" 3.0,
}

/// The ones worth asking for by hand.
pub const MENU: [Bit; 9] = [
    Bit::Telescope, Bit::Drums, Bit::Sax, Bit::YoYo, Bit::Rabbit, Bit::Meditate, Bit::Robot, Bit::Moonwalk, Bit::Popcorn,
];

/// How many recent ones are not repeated.
pub const MEMORY: usize = 14;

impl Bit {
    /// How much the moment suits this one; 0 means not at all.
    pub fn weight(self, p: &Pet, w: &World) -> f64 {
        let on = |b: bool, k: f64| if b { k } else { 0.0 };
        let h = |a: u32, b: u32| if a <= b { (a..b).contains(&w.hour) } else { w.hour >= a || w.hour < b };
        let season = Season::of(w.month);
        let is = |s: Season| season == s;
        let wears = |c: Costume| p.costume == c;
        let win = matches!(p.support, Some(Support::Window(_)));
        let dock = p.support == Some(Support::Dock);
        let at = |x: Place| Place::under(p.support, w) == Some(x);
        use Bit::*;
        match self {
            Toothbrush => on(h(6, 10) || h(22, 24), 3.0),
            Pancake => on(h(7, 11), 3.0) + on(wears(Costume::Chef), 4.0),
            Newspaper => on(h(7, 11), 2.5),
            Noodles => on(h(12, 15), 3.0) + on(wears(Costume::Chef), 2.0),
            Cookies => on(h(15, 18), 3.0) + on(wears(Costume::Santa), 2.0),
            Popcorn => on(h(19, 24), 3.0),
            Candle => on(h(21, 5), 2.5) + on(wears(Costume::Detective), 2.0),
            Telescope => on(h(20, 5), 3.5) + on(wears(Costume::Astronaut), 3.0),
            Sheep => on(h(22, 5), 3.0),
            Teddy => on(h(20, 6), 2.0),
            Snowball => on(is(Season::Winter), 2.0),
            Sled => on(is(Season::Winter), 2.0),
            Cocoa => on(is(Season::Winter), 2.0),
            Sparkler => on(festive(w.month, w.day), 2.5),
            Tree => on(w.month == 12, 2.5),
            Knit => on(is(Season::Winter) || is(Season::Autumn), 1.5),
            Butterfly => on(is(Season::Spring) || is(Season::Summer), 2.0),
            Kite => on(is(Season::Spring) || is(Season::Autumn), 1.8),
            RainCloud => on(is(Season::Spring) || is(Season::Autumn), 1.8),
            IceCream => on(is(Season::Summer), 2.2),
            Watermelon => on(is(Season::Summer), 2.0),
            Fan => on(is(Season::Summer), 1.5) + on(w.load > 0.8, 4.0),
            Pool => on(is(Season::Summer), 2.0),
            SandCastle => on(is(Season::Summer), 2.0),
            LeafPile => on(is(Season::Autumn), 2.5),
            Mushroom => on(is(Season::Autumn), 2.0),
            Carve => on(w.month == 10, 2.5),
            Ghost => on(w.month == 10, 3.0) + on(h(23, 4), 0.7),
            LowBattery => on(!w.charging && w.battery.is_some_and(|b| b < 0.2), 14.0),
            Extinguisher => on(w.load > 1.0, 9.0),
            Typewriter => 0.3 + on(at(Place::Post) || at(Place::Build), 3.0) + 0.6 * p.character.traits.coder.max(0.0),
            Radio => 0.6 + on(at(Place::Stage), 2.0),
            Drums => 0.5 + on(at(Place::Stage), 2.5) + p.character.traits.musical.max(0.0),
            Sax => 0.4 + on(at(Place::Stage), 2.5) + on(h(20, 2), 1.0),
            Vacuum => on(dock, 2.0),
            Binoculars => on(win, 1.8) + on(wears(Costume::Pirate), 2.5),
            PaperPlane => on(win, 1.4) + 0.4,
            YoYo => 0.8,
            Rabbit => 0.4 + on(wears(Costume::Wizard), 5.0),
            HulaHoop => 0.8 + on(wears(Costume::Party), 2.0),
            JumpRope => 0.8,
            Pogo => 0.7,
            Meditate => 0.6 + on(h(5, 8), 1.5) + on(wears(Costume::Ninja), 2.0),
            Handstand => 0.6 + on(wears(Costume::Ninja), 2.0),
            Dominoes => 0.7,
            Cube => 0.7 + 0.5 * p.character.traits.coder.max(0.0),
            Robot => 0.6 + on(at(Place::Mine) || at(Place::Build), 1.0) + on(wears(Costume::Astronaut), 2.0),
            Moonwalk => 0.7 + on(w.music, 3.0),
            Selfie => 0.6 + on(at(Place::Studio), 1.5),
            Sneeze => 0.4 + on(is(Season::Spring) || is(Season::Winter), 0.6),
        }
    }

    /// Needs moving along the floor: signed speed forward, in logical pixels per second.
    pub fn drift(self, t: f64) -> f64 {
        match self {
            Bit::Sled => (t * 40.0).min(70.0),
            Bit::Moonwalk => -14.0,
            Bit::Vacuum => if (t % 2.0) < 1.0 { 12.0 } else { -12.0 },
            _ => 0.0,
        }
    }

    /// Particles and the pause before the next ones; coordinates are relative to the feet.
    pub fn emit(self, t: f64, rng: &mut Rng) -> (f64, Vec<crate::places::Bit>) {
        let r = rng.range(-1.0, 1.0);
        let c = rng.range(0.0, 6.0) as u8;
        let one = |wait: f64, k: Kind, u: f64, v: f64, vx: f64, vy: f64, life: f64| (wait, vec![(k, u, v, vx, vy, life)]);
        use Bit::*;
        match self {
            Toothbrush => one(0.5, Kind::Bubble, 6.0, 8.0, 8.0 + r * 8.0, -16.0, 1.0),
            Pancake => one(0.4, Kind::Steam, 18.0, 13.0, r * 4.0, -14.0, 1.0),
            Noodles => one(0.4, Kind::Steam, r * 4.0, 13.0, r * 3.0, -14.0, 1.0),
            Cocoa => one(0.4, Kind::Steam, 13.0, 15.0, r * 3.0, -14.0, 1.1),
            Popcorn if t > 1.0 => one(0.7, Kind::Snow, 14.0, 7.0, r * 30.0, -90.0, 0.6),
            Telescope => one(1.1, Kind::Star, 22.0 + r * 14.0, 40.0 + r * 10.0, 0.0, 0.0, 1.0),
            Sled => one(0.06, Kind::Snow, -14.0, 1.0, -40.0 + r * 20.0, -30.0 + r * 20.0, 0.6),
            Snowball if t % 2.0 > 1.5 && t % 2.0 < 1.75 => one(0.05, Kind::Snow, 37.0, 9.0, r * 50.0, -30.0 + r * 40.0, 0.5),
            Snowball => (0.05, vec![]),
            Sparkler => one(0.05, Kind::Spark, 20.0, 19.0, r * 80.0, -60.0 + rng.range(-60.0, 60.0), 0.5),
            Tree if t > 7.5 => one(0.25, Kind::Star, 24.0 + r * 10.0, 18.0 + r * 12.0, 0.0, -4.0, 0.7),
            Kite => one(0.6, Kind::Dust, -30.0, 30.0 + r * 14.0, 60.0, 0.0, 0.8),
            Fan => one(0.12, Kind::Dust, 16.0, 11.0 + r * 5.0, -90.0, r * 6.0, 0.4),
            Pool => one(0.35, Kind::Sweat, r * 13.0, 7.0, r * 40.0, -40.0, 0.5),
            LeafPile => one(0.08, Kind::Leaf(c % 3), r * 14.0, 9.0, r * 60.0, -50.0, 0.9),
            Mushroom if t > 5.0 => one(0.2, Kind::Star, 18.0 + r * 8.0, 12.0, r * 10.0, -14.0, 0.7),
            Carve if t < 6.0 => one(0.3, Kind::Confetti(1), 13.0, 9.0, r * 50.0, -60.0, 0.6),
            LowBattery => one(1.2, Kind::Zzz, 9.0, 16.0, 6.0, -10.0, 1.4),
            Extinguisher if t > 0.8 && t < 4.4 => one(0.05, Kind::Dust, 17.0, 9.0, 70.0 + r * 16.0, r * 22.0, 0.4),
            Radio => one(0.45, Kind::Note, 18.0 + r * 5.0, 14.0, r * 16.0, -26.0, 1.5),
            Drums => one(0.4, Kind::Note, r * 14.0, 20.0, r * 18.0, -24.0, 1.2),
            Sax => one(0.4, Kind::Note, 17.0, 10.0, 16.0 + r * 8.0, -20.0, 1.6),
            Vacuum => one(0.18, Kind::Dust, 34.0, 2.0 + r, -40.0, 0.0, 0.3),
            Rabbit if (3.0..3.6).contains(&t) => one(0.05, Kind::Star, 19.0, 12.0, r * 60.0, -40.0 + r * 20.0, 0.7),
            Meditate if t > 2.0 => one(0.5, Kind::Star, r * 18.0, 6.0 + rng.range(0.0, 16.0), 0.0, -10.0, 1.0),
            Dominoes if t > 6.0 => one(0.1, Kind::Confetti(c), 30.0, 8.0, r * 70.0, -120.0, 1.0),
            Cube if t > 6.4 => one(0.15, Kind::Star, r * 12.0, 16.0, r * 20.0, -20.0, 0.7),
            Robot => one(0.5, Kind::Spark, r * 10.0, 16.0, r * 50.0, -40.0, 0.4),
            Moonwalk => one(0.4, Kind::Star, r * 12.0, 3.0, 0.0, -6.0, 0.6),
            Sneeze if (1.7..1.95).contains(&t) => one(0.02, Kind::Sweat, 8.0, 9.0, 110.0 + r * 40.0, r * 60.0, 0.5),
            Sneeze => (0.03, vec![]),
            _ => (0.3, vec![]),
        }
    }
}

/// Picks a scene for the moment, skipping recent ones.
pub fn pick(p: &Pet, w: &World, recent: &[Bit], rng: &mut Rng) -> Option<Bit> {
    let opts: Vec<(f64, Bit)> = Bit::ALL.iter().filter(|b| !recent.contains(b)).map(|&b| (b.weight(p, w), b)).filter(|x| x.0 > 0.0).collect();
    rng.weighted(&opts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn there_are_fifty_with_distinct_labels() {
        assert_eq!(Bit::ALL.len(), 50);
        assert_eq!(Bit::ALL.iter().map(|b| b.label()).collect::<HashSet<_>>().len(), 50);
    }

    #[test]
    fn every_bit_has_its_moment_and_every_moment_has_choice() {
        let mut seen = HashSet::<Bit>::new();
        let mut p = Pet::new(0.0, 0.0, 3.0, 1);
        for month in 1..=12 {
            for hour in 0..24 {
                for on in [Support::Floor, Support::Dock, Support::Window(1)] {
                    for stress in [false, true] {
                        p.support = Some(on);
                        let w = World { month, day: 20, hour, load: if stress { 1.5 } else { 0.1 }, battery: Some(if stress { 0.1 } else { 0.9 }), ..Default::default() };
                        let now: Vec<Bit> = Bit::ALL.iter().copied().filter(|b| b.weight(&p, &w) > 0.0).collect();
                        assert!(now.len() > MEMORY + 2, "{month} {hour} {on:?}: {}", now.len());
                        seen.extend(now);
                    }
                }
            }
        }
        assert_eq!(seen.len(), 50);
    }

    #[test]
    fn out_of_season_never_happens() {
        let p = Pet::new(0.0, 0.0, 3.0, 1);
        let july = World { month: 7, day: 10, hour: 13, ..Default::default() };
        for b in [Bit::Snowball, Bit::Sled, Bit::Tree, Bit::LeafPile, Bit::Telescope, Bit::LowBattery, Bit::Extinguisher] {
            assert_eq!(b.weight(&p, &july), 0.0, "{b:?}");
        }
    }

    #[test]
    fn particles_do_not_flood() {
        let mut rng = Rng::new(3);
        for &b in Bit::ALL {
            let (mut t, mut n) = (0.0, 0);
            while t < b.secs() {
                let (wait, v) = b.emit(t, &mut rng);
                assert!(wait >= 0.02, "{b:?}");
                n += v.len();
                t += wait;
            }
            assert!((n as f64) < b.secs() * 25.0, "{b:?} {n}");
        }
    }
}
