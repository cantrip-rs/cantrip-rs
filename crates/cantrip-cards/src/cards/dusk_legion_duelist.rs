use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS};
use cantrip_oracle as oracle;

/// Vigilance is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        PLUS_ONE_COUNTERS_PUT_ON_THIS,
        effects::draw_a_card,
        "Whenever one or more +1/+1 counters are put on this creature, draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::DUSK_LEGION_DUELIST
};
