use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put a +1/+1 counter on enchanted creature." (CR 503.1a, 122.6): the upkeep is the Aura
/// controller's own, so only the controller's upkeep triggers it.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        attach::plus_one_counter_on_enchanted_creature,
        "At the beginning of your upkeep, put a +1/+1 counter on enchanted creature.",
    )],
    ..oracle::FORCED_ADAPTATION
};
