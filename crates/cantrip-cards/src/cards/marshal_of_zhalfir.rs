use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>,
        statics::plus_pt::<1, 1>,
        "Other Knights you control get +1/+1.",
    )],
    abilities: &[ability(cost("{W}{U}").and(TAP), effects::tap_targets, "{W}{U}, {T}: Tap another target creature.")
        .targets(&[targets::OTHER_CREATURE])],
    ..oracle::MARSHAL_OF_ZHALFIR
};
