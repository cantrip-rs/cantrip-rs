use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "put a +1/+1 counter on each other creature you control" (CR 122.1): the creatures the controller controls as it resolves,
/// not this one. Enrage: CR 207.2c, 603.2c, 510.2, 113.7a.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::plus_one_counter_on_each_other_creature_you_control,
        "Enrage \u{2014} Whenever this creature is dealt damage, put a +1/+1 counter on each other creature you control.",
    )],
    ..oracle::BELLOWING_AEGISAUR
};
