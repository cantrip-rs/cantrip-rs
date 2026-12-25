use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}{U}"), exchange::control_of_this_and_target, "{2}{U}{U}: Exchange control of this creature and target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::PHYREXIAN_INFILTRATOR
};
