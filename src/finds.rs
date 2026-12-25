//! Finds: 14 places with six finds each, from two common ones to a legendary one.
//! Which place gives what, how rare it is, and luck.

use crate::bits::{self, Bit};
use crate::pet::Rng;
use crate::places::Place;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn label(self) -> &'static str {
        ["Common", "Uncommon", "Rare", "Epic", "Legendary"][self as usize]
    }
    /// Together with two common finds a set adds up to 100.
    pub fn weight(self) -> f64 {
        [30.0, 22.0, 11.0, 5.0, 2.0][self as usize]
    }
}

/// Finds in a set.
pub const SET: usize = 6;
pub const SPOTS: usize = 14;
pub const RARITIES: [Rarity; SET] = [Rarity::Common, Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];

/// Where finds come from. The order matches the sets in `ALL`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Pond,
    NightPond,
    Trash,
    Mine,
    Beach,
    Camp,
    Workshop,
    Studio,
    Post,
    Stage,
    Trail,
    Arcade,
    Garden,
    Games,
}

impl Spot {
    pub const ALL: [Spot; SPOTS] = [
        Spot::Pond, Spot::NightPond, Spot::Trash, Spot::Mine, Spot::Beach, Spot::Camp, Spot::Workshop, Spot::Studio, Spot::Post, Spot::Stage, Spot::Trail, Spot::Arcade, Spot::Garden, Spot::Games,
    ];

    pub fn label(self) -> &'static str {
        ["Pond", "Night pond", "Trash", "Mine", "Beach", "Camp", "Workshop", "Studio", "Post office", "Stage", "Trail", "Arcade", "Garden", "Playtime"][self as usize]
    }

    /// How to get there.
    pub fn hint(self) -> &'static str {
        [
            "Fishing between 6:00 and 20:00",
            "Fishing between 20:00 and 6:00",
            "Digging in the Trash",
            "Swinging a pickaxe on a terminal",
            "Surfing on a browser; paddling pools and sandcastles",
            "Camping on a calendar; stargazing",
            "Building on a code editor; robot dances",
            "Painting on a graphics app; taking selfies",
            "Delivering mail on a mail or chat app; typing a novel, flying paper planes",
            "Performing on a music app; playing an instrument",
            "Hiking on Finder; looking far away",
            "Playing a game, most often while you play too",
            "Watering the flower; leaves, mushrooms and butterflies",
            "Playing with the cursor: toys, tickling, high fives, hide and seek",
        ][self as usize]
    }

    pub fn of_place(p: Place) -> Spot {
        match p {
            Place::Mine => Spot::Mine,
            Place::Wave => Spot::Beach,
            Place::Stage => Spot::Stage,
            Place::Camp => Spot::Camp,
            Place::Build => Spot::Workshop,
            Place::Studio => Spot::Studio,
            Place::Post => Spot::Post,
            Place::Trail => Spot::Trail,
        }
    }

    /// Little scenes lead somewhere too, so no set depends on owning a certain app.
    pub fn of_bit(b: Bit) -> Option<Spot> {
        Some(match b {
            Bit::Pool | Bit::SandCastle => Spot::Beach,
            Bit::Telescope => Spot::Camp,
            Bit::Robot => Spot::Workshop,
            Bit::Selfie => Spot::Studio,
            Bit::Typewriter | Bit::PaperPlane => Spot::Post,
            Bit::Drums | Bit::Sax | Bit::Radio => Spot::Stage,
            Bit::Binoculars => Spot::Trail,
            Bit::LeafPile | Bit::Mushroom | Bit::Butterfly => Spot::Garden,
            b if bits::GAMES.contains(&b) => Spot::Arcade,
            _ => return None,
        })
    }

    /// The finds of this place.
    pub fn range(self) -> std::ops::Range<usize> {
        let i = self as usize * SET;
        i..i + SET
    }

    /// Every day one place is lucky: finds are more frequent and rare ones twice as likely.
    pub fn lucky(month: u32, day: u32) -> Spot {
        Spot::ALL[((month * 3 + day * 5) % SPOTS as u32) as usize]
    }
}

pub struct Find {
    /// Name in the file; must not change.
    pub key: &'static str,
    pub name: &'static str,
    pub art: &'static [&'static str],
}

