use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player sacrifices a creature, you may put a +1/+1 counter on this creature." (CR 701.21a, 603.2c, 122.1.) Each creature
/// sacrificed is its own trigger, the Beetle's own sacrifice included (CR 603.10a); nothing is asked once it has left (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_SACRIFICES_A_CREATURE,
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever a player sacrifices a creature, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::MORTICIAN_BEETLE
};
