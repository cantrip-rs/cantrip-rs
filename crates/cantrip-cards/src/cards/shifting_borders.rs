use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND.between(2, 2)], exchange::control_of_two_targets),
    splice: Some(Splice::onto_arcane(cost("{3}{U}"))),
    ..oracle::SHIFTING_BORDERS
};
