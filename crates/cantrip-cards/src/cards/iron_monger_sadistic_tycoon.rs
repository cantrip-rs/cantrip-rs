use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// Flying is a core keyword. "Whenever a creature you control connives, put a +1/+1 counter on each Villain you control." (CR
/// 701.50, 122.1): every Villain you control as it resolves, Iron Monger among them, "Villain" read through its words (CR 612).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_CONNIVES,
        effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Villain) }>,
        "Whenever a creature you control connives, put a +1/+1 counter on each Villain you control.",
    )],
    ..oracle::IRON_MONGER_SADISTIC_TYCOON
};
