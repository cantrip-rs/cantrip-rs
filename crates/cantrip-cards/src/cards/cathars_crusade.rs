use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters, put a +1/+1 counter on each creature you control." Once for each creature, the ones
/// entering beside this enchantment included (CR 603.2c, 603.6a); the counters go on the creatures you control as the ability
/// resolves, all at once - the one that entered if it is still there, and any that entered since (CR 608.2h, 101.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        effects::plus_one_counter_on_each_creature_you_control,
        "Whenever a creature you control enters, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::CATHARS_CRUSADE
};
