use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// Zof Bloodbog, the back face (CR 712.9): "This land enters tapped. {T}: Add {B}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::B), "{T}: Add {B}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::ZOF_BLOODBOG
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_opponent_loses_life_you_gain_life::<4>),
    back: Some(&BACK),
    ..oracle::ZOF_CONSUMPTION
};
