use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{U}, {T}"),
        effects::gain_control_of_target,
        "{U}{U}, {T}: Gain control of target legendary permanent.",
    )
    .targets(&[targets::LEGENDARY_PERMANENT])],
    ..oracle::EMPRESS_GALINA
};
