use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_if_you_sacrifice_an_untapped::<{ lands::sub(Subtype::Mountain) }>),
    abilities: &[
        mana_ability(TAP, add_each(&[Mana::C, Mana::R]), "{T}: Add {C}{R}."),
        ability(cost("{1}, {T}"), effects::damage_first_target::<1>, "{1}, {T}: This land deals 1 damage to target attacking creature.")
            .targets(&[targets::ATTACKING_CREATURE]),
    ],
    ..oracle::BALDUVIAN_TRADING_POST
};
