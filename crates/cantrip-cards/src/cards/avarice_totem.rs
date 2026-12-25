use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}"), exchange::control_of_this_and_target, "{5}: Exchange control of this artifact and target nonland permanent.")
        .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::AVARICE_TOTEM
};
