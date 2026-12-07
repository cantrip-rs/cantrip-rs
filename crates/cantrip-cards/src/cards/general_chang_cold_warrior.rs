use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::creature)),
        // "Put a +1/+1 counter on each Klingon you control": the Klingon is read through this ability's words once, by the
        // shared effect (CR 205.3, 612.2); all the counters are placed together (CR 101.4, 122.1, 608.2c).
        effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Klingon) }>,
        "{1}, Sacrifice a creature: Put a +1/+1 counter on each Klingon you control.",
    )],
    ..oracle::GENERAL_CHANG_COLD_WARRIOR
};