const fn f(key: &'static str, name: &'static str, art: &'static [&'static str]) -> Find {
    Find { key, name, art }
}

pub const ALL: &[Find] = &[
    // Pond
    f("fish", "Little fish", &["...b...", "..bbb..", ".bbkbb.", ".bbbbb.", "..ccb..", "...b...", "..bbb..", ".bb.bb."]),
    f("boot", "Old boot", &[".nnnn..", ".NNNN..", ".nnnn..", ".nnnw..", ".nnnnnn", "nnnnnnn", "kkkkkkk"]),
    f("shell", "Seashell", &["..mmm..", ".mwmwm.", "mwmwmwm", "mwmwmwm", ".mwmwm.", "..MMM.."]),
    f("crab", "Little crab", &["rr....rr", "r......r", ".r.kk.r.", ".rrrrrr.", "rrwrrwrr", ".RrrrrR.", "R.R..R.R"]),
    f("goldfish", "Goldfish", &["...y...", "..yyy..", ".yykyy.", ".ywyyy.", ".yyyyy.", "..YyY..", "...y...", ".yyYyy.", "yy...yy"]),
    f("crown", "Frog prince's crown", &["y..y..y", "yy.y.yy", "yyyyyyy", "yryryby", "yyyyyyy", "YYYYYYY"]),
    // NightPond
    f("weed", "Seaweed", &["..g...g", ".gg..gg", ".G..gG.", "..g.G..", "..gg.g.", ".gG.gg.", "..gGg..", "..GGG.."]),
    f("star", "Starfish", &["...o...", "...o...", "ooowooo", ".owoqo.", ".ooooo.", ".oo.oo.", "O.....O"]),
    f("glowfish", "Lantern fish", &["..yy....", ".S..S...", "S.dddd.d", ".dddddd.", "dwkdddd.", "dddddd.d", ".wdwd..."]),
    f("bottle", "Message in a bottle", &["...n...", "...n...", "..ggg..", ".gcccg.", ".gwwwg.", ".gwrwg.", ".gwwwg.", ".GGGGG."]),
    f("pearl", "Pearl", &["..PPPP..", ".PppppP.", ".PpwwpP.", "..wwww..", ".Pwwsp..", ".PpsspP.", "..PPPP.."]),
    f("chest", "Treasure chest", &["..y.ry..", ".yyyyby.", "NnnnnnnN", "NYYYYYYN", "NnnyynnN", "NnnkknnN", "NNNNNNNN"]),
    // Trash
    f("can", "Tin can", &["....ss.", "...s...", ".sssss.", ".rrrrr.", ".rwwwr.", ".rrrrr.", ".SSSSS."]),
    f("sock", "Lonely sock", &["..wwww.", "..rrrr.", "..wwww.", "..rrrr.", ".wwwww.", "rrrrrr.", "rrrrr.."]),
    f("button", "Button", &["..bbb..", ".bcccb.", "bckbkcb", "bcbbbcb", "bckbkcb", ".bcccb.", "..BBB.."]),
    f("duck", "Rubber duck", &["..yyy...", ".yykyy..", "rryyyy..", "..yyy..y", ".yyyyyyy", ".yyYYyyy", "..yyyyy."]),
    f("floppy", "Floppy disk", &["BBsssBB.", "BBsBsBBB", "BBsssBBB", "BBBBBBBB", "BwwwwwwB", "BwSSSSwB", "BwwwwwwB"]),
    f("lamp", "Magic lamp", &["...r....", "..yyy...", "y.yyy.yy", "yyyyyy.y", ".yyyyyyy", "..yyyyy.", "...YY...", "..YYYY.."]),
    // Mine
    f("coal", "Lump of coal", &["..ddd..", ".dSSdd.", "ddSdddd", "dddddSd", "ddkddSk", ".dkkddk", "..kkkk."]),
    f("copper", "Copper ore", &["..sss..", ".soqss.", "soqosSs", "ssossoS", "sSssoqS", ".SsoooS", "..SSSS."]),
    f("minelamp", "Miner's lamp", &["..SSS..", ".S...S.", ".SSSSS.", ".yywyy.", ".ywwwy.", ".yywyy.", ".SSSSS.", "SSSSSSS"]),
    f("fossil", "Ammonite", &["..ttt..", ".tnnnt.", "tntttnt", "tntnntt", "tnttttt", ".tnnnnt", "..tttt."]),
    f("ruby", "Ruby", &[".mmmmm.", "mrwrrrm", "rrwrrrR", ".rrrrR.", ".rrrrR.", "..rrR..", "...R..."]),
    f("crystal", "Magic crystal", &["...w...", "..wcp..", ".wccpp.", ".wccpp.", ".wccpP.", ".cccpP.", "..ccP..", "...P..."]),
    // Beach
    f("seaglass", "Sea glass", &["..ccc..", ".cwgcc.", "cwgggcc", "cggggGc", ".cgGGc.", "..ccc.."]),
    f("coconut", "Coconut", &["..nnn..", ".nNnnn.", "nNkNknN", "nnNNNnN", "nnNkNnN", ".nnnnN.", "..NNN.."]),
    f("shades", "Sunglasses", &["d......d", "dkkddkkd", "dkwkdkwd", "dkkddkkd", ".dd..dd."]),
    f("anchor", "Small anchor", &["..SSS..", "..S.S..", "..SSS..", "SSSSSSS", "...S...", "S..S..S", "SS.S.SS", ".SSSSS.", "...S..."]),
    f("ship", "Ship in a bottle", &[".cccccc.", "ccwwccck", "cwwwwcnn", "cwwwwcnn", "cNNNNcck", ".cbbbcc."]),
    f("trident", "Sea king's trident", &["y..y..y", "y..y..y", "y..y..y", "yyyyyyy", "..YyY..", "...y...", "...y...", "...y...", "...Y..."]),
    // Camp
    f("stick", "Twig", &["......n", "gg...n.", ".ggnn..", "..nn...", ".nn.gg.", "nN...g.", "N......"]),
    f("marshmallow", "Marshmallow", &[".wwww.", "wwwwws", "wwwwws", "wwttws", ".wnnw.", "..n...", "..n...", "..n..."]),
    f("acorn", "Acorn", &["...N...", ".nNNNn.", "nNnNnNn", "NNNNNNN", ".tttnt.", ".ttttn.", "..ttn..", "...n..."]),
    f("compass", "Compass", &["...Y...", "..YYY..", ".YwrwY.", "YwwrwwY", "YwwkwwY", "YwwbwwY", ".YwbwY.", "..YYY.."]),
    f("fireflies", "Jar of fireflies", &[".SSSSS.", ".cSSSc.", "c.y..cc", "c...y.c", "c.y...c", "cy...yc", "c..y..c", ".ccccc."]),
    f("meteor", "Fallen star", &["......yy", "....yyw.", "y..yyw..", ".yyyy...", ".ywwyy..", "yywwyy..", ".yyyyy..", "..yYy...", "..Y.Y..."]),
    // Workshop
    f("bolt", "Bolt", &["sssssss", "sSsssSs", ".SSSSS.", "..sss..", "..SsS..", "..sss..", "..SsS..", "..sss.."]),
    f("gear", "Gear", &["..s.s...", "s.sss.s.", ".sssss..", "ss.S.ss.", ".sSSSs..", "ss.S.ss.", ".sssss..", "s.sss.s.", "..s.s..."]),
    f("spring", "Spring", &["sssssss", "S.....S", ".SSSSS.", "s.....s", ".sssss.", "S.....S", ".SSSSS.", "sssssss"]),
    f("bulb", "Light bulb", &["..yyy..", ".ywyyy.", "ywyyyyy", "yyyoyyy", ".yyoyy.", "..yoy..", "..SSS..", "..sss..", "...S..."]),
    f("robot", "Tiny robot", &["...r...", "...S...", ".sssss.", ".scscs.", ".sssss.", "b.SSS.b", "bbSySbb", "..SSS..", "..S.S.."]),
    f("wrench", "Golden wrench", &["yy...yy", "yy...yy", ".yyyyy.", "..yyy..", "...yY..", "...yY..", "..yyY..", "..y.Y..", "..yyY.."]),
    // Studio
    f("pencil", "Pencil stub", &["......mm", ".....smm", "....yys.", "...yyY..", "..yyY...", ".yyY....", "tyY.....", "ktt....."]),
    f("paint", "Paint tube", &["..SSS..", ".bbbbb.", ".bwwwb.", ".bwbwb.", ".bwwwb.", ".bbbbb.", ".sssss.", "sssssss"]),
    f("brush", "Paintbrush", &["......rr", ".....rr.", "....rr..", "...ss...", ".Nss....", "NnN.....", "nNN.....", "nn......"]),
    f("palette", "Palette", &["..tttt..", ".trttbt.", "ttttttyt", "tgttt.tt", "tttt...t", ".tpttttt", "..ttttt."]),
    f("vase", "Ancient vase", &[".OOOOO.", "..ooo..", ".okoko.", "ooooooo", "kokokok", "ooooooo", ".okoko.", "..ooo..", ".OOOOO."]),
    f("masterpiece", "Tiny masterpiece", &["YyyyyyyY", "yccccwwy", "yccyyccy", "ycyyyycy", "yggggggy", "ygGgGGgy", "YyyyyyyY"]),
    // Post
    f("stamp", "Stamp", &["w.w.w.w.", ".rrrrrrw", "wrwwyrr.", ".rwwwwrw", "wrgwwgr.", ".rggggrw", "wrrrrrr.", ".w.w.w.w"]),
    f("letter", "Lost letter", &["wwwwwwww", "wswwwwsw", "wwswwsww", "wwwsswww", "wwwrrwww", "wwwwwwww", "ssssssss"]),
    f("postcard", "Postcard", &["wwwwwwww", "wcccwrrw", "wcyywrrw", "wbbbwwww", "wttbwSSw", "wtttwSSw", "wwwwwwww"]),
    f("seal", "Wax seal", &["..rrrr..", ".rrRRrr.", "rrRrrRrr", "rRrwwrRr", "rRrwwrRr", "rrRrrRrr", ".rrRRrr.", "..rr.rr."]),
    f("crane", "Paper crane", &["p......m", "pp....mm", ".pp..mm.", ".pppmm..", "kpppmmm.", ".p.pmmmm", "...pm..m", "...p...."]),
    f("goldletter", "Golden letter", &["yyyyyyyy", "yYyyyyYy", "yyYyyYyy", "yyyYYyyy", "yyyrryyy", "yyyyyyyy", "YYYYYYYY"]),
    // Stage
    f("pick", "Guitar pick", &["ppppppp", "pwppppp", "pwppppP", ".ppppP.", ".ppppP.", "..ppP..", "...P..."]),
    f("bell", "Little bell", &["...Y...", "..yyy..", ".ywyyy.", ".ywyyy.", ".yyyyY.", "yyyyyYY", "YYYYYYY", "...N..."]),
    f("cassette", "Cassette", &["dddddddd", "dmmmmmmd", "dwwwwwwd", "dwkwwkwd", "dwwwwwwd", "ddSSSSdd", "dddddddd"]),
    f("vinyl", "Vinyl record", &["..kkkk..", ".kSkkdk.", "kSkrrkdk", "kkrwyrkk", "kkryyrkk", "kdkrrkSk", ".kdkkSk.", "..kkkk.."]),
    f("musicbox", "Music box", &["...mw...", "...mm...", "..mmmm..", "...tt...", "NnnnnnnN", "nyynnyyn", "nnnyynnY", "nnnnnnnN", "NNNNNNNN"]),
    f("mic", "Golden microphone", &["..yyy..", ".ywyYy.", ".yYyyY.", ".yyYyy.", "..YYY..", "..yYY..", "..yyY..", "...yY..", "...YY.."]),
    // Trail
    f("pebble", "Round pebble", &["..ssss..", ".swssss.", "swssssSs", "ssssSsss", "sSssssSS", ".SSSSSS."]),
    f("feather", "Feather", &["......ww", "....wccb", "...wcbb.", "..wcbbb.", ".wcbbb..", ".cbbb...", ".cbb....", ".s......", "s......."]),
    f("key", "Mystery key", &["..yyy..", ".yy.yy.", ".yy.yy.", "..yyy..", "...Y...", "...Yyy.", "...Y...", "...Yyy."]),
    f("coin", "Old coin", &["..yyy..", ".ywwyy.", "ywyYyyY", "ywyYyyY", "yyyYyyY", ".yyyyY.", "..YYY.."]),
    f("idol", "Golden idol", &[".yy.yy.", ".yyyyy.", "yykykyy", ".yyyyy.", ".yRRRy.", "y.yyy.y", "yyyYyyy", ".yyyyy.", "YYYYYYY"]),
    f("egg", "Dragon egg", &["...gg...", "..gggg..", ".gwggGg.", ".ggggGG.", "ggGggggG", "gGGgggGg", "gggGgGGg", ".gggggG.", "..GGGG.."]),
    // Arcade
    f("token", "Arcade token", &["..SSSS..", ".SssssS.", "SssyyssS", "SsyssysS", "SsyssysS", "SssyyssS", ".SssssS.", "..SSSS.."]),
    f("pixelheart", "Pixel heart", &[".rr..rr.", "rwrrrrrr", "rrrrrrrr", "rrrrrrrR", ".rrrrrR.", "..rrrR..", "...rR..."]),
    f("die", "Six-sided die", &["wwwwwww", "wkwwwkw", "wwwwwww", "wwwkwww", "wwwwwww", "wkwwwks", "wssssss"]),
    f("joystick", "Joystick", &["..rrr..", "..rwr..", "..rrr..", "...S...", "...S...", ".ddSdd.", "ddddydd", "ddddddd", "kkkkkkk"]),
    f("cartridge", "Old cartridge", &["SSSSSSSS", "SssssssS", "SwwwwwwS", "SwrwwbwS", "SwwyywwS", "SwwwwwwS", "SSSSSSSS", ".SYYYYS."]),
    f("cup", "Champion's cup", &["yyyyyyy", "YywyyyY", "yywyyyy", "YywyyyY", ".yyyyy.", "..yyy..", "...Y...", "..yyy..", ".NNNNN."]),
    // Garden
    f("leaf", "Red leaf", &["...r...", "r.rrr.r", "rrroorr", ".rooor.", "rroorrr", ".rrorr.", "...n...", "...n..."]),
    f("ladybug", "Ladybug", &["..kkk..", ".kwkwk.", ".rrkrr.", "rkrkrkr", "rrrkrrr", "rkrkrkr", ".rrkrr."]),
    f("mushroom", "Mushroom", &["..rrrr..", ".rwrrwr.", "rrrrrrrr", "rwrrrwrr", "RRRRRRRR", "..wwws..", "..wwws..", "..wwws.."]),
    f("butterfly", "Butterfly", &["bb.kk.bb", "bcbkkbcb", "bcckkccb", ".bbkkbb.", "..pkkp..", ".ppkkpp.", ".pmppmp.", "..p..p.."]),
    f("clover", "Four-leaf clover", &["..gg.gg.", ".ggGgGgg", ".gGgGgGg", "..gGGGg.", ".gGgGgGg", ".ggGgGgg", "..ggGgg.", "....G...", "...G...."]),
    f("apple", "Golden apple", &["....N.gg", "...N.gg.", ".yyNyyy.", "ywyyyyyy", "ywyyyyyY", "yyyyyyyY", ".yyyyyY.", "..yYYY.."]),
    // Games
    f("yarn", "Ball of yarn", &["..mmmm..", ".mMmmMm.", "mMmmMmmm", "mmmMmmMm", "mmMmmMmm", ".MmmMmm.", "..mmmm.m", "......mm"]),
    f("biscuit", "Half-eaten cookie", &["..tttt..", ".ttNt...", "tttttt..", "tNttNt..", "tttttttt", "ttNtttNt", ".tttttt.", "..tttt.."]),
    f("yoyo", "Yo-yo", &["...w....", "...w....", "..bbbb..", ".bbwwbb.", ".bwrrwb.", ".bwrrwb.", ".bbwwbb.", "..BBBB.."]),
    f("whistle", "Trainer's whistle", &["......s.", ".....s.s", "yyyyyys.", "ykkyyyy.", "yyyyyy..", "yyyYyy..", ".yyyy..."]),
    f("medal", "Best friend's medal", &["rr...bb", ".rr.bb.", "..rwb..", "..yyy..", ".yymyy.", "yymmmyy", ".yymyy.", "..YYY.."]),
    f("wishstar", "Wishing star", &["....w...", "...wyw..", "wwwyyyww", ".wyyyyw.", "..wyyw..", ".wyyyyw.", ".wyw.wyw", "ww....ww"]),
];

