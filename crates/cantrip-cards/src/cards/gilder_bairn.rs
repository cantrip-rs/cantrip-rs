use cantrip_api::*;
use cantrip_mechanics::{double, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G/U}, {Q}"),
        double::each_kind_of_counter_on_each_target,
        "{2}{G/U}, {Q}: Double the number of each kind of counter on target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::GILDER_BAIRN
};
