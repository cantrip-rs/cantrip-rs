use cantrip_api::*;
use cantrip_mechanics::{prepare, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<2>),
        prepare::become_prepared,
        "Whenever you attack with two or more creatures, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)",
    )],
    prepare: Some(&crate::replenish::CARD),
    ..oracle::EIGANJO_DYNASTORIAN
};
