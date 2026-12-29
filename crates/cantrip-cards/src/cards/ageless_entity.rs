use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever you gain life, put that many +1/+1 counters on this creature." (CR 119.3, 122.1): the life gained in that one
    // event, "you" the creature's controller (CR 109.5); the shared body for "that many" counters from a life gain.
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        effects::that_many_counters_on_self::<{ CounterKind::PlusOne as usize }>,
        "Whenever you gain life, put that many +1/+1 counters on this creature.",
    )],
    ..oracle::AGELESS_ENTITY
};
