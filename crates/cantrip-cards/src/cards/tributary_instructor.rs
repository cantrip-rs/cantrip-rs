use cantrip_api::*;
use cantrip_mechanics::{effects, mentor, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_a_plus_one_counter_dies),
            effects::draw_a_card,
            "Whenever a creature you control with a +1/+1 counter on it dies, draw a card.",
        ),
    ],
    ..oracle::TRIBUTARY_INSTRUCTOR
};
