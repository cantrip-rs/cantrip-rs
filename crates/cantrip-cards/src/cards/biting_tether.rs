use cantrip_api::*;
use cantrip_mechanics::{attach, attach::attached_object, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        attach::minus_one_counter_on_enchanted_creature,
        "At the beginning of your upkeep, put a -1/-1 counter on enchanted creature.",
    )],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::BITING_TETHER
};
