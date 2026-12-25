use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND_YOU_CONTROL, targets::LAND_AN_OPPONENT_CONTROLS], exchange::control_of_two_targets),
    ..oracle::POLITICAL_TRICKERY
};
