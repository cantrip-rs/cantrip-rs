use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}"), regenerate::this_effect, "{W}: Regenerate this creature.")],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself_while_you_control_a::<{ lands::sub(Subtype::Plains) }>,
        statics::plus_pt::<1, 1>,
        "This creature gets +1/+1 as long as you control a Plains.",
    )],
    ..oracle::HEDGE_TROLL
};