pub fn rarity(i: usize) -> Rarity {
    RARITIES[i % SET]
}

pub fn spot(i: usize) -> Spot {
    Spot::ALL[i / SET % Spot::ALL.len()]
}

/// What the pet needs to know about the collection to try its luck.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Bag {
    /// One bit for every find already made.
    pub known: u128,
    /// Repeats in a row in each place.
    pub dry: [u8; SPOTS],
}

impl Bag {
    pub fn has(&self, i: usize) -> bool {
        self.known >> i & 1 == 1
    }
}

/// A random find from a place. Every repeat makes the missing ones likelier, so any set can be finished.
pub fn roll(rng: &mut Rng, at: Spot, bag: &Bag, lucky: bool) -> usize {
    let hope = 1.0 + 0.12 * bag.dry[at as usize] as f64;
    let opts: Vec<(f64, usize)> = at
        .range()
        .map(|i| {
            let r = rarity(i);
            let mut w = r.weight();
            if lucky && r >= Rarity::Rare {
                w *= 2.0;
            }
            (if bag.has(i) { w } else { w * hope }, i)
        })
        .collect();
    rng.weighted(&opts).unwrap_or(at.range().start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sound() {
        assert_eq!(ALL.len(), Spot::ALL.len() * SET);
        assert!(ALL.len() <= 128, "the bag has a bit for each");
        assert!(Spot::ALL.iter().enumerate().all(|(i, s)| *s as usize == i));
        for (i, a) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|b| b.key != a.key && b.name != a.name && b.art != a.art), "{}", a.key);
            assert!(a.art.len() <= 9 && a.art.iter().all(|r| r.len() == a.art[0].len() && r.len() <= 8), "{}", a.key);
            let known = |ch: char| ch == '.' || crate::canvas::color(ch).is_some();
            assert!(a.art.iter().all(|r| r.chars().all(known)), "{}", a.key);
        }
        // Finds from earlier versions must not be lost.
        for k in ["fish", "boot", "can", "weed", "shell", "stick", "button", "sock", "duck", "star", "crab", "key", "coin", "floppy", "bottle", "pearl", "compass", "goldfish", "crystal", "chest"] {
            assert!(ALL.iter().any(|x| x.key == k), "{k}");
        }
    }

    #[test]
    fn rare_is_rare_and_luck_helps() {
        let mut rng = Rng::new(77);
        let bag = Bag { known: u128::MAX, ..Default::default() };
        let mut count = |lucky| {
            let mut n = [0; SET];
            for _ in 0..20_000 {
                let i = roll(&mut rng, Spot::Camp, &bag, lucky);
                assert_eq!(spot(i), Spot::Camp);
                n[i % SET] += 1;
            }
            n
        };
        let (n, l) = (count(false), count(true));
        assert!(n[1] > n[2] && n[2] > n[3] && n[3] > n[4] && n[4] > n[5] && n[5] > 200, "{n:?}");
        assert!(l[5] > n[5] * 3 / 2 && l[3] > n[3] * 3 / 2, "{n:?} {l:?}");
    }

    #[test]
    fn every_place_gets_its_lucky_day() {
        let mut n = [0; SPOTS];
        for (m, d) in (1..=12).flat_map(|m| (1..=30).map(move |d| (m, d))) {
            assert_ne!(Spot::lucky(m, d), Spot::lucky(m, d + 1));
            n[Spot::lucky(m, d) as usize] += 1;
        }
        assert!(n.iter().all(|k| (20..=36).contains(k)), "{n:?}");
    }

    /// How long a set takes: long enough to be a goal, short enough to be reached.
    #[test]
    fn a_set_can_be_finished() {
        let mut all: Vec<u32> = (0..400)
            .map(|seed| {
                let mut home = crate::home::Home::parse("");
                let mut rng = Rng::new(seed * 7919 + 1);
                let mut n = 0;
                while Spot::Mine.range().any(|i| home.count(i) == 0) {
                    let i = roll(&mut rng, Spot::Mine, &home.bag(), false);
                    home.apply(crate::home::Event::Found(i), 0);
                    n += 1;
                }
                n
            })
            .collect();
        all.sort();
        println!("finds to finish a set: median {}, 95% {}, worst {}", all[200], all[380], all[399]);
        assert!((15..45).contains(&all[200]) && all[399] < 120, "{} {}", all[200], all[399]);
    }
}
