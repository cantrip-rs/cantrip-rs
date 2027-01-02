use cantrip_api::*;
use cantrip_mechanics::{fight, mana, targets};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::KHALNI_TERRITORY
};

/// "Target creature you control fights target creature you don't control." (CR 701.14a-b): with either target illegal as it
/// resolves, no damage is dealt (ruling 2020-09-25).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], fight::first_target_fights_second),
    back: Some(&BACK),
    ..oracle::KHALNI_AMBUSH
};
