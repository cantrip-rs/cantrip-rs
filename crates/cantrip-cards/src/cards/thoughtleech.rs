use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(
                EventMask::TAPPED,
                triggers::subtype_an_opponent_controls_becomes_tapped::<{ lands::sub(Subtype::Island) }>,
            ),
            effects::may_gain_1_life,
            "Whenever an Island an opponent controls becomes tapped, you may gain 1 life.",
        ),
    ],
    ..oracle::THOUGHTLEECH
};
