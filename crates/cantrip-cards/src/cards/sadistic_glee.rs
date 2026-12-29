use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dies, put a +1/+1 counter on enchanted creature." (CR 603.2c): the creature this Aura is attached to as
/// the ability resolves (CR 608.2h); a creature that is gone gets nothing.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::CREATURE_DIES,
        attach::plus_one_counter_on_enchanted_creature,
        "Whenever a creature dies, put a +1/+1 counter on enchanted creature.",
    )],
    ..oracle::SADISTIC_GLEE
};
