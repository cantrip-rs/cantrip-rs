use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// "Enchant creature with mana value 2 or less" (CR 303.4a: the enchant ability is the Aura's target) and "You control
/// enchanted creature." (CR 613.1b, layer 2), for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::creature_with_mana_value_at_most::<2>)),
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::THREADS_OF_DISLOYALTY
};
