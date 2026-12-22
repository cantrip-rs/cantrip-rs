use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_target;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// Goblin Assault Team: "When this creature dies, put a +1/+1 counter on target creature you control" (CR 603.10a, 122.1a): the target is chosen
/// as the trigger goes on the stack; with no other creature of yours it has no target and is removed (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        plus_one_counter_on_target,
        "When this creature dies, put a +1/+1 counter on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::GOBLIN_ASSAULT_TEAM
};
