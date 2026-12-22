use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, triggers::subtype_you_control_becomes_tapped::<{ lands::sub(Subtype::Merfolk) }>),
        effects::may_gain_1_life,
        "Whenever a Merfolk you control becomes tapped, you may gain 1 life.",
    )],
    ..oracle::JUDGE_OF_CURRENTS
};
