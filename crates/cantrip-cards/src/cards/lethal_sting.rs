use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target),
    // "As an additional cost to cast this spell, put a -1/-1 counter on a creature you control" (CR 118.8, 601.2h): no blighting. No
    // creature that can have the counter, no cast (the ruling).
    additional_cost: Some(counters::PUT_A_MINUS_ONE_ON_A_CREATURE_YOU_CONTROL),
    ..oracle::LETHAL_STING
};
