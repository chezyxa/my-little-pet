//! Находки: что можно выудить на рыбалке или откопать в Корзине.

use crate::pet::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

impl Rarity {
    pub fn label(self) -> &'static str {
        match self {
            Rarity::Common => "обычная",
            Rarity::Uncommon => "необычная",
            Rarity::Rare => "редкая",
            Rarity::Legendary => "легендарная",
        }
    }
    fn weight(self) -> f64 {
        match self {
            Rarity::Common => 10.0,
            Rarity::Uncommon => 4.0,
            Rarity::Rare => 1.5,
            Rarity::Legendary => 0.5,
        }
    }
}

pub struct Find {
    /// Имя в файле; менять нельзя.
    pub key: &'static str,
    pub name: &'static str,
    pub rarity: Rarity,
    /// Встречается и в Корзине.
    pub trash: bool,
    pub art: &'static [&'static str],
}

const fn f(key: &'static str, name: &'static str, rarity: Rarity, trash: bool, art: &'static [&'static str]) -> Find {
    Find { key, name, rarity, trash, art }
}

use Rarity::*;

pub const ALL: &[Find] = &[
    f("fish", "Рыбка", Common, false, &["...b...", "..bbb..", ".bbkbb.", ".bbbbb.", "..ccb..", "...b...", "..bbb..", ".bb.bb."]),
    f("boot", "Старый ботинок", Common, true, &[".nnnn..", ".NNNN..", ".nnnn..", ".nnnw..", ".nnnnnn", "nnnnnnn", "kkkkkkk"]),
    f("can", "Консервная банка", Common, true, &["....ss.", "...s...", ".sssss.", ".rrrrr.", ".rwwwr.", ".rrrrr.", ".SSSSS."]),
    f("weed", "Водоросли", Common, false, &["..g...g", ".gg..gg", ".G..gG.", "..g.G..", "..gg.g.", ".gG.gg.", "..gGg..", "..GGG.."]),
    f("shell", "Ракушка", Common, false, &["..mmm..", ".mwmwm.", "mwmwmwm", "mwmwmwm", ".mwmwm.", "..MMM.."]),
    f("stick", "Ветка", Common, false, &["......n", "gg...n.", ".ggnn..", "..nn...", ".nn.gg.", "nN...g.", "N......"]),
    f("button", "Пуговица", Common, true, &["..bbb..", ".bcccb.", "bckbkcb", "bcbbbcb", "bckbkcb", ".bcccb.", "..BBB.."]),
    f("sock", "Одинокий носок", Common, true, &["..wwww.", "..rrrr.", "..wwww.", "..rrrr.", ".wwwww.", "rrrrrr.", "rrrrr.."]),
    f("duck", "Резиновая уточка", Uncommon, true, &["..yyy...", ".yykyy..", "rryyyy..", "..yyy..y", ".yyyyyyy", ".yyYYyyy", "..yyyyy."]),
    f("star", "Морская звезда", Uncommon, false, &["...o...", "...o...", "ooowooo", ".owoqo.", ".ooooo.", ".oo.oo.", "O.....O"]),
    f("crab", "Крабик", Uncommon, false, &["rr....rr", "r......r", ".r.kk.r.", ".rrrrrr.", "rrwrrwrr", ".RrrrrR.", "R.R..R.R"]),
    f("key", "Ключ от неизвестно чего", Uncommon, true, &["..yyy..", ".yy.yy.", ".yy.yy.", "..yyy..", "...Y...", "...Yyy.", "...Y...", "...Yyy."]),
    f("coin", "Монетка", Uncommon, true, &["..yyy..", ".ywwyy.", "ywyYyyY", "ywyYyyY", "yyyYyyY", ".yyyyY.", "..YYY.."]),
    f("floppy", "Дискета", Uncommon, true, &["BBsssBB.", "BBsBsBBB", "BBsssBBB", "BBBBBBBB", "BwwwwwwB", "BwSSSSwB", "BwwwwwwB"]),
    f("bottle", "Письмо в бутылке", Rare, false, &["...n...", "...n...", "..ggg..", ".gcccg.", ".gwwwg.", ".gwrwg.", ".gwwwg.", ".GGGGG."]),
    f("pearl", "Жемчужина", Rare, false, &["..PPPP..", ".PppppP.", ".PpwwpP.", "..wwww..", ".Pwwsp..", ".PpsspP.", "..PPPP.."]),
    f("compass", "Компас", Rare, true, &["...Y...", "..YYY..", ".YwrwY.", "YwwrwwY", "YwwkwwY", "YwwbwwY", ".YwbwY.", "..YYY.."]),
    f("goldfish", "Золотая рыбка", Rare, false, &["...y...", "..yyy..", ".yykyy.", ".ywyyy.", ".yyyyy.", "..YyY..", "...y...", ".yyYyy.", "yy...yy"]),
    f("crystal", "Волшебный кристалл", Legendary, false, &["...w...", "..wcp..", ".wccpp.", ".wccpp.", ".wccpP.", ".cccpP.", "..ccP..", "...P..."]),
    f("chest", "Сундук с сокровищами", Legendary, false, &["..y.ry..", ".yyyyby.", "NnnnnnnN", "NYYYYYYN", "NnnyynnN", "NnnkknnN", "NNNNNNNN"]),
];

/// Случайная находка с учётом редкости.
pub fn roll(rng: &mut Rng, trash: bool) -> usize {
    let opts: Vec<(f64, usize)> =
        ALL.iter().enumerate().filter(|(_, x)| x.trash || !trash).map(|(i, x)| (x.rarity.weight(), i)).collect();
    rng.weighted(&opts).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sound() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|b| b.key != a.key && b.name != a.name));
            assert!(a.art.len() <= 9 && a.art.iter().all(|r| r.len() == a.art[0].len() && r.len() <= 8), "{}", a.key);
            let known = |ch: char| ch == '.' || crate::canvas::color(ch).is_some();
            assert!(a.art.iter().all(|r| r.chars().all(known)), "{}", a.key);
        }
    }

    #[test]
    fn everything_drops_and_rare_is_rare() {
        let mut rng = Rng::new(77);
        let mut n = vec![0; ALL.len()];
        for _ in 0..20_000 {
            n[roll(&mut rng, false)] += 1;
            assert!(ALL[roll(&mut rng, true)].trash);
        }
        assert!(n.iter().all(|&k| k > 0));
        let max = |r| ALL.iter().zip(&n).filter(|(x, _)| x.rarity == r).map(|(_, k)| *k).max().unwrap();
        assert!(max(Common) > max(Uncommon) && max(Uncommon) > max(Rare) && max(Rare) > max(Legendary));
    }
}
