use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_if_you_sacrifice_an_untapped::<{ lands::sub(Subtype::Island) }>),
    abilities: &[
        mana_ability(TAP, add_each(&[Mana::C, Mana::U]), "{T}: Add {C}{U}."),
        ability(cost("{1}, {T}"), effects::scry_one, "{1}, {T}: Scry 1."),
    ],
    ..oracle::SOLDEVI_EXCAVATIONS
};
