use cantrip_api::*;
use cantrip_mechanics::{
    lands,
    statics::{itself_while_you_control_a, plus_pt},
};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 as long as you control a Mountain." and "... a Plains." (CR 604.2, 613.4c): two abilities, each
/// asking the land types, so one land with both gives both.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            itself_while_you_control_a::<{ lands::sub(Subtype::Mountain) }>,
            plus_pt::<1, 1>,
            "This creature gets +1/+1 as long as you control a Mountain.",
        ),
        static_ability(
            Layer::PtModify,
            itself_while_you_control_a::<{ lands::sub(Subtype::Plains) }>,
            plus_pt::<1, 1>,
            "This creature gets +1/+1 as long as you control a Plains.",
        ),
    ],
    ..oracle::WILD_NACATL
};
